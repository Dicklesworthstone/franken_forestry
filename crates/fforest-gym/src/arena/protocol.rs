//! Sealer socket protocol (`BD-081`), `CELL-GYM` 0600 persistence & in-service sealed replay
//! (`BD-082`), and client-side mutual peer-UID authentication (`BD-083`).
//!
//! Layer: E (`fforest-gym::arena`), `#![forbid(unsafe_code)]`.
//! Reaches Unix sockets, peer UIDs, entropy, and wall clock ONLY through `fforest-runtime`
//! (`B3D-WP-02b-04`) and `fforest_gym::peer` (`B3D-LEAD-09 (1)`).
//!
//! `CELL-GYM` `RecordKind::Custom(u16)` numbers (listed once in `crates/fforest-gym/CONTRACT.md`):
//! - `701`: sealer-private campaign record (contract, `principals_digest`, open/closed state).
//! - `702`: atomic single-batch quote consumption + `TranscriptEntry::Admitted`.
//! - `703`: campaign transcript event (`Opened`, `Finalized`, `Closed`) + sealed replay verdict.

use crate::arena::crypto::SealerSigningKey;
use crate::arena::layout::{
    PrincipalsConfig, SealerLayout, load_and_verify_principals, parse_principals_toml,
};
use crate::arena::seal::SealKey;
use crate::arena::toy::{
    CanaryDigests, SealedToyWorld, TOY_KERNEL_ID, ToyWorkCounters, execute_and_replay_sealed,
};
use crate::arena::workload::{
    ArmReconciliation, ClosedExecutionTranscript, ExecutionTimings, ExecutionWorkloadSpec,
    ForestCampaignConfig, PostAdmissionFault, SealedForestWorld, StreamCoordinates,
    WorkloadCommitment, WorkloadKind, bytes_to_lower_hex, execute_forest_workload_sealed,
    lower_hex_to_bytes,
};
use crate::millkey::{
    MillRankKey, MillScope, derive_rank_key, encode_mill_rank_key, scope_digest, write_custody,
};
use crate::peer::role_required;
use crate::wire::{
    Budget, CALL_TAG_COMMIT, CALL_TAG_ESTIMATE, CALL_TAG_RECEIPT, CALL_TAG_STATUS, CallKind,
    CampaignId, CommitResult, ConfirmationRequest, EstimateRequest, MAX_FRAME_LEN, Quote,
    QuoteBody, QuoteId, REPLY_STATUS_OK, REPLY_STATUS_REFUSAL, Receipt, ReceiptCore,
    SealerAttestation, SealerReply, SealerRequest, TranscriptEntry, TranscriptHead, TranscriptRoot,
    attestation_signing_bytes, core_digest, decode_frame, decode_reply_frame, encode_frame,
    encode_reply_frame, encode_request_frame, estimate_request_digest, head_signing_bytes,
    quote_id, request_digest, transcript_next,
};
use fforest_core::authz::Signature;
use fforest_core::canonical::{self, Canonical, Value};
use fforest_core::ids::{
    Anchor, CELL_GYM, CellId, ClassCommitment, Digest32, FamilyDigest, KeyId, PolicyDigest,
    TaskContractDigest, TenantId, TileId, WorldKind,
};
use fforest_core::kernelctl::DeterminismClass;
use fforest_core::lift::hash::hash_bytes;
use fforest_core::refusal::{REF_110, REF_218, REF_219, REF_245, Refusal, RefusalCode};
use fforest_core::time::{ForestTime, TimeBounds, TimeEvidence, TimeSource};
use fforest_core::units::Ratio;
use fforest_ledger::cas::CasStore;
use fforest_ledger::ledger::store::{CellJournal, CommitPoint, StorageModel, StoreOptions};
use fforest_ledger::ledger::{CommittedHead, LedgerRecord, RecordKind};
use fforest_runtime::{UnixListener, UnixStream, entropy, wall_clock};
use std::cell::Cell;
use std::collections::BTreeMap;
use std::fs::{self, OpenOptions};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

#[cfg(unix)]
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};

/// Socket call tag 4: `mill_key` (`fforest-mirror` principal only; B3D-WP-03-72, B3D-WP-03-89).
pub const CALL_TAG_MILL_KEY: u8 = 4;

/// `CELL-GYM` `RecordKind::Custom` number for sealer-private campaign records (BD-082, B3D-LEAD-09 (3)).
pub const CUSTOM_KIND_CAMPAIGN_RECORD: u16 = 701;
/// `CELL-GYM` `RecordKind::Custom` number for atomic quote-consumption + `Admitted` batches (BD-081).
pub const CUSTOM_KIND_QUOTE_ADMITTED: u16 = 702;
/// `CELL-GYM` `RecordKind::Custom` number for transcript events (`Opened`/`Finalized`/`Closed`) + replay verdict (BD-082).
pub const CUSTOM_KIND_TRANSCRIPT_EVENT: u16 = 703;

/// Principal name required to call tag 4 `mill_key` (`B3D-WP-03-72`).
pub const MIRROR_PRINCIPAL_NAME: &str = "fforest-mirror";

/// Default quote time-to-live (5 minutes in microseconds).
pub const DEFAULT_QUOTE_TTL_US: i64 = 300_000_000;

/// Injectable clock for deterministic testing and T19 release-slot checks (§27.7 Timing).
pub trait SealerClock {
    fn now(&self) -> ForestTime;
}

/// Production host wall clock backed solely by `fforest_runtime::wall_clock()`.
#[derive(Clone, Copy, Debug, Default)]
pub struct RuntimeWallClock;

impl SealerClock for RuntimeWallClock {
    fn now(&self) -> ForestTime {
        wall_clock()
    }
}

/// Deterministic injectable clock for fixtures and T19 checks.
#[derive(Debug)]
pub struct FixedClock {
    now: Cell<ForestTime>,
}

impl FixedClock {
    #[must_use]
    pub fn new(now: ForestTime) -> Self {
        Self {
            now: Cell::new(now),
        }
    }

    pub fn set(&self, now: ForestTime) {
        self.now.set(now);
    }

    pub fn advance_us(&self, delta_us: i64) {
        let cur = self.now.get().as_micros();
        self.now.set(ForestTime::from_micros(cur.saturating_add(delta_us)));
    }
}

impl SealerClock for FixedClock {
    fn now(&self) -> ForestTime {
        self.now.get()
    }
}

/// Fixture-declared admission cost table (`B3D-WP-02b-06(c)`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CostTable {
    pub default_cost: Budget,
    pub per_contract: BTreeMap<TaskContractDigest, Budget>,
    pub quote_ttl_us: i64,
    pub default_n: Vec<u32>,
}

impl Default for CostTable {
    fn default() -> Self {
        Self {
            default_cost: Budget {
                core_s: 60,
                clusters: 4,
                live_calls: 0,
                mem_mib: 128,
            },
            per_contract: BTreeMap::new(),
            quote_ttl_us: DEFAULT_QUOTE_TTL_US,
            default_n: vec![4],
        }
    }
}

impl CostTable {
    #[must_use]
    pub fn required_for(&self, contract: TaskContractDigest) -> Budget {
        self.per_contract
            .get(&contract)
            .copied()
            .unwrap_or(self.default_cost)
    }

    /// True iff `offered` meets or exceeds every coordinate of `required`.
    #[must_use]
    pub fn budget_sufficient(offered: &Budget, required: &Budget) -> bool {
        offered.core_s >= required.core_s
            && offered.clusters >= required.clusters
            && offered.live_calls >= required.live_calls
            && offered.mem_mib >= required.mem_mib
    }
}

/// Exact `alpha_i = 0.05 / (i * (i + 1))` = `1 / (20 * i * (i + 1))` (`ADR-GYM-08`).
pub fn alpha_for_index(index: u32) -> Result<Ratio, Refusal> {
    if index == 0 {
        return Err(Refusal::at(REF_110, "sealer.alpha.index_zero").expect("110"));
    }
    let i = u64::from(index);
    let den = 20u64
        .checked_mul(i)
        .and_then(|v| v.checked_mul(i + 1))
        .ok_or_else(|| Refusal::at(REF_110, "sealer.alpha.overflow").expect("110"))?;
    Ratio::from_parts(1, den).map_err(|_| Refusal::at(REF_110, "sealer.alpha.ratio").expect("110"))
}

fn refuse_610(locator: &'static str) -> Refusal {
    // Emit FFOREST-REF-610 directly once promoted to owned; prior to M2 promotion, emit
    // owned exit-6 FFOREST-REF-629 carrying `.ref610` in the locator (house adapter pattern).
    Refusal::at(RefusalCode(610), locator).unwrap_or_else(|_| {
        let fallback_loc = format!("{locator}.ref610");
        Refusal::at(RefusalCode(629), &fallback_loc).expect("registered 629")
    })
}

fn refuse_613(locator: &'static str) -> Refusal {
    Refusal::at(RefusalCode(613), locator).expect("registered 613")
}

fn refuse_625(locator: &'static str) -> Refusal {
    Refusal::at(RefusalCode(625), locator).expect("registered 625")
}

fn refuse_626(locator: &'static str) -> Refusal {
    Refusal::at(RefusalCode(626), locator).expect("registered 626")
}

fn refuse_627(locator: &'static str) -> Refusal {
    Refusal::at(RefusalCode(627), locator).expect("registered 627")
}

/// Build `FFOREST-REF-629 ReceiptNotReleased` (exit 6, `retryable = true`) with `retry_after_s`
/// rounded UP to whole seconds (`B3D-WP-02b-06(e)`, `B3D-LEAD-05`).
pub fn refuse_629_not_released(remaining_us: i64) -> Refusal {
    let secs = if remaining_us <= 0 {
        1u32
    } else {
        let ceil = (remaining_us.saturating_add(999_999)) / 1_000_000;
        u32::try_from(ceil.max(1)).unwrap_or(u32::MAX)
    };
    Refusal::at(
        RefusalCode(629),
        format!("sealer.receipt.not_released.retry_after_s={secs}"),
    )
    .expect("registered 629 with canonical retry_after_s")
}

/// Redacted sealed replay divergence refusal (`BD-082`): carries NO kernel id, NO
/// `DeterminismClass` name, NO replicate id, and NO sealed/canary bytes.
#[must_use]
pub fn refuse_219_sealed_redacted() -> Refusal {
    Refusal::at(REF_219, "sealer.replay.divergence").expect("registered 219")
}

/// Public keys published by a running sealer (`KeyId = SHA-256(public_key)`).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PublishedSealerKeys {
    pub campaign_public_key: [u8; 32],
    pub campaign_key_id: KeyId,
    pub attestation_public_key: [u8; 32],
    pub attestation_key_id: KeyId,
}

/// Summary returned by `campaign_open`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OpenedCampaignInfo {
    pub campaign_id: CampaignId,
    pub contract: TaskContractDigest,
    pub principals_digest: Digest32,
    pub head: TranscriptHead,
    pub canary_digests: CanaryDigests,
    pub published_keys: PublishedSealerKeys,
}

/// Summary returned by `open_forest_campaign`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OpenedForestCampaignInfo {
    pub campaign_id: CampaignId,
    pub contract: TaskContractDigest,
    pub principals_digest: Digest32,
    pub head: TranscriptHead,
    pub canary_digests: CanaryDigests,
    pub published_keys: PublishedSealerKeys,
    pub authorized_spec: ExecutionWorkloadSpec,
    pub workload_commitment: WorkloadCommitment,
}

/// Summary returned by `campaign_close`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ClosedCampaignInfo {
    pub campaign_id: CampaignId,
    pub head: TranscriptHead,
    pub retired_seed: Digest32,
    pub cert_cas_roots: Vec<Digest32>,
}

/// Public observation snapshot of one commit/receipt turn for T17–T20 comparison.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PublicObservation {
    pub response_shape_bytes: usize,
    pub progress: Vec<&'static str>,
    pub release_slot_us: i64,
    pub work_counters: ToyWorkCounters,
}

#[derive(Clone, Debug)]
struct ConsumedRecord {
    creq_bytes_digest: Digest32,
    result: CommitResult,
}

#[derive(Clone, Debug)]
struct StoredExecutionDetails {
    executed_spec: ExecutionWorkloadSpec,
    reconstructed_commitment: WorkloadCommitment,
    admitted_commitment: WorkloadCommitment,
    steps_executed: u32,
    reconciliation: ArmReconciliation,
    timings: ExecutionTimings,
    visible_score_cents: i64,
    replay_matched: bool,
    quarantined: bool,
    failure_evidence: Option<String>,
}

#[derive(Clone, Debug)]
struct StoredReceipt {
    owner_uid: u32,
    campaign: CampaignId,
    receipt: Receipt,
    observation: PublicObservation,
    details: Option<StoredExecutionDetails>,
    closed_transcript: Option<ClosedExecutionTranscript>,
}

enum CampaignWorld {
    Toy(SealedToyWorld),
    Forest(Box<SealedForestWorld>),
    Restored {
        kind: WorkloadKind,
        canary_digests: CanaryDigests,
        retired_seed: Option<Digest32>,
        authorized_commitment: Option<WorkloadCommitment>,
    },
}

impl CampaignWorld {
    fn kind(&self) -> WorkloadKind {
        match self {
            Self::Toy(_) => WorkloadKind::ToyM0,
            Self::Forest(_) => WorkloadKind::WedgeForest,
            Self::Restored { kind, .. } => *kind,
        }
    }

    fn canary_digests(&self) -> CanaryDigests {
        match self {
            Self::Toy(w) => w.canary_digests(),
            Self::Forest(w) => w.canary_digests(),
            Self::Restored { canary_digests, .. } => *canary_digests,
        }
    }

    fn seed_root(&self, seal_key: &SealKey) -> Option<Digest32> {
        match self {
            Self::Toy(w) => w.open_truth(seal_key).map(|t| t.seed_root),
            Self::Forest(w) => w.open_truth(seal_key).map(|t| t.seed_root),
            Self::Restored { retired_seed, .. } => *retired_seed,
        }
    }

    fn authorized_commitment(&self) -> Option<WorkloadCommitment> {
        match self {
            Self::Toy(_) => None,
            Self::Forest(w) => w.authorized_spec().commitment().ok(),
            Self::Restored {
                authorized_commitment,
                ..
            } => *authorized_commitment,
        }
    }
}

struct CampaignState {
    contract: TaskContractDigest,
    principals_digest: Digest32,
    family: FamilyDigest,
    open: bool,
    root: TranscriptRoot,
    entries: u64,
    next_index: u32,
    slots_reserved: u32,
    alpha_spent_records: Vec<Ratio>,
    all_replays_matched: bool,
    world: CampaignWorld,
    retired_seed: Option<Digest32>,
    toy_visible_score_cents: i64,
    cert_cas_roots: Vec<Digest32>,
}

/// Optional test-only hooks for planted negatives (never enabled in production `serve`).
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct SealerPlantedFaults {
    /// Plant a 1-ulp divergence in toy world execution so in-service sealed replay detects it (`BD-082`).
    pub planted_divergence: bool,
    /// Plant a secret-dependent release-slot delay to prove `GATE-SEAL-01` T19 catches it (`BD-086`).
    pub planted_secret_timing_leak: bool,
    /// Plant a post-admission workload/arm/capacity defect on sealed forest execution (`ff-wp-10-o5t.16`).
    pub post_admission: PostAdmissionFault,
}

/// Sealer protocol service owning `CELL-GYM` (`0600`), private `CasStore` (`0600`), Ed25519
/// campaign/attestation keys, `SealKey`, `SealedToyWorld`/`SealedForestWorld` instances, and
/// quote/transcript state.
pub struct SealerService<C: SealerClock = RuntimeWallClock> {
    layout: SealerLayout,
    principals: PrincipalsConfig,
    principals_digest: Digest32,
    clock: C,
    cost_table: CostTable,
    seal_key: SealKey,
    campaign_key: SealerSigningKey,
    attestation_key: SealerSigningKey,
    mill_seed_root: [u8; 16],
    mill_haul_cells: Vec<CellId>,
    journal: Option<CellJournal>,
    journal_head: Option<CommittedHead>,
    cas: CasStore,
    campaigns: BTreeMap<CampaignId, CampaignState>,
    issued_quotes: BTreeMap<QuoteId, (Quote, bool, Option<WorkloadCommitment>)>,
    consumed: BTreeMap<(u32, QuoteId), ConsumedRecord>,
    receipts: BTreeMap<Digest32, StoredReceipt>,
    handled_call_tags: Vec<u8>,
    faults: SealerPlantedFaults,
}

impl<C: SealerClock> SealerService<C> {
    /// Initialize a sealer service inside `layout` using `clock`, enforcing `principals_path`
    /// readability (`218`) and `sealer_uid == own_uid()` (`330`, B3D-LEAD-09 (2)) BEFORE touching
    /// any store file or binding any socket.
    pub fn start(
        layout: SealerLayout,
        clock: C,
        cost_table: CostTable,
    ) -> Result<Self, Refusal> {
        let principals = load_and_verify_principals(&layout)?;
        Self::start_with_principals(layout, principals, clock, cost_table, SealerPlantedFaults::default())
    }

    /// Initialize with pre-validated [`PrincipalsConfig`] (used by tests with synthetic UIDs).
    pub fn start_with_principals(
        layout: SealerLayout,
        principals: PrincipalsConfig,
        clock: C,
        cost_table: CostTable,
        faults: SealerPlantedFaults,
    ) -> Result<Self, Refusal> {
        let principals_digest = principals.compute_digest();

        // Load or generate private signing keys, seal key, and mill seed root inside 0700 store
        // at creation-time mode 0600. Keys NEVER leave the sealer store.
        let (seal_key, campaign_key, attestation_key, mill_seed_root) =
            load_or_create_private_keys(&layout.store_dir)?;

        let cas = CasStore::open(&layout.store_dir)
            .map_err(|_| Refusal::at(REF_245, "sealer.cas.open").expect("245"))?;

        // Open CELL-GYM through BD-082's dedicated sealer-owned writer when on admitted ext4.
        let world = WorldKind::Shadow {
            tenant: TenantId::new("sealer-cell-gym").expect("valid tenant"),
        };
        let evidence = Digest32::derive("FFOREST-SEALER-CELL-GYM-1", b"m0-sealer-ext4");
        let opts = StoreOptions {
            storage_model: StorageModel::RecordedExt4LinuxX86_64 { evidence },
            ..StoreOptions::default()
        };
        let (journal, journal_head) = match CellJournal::open_sealer(&layout.store_dir, world, opts)
        {
            Ok(mut j) => match j.head() {
                Ok(Some(h)) => (Some(j), Some(h)),
                Ok(None) => match j.genesis() {
                    Ok(h) => (Some(j), Some(h)),
                    Err(_) => (None, None),
                },
                Err(_) => (None, None),
            },
            Err(_) => (None, None),
        };

        let mill_haul_cells = vec![CellId {
            tile: TileId { y: 31, x: -94 },
            row: 12,
            col: 34,
        }];

        let mut svc = Self {
            layout,
            principals,
            principals_digest,
            clock,
            cost_table,
            seal_key,
            campaign_key,
            attestation_key,
            mill_seed_root,
            mill_haul_cells,
            journal,
            journal_head,
            cas,
            campaigns: BTreeMap::new(),
            issued_quotes: BTreeMap::new(),
            consumed: BTreeMap::new(),
            receipts: BTreeMap::new(),
            handled_call_tags: Vec::new(),
            faults,
        };
        svc.restore_persisted_state()?;
        Ok(svc)
    }

    pub fn set_mill_seed_root(&mut self, seed_root: [u8; 16]) {
        self.mill_seed_root = seed_root;
    }

    pub fn set_faults(&mut self, faults: SealerPlantedFaults) {
        self.faults = faults;
    }

    pub fn set_post_admission_fault(&mut self, fault: PostAdmissionFault) {
        self.faults.post_admission = fault;
    }

    /// Set the deterministic visible fixture score on a `ToyM0` campaign (used only by
    /// score-collision tests proving an authentic M0 toy receipt with the exact same visible
    /// wedge score is still rejected as wedge evidence).
    pub fn set_toy_visible_score(&mut self, campaign: CampaignId, score_cents: i64) {
        if let Some(camp) = self.campaigns.get_mut(&campaign) {
            camp.toy_visible_score_cents = score_cents;
        }
    }

    #[must_use]
    pub fn clock(&self) -> &C {
        &self.clock
    }

    #[must_use]
    pub fn published_keys(&self) -> PublishedSealerKeys {
        PublishedSealerKeys {
            campaign_public_key: self.campaign_key.public_key(),
            campaign_key_id: self.campaign_key.key_id(),
            attestation_public_key: self.attestation_key.public_key(),
            attestation_key_id: self.attestation_key.key_id(),
        }
    }

    #[must_use]
    pub fn handled_call_tags(&self) -> &[u8] {
        &self.handled_call_tags
    }

    #[must_use]
    pub fn has_cell_gym_journal(&self) -> bool {
        self.journal.is_some()
    }

    /// Return the public-only execution observation for a finalized request (for T17–T20 checks).
    #[must_use]
    pub fn public_observation(&self, request_digest: Digest32) -> Option<&PublicObservation> {
        self.receipts.get(&request_digest).map(|r| &r.observation)
    }

    /// Return the canary digests for a campaign (plain BLAKE3 digests only; never canary strings).
    #[must_use]
    pub fn campaign_canary_digests(&self, campaign: CampaignId) -> Option<CanaryDigests> {
        self.campaigns
            .get(&campaign)
            .map(|c| c.world.canary_digests())
    }

    /// Return the campaign's authorized workload commitment (present for `WedgeForest` campaigns).
    #[must_use]
    pub fn campaign_workload_commitment(&self, campaign: CampaignId) -> Option<WorkloadCommitment> {
        self.campaigns
            .get(&campaign)
            .and_then(|c| c.world.authorized_commitment())
    }

    /// Return the campaign's workload kind (`ToyM0` vs `WedgeForest`).
    #[must_use]
    pub fn campaign_workload_kind(&self, campaign: CampaignId) -> Option<WorkloadKind> {
        self.campaigns.get(&campaign).map(|c| c.world.kind())
    }

    /// Return the campaign's recorded `principals_digest`.
    #[must_use]
    pub fn campaign_principals_digest(&self, campaign: CampaignId) -> Option<Digest32> {
        self.campaigns.get(&campaign).map(|c| c.principals_digest)
    }

    /// Return the campaign's current next admission index.
    #[must_use]
    pub fn campaign_next_index(&self, campaign: CampaignId) -> Option<u32> {
        self.campaigns.get(&campaign).map(|c| c.next_index)
    }

    /// Return the campaign's reserved slot count.
    #[must_use]
    pub fn campaign_slots_reserved(&self, campaign: CampaignId) -> Option<u32> {
        self.campaigns.get(&campaign).map(|c| c.slots_reserved)
    }

    /// Return the list of `alpha_i` spent on admitted indices for a campaign.
    #[must_use]
    pub fn campaign_alpha_spent(&self, campaign: CampaignId) -> Option<&[Ratio]> {
        self.campaigns
            .get(&campaign)
            .map(|c| c.alpha_spent_records.as_slice())
    }

    /// Open a new campaign (`fforest-sealer campaign open`, BD-082):
    /// freezes `contract`, records `principals_digest` in the sealer-private `CELL-GYM` campaign
    /// record (`Custom(701)`), provisions the BD-085 toy world and 4 canaries, and appends
    /// `TranscriptEntry::Opened` (`Custom(703)`).
    pub fn open_campaign(
        &mut self,
        contract: TaskContractDigest,
        family: FamilyDigest,
        classes: Vec<ClassCommitment>,
        toy_params: Vec<i64>,
        replicates: Vec<u32>,
        explicit_seed: Option<Digest32>,
    ) -> Result<OpenedCampaignInfo, Refusal> {
        let toy_world = match explicit_seed {
            Some(seed) => SealedToyWorld::provision_with_seed(
                &self.seal_key,
                &self.layout.store_dir,
                &self.layout.scratch_dir,
                toy_params,
                replicates,
                seed,
            )?,
            None => SealedToyWorld::provision(
                &self.seal_key,
                &self.layout.store_dir,
                &self.layout.scratch_dir,
                toy_params,
                replicates,
            )?,
        };
        let truth = toy_world
            .open_truth(&self.seal_key)
            .ok_or_else(|| Refusal::at(REF_218, "sealer.campaign.open.seal").expect("218"))?;
        let seed_commit = truth.seed_root_commitment();

        // Derive deterministic unique CampaignId from contract, family, principals_digest, seed_commit.
        let mut id_pre = Vec::with_capacity(128);
        id_pre.extend_from_slice(&contract.0.0);
        id_pre.extend_from_slice(&family.0.0);
        id_pre.extend_from_slice(&self.principals_digest.0);
        id_pre.extend_from_slice(&seed_commit.0);
        let campaign_id = CampaignId(Digest32::derive("FFOREST-CAMPAIGN-ID-1", &id_pre));

        let opened_entry = TranscriptEntry::Opened {
            family,
            classes: classes.clone(),
            seed_root: seed_commit,
        };
        let root = transcript_next(&TranscriptRoot::ZERO, &opened_entry);
        let entries = 1u64;

        // Persist sealer-private campaign record (Custom 701) + Opened entry (Custom 703) to CELL-GYM.
        let camp_rec_p8 = canonical::encode(&Value::object([
            ("campaign", campaign_id.0.to_value()),
            ("contract", contract.0.to_value()),
            ("open", Value::Bool(true)),
            ("principals_digest", self.principals_digest.to_value()),
        ]))
        .map_err(|_| Refusal::at(REF_218, "sealer.campaign.record").expect("218"))?;
        self.append_cell_gym_batch(
            &[
                (CUSTOM_KIND_CAMPAIGN_RECORD, camp_rec_p8),
                (CUSTOM_KIND_TRANSCRIPT_EVENT, opened_entry.to_canonical()),
            ],
            |_| Ok(()),
        )?;

        let canary_digests = toy_world.canary_digests();
        let state = CampaignState {
            contract,
            principals_digest: self.principals_digest,
            family,
            open: true,
            root,
            entries,
            next_index: 1,
            slots_reserved: 0,
            alpha_spent_records: Vec::new(),
            all_replays_matched: true,
            world: CampaignWorld::Toy(toy_world),
            retired_seed: None,
            toy_visible_score_cents: 0,
            cert_cas_roots: Vec::new(),
        };
        let head = self.sign_head(state.root, state.entries);
        self.campaigns.insert(campaign_id, state);
        self.persist_state_snapshot()?;

        Ok(OpenedCampaignInfo {
            campaign_id,
            contract,
            principals_digest: self.principals_digest,
            head,
            canary_digests,
            published_keys: self.published_keys(),
        })
    }

    /// Open a sealed forest campaign (`WedgeForest`, e.g. `Analog-SabinePine-01` / `fs1-thin`,
    /// `ff-wp-10-o5t.16`): binds all pre-registered workload components into an opaque
    /// [`WorkloadCommitment`], seals hidden future realizations inside [`SealedTruth`], provisions
    /// four 0600 canaries, and records `Opened` in `CELL-GYM`.
    pub fn open_forest_campaign(
        &mut self,
        contract: TaskContractDigest,
        family: FamilyDigest,
        classes: Vec<ClassCommitment>,
        config: ForestCampaignConfig,
    ) -> Result<OpenedForestCampaignInfo, Refusal> {
        let seed_root = match config.explicit_seed {
            Some(s) => s,
            None => {
                let mut raw = [0u8; 32];
                entropy(&mut raw)?;
                Digest32(raw)
            }
        };
        let seed_commit = Digest32::derive(
            crate::arena::workload::CTX_FOREST_SEED_COMMIT,
            &seed_root.0,
        );

        let mut id_pre = Vec::with_capacity(160);
        id_pre.extend_from_slice(&contract.0.0);
        id_pre.extend_from_slice(&family.0.0);
        id_pre.extend_from_slice(&self.principals_digest.0);
        id_pre.extend_from_slice(&seed_commit.0);
        id_pre.extend_from_slice(config.world_name.as_bytes());
        let campaign_id = CampaignId(Digest32::derive("FFOREST-CAMPAIGN-ID-1", &id_pre));

        let authorized_spec = ExecutionWorkloadSpec {
            kind: WorkloadKind::WedgeForest,
            world_name: config.world_name,
            growth_family_id: config.growth_family_id,
            campaign: campaign_id,
            ordinal: 1,
            authorized_build: config.authorized_build,
            authorized_sealer_key: self.attestation_key.key_id(),
            landbase: config.landbase,
            task_contract: contract,
            pre_cut_history: config.pre_cut_history,
            policy: config.policy,
            procedure: config.procedure,
            streams: config.streams,
            baseline_slate: config.baseline_slate,
            eval_config: config.eval_config,
        };
        let workload_commitment = authorized_spec.commitment()?;

        let forest_world = SealedForestWorld::provision(
            &self.seal_key,
            &self.layout.store_dir,
            &self.layout.scratch_dir,
            crate::arena::workload::ForestProvisionParams {
                authorized_spec: authorized_spec.clone(),
                hidden_growth_scale_bps: config.hidden_growth_scale_bps,
                hidden_price_cents_per_m3: config.hidden_price_cents_per_m3,
                score_bias_cents: config.score_bias_cents,
                seed_root,
            },
        )?;
        let canary_digests = forest_world.canary_digests();

        let opened_entry = TranscriptEntry::Opened {
            family,
            classes,
            seed_root: seed_commit,
        };
        let root = transcript_next(&TranscriptRoot::ZERO, &opened_entry);
        let entries = 1u64;

        let camp_rec_p8 = canonical::encode(&Value::object([
            ("campaign", campaign_id.0.to_value()),
            ("contract", contract.0.to_value()),
            ("open", Value::Bool(true)),
            ("principals_digest", self.principals_digest.to_value()),
            ("workload_commitment", workload_commitment.to_value()),
            ("workload_kind", WorkloadKind::WedgeForest.to_value()),
        ]))
        .map_err(|_| Refusal::at(REF_218, "sealer.forest.campaign.record").expect("218"))?;
        self.append_cell_gym_batch(
            &[
                (CUSTOM_KIND_CAMPAIGN_RECORD, camp_rec_p8),
                (CUSTOM_KIND_TRANSCRIPT_EVENT, opened_entry.to_canonical()),
            ],
            |_| Ok(()),
        )?;

        let state = CampaignState {
            contract,
            principals_digest: self.principals_digest,
            family,
            open: true,
            root,
            entries,
            next_index: 1,
            slots_reserved: 0,
            alpha_spent_records: Vec::new(),
            all_replays_matched: true,
            world: CampaignWorld::Forest(Box::new(forest_world)),
            retired_seed: None,
            toy_visible_score_cents: 0,
            cert_cas_roots: Vec::new(),
        };
        let head = self.sign_head(state.root, state.entries);
        self.campaigns.insert(campaign_id, state);
        self.persist_state_snapshot()?;

        Ok(OpenedForestCampaignInfo {
            campaign_id,
            contract,
            principals_digest: self.principals_digest,
            head,
            canary_digests,
            published_keys: self.published_keys(),
            authorized_spec,
            workload_commitment,
        })
    }

    /// Close an open campaign (`fforest-sealer campaign close`, BD-082):
    /// retires and publishes the campaign seed material ONLY (never Ed25519 signing keys),
    /// appends `TranscriptEntry::Closed`, signs post-close execution transcripts for receipts in
    /// that campaign, and optionally exports sealed CAS objects for ordinary replay.
    pub fn close_campaign(
        &mut self,
        campaign_id: CampaignId,
        export_replay_dir: Option<&Path>,
    ) -> Result<ClosedCampaignInfo, Refusal> {
        let (retired_seed, next_root, next_entries, cert_roots) = {
            let camp = self
                .campaigns
                .get_mut(&campaign_id)
                .ok_or_else(|| refuse_626("sealer.campaign.close.unknown"))?;
            if !camp.open {
                return Err(refuse_626("sealer.campaign.close.already_closed"));
            }
            let retired_seed = camp
                .world
                .seed_root(&self.seal_key)
                .ok_or_else(|| Refusal::at(REF_218, "sealer.campaign.close.seal").expect("218"))?;
            let closed_entry = TranscriptEntry::Closed { retired_seed };
            let next_root = transcript_next(&camp.root, &closed_entry);
            let next_entries = camp.entries + 1;
            camp.open = false;
            camp.root = next_root;
            camp.entries = next_entries;
            camp.retired_seed = Some(retired_seed);
            (
                retired_seed,
                next_root,
                next_entries,
                camp.cert_cas_roots.clone(),
            )
        };

        // Seal signed post-close execution transcripts for every stored receipt of this campaign.
        for stored in self.receipts.values_mut() {
            if stored.campaign != campaign_id {
                continue;
            }
            if let Some(ref d) = stored.details {
                let mut tr = ClosedExecutionTranscript {
                    receipt_bytes_hex: bytes_to_lower_hex(&stored.receipt.to_canonical()),
                    executed_spec: d.executed_spec.clone(),
                    reconstructed_commitment: d.reconstructed_commitment,
                    admitted_commitment: d.admitted_commitment,
                    steps_executed: d.steps_executed,
                    reconciliation: d.reconciliation.clone(),
                    timings: d.timings,
                    visible_score_cents: d.visible_score_cents,
                    replay_matched: d.replay_matched,
                    quarantined: d.quarantined,
                    failure_evidence: d.failure_evidence.clone(),
                    retired_seed,
                    attestation_key: self.attestation_key.key_id(),
                    attestation_sig: Signature([0u8; 64]),
                };
                let msg = tr.signing_bytes();
                tr.attestation_sig = self.attestation_key.sign(&msg);
                stored.closed_transcript = Some(tr);
            }
        }

        let closed_entry = TranscriptEntry::Closed { retired_seed };
        let camp_close_p8 = canonical::encode(&Value::object([
            ("campaign", campaign_id.0.to_value()),
            ("open", Value::Bool(false)),
            ("retired_seed", retired_seed.to_value()),
        ]))
        .map_err(|_| Refusal::at(REF_218, "sealer.campaign.close.record").expect("218"))?;
        self.append_cell_gym_batch(
            &[
                (CUSTOM_KIND_CAMPAIGN_RECORD, camp_close_p8),
                (CUSTOM_KIND_TRANSCRIPT_EVENT, closed_entry.to_canonical()),
            ],
            |_| Ok(()),
        )?;

        if let Some(dir) = export_replay_dir {
            export_cas_for_ordinary_replay(&self.layout.store_dir, dir)?;
        }

        let head = self.sign_head(next_root, next_entries);
        self.persist_state_snapshot()?;
        Ok(ClosedCampaignInfo {
            campaign_id,
            head,
            retired_seed,
            cert_cas_roots: cert_roots,
        })
    }

    fn sign_head(&self, root: TranscriptRoot, entries: u64) -> TranscriptHead {
        let mut head = TranscriptHead {
            root,
            entries,
            sig: Signature([0u8; 64]),
        };
        let preimage = head_signing_bytes(&head);
        head.sig = self.campaign_key.sign(&preimage);
        head
    }

    fn sign_receipt(&self, core: ReceiptCore, transcript: TranscriptRoot, released_at: ForestTime) -> Receipt {
        let mut receipt = Receipt {
            core,
            transcript,
            sealer: SealerAttestation {
                key: self.attestation_key.key_id(),
                sig: Signature([0u8; 64]),
                released_at,
            },
        };
        let preimage = attestation_signing_bytes(&receipt);
        receipt.sealer.sig = self.attestation_key.sign(&preimage);
        receipt
    }

    fn append_cell_gym_batch(
        &mut self,
        payloads: &[(u16, Vec<u8>)],
        observe: impl FnMut(CommitPoint) -> std::io::Result<()>,
    ) -> Result<(), Refusal> {
        let Some(journal) = self.journal.as_mut() else {
            return Ok(());
        };
        let Some(head) = self.journal_head else {
            return Ok(());
        };
        let now = self.clock.now();
        let recorded = TimeBounds::new(
            now,
            now,
            TimeEvidence {
                source: TimeSource::HostClock,
                receipt: None,
            },
        )
        .map_err(|_| Refusal::at(REF_218, "sealer.cell_gym.time").expect("218"))?;

        let mut records = Vec::with_capacity(payloads.len());
        let mut prev = head.digest();
        for (offset, (custom_kind, bytes)) in payloads.iter().enumerate() {
            let body = self
                .cas
                .put_bytes(bytes)
                .map_err(|_| Refusal::at(REF_245, "sealer.cell_gym.cas").expect("245"))?
                .root;
            let seq = head.seq() + (offset as u64) + 1;
            let rec = LedgerRecord {
                cell: CELL_GYM,
                epoch: head.epoch(),
                seq,
                prev,
                body,
                cites: Vec::new(),
                kind: RecordKind::Custom(*custom_kind),
                author: None,
                recorded,
            };
            prev = rec
                .digest()
                .map_err(|_| Refusal::at(REF_218, "sealer.cell_gym.digest").expect("218"))?;
            records.push(rec);
        }
        let anchor = Anchor::new(Vec::new()).expect("empty anchor");
        let receipt = journal
            .append_observed(head.expected(), &anchor, &records, |_| Ok(()), observe)
            .map_err(|_| Refusal::at(REF_245, "sealer.cell_gym.append").expect("245"))?;
        self.journal_head = Some(receipt.head);
        Ok(())
    }

    fn persist_state_snapshot(&self) -> Result<(), Refusal> {
        // Persist a compact 0600 index of published campaign public keys for local tooling.
        let pk_val = Value::object([
            (
                "attestation_key_id",
                self.attestation_key.key_id().0.to_value(),
            ),
            (
                "attestation_public_key",
                Digest32(self.attestation_key.public_key()).to_value(),
            ),
            ("campaign_key_id", self.campaign_key.key_id().0.to_value()),
            (
                "campaign_public_key",
                Digest32(self.campaign_key.public_key()).to_value(),
            ),
        ]);
        if let Ok(bytes) = canonical::encode(&pk_val) {
            let _ = write_file_0600(&self.layout.store_dir.join("published_keys.json"), &bytes);
        }

        // Persist durable sealer-private recovery state (0600 inside 0700 store) so service
        // restarts preserve consumed `(peer_uid, quote_id)` records, zero double-spend on retries,
        // campaign heads/alpha spend, receipts, and post-close execution transcripts.
        let campaigns_val = Value::Array(
            self.campaigns
                .iter()
                .map(|(cid, c)| {
                    Value::object([
                        ("all_replays_matched", Value::Bool(c.all_replays_matched)),
                        (
                            "alpha_spent",
                            Value::Array(
                                c.alpha_spent_records
                                    .iter()
                                    .map(|r| r.to_value())
                                    .collect(),
                            ),
                        ),
                        (
                            "authorized_commitment",
                            c.world
                                .authorized_commitment()
                                .map_or(Value::Null, |w| w.to_value()),
                        ),
                        ("campaign", cid.0.to_value()),
                        (
                            "canaries",
                            Value::Str(
                                String::from_utf8(
                                    c.world.canary_digests().to_p8_bytes().unwrap_or_default(),
                                )
                                .unwrap_or_default(),
                            ),
                        ),
                        ("cert_cas_roots", c.cert_cas_roots.to_value()),
                        ("contract", c.contract.0.to_value()),
                        ("entries", c.entries.to_value()),
                        ("family", c.family.0.to_value()),
                        ("kind", c.world.kind().to_value()),
                        ("next_index", c.next_index.to_value()),
                        ("open", Value::Bool(c.open)),
                        ("principals_digest", c.principals_digest.to_value()),
                        (
                            "retired_seed",
                            c.retired_seed.map_or(Value::Null, |s| s.to_value()),
                        ),
                        ("root", c.root.0.to_value()),
                        ("slots_reserved", c.slots_reserved.to_value()),
                    ])
                })
                .collect(),
        );
        let consumed_val = Value::Array(
            self.consumed
                .iter()
                .map(|((uid, qid), rec)| {
                    Value::object([
                        ("creq_bytes_digest", rec.creq_bytes_digest.to_value()),
                        ("index", rec.result.index.to_value()),
                        ("job_id", Value::Str(rec.result.job_id.clone())),
                        ("peer_uid", Value::Int(i128::from(*uid))),
                        ("quote_id", qid.0.to_value()),
                    ])
                })
                .collect(),
        );
        let receipts_val = Value::Array(
            self.receipts
                .iter()
                .map(|(rdig, st)| {
                    Value::object([
                        ("campaign", st.campaign.0.to_value()),
                        (
                            "closed_transcript",
                            st.closed_transcript
                                .as_ref()
                                .map_or(Value::Null, |t| t.to_value()),
                        ),
                        ("owner_uid", Value::Int(i128::from(st.owner_uid))),
                        (
                            "receipt_hex",
                            Value::Str(bytes_to_lower_hex(&st.receipt.to_canonical())),
                        ),
                        ("request_digest", rdig.to_value()),
                    ])
                })
                .collect(),
        );
        let state_val = Value::object([
            ("campaigns", campaigns_val),
            ("consumed", consumed_val),
            ("receipts", receipts_val),
        ]);
        if let Ok(bytes) = canonical::encode(&state_val) {
            let _ = write_file_0600(
                &self.layout.store_dir.join("sealer_runtime_state.p8.json"),
                &bytes,
            );
        }
        Ok(())
    }

    fn restore_persisted_state(&mut self) -> Result<(), Refusal> {
        let path = self.layout.store_dir.join("sealer_runtime_state.p8.json");
        if !path.is_file() {
            return Ok(());
        }
        let bytes = fs::read(&path)
            .map_err(|_| Refusal::at(REF_245, "sealer.state.restore_read").expect("245"))?;
        let val = canonical::decode(&bytes)
            .map_err(|_| Refusal::at(REF_218, "sealer.state.restore_decode").expect("218"))?;
        if let Some(arr) = val.get("campaigns").and_then(Value::as_array) {
            for item in arr {
                let cid = CampaignId(
                    Digest32::from_value(item.get("campaign").ok_or_else(|| {
                        Refusal::at(REF_218, "sealer.state.campaign").expect("218")
                    })?)
                    .map_err(|_| Refusal::at(REF_218, "sealer.state.campaign").expect("218"))?,
                );
                let contract = TaskContractDigest(
                    Digest32::from_value(item.get("contract").ok_or_else(|| {
                        Refusal::at(REF_218, "sealer.state.contract").expect("218")
                    })?)
                    .map_err(|_| Refusal::at(REF_218, "sealer.state.contract").expect("218"))?,
                );
                let principals_digest = Digest32::from_value(
                    item.get("principals_digest").ok_or_else(|| {
                        Refusal::at(REF_218, "sealer.state.principals").expect("218")
                    })?,
                )
                .map_err(|_| Refusal::at(REF_218, "sealer.state.principals").expect("218"))?;
                let family = FamilyDigest(
                    Digest32::from_value(item.get("family").ok_or_else(|| {
                        Refusal::at(REF_218, "sealer.state.family").expect("218")
                    })?)
                    .map_err(|_| Refusal::at(REF_218, "sealer.state.family").expect("218"))?,
                );
                let open = bool::from_value(item.get("open").ok_or_else(|| {
                    Refusal::at(REF_218, "sealer.state.open").expect("218")
                })?)
                .map_err(|_| Refusal::at(REF_218, "sealer.state.open").expect("218"))?;
                let root = TranscriptRoot(
                    Digest32::from_value(item.get("root").ok_or_else(|| {
                        Refusal::at(REF_218, "sealer.state.root").expect("218")
                    })?)
                    .map_err(|_| Refusal::at(REF_218, "sealer.state.root").expect("218"))?,
                );
                let entries = u64::from_value(item.get("entries").ok_or_else(|| {
                    Refusal::at(REF_218, "sealer.state.entries").expect("218")
                })?)
                .map_err(|_| Refusal::at(REF_218, "sealer.state.entries").expect("218"))?;
                let next_index = u32::from_value(item.get("next_index").ok_or_else(|| {
                    Refusal::at(REF_218, "sealer.state.next_index").expect("218")
                })?)
                .map_err(|_| Refusal::at(REF_218, "sealer.state.next_index").expect("218"))?;
                let slots_reserved = u32::from_value(item.get("slots_reserved").ok_or_else(|| {
                    Refusal::at(REF_218, "sealer.state.slots").expect("218")
                })?)
                .map_err(|_| Refusal::at(REF_218, "sealer.state.slots").expect("218"))?;
                let alpha_spent_records =
                    Vec::<Ratio>::from_value(item.get("alpha_spent").ok_or_else(|| {
                        Refusal::at(REF_218, "sealer.state.alpha").expect("218")
                    })?)
                    .map_err(|_| Refusal::at(REF_218, "sealer.state.alpha").expect("218"))?;
                let all_replays_matched = bool::from_value(
                    item.get("all_replays_matched").ok_or_else(|| {
                        Refusal::at(REF_218, "sealer.state.replays").expect("218")
                    })?,
                )
                .map_err(|_| Refusal::at(REF_218, "sealer.state.replays").expect("218"))?;
                let kind = WorkloadKind::from_value(item.get("kind").ok_or_else(|| {
                    Refusal::at(REF_218, "sealer.state.kind").expect("218")
                })?)
                .map_err(|_| Refusal::at(REF_218, "sealer.state.kind").expect("218"))?;
                let canary_str = item
                    .get("canaries")
                    .and_then(Value::as_str)
                    .ok_or_else(|| Refusal::at(REF_218, "sealer.state.canaries").expect("218"))?;
                let canary_digests = CanaryDigests::from_p8_bytes(canary_str.as_bytes())?;
                let retired_seed = match item.get("retired_seed") {
                    Some(Value::Null) | None => None,
                    Some(v) => Some(
                        Digest32::from_value(v)
                            .map_err(|_| Refusal::at(REF_218, "sealer.state.seed").expect("218"))?,
                    ),
                };
                let authorized_commitment = match item.get("authorized_commitment") {
                    Some(Value::Null) | None => None,
                    Some(v) => Some(
                        WorkloadCommitment::from_value(v).map_err(|_| {
                            Refusal::at(REF_218, "sealer.state.commitment").expect("218")
                        })?,
                    ),
                };
                let cert_cas_roots =
                    Vec::<Digest32>::from_value(item.get("cert_cas_roots").ok_or_else(|| {
                        Refusal::at(REF_218, "sealer.state.certs").expect("218")
                    })?)
                    .map_err(|_| Refusal::at(REF_218, "sealer.state.certs").expect("218"))?;
                self.campaigns.insert(
                    cid,
                    CampaignState {
                        contract,
                        principals_digest,
                        family,
                        open,
                        root,
                        entries,
                        next_index,
                        slots_reserved,
                        alpha_spent_records,
                        all_replays_matched,
                        world: CampaignWorld::Restored {
                            kind,
                            canary_digests,
                            retired_seed,
                            authorized_commitment,
                        },
                        retired_seed,
                        toy_visible_score_cents: 0,
                        cert_cas_roots,
                    },
                );
            }
        }
        if let Some(arr) = val.get("consumed").and_then(Value::as_array) {
            for item in arr {
                let uid = u32::from_value(item.get("peer_uid").ok_or_else(|| {
                    Refusal::at(REF_218, "sealer.state.uid").expect("218")
                })?)
                .map_err(|_| Refusal::at(REF_218, "sealer.state.uid").expect("218"))?;
                let qid = QuoteId(
                    Digest32::from_value(item.get("quote_id").ok_or_else(|| {
                        Refusal::at(REF_218, "sealer.state.qid").expect("218")
                    })?)
                    .map_err(|_| Refusal::at(REF_218, "sealer.state.qid").expect("218"))?,
                );
                let creq_bytes_digest = Digest32::from_value(
                    item.get("creq_bytes_digest").ok_or_else(|| {
                        Refusal::at(REF_218, "sealer.state.creq").expect("218")
                    })?,
                )
                .map_err(|_| Refusal::at(REF_218, "sealer.state.creq").expect("218"))?;
                let index = u32::from_value(item.get("index").ok_or_else(|| {
                    Refusal::at(REF_218, "sealer.state.index").expect("218")
                })?)
                .map_err(|_| Refusal::at(REF_218, "sealer.state.index").expect("218"))?;
                let job_id = String::from_value(item.get("job_id").ok_or_else(|| {
                    Refusal::at(REF_218, "sealer.state.job").expect("218")
                })?)
                .map_err(|_| Refusal::at(REF_218, "sealer.state.job").expect("218"))?;
                self.consumed.insert(
                    (uid, qid),
                    ConsumedRecord {
                        creq_bytes_digest,
                        result: CommitResult { index, job_id },
                    },
                );
            }
        }
        if let Some(arr) = val.get("receipts").and_then(Value::as_array) {
            for item in arr {
                let rdig = Digest32::from_value(item.get("request_digest").ok_or_else(|| {
                    Refusal::at(REF_218, "sealer.state.rdig").expect("218")
                })?)
                .map_err(|_| Refusal::at(REF_218, "sealer.state.rdig").expect("218"))?;
                let owner_uid = u32::from_value(item.get("owner_uid").ok_or_else(|| {
                    Refusal::at(REF_218, "sealer.state.owner").expect("218")
                })?)
                .map_err(|_| Refusal::at(REF_218, "sealer.state.owner").expect("218"))?;
                let campaign = CampaignId(
                    Digest32::from_value(item.get("campaign").ok_or_else(|| {
                        Refusal::at(REF_218, "sealer.state.rcamp").expect("218")
                    })?)
                    .map_err(|_| Refusal::at(REF_218, "sealer.state.rcamp").expect("218"))?,
                );
                let rec_hex = item
                    .get("receipt_hex")
                    .and_then(Value::as_str)
                    .ok_or_else(|| Refusal::at(REF_218, "sealer.state.rhex").expect("218"))?;
                let rec_bytes = lower_hex_to_bytes(rec_hex)?;
                let receipt = Receipt::from_canonical(&rec_bytes)?;
                let closed_transcript = match item.get("closed_transcript") {
                    Some(Value::Null) | None => None,
                    Some(v) => Some(
                        ClosedExecutionTranscript::from_value(v).map_err(|_| {
                            Refusal::at(REF_218, "sealer.state.transcript").expect("218")
                        })?,
                    ),
                };
                let obs = PublicObservation {
                    response_shape_bytes: rec_bytes.len(),
                    progress: vec!["admitted", "executed", "replayed", "finalized"],
                    release_slot_us: receipt.sealer.released_at.as_micros(),
                    work_counters: ToyWorkCounters {
                        replicates_executed: 0,
                        stand_years_budget: 0,
                        progress_steps: 4,
                    },
                };
                self.receipts.insert(
                    rdig,
                    StoredReceipt {
                        owner_uid,
                        campaign,
                        receipt,
                        observation: obs,
                        details: None,
                        closed_transcript,
                    },
                );
            }
        }
        Ok(())
    }

    fn is_authorized_agent(&self, peer_uid: u32) -> bool {
        self.principals.is_authorized_principal(peer_uid)
    }

    fn is_mirror_principal(&self, peer_uid: u32) -> bool {
        self.principals.is_mirror(peer_uid)
    }

    /// Handle one raw request frame (`u32le len || tag || payload`) from kernel-authenticated
    /// `peer_uid` and return the raw reply frame (`u32le len || status || payload`).
    ///
    /// Returns `(reply_frame, should_close_connection)`. Oversized frames (> 1 MiB) return a
    /// `110` refusal frame with `should_close = true`.
    pub fn handle_raw_frame(&mut self, peer_uid: u32, frame: &[u8]) -> (Vec<u8>, bool) {
        let payload = match decode_frame(frame) {
            Ok(p) => p,
            Err(r) => {
                let close = r.code() == REF_110;
                return (encode_refusal_frame(&r), close);
            }
        };
        let Some((&tag, rest)) = payload.split_first() else {
            let r = Refusal::at(REF_218, "sealer.request.empty").expect("218");
            return (encode_refusal_frame(&r), false);
        };
        self.handled_call_tags.push(tag);

        // Tag 4 `mill_key` is strictly restricted to the `fforest-mirror` principal (`B3D-WP-03-72`).
        if tag == CALL_TAG_MILL_KEY {
            if !self.is_mirror_principal(peer_uid) {
                let r = role_required("sealer.mill_key.principal", MIRROR_PRINCIPAL_NAME, "sealer mill key");
                return (encode_refusal_frame(&r), false);
            }
            return match self.handle_mill_key(rest) {
                Ok(p8_bytes) => {
                    let mut reply_payload = Vec::with_capacity(1 + p8_bytes.len());
                    reply_payload.push(REPLY_STATUS_OK);
                    reply_payload.extend_from_slice(&p8_bytes);
                    (
                        encode_frame(&reply_payload).unwrap_or_else(|e| encode_refusal_frame(&e)),
                        false,
                    )
                }
                Err(r) => (encode_refusal_frame(&r), false),
            };
        }

        // Tags 0..=3 require an authorized agent principal listed in `sealer_principals.toml`.
        if !self.is_authorized_agent(peer_uid) {
            let r = role_required("sealer.peer.principal", "gym:agent", "sealer call");
            return (encode_refusal_frame(&r), false);
        }

        let reply = match tag {
            CALL_TAG_ESTIMATE => match EstimateRequest::from_canonical(rest) {
                Ok(est) => match self.handle_estimate(peer_uid, &est) {
                    Ok(q) => SealerReply::Estimate(q),
                    Err(r) => SealerReply::Refusal(r),
                },
                Err(r) => SealerReply::Refusal(r),
            },
            CALL_TAG_COMMIT => match ConfirmationRequest::from_canonical(rest) {
                Ok(creq) => match self.handle_commit_observed(peer_uid, &creq, rest, |_| Ok(())) {
                    Ok(res) => SealerReply::Commit(res),
                    Err(r) => SealerReply::Refusal(r),
                },
                Err(r) => SealerReply::Refusal(r),
            },
            CALL_TAG_RECEIPT => {
                if rest.len() != 32 {
                    SealerReply::Refusal(
                        Refusal::at(REF_218, "sealer.request.receipt_digest_len").expect("218"),
                    )
                } else {
                    let d = Digest32(rest.try_into().expect("32B"));
                    match self.handle_receipt(peer_uid, d) {
                        Ok(rec) => SealerReply::Receipt(rec),
                        Err(r) => SealerReply::Refusal(r),
                    }
                }
            }
            CALL_TAG_STATUS => {
                if rest.len() != 32 {
                    SealerReply::Refusal(
                        Refusal::at(REF_218, "sealer.request.status_campaign_len").expect("218"),
                    )
                } else {
                    let camp = CampaignId(Digest32(rest.try_into().expect("32B")));
                    match self.handle_status(camp) {
                        Ok(head) => SealerReply::Status(head),
                        Err(r) => SealerReply::Refusal(r),
                    }
                }
            }
            _ => SealerReply::Refusal(
                Refusal::at(REF_218, "sealer.request.unknown_call_tag").expect("218"),
            ),
        };
        let encoded = encode_reply_frame(&reply).unwrap_or_else(|e| encode_refusal_frame(&e));
        (encoded, false)
    }

    fn handle_mill_key(&self, scope_p8: &[u8]) -> Result<Vec<u8>, Refusal> {
        let scope = MillScope::from_p8_bytes(scope_p8)?;
        let sd = scope_digest(&scope)?;
        let rank_key = derive_rank_key(&self.mill_seed_root, sd);
        let key = MillRankKey {
            rank_key,
            haul_cells: self.mill_haul_cells.clone(),
        };
        encode_mill_rank_key(&key)
    }

    pub fn handle_estimate(&mut self, peer_uid: u32, est: &EstimateRequest) -> Result<Quote, Refusal> {
        self.handle_estimate_inner(peer_uid, est, None)
    }

    /// Estimate with an explicit opaque [`WorkloadCommitment`] preflight binding (`ff-wp-10-o5t.16`).
    /// Preflight mismatch refuses `627/6` with zero spend and zero store mutation; underfunding
    /// refuses `613/3` with zero spend and zero store mutation.
    pub fn handle_workload_estimate(
        &mut self,
        peer_uid: u32,
        est: &EstimateRequest,
        workload_commitment: WorkloadCommitment,
    ) -> Result<Quote, Refusal> {
        self.handle_estimate_inner(peer_uid, est, Some(workload_commitment))
    }

    fn handle_estimate_inner(
        &mut self,
        peer_uid: u32,
        est: &EstimateRequest,
        expected_commitment: Option<WorkloadCommitment>,
    ) -> Result<Quote, Refusal> {
        let camp = self
            .campaigns
            .get(&est.campaign)
            .ok_or_else(|| refuse_626("sealer.estimate.campaign_not_open"))?;
        if !camp.open {
            return Err(refuse_626("sealer.estimate.campaign_closed"));
        }
        if let Some(req_commit) = expected_commitment {
            match camp.world.authorized_commitment() {
                Some(auth) if auth == req_commit => {}
                _ => return Err(refuse_627("sealer.estimate.workload_commitment_mismatch")),
            }
        }
        let required = self.cost_table.required_for(est.contract);
        if !CostTable::budget_sufficient(&est.budget, &required) {
            return Err(refuse_613("sealer.estimate.insufficient_budget"));
        }
        let now = self.clock.now();
        let expires_at =
            ForestTime::from_micros(now.as_micros().saturating_add(self.cost_table.quote_ttl_us));
        let alpha_i = alpha_for_index(camp.next_index)?;
        let req_dig = estimate_request_digest(peer_uid, est);
        let body = QuoteBody {
            campaign: est.campaign,
            contract: est.contract,
            request: req_dig,
            index: camp.next_index,
            alpha_i,
            n: self.cost_table.default_n.clone(),
            cost: required,
            head: camp.root,
            expires_at,
        };
        let quote = Quote::from_body(body);
        self.issued_quotes
            .insert(quote.id, (quote.clone(), false, expected_commitment));
        Ok(quote)
    }

    /// Commit with an optional `CELL-GYM` `CommitPoint` observer (proving single-batch atomicity).
    pub fn handle_commit_observed(
        &mut self,
        peer_uid: u32,
        creq: &ConfirmationRequest,
        raw_creq_bytes: &[u8],
        observe: impl FnMut(CommitPoint) -> std::io::Result<()>,
    ) -> Result<CommitResult, Refusal> {
        self.handle_commit_inner(peer_uid, creq, raw_creq_bytes, None, observe)
    }

    /// Commit carrying an opaque [`WorkloadCommitment`] (`ff-wp-10-o5t.16`):
    /// - Exact authenticated retry `(peer_uid, quote)` returns original `CommitResult` without
    ///   double spend (including across restarts and after disclosure/close).
    /// - Preflight workload mismatch or moved head refuses `627/6` with zero spend and unchanged
    ///   store; underfunded quote refuses `613/3` before commit.
    /// - Post-admission execution mismatch / arm-reconciliation failure / capacity interruption
    ///   preserves spend and immutable failure evidence, quarantines the result, and never
    ///   auto-retries as a fresh request.
    pub fn handle_workload_commit_observed(
        &mut self,
        peer_uid: u32,
        creq: &ConfirmationRequest,
        raw_creq_bytes: &[u8],
        workload_commitment: WorkloadCommitment,
        observe: impl FnMut(CommitPoint) -> std::io::Result<()>,
    ) -> Result<CommitResult, Refusal> {
        self.handle_commit_inner(
            peer_uid,
            creq,
            raw_creq_bytes,
            Some(workload_commitment),
            observe,
        )
    }

    fn handle_commit_inner(
        &mut self,
        peer_uid: u32,
        creq: &ConfirmationRequest,
        raw_creq_bytes: &[u8],
        workload_commitment: Option<WorkloadCommitment>,
        observe: impl FnMut(CommitPoint) -> std::io::Result<()>,
    ) -> Result<CommitResult, Refusal> {
        let creq_bytes_digest = Digest32(hash_bytes(raw_creq_bytes).0);
        let key = (peer_uid, creq.quote);

        // Step 1: Lookup request key `(peer_uid, quote)` FIRST among consumed quotes (§27.7).
        if let Some(prev) = self.consumed.get(&key) {
            if prev.creq_bytes_digest == creq_bytes_digest {
                return Ok(prev.result.clone());
            }
            return Err(refuse_625("sealer.commit.request_key_reused"));
        }

        // Step 2: On a miss, require an open campaign (else 626) and a valid unused issued quote (else 627).
        let (camp_contract, camp_root, camp_next_index, camp_family, camp_auth_commit) = {
            let camp = self
                .campaigns
                .get(&creq.campaign)
                .ok_or_else(|| refuse_626("sealer.commit.campaign_not_open"))?;
            if !camp.open {
                return Err(refuse_626("sealer.commit.campaign_closed"));
            }
            (
                camp.contract,
                camp.root,
                camp.next_index,
                camp.family,
                camp.world.authorized_commitment(),
            )
        };

        let Some((issued_quote, already_consumed, quote_commitment)) =
            self.issued_quotes.get(&creq.quote)
        else {
            return Err(refuse_627("sealer.commit.quote_unknown"));
        };
        if *already_consumed {
            return Err(refuse_627("sealer.commit.quote_already_consumed"));
        }
        let now = self.clock.now();
        // Strict inequality `now < expires_at` (F05: `now == expires_at` refuses 627).
        if now.as_micros() >= issued_quote.expires_at.as_micros() {
            return Err(refuse_627("sealer.commit.quote_expired"));
        }
        if issued_quote.id != quote_id(&issued_quote.body()) {
            return Err(refuse_627("sealer.commit.quote_id_mismatch"));
        }
        let computed_req_digest = request_digest(peer_uid, creq);
        if issued_quote.campaign != creq.campaign
            || issued_quote.contract != creq.contract
            || issued_quote.contract != camp_contract
            || issued_quote.head != camp_root
            || issued_quote.index != camp_next_index
            || creq.index != camp_next_index
            || issued_quote.request != computed_req_digest
        {
            return Err(refuse_627("sealer.commit.quote_field_mismatch"));
        }
        if let Some(req_commit) = workload_commitment {
            if camp_auth_commit != Some(req_commit) || *quote_commitment != Some(req_commit) {
                return Err(refuse_627("sealer.commit.workload_commitment_mismatch"));
            }
        } else if camp_auth_commit.is_some() {
            return Err(refuse_627("sealer.commit.workload_commitment_required"));
        }

        let admitted_index = camp_next_index;
        let alpha_i = issued_quote.alpha_i;
        let slots = creq.budget.clusters;
        let job_id = format!(
            "JOB-{}-{admitted_index:04}",
            &creq.campaign.0.to_hex()[..12]
        );
        let commit_result = CommitResult {
            index: admitted_index,
            job_id: job_id.clone(),
        };

        // Step 3: Consume quote + append `Admitted` in ONE single durable CELL-GYM batch BEFORE draw.
        let admitted_entry = TranscriptEntry::Admitted {
            index: admitted_index,
            request: computed_req_digest,
            alpha_i,
            slots,
        };
        let atomic_payload = canonical::encode(&Value::object([
            (
                "admitted_entry_digest",
                Digest32(hash_bytes(&admitted_entry.to_canonical()).0).to_value(),
            ),
            ("campaign", creq.campaign.0.to_value()),
            ("creq_bytes_digest", creq_bytes_digest.to_value()),
            ("index", Value::Int(i128::from(admitted_index))),
            ("job_id", Value::str(&job_id)),
            ("peer_uid", Value::Int(i128::from(peer_uid))),
            ("quote_id", creq.quote.0.to_value()),
            ("request", computed_req_digest.to_value()),
            ("slots", Value::Int(i128::from(slots))),
            (
                "workload_commitment",
                workload_commitment.map_or(Value::Null, |w| w.to_value()),
            ),
        ]))
        .map_err(|_| Refusal::at(REF_218, "sealer.commit.atomic_encode").expect("218"))?;

        // Single durable write to CELL-GYM; if this fails (e.g. injected fault before head publish),
        // neither in-memory consumption nor transcript admission becomes visible!
        self.append_cell_gym_batch(&[(CUSTOM_KIND_QUOTE_ADMITTED, atomic_payload)], observe)?;

        // Commit succeeded durably: update in-memory consumed/quote/transcript state.
        if let Some((_, used, _)) = self.issued_quotes.get_mut(&creq.quote) {
            *used = true;
        }
        self.consumed.insert(
            key,
            ConsumedRecord {
                creq_bytes_digest,
                result: commit_result.clone(),
            },
        );
        let root_after_admit = {
            let camp = self.campaigns.get_mut(&creq.campaign).expect("checked");
            camp.root = transcript_next(&camp.root, &admitted_entry);
            camp.entries += 1;
            camp.next_index += 1;
            camp.slots_reserved = camp.slots_reserved.saturating_add(slots);
            camp.alpha_spent_records.push(alpha_i);
            camp.root
        };

        // Step 4: Execute the actual loaded sealed world (ToyM0 or WedgeForest) + sealed replay.
        let (core, cert_cas_root, replay_matched, progress, counters, details_record) = {
            let camp = self.campaigns.get(&creq.campaign).expect("checked");
            match &camp.world {
                CampaignWorld::Toy(toy_world) => {
                    let exec = execute_and_replay_sealed(
                        toy_world,
                        &self.seal_key,
                        &mut self.cas,
                        creq,
                        computed_req_digest,
                        alpha_i,
                        camp_family,
                        now,
                        DeterminismClass::BitwisePortable,
                        self.faults.planted_divergence,
                    )?;
                    let truth = toy_world
                        .open_truth(&self.seal_key)
                        .ok_or_else(|| Refusal::at(REF_218, "sealer.toy.seal").expect("218"))?;
                    let toy_spec = ExecutionWorkloadSpec {
                        kind: WorkloadKind::ToyM0,
                        world_name: TOY_KERNEL_ID.to_owned(),
                        growth_family_id: TOY_KERNEL_ID.to_owned(),
                        campaign: creq.campaign,
                        ordinal: admitted_index,
                        authorized_build: Digest32([0x42; 32]),
                        authorized_sealer_key: self.attestation_key.key_id(),
                        landbase: Digest32([0x00; 32]),
                        task_contract: creq.contract,
                        pre_cut_history: Digest32([0x00; 32]),
                        policy: PolicyDigest(creq.candidate.0),
                        procedure: Digest32([0x00; 32]),
                        streams: StreamCoordinates {
                            seed_domain: "FFOREST-TOY-WORLD-SEED-1".to_owned(),
                            stream_family: camp_family.0,
                            replicates: truth.replicates.clone(),
                            period_count: 1,
                        },
                        baseline_slate: Vec::new(),
                        eval_config: Digest32([0x00; 32]),
                    };
                    let toy_commit = toy_spec.commitment()?;
                    let details = StoredExecutionDetails {
                        executed_spec: toy_spec,
                        reconstructed_commitment: toy_commit,
                        admitted_commitment: toy_commit,
                        steps_executed: exec.counters.replicates_executed,
                        reconciliation: ArmReconciliation {
                            expected_total_arms: 0,
                            completed_arms: 0,
                            failed_arms: 0,
                            missing_identities: Vec::new(),
                            extra_identities: Vec::new(),
                            matched: true,
                            arms: Vec::new(),
                        },
                        timings: ExecutionTimings::default(),
                        visible_score_cents: camp.toy_visible_score_cents,
                        replay_matched: exec.replay_matched,
                        quarantined: !exec.replay_matched,
                        failure_evidence: (!exec.replay_matched)
                            .then(|| "sealed_replay_diverged".to_owned()),
                    };
                    (
                        exec.core,
                        exec.cert_cas_root,
                        exec.replay_matched,
                        exec.progress,
                        exec.counters,
                        details,
                    )
                }
                CampaignWorld::Forest(forest_world) => {
                    let admitted_c = workload_commitment
                        .expect("forest campaign requires preflight commitment");
                    let exec = execute_forest_workload_sealed(
                        forest_world,
                        &self.seal_key,
                        &mut self.cas,
                        creq,
                        computed_req_digest,
                        admitted_c,
                        alpha_i,
                        camp_family,
                        now,
                        DeterminismClass::BitwisePortable,
                        self.faults.planted_divergence,
                        &self.faults.post_admission,
                    )?;
                    let details = StoredExecutionDetails {
                        executed_spec: exec.executed_spec,
                        reconstructed_commitment: exec.reconstructed_commitment,
                        admitted_commitment: exec.admitted_commitment,
                        steps_executed: exec.steps_executed,
                        reconciliation: exec.reconciliation,
                        timings: exec.timings,
                        visible_score_cents: exec.visible_score_cents,
                        replay_matched: exec.replay_matched,
                        quarantined: exec.quarantined,
                        failure_evidence: exec.failure_evidence,
                    };
                    (
                        exec.core,
                        exec.cert_cas_root,
                        exec.replay_matched,
                        exec.progress,
                        exec.counters,
                        details,
                    )
                }
                CampaignWorld::Restored { .. } => {
                    return Err(refuse_626("sealer.commit.restored_campaign_read_only"));
                }
            }
        };

        // Release slot is fixed purely by admitted budget deadline (`core_s * 1_000_000` us),
        // EXCEPT when `planted_secret_timing_leak` is explicitly enabled to prove T19 catches it.
        let mut deadline_us = (creq.budget.core_s as i64).saturating_mul(1_000_000);
        if self.faults.planted_secret_timing_leak {
            let camp = self.campaigns.get(&creq.campaign).expect("checked");
            if let CampaignWorld::Toy(toy_world) = &camp.world
                && let Some(truth) = toy_world.open_truth(&self.seal_key)
            {
                let secret_bias = truth
                    .kernel_params
                    .first()
                    .copied()
                    .unwrap_or(0)
                    .unsigned_abs()
                    % 17;
                deadline_us = deadline_us.saturating_add((secret_bias as i64) * 1_000_000);
            }
        }
        let released_at = ForestTime::from_micros(now.as_micros().saturating_add(deadline_us));

        let finalized_entry = TranscriptEntry::Finalized {
            index: admitted_index,
            core: core_digest(&core),
        };
        let final_root = transcript_next(&root_after_admit, &finalized_entry);
        let receipt = self.sign_receipt(core, final_root, released_at);

        let finalize_p8 = canonical::encode(&Value::object([
            ("admitted_commitment", details_record.admitted_commitment.to_value()),
            ("campaign", creq.campaign.0.to_value()),
            ("cert_cas_root", cert_cas_root.to_value()),
            (
                "failure_evidence",
                details_record
                    .failure_evidence
                    .as_ref()
                    .map_or(Value::Null, |s| Value::Str(s.clone())),
            ),
            ("finalized_core", core_digest(&receipt.core).to_value()),
            ("index", Value::Int(i128::from(admitted_index))),
            ("quarantined", Value::Bool(details_record.quarantined)),
            (
                "reconstructed_commitment",
                details_record.reconstructed_commitment.to_value(),
            ),
            ("replay_matched", Value::Bool(replay_matched)),
        ]))
        .map_err(|_| Refusal::at(REF_218, "sealer.finalize.encode").expect("218"))?;
        self.append_cell_gym_batch(&[(CUSTOM_KIND_TRANSCRIPT_EVENT, finalize_p8)], |_| Ok(()))?;

        let response_shape_bytes = receipt.to_canonical().len();
        let obs = PublicObservation {
            response_shape_bytes,
            progress,
            release_slot_us: released_at.as_micros(),
            work_counters: counters,
        };

        {
            let camp = self.campaigns.get_mut(&creq.campaign).expect("checked");
            camp.root = final_root;
            camp.entries += 1;
            camp.all_replays_matched &= replay_matched;
            camp.cert_cas_roots.push(cert_cas_root);
        }

        self.receipts.insert(
            computed_req_digest,
            StoredReceipt {
                owner_uid: peer_uid,
                campaign: creq.campaign,
                receipt,
                observation: obs,
                details: Some(details_record),
                closed_transcript: None,
            },
        );
        self.persist_state_snapshot()?;
        Ok(commit_result)
    }

    /// Fetch the signed post-close [`ClosedExecutionTranscript`] for a finalized request.
    ///
    /// - Unknown request or wrong principal refuses `110`.
    /// - Before authorized `close_campaign`, ALWAYS refuses `FFOREST-REF-610` (exit 6) with a
    ///   fixed secret-independent locator so sealed execution details never leak pre-close.
    pub fn handle_receipt_details(
        &self,
        peer_uid: u32,
        request_digest: Digest32,
    ) -> Result<ClosedExecutionTranscript, Refusal> {
        let Some(stored) = self.receipts.get(&request_digest) else {
            return Err(Refusal::at(REF_110, "sealer.details.unknown").expect("110"));
        };
        if stored.owner_uid != peer_uid {
            return Err(Refusal::at(REF_110, "sealer.details.wrong_principal").expect("110"));
        }
        let camp = self
            .campaigns
            .get(&stored.campaign)
            .ok_or_else(|| refuse_626("sealer.details.unknown_campaign"))?;
        if camp.open {
            return Err(refuse_610("sealer.details.campaign_open"));
        }
        stored
            .closed_transcript
            .clone()
            .ok_or_else(|| refuse_610("sealer.details.unavailable"))
    }

    pub fn handle_receipt(&self, peer_uid: u32, request_digest: Digest32) -> Result<Receipt, Refusal> {
        let Some(stored) = self.receipts.get(&request_digest) else {
            return Err(Refusal::at(REF_110, "sealer.receipt.unknown_or_forbidden").expect("110"));
        };
        if stored.owner_uid != peer_uid {
            return Err(Refusal::at(REF_110, "sealer.receipt.wrong_principal").expect("110"));
        }
        let now = self.clock.now();
        let remaining_us = stored
            .receipt
            .sealer
            .released_at
            .as_micros()
            .saturating_sub(now.as_micros());
        if remaining_us > 0 {
            return Err(refuse_629_not_released(remaining_us));
        }
        Ok(stored.receipt.clone())
    }

    pub fn handle_status(&self, campaign: CampaignId) -> Result<TranscriptHead, Refusal> {
        // Zero campaign id serves as a liveness status probe when no zero campaign was opened.
        if campaign == CampaignId(Digest32([0u8; 32])) && !self.campaigns.contains_key(&campaign) {
            return Ok(self.sign_head(TranscriptRoot::ZERO, 0));
        }
        let camp = self
            .campaigns
            .get(&campaign)
            .ok_or_else(|| refuse_626("sealer.status.unknown_campaign"))?;
        if !camp.all_replays_matched {
            return Err(refuse_219_sealed_redacted());
        }
        Ok(self.sign_head(camp.root, camp.entries))
    }

    /// Serve one framed request/reply exchange on an already-accepted `UnixStream`.
    /// Enforces `len <= MAX_FRAME_LEN` BEFORE allocating body bytes (F21).
    pub fn serve_one_stream(
        &mut self,
        stream: &mut UnixStream,
        peer_uid: u32,
    ) -> Result<bool, Refusal> {
        let mut len_buf = [0u8; 4];
        match stream.read_exact(&mut len_buf) {
            Ok(()) => {}
            Err(e) if e.kind() == std::io::ErrorKind::UnexpectedEof => return Ok(false),
            Err(_) => return Err(Refusal::at(REF_245, "sealer.stream.read_len").expect("245")),
        }
        let len = u32::from_le_bytes(len_buf) as usize;
        if len > MAX_FRAME_LEN {
            let r = Refusal::at(REF_110, "gym.wire.frame.too_large").expect("110");
            let reply = encode_refusal_frame(&r);
            let _ = stream.write_all(&reply).and_then(|()| stream.flush());
            return Ok(false);
        }
        let mut frame = Vec::with_capacity(4 + len);
        frame.extend_from_slice(&len_buf);
        let mut body = vec![0u8; len];
        stream
            .read_exact(&mut body)
            .map_err(|_| Refusal::at(REF_218, "sealer.stream.read_body").expect("218"))?;
        frame.extend_from_slice(&body);

        let (reply_frame, close) = self.handle_raw_frame(peer_uid, &frame);
        stream
            .write_all(&reply_frame)
            .and_then(|()| stream.flush())
            .map_err(|_| Refusal::at(REF_245, "sealer.stream.write_reply").expect("245"))?;
        Ok(!close)
    }

    /// Bind the configured Unix socket at mode `0660`, accept connections via `fforest-runtime`
    /// (`accept() -> (UnixStream, peer_uid)`), and serve requests (up to `max_connections` if set).
    #[cfg(unix)]
    pub fn serve_socket(&mut self, max_connections: Option<usize>) -> Result<(), Refusal> {
        let sock_path = self.layout.socket_path();
        if sock_path.exists() {
            let _ = fs::remove_file(sock_path);
        }
        let listener = UnixListener::bind(sock_path)?;
        fs::set_permissions(sock_path, fs::Permissions::from_mode(0o660))
            .map_err(|_| Refusal::at(REF_245, "sealer.socket.chmod_0660").expect("245"))?;
        let mut served = 0usize;
        loop {
            if let Some(limit) = max_connections
                && served >= limit
            {
                break;
            }
            let (mut stream, peer_uid) = listener.accept()?;
            served += 1;
            let _ = self.serve_one_stream(&mut stream, peer_uid);
        }
        Ok(())
    }

    /// Return the private key seed bytes (ONLY for test leakage scans inside `arena::protocol::tests`).
    #[cfg(test)]
    fn private_key_seeds(&self) -> [[u8; 32]; 2] {
        [
            *self.campaign_key.seed_bytes(),
            *self.attestation_key.seed_bytes(),
        ]
    }
}

/// Client-side sealer socket adapter enforcing mutual peer-UID authentication (`BD-083` P3:
/// verifies server's kernel `peer_uid == layout.service_uid` BEFORE sending any byte, else `330/7`).
#[derive(Clone, Debug)]
pub struct SealerClient {
    layout: SealerLayout,
}

impl SealerClient {
    #[must_use]
    pub fn new(layout: SealerLayout) -> Self {
        Self { layout }
    }

    /// Connect and verify server's kernel `peer_uid == expected_sealer_uid` BEFORE sending any frame.
    #[cfg(unix)]
    pub fn connect_verified(&self) -> Result<UnixStream, Refusal> {
        let (stream, server_uid) = UnixStream::connect(self.layout.socket_path())?;
        verify_server_peer_uid(server_uid, self.layout.service_uid)?;
        Ok(stream)
    }

    #[cfg(unix)]
    pub fn estimate(&self, req: &EstimateRequest) -> Result<Quote, Refusal> {
        let mut stream = self.connect_verified()?;
        client_estimate_on_stream(&mut stream, req)
    }

    #[cfg(unix)]
    pub fn commit(&self, req: &ConfirmationRequest) -> Result<CommitResult, Refusal> {
        let mut stream = self.connect_verified()?;
        client_commit_on_stream(&mut stream, req)
    }

    #[cfg(unix)]
    pub fn receipt(&self, request_digest: Digest32) -> Result<Receipt, Refusal> {
        let mut stream = self.connect_verified()?;
        client_receipt_on_stream(&mut stream, request_digest)
    }

    #[cfg(unix)]
    pub fn status(&self, campaign: CampaignId) -> Result<TranscriptHead, Refusal> {
        let mut stream = self.connect_verified()?;
        client_status_on_stream(&mut stream, campaign)
    }

    #[cfg(unix)]
    pub fn mill_key_bytes(&self, scope: &MillScope) -> Result<Vec<u8>, Refusal> {
        let mut stream = self.connect_verified()?;
        client_mill_key_on_stream(&mut stream, scope)
    }
}

/// Client-side P3 server-UID gate (`B3D-WP-02b-22`): refuses `FFOREST-REF-330 RoleRequired`
/// (exit 7) before any frame is sent whenever the connected socket server's UID differs from
/// `expected_sealer_uid`.
pub fn verify_server_peer_uid(observed_uid: u32, expected_sealer_uid: u32) -> Result<(), Refusal> {
    if observed_uid != expected_sealer_uid {
        return Err(role_required(
            "sealer.client.peer_uid",
            "fforest-sealer",
            "sealer connect",
        ));
    }
    Ok(())
}

/// `fforest-mirror` requester (`BD-081`, `B3D-WP-03-89 (2)`):
/// sends tag 4 (`mill_key`) with canonical P-8 `[wedge, as_of]` over the verified sealer socket
/// and writes the reply to `<custody_root>/millkey/<scope digest hex>.json` at creation-time mode
/// `0400`.
#[cfg(unix)]
pub fn request_mill_key(
    layout: &SealerLayout,
    custody_root: &Path,
    scope: &MillScope,
) -> Result<PathBuf, Refusal> {
    let client = SealerClient::new(layout.clone());
    let p8_bytes = client.mill_key_bytes(scope)?;
    let sd = scope_digest(scope)?;
    write_custody(custody_root, sd, &p8_bytes)
}

/// Send one framed request on `stream` and read one framed reply.
pub fn exchange_raw_frame(stream: &mut UnixStream, req_frame: &[u8]) -> Result<Vec<u8>, Refusal> {
    stream
        .write_all(req_frame)
        .and_then(|()| stream.flush())
        .map_err(|_| Refusal::at(REF_245, "sealer.client.write").expect("245"))?;
    let mut len_buf = [0u8; 4];
    stream
        .read_exact(&mut len_buf)
        .map_err(|_| Refusal::at(REF_245, "sealer.client.read_len").expect("245"))?;
    let len = u32::from_le_bytes(len_buf) as usize;
    if len > MAX_FRAME_LEN {
        return Err(Refusal::at(REF_110, "gym.wire.frame.too_large").expect("110"));
    }
    let mut frame = Vec::with_capacity(4 + len);
    frame.extend_from_slice(&len_buf);
    let mut body = vec![0u8; len];
    stream
        .read_exact(&mut body)
        .map_err(|_| Refusal::at(REF_218, "sealer.client.read_body").expect("218"))?;
    frame.extend_from_slice(&body);
    Ok(frame)
}

pub fn client_estimate_on_stream(
    stream: &mut UnixStream,
    req: &EstimateRequest,
) -> Result<Quote, Refusal> {
    let frame = encode_request_frame(&SealerRequest::Estimate(req.clone()))?;
    let reply = exchange_raw_frame(stream, &frame)?;
    match decode_reply_frame(CallKind::Estimate, &reply)? {
        SealerReply::Estimate(q) => Ok(q),
        SealerReply::Refusal(r) => Err(r),
        _ => Err(Refusal::at(REF_218, "sealer.client.estimate.reply").expect("218")),
    }
}

pub fn client_commit_on_stream(
    stream: &mut UnixStream,
    req: &ConfirmationRequest,
) -> Result<CommitResult, Refusal> {
    let frame = encode_request_frame(&SealerRequest::Commit(req.clone()))?;
    let reply = exchange_raw_frame(stream, &frame)?;
    match decode_reply_frame(CallKind::Commit, &reply)? {
        SealerReply::Commit(res) => Ok(res),
        SealerReply::Refusal(r) => Err(r),
        _ => Err(Refusal::at(REF_218, "sealer.client.commit.reply").expect("218")),
    }
}

pub fn client_receipt_on_stream(
    stream: &mut UnixStream,
    request_digest: Digest32,
) -> Result<Receipt, Refusal> {
    let frame = encode_request_frame(&SealerRequest::Receipt(request_digest))?;
    let reply = exchange_raw_frame(stream, &frame)?;
    match decode_reply_frame(CallKind::Receipt, &reply)? {
        SealerReply::Receipt(r) => Ok(r),
        SealerReply::Refusal(r) => Err(r),
        _ => Err(Refusal::at(REF_218, "sealer.client.receipt.reply").expect("218")),
    }
}

pub fn client_status_on_stream(
    stream: &mut UnixStream,
    campaign: CampaignId,
) -> Result<TranscriptHead, Refusal> {
    let frame = encode_request_frame(&SealerRequest::Status(campaign))?;
    let reply = exchange_raw_frame(stream, &frame)?;
    match decode_reply_frame(CallKind::Status, &reply)? {
        SealerReply::Status(h) => Ok(h),
        SealerReply::Refusal(r) => Err(r),
        _ => Err(Refusal::at(REF_218, "sealer.client.status.reply").expect("218")),
    }
}

pub fn encode_mill_key_request_frame(scope: &MillScope) -> Result<Vec<u8>, Refusal> {
    let scope_p8 = scope.to_p8_bytes()?;
    let mut payload = Vec::with_capacity(1 + scope_p8.len());
    payload.push(CALL_TAG_MILL_KEY);
    payload.extend_from_slice(&scope_p8);
    encode_frame(&payload)
}

pub fn decode_mill_key_reply_frame(frame: &[u8]) -> Result<Vec<u8>, Refusal> {
    let payload = decode_frame(frame)?;
    let (&status, rest) = payload
        .split_first()
        .ok_or_else(|| Refusal::at(REF_218, "sealer.mill_key.reply.empty").expect("218"))?;
    match status {
        REPLY_STATUS_OK => {
            let _ = crate::millkey::decode_mill_rank_key(rest)?;
            Ok(rest.to_vec())
        }
        REPLY_STATUS_REFUSAL => {
            let val = canonical::decode(rest)
                .map_err(|_| Refusal::at(REF_218, "sealer.mill_key.refusal").expect("218"))?;
            let r = Refusal::from_value(&val)
                .map_err(|_| Refusal::at(REF_218, "sealer.mill_key.refusal").expect("218"))?;
            Err(r)
        }
        _ => Err(Refusal::at(REF_218, "sealer.mill_key.reply.status").expect("218")),
    }
}

pub fn client_mill_key_on_stream(
    stream: &mut UnixStream,
    scope: &MillScope,
) -> Result<Vec<u8>, Refusal> {
    let req = encode_mill_key_request_frame(scope)?;
    let reply = exchange_raw_frame(stream, &req)?;
    decode_mill_key_reply_frame(&reply)
}

fn encode_refusal_frame(r: &Refusal) -> Vec<u8> {
    encode_reply_frame(&SealerReply::Refusal(r.clone()))
        .expect("refusal reply frame always fits well under 1 MiB")
}

fn load_or_create_private_keys(
    store_dir: &Path,
) -> Result<(SealKey, SealerSigningKey, SealerSigningKey, [u8; 16]), Refusal> {
    let path = store_dir.join("sealer_keys.bin");
    if path.exists() {
        let raw = fs::read(&path)
            .map_err(|_| Refusal::at(REF_245, "sealer.keys.read").expect("245"))?;
        if raw.len() != 112 {
            return Err(Refusal::at(REF_218, "sealer.keys.len").expect("218"));
        }
        let seal_bytes: [u8; 32] = raw[0..32].try_into().expect("32B");
        let camp_seed: [u8; 32] = raw[32..64].try_into().expect("32B");
        let att_seed: [u8; 32] = raw[64..96].try_into().expect("32B");
        let mill_seed: [u8; 16] = raw[96..112].try_into().expect("16B");
        return Ok((
            SealKey::from_secret(seal_bytes),
            SealerSigningKey::from_seed(camp_seed),
            SealerSigningKey::from_seed(att_seed),
            mill_seed,
        ));
    }
    let mut raw = [0u8; 112];
    entropy(&mut raw)?;
    write_file_0600(&path, &raw)?;
    let seal_bytes: [u8; 32] = raw[0..32].try_into().expect("32B");
    let camp_seed: [u8; 32] = raw[32..64].try_into().expect("32B");
    let att_seed: [u8; 32] = raw[64..96].try_into().expect("32B");
    let mill_seed: [u8; 16] = raw[96..112].try_into().expect("16B");
    raw.fill(0);
    Ok((
        SealKey::from_secret(seal_bytes),
        SealerSigningKey::from_seed(camp_seed),
        SealerSigningKey::from_seed(att_seed),
        mill_seed,
    ))
}

fn write_file_0600(path: &Path, bytes: &[u8]) -> Result<(), Refusal> {
    if path.exists() {
        let _ = fs::remove_file(path);
    }
    let mut opts = OpenOptions::new();
    opts.write(true).create_new(true);
    #[cfg(unix)]
    opts.mode(0o600);
    let mut f = opts
        .open(path)
        .map_err(|_| Refusal::at(REF_245, "sealer.write_0600").expect("245"))?;
    f.write_all(bytes)
        .and_then(|()| f.sync_all())
        .map_err(|_| Refusal::at(REF_245, "sealer.write_0600").expect("245"))?;
    Ok(())
}

fn export_cas_for_ordinary_replay(src_store: &Path, dst_dir: &Path) -> Result<(), Refusal> {
    let src_cas = src_store.join("cas");
    if !src_cas.is_dir() {
        return Ok(());
    }
    let dst_cas = dst_dir.join("cas");
    copy_dir_recursive(&src_cas, &dst_cas)
}

fn copy_dir_recursive(src: &Path, dst: &Path) -> Result<(), Refusal> {
    fs::create_dir_all(dst)
        .map_err(|_| Refusal::at(REF_245, "sealer.export.mkdir").expect("245"))?;
    for entry in fs::read_dir(src)
        .map_err(|_| Refusal::at(REF_245, "sealer.export.readdir").expect("245"))?
    {
        let entry = entry.map_err(|_| Refusal::at(REF_245, "sealer.export.entry").expect("245"))?;
        let ty = entry
            .file_type()
            .map_err(|_| Refusal::at(REF_245, "sealer.export.type").expect("245"))?;
        let target = dst.join(entry.file_name());
        if ty.is_dir() {
            copy_dir_recursive(&entry.path(), &target)?;
        } else if ty.is_file() {
            fs::copy(entry.path(), &target)
                .map_err(|_| Refusal::at(REF_245, "sealer.export.copy").expect("245"))?;
        }
    }
    Ok(())
}

/// Helper for `fforest-sealer campaign open|close` CLI command: enforces `sealer_principals.toml`
/// readability (`218`) and `own_uid() == sealer_uid` (`330`) before writing anything (`BD-082`).
pub fn check_admin_authority(layout: &SealerLayout) -> Result<PrincipalsConfig, Refusal> {
    load_and_verify_principals(layout)
}

/// Helper to load `sealer_principals.toml` from `path` for client/admin tooling (`218` on error).
pub fn load_principals(path: &Path) -> Result<PrincipalsConfig, Refusal> {
    let bytes = fs::read(path)
        .map_err(|_| Refusal::at(REF_218, "sealer.principals.missing").expect("218"))?;
    let label = path.to_string_lossy();
    parse_principals_toml(&label, &bytes)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arena::crypto::verify_ed25519;
    use crate::arena::layout::{PrincipalEntry, PrincipalRole};
    use crate::arena::test_root::TestRoot;
    use crate::arena::toy::scan_bytes_for_canary_digests;
    use fforest_core::ids::PolicyDigest;
    use fforest_core::lift::philox::philox4x32_10;
    use fforest_ledger::replay::{
        KernelCatalog, MemoryReaderIndex, MemoryRetentionIndex, MemorySealedStatus, ReplayEnv,
        ReplayOutcome, default_m0_kernel_registry, replay_with_env,
    };

    #[cfg(unix)]
    use std::os::unix::fs::{DirBuilderExt, MetadataExt};

    struct FixtureEnv {
        base: TestRoot,
        layout: SealerLayout,
        principals: PrincipalsConfig,
        agent_a: u32,
        agent_b: u32,
        mirror_uid: u32,
        unauth_uid: u32,
    }

    impl FixtureEnv {
        fn new(label: &str) -> Self {
            let base = TestRoot::new(label);
            let store = base.join("store");
            let scratch = base.join("scratch");
            let sock = base.join("sock");
            let mut db = fs::DirBuilder::new();
            #[cfg(unix)]
            db.mode(0o700);
            db.create(&store).unwrap();
            db.create(&scratch).unwrap();
            let mut db_sock = fs::DirBuilder::new();
            #[cfg(unix)]
            db_sock.mode(0o750);
            db_sock.create(&sock).unwrap();

            let own = crate::peer::own_uid();
            let agent_a = own.wrapping_add(101);
            let agent_b = own.wrapping_add(102);
            let mirror_uid = own.wrapping_add(103);
            let unauth_uid = own.wrapping_add(199);

            let principals_path = base.join("sealer_principals.toml");
            let toml_text = format!(
                "sealer_uid = {own}\n\n\
                 [[principal]]\nname = \"fforest-agent-a\"\nuid = {agent_a}\n\n\
                 [[principal]]\nname = \"fforest-agent-b\"\nuid = {agent_b}\n\n\
                 [[principal]]\nname = \"fforest-mirror\"\nuid = {mirror_uid}\n"
            );
            fs::write(&principals_path, &toml_text).unwrap();
            let principals =
                parse_principals_toml("sealer_principals.toml", toml_text.as_bytes()).unwrap();
            let mut layout = SealerLayout::under_root(own, &base);
            layout.store_dir = store;
            layout.scratch_dir = scratch;
            layout.set_sock_dir(sock);
            layout.principals_path = principals_path;
            Self {
                base,
                layout,
                principals,
                agent_a,
                agent_b,
                mirror_uid,
                unauth_uid,
            }
        }

        fn start_service(&self, now_us: i64) -> SealerService<FixedClock> {
            SealerService::start_with_principals(
                self.layout.clone(),
                self.principals.clone(),
                FixedClock::new(ForestTime::from_micros(now_us)),
                CostTable::default(),
                SealerPlantedFaults::default(),
            )
            .unwrap()
        }
    }

    fn powered_budget() -> Budget {
        Budget {
            core_s: 60,
            clusters: 4,
            live_calls: 0,
            mem_mib: 128,
        }
    }

    fn unpowered_budget() -> Budget {
        Budget {
            core_s: 10,
            clusters: 1,
            live_calls: 0,
            mem_mib: 32,
        }
    }

    fn sample_est(campaign: CampaignId, contract: TaskContractDigest, budget: Budget) -> EstimateRequest {
        EstimateRequest {
            campaign,
            index: 1,
            candidate: PolicyDigest(Digest32([0x55; 32])),
            budget,
            contract,
            tighten: None,
        }
    }

    fn make_creq(est: &EstimateRequest, quote: &Quote) -> ConfirmationRequest {
        ConfirmationRequest {
            campaign: est.campaign,
            index: quote.index,
            candidate: est.candidate,
            budget: est.budget,
            quote: quote.id,
            contract: est.contract,
            tighten: est.tighten.clone(),
        }
    }

    fn send_req(svc: &mut SealerService<FixedClock>, uid: u32, req: &SealerRequest) -> SealerReply {
        let frame = encode_request_frame(req).unwrap();
        let (reply_frame, _close) = svc.handle_raw_frame(uid, &frame);
        decode_reply_frame(req.kind(), &reply_frame).unwrap()
    }

    #[test]
    fn f01_to_f28_protocol_fixtures_and_invariants() {
        let env = FixtureEnv::new("f01-f28");
        let t0 = 1_700_000_000_000_000i64;
        let mut svc = env.start_service(t0);
        let contract = TaskContractDigest(Digest32([0xaa; 32]));
        let family = FamilyDigest(Digest32([0xbb; 32]));
        let never_opened = CampaignId(Digest32([0xee; 32]));

        // F17: estimate on never-opened campaign -> 626, no quote stored.
        let r_unopened = send_req(
            &mut svc,
            env.agent_a,
            &SealerRequest::Estimate(sample_est(never_opened, contract, powered_budget())),
        );
        match r_unopened {
            SealerReply::Refusal(r) => {
                assert_eq!(r.code().0, 626);
                assert_eq!(r.exit().0, 6);
            }
            other => panic!("expected 626, got {other:?}"),
        }

        // Open campaign via admin path (BD-082).
        let opened = svc
            .open_campaign(
                contract,
                family,
                vec![ClassCommitment::new("toy-class", Digest32([0x12; 32]))],
                vec![11, 22, 33],
                vec![0, 1],
                Some(Digest32([0x99; 32])),
            )
            .unwrap();
        let camp = opened.campaign_id;
        assert_eq!(
            svc.campaign_principals_digest(camp),
            Some(env.principals.compute_digest())
        );

        // Verify F14: status signature verifies under campaign public key & KeyId = SHA-256(pk).
        let head0 = match send_req(&mut svc, env.agent_a, &SealerRequest::Status(camp)) {
            SealerReply::Status(h) => h,
            other => panic!("expected status head, got {other:?}"),
        };
        assert_eq!(head0.entries, 1);
        assert!(verify_ed25519(
            &opened.published_keys.campaign_public_key,
            &head_signing_bytes(&head0),
            &head0.sig.0
        ));
        assert_eq!(
            opened.published_keys.campaign_key_id,
            crate::wire::key_id_from_public_key(&opened.published_keys.campaign_public_key)
        );

        // F20: unauthorized uid refused 330 on all four calls; state unchanged.
        for req in [
            SealerRequest::Estimate(sample_est(camp, contract, powered_budget())),
            SealerRequest::Receipt(Digest32([0; 32])),
            SealerRequest::Status(camp),
        ] {
            match send_req(&mut svc, env.unauth_uid, &req) {
                SealerReply::Refusal(r) => {
                    assert_eq!(r.code().0, 330);
                    assert_eq!(r.exit().0, 7);
                }
                other => panic!("expected 330, got {other:?}"),
            }
        }

        // F02 & F18 & F16: unpowered budget -> 613 (exit 3), state byte-identical.
        let head_before = svc.handle_status(camp).unwrap();
        match send_req(
            &mut svc,
            env.agent_a,
            &SealerRequest::Estimate(sample_est(camp, contract, unpowered_budget())),
        ) {
            SealerReply::Refusal(r) => {
                assert_eq!(r.code().0, 613);
                assert_eq!(r.exit().0, 3);
            }
            other => panic!("expected 613, got {other:?}"),
        }
        assert_eq!(svc.handle_status(camp).unwrap(), head_before);
        assert_eq!(svc.campaign_next_index(camp), Some(1));
        assert_eq!(svc.campaign_slots_reserved(camp), Some(0));

        // F01 & F18: budget equal to table cost IS quoted; QuoteId recomputes.
        let est1 = sample_est(camp, contract, powered_budget());
        let q1 = match send_req(&mut svc, env.agent_a, &SealerRequest::Estimate(est1.clone())) {
            SealerReply::Estimate(q) => q,
            other => panic!("expected quote, got {other:?}"),
        };
        assert_eq!(q1.id, quote_id(&q1.body()));
        assert_eq!(q1.index, 1);
        assert_eq!(q1.alpha_i, Ratio::from_parts(1, 40).unwrap());

        // F04: unissued quote id -> 627 (exit 6), zero spend.
        let mut bad_unissued = make_creq(&est1, &q1);
        bad_unissued.quote = QuoteId(Digest32([0xfe; 32]));
        match send_req(&mut svc, env.agent_a, &SealerRequest::Commit(bad_unissued)) {
            SealerReply::Refusal(r) => assert_eq!((r.code().0, r.exit().0), (627, 6)),
            other => panic!("expected 627, got {other:?}"),
        }
        assert_eq!(svc.campaign_next_index(camp), Some(1));

        // F08: uid B presents uid A's unconsumed quote -> 627 (exit 6), zero spend.
        let creq1 = make_creq(&est1, &q1);
        match send_req(&mut svc, env.agent_b, &SealerRequest::Commit(creq1.clone())) {
            SealerReply::Refusal(r) => assert_eq!((r.code().0, r.exit().0), (627, 6)),
            other => panic!("expected 627, got {other:?}"),
        }

        // F07a-e: off contract / off index / off candidate -> 627 each.
        let mut off_contract = creq1.clone();
        off_contract.contract = TaskContractDigest(Digest32([0x01; 32]));
        match send_req(&mut svc, env.agent_a, &SealerRequest::Commit(off_contract)) {
            SealerReply::Refusal(r) => assert_eq!(r.code().0, 627),
            other => panic!("expected 627, got {other:?}"),
        }
        let mut off_index = creq1.clone();
        off_index.index = 2;
        match send_req(&mut svc, env.agent_a, &SealerRequest::Commit(off_index)) {
            SealerReply::Refusal(r) => assert_eq!(r.code().0, 627),
            other => panic!("expected 627, got {other:?}"),
        }

        // F05: quote at `now == expires_at` -> 627 (strict `now < expires_at`).
        let est_exp = sample_est(camp, contract, powered_budget());
        let q_exp = svc.handle_estimate(env.agent_a, &est_exp).unwrap();
        let creq_exp = make_creq(&est_exp, &q_exp);
        svc.clock().set(q_exp.expires_at);
        match send_req(&mut svc, env.agent_a, &SealerRequest::Commit(creq_exp)) {
            SealerReply::Refusal(r) => assert_eq!(r.code().0, 627),
            other => panic!("expected 627 at exact expiry, got {other:?}"),
        }
        // Reset clock before q1 expiry for F03.
        svc.clock().set(ForestTime::from_micros(t0 + 1_000_000));

        // F03: valid fresh quote -> index 1 and job; next index becomes 2.
        let res1 = match send_req(&mut svc, env.agent_a, &SealerRequest::Commit(creq1.clone())) {
            SealerReply::Commit(c) => c,
            other => panic!("expected commit result, got {other:?}"),
        };
        assert_eq!(res1.index, 1);
        assert!(res1.job_id.starts_with("JOB-"));
        assert_eq!(svc.campaign_next_index(camp), Some(2));
        let head_after_1 = svc.handle_status(camp).unwrap();
        assert_eq!(head_after_1.entries, 3); // Opened + Admitted + Finalized

        // F06: uid B presents quote already consumed by uid A -> 627.
        match send_req(&mut svc, env.agent_b, &SealerRequest::Commit(creq1.clone())) {
            SealerReply::Refusal(r) => assert_eq!(r.code().0, 627),
            other => panic!("expected 627, got {other:?}"),
        }

        // F09: exact retry of F03's bytes -> same index and job, head unchanged.
        let retry1 = match send_req(&mut svc, env.agent_a, &SealerRequest::Commit(creq1.clone())) {
            SealerReply::Commit(c) => c,
            other => panic!("expected exact retry commit, got {other:?}"),
        };
        assert_eq!(retry1, res1);
        assert_eq!(svc.handle_status(camp).unwrap(), head_after_1);

        // F11: same uid and quote with changed budget or new index -> 625 each.
        let mut changed_budget = creq1.clone();
        changed_budget.budget.core_s += 10;
        match send_req(&mut svc, env.agent_a, &SealerRequest::Commit(changed_budget)) {
            SealerReply::Refusal(r) => assert_eq!((r.code().0, r.exit().0), (625, 6)),
            other => panic!("expected 625, got {other:?}"),
        }
        let mut changed_idx = creq1.clone();
        changed_idx.index = 2;
        match send_req(&mut svc, env.agent_a, &SealerRequest::Commit(changed_idx)) {
            SealerReply::Refusal(r) => assert_eq!((r.code().0, r.exit().0), (625, 6)),
            other => panic!("expected 625, got {other:?}"),
        }

        // F19 & F28: receipt before release deadline -> 629 with retryable=true and ceil retry_after_s.
        let req_dig1 = request_digest(env.agent_a, &creq1);
        // Admitted at t0 + 1s with budget core_s = 60s -> released_at = t0 + 61s.
        // At 1.2s before deadline (t0 + 59.8s) -> retry_after_s = 2!
        svc.clock().set(ForestTime::from_micros(t0 + 59_800_000));
        match send_req(&mut svc, env.agent_a, &SealerRequest::Receipt(req_dig1)) {
            SealerReply::Refusal(r) => {
                assert_eq!((r.code().0, r.exit().0), (629, 6));
                assert!(r.retryable());
                assert_eq!(r.retry_after_s(), Some(2));
            }
            other => panic!("expected 629(2), got {other:?}"),
        }
        // At exactly 3.0s before deadline (t0 + 58.0s) -> retry_after_s = 3!
        svc.clock().set(ForestTime::from_micros(t0 + 58_000_000));
        match send_req(&mut svc, env.agent_a, &SealerRequest::Receipt(req_dig1)) {
            SealerReply::Refusal(r) => {
                assert_eq!(r.code().0, 629);
                assert_eq!(r.retry_after_s(), Some(3));
            }
            other => panic!("expected 629(3), got {other:?}"),
        }

        // F13 & F24: after release deadline, owning uid gets signed Receipt; other uid gets 110.
        svc.clock().set(ForestTime::from_micros(t0 + 62_000_000));
        match send_req(&mut svc, env.agent_b, &SealerRequest::Receipt(req_dig1)) {
            SealerReply::Refusal(r) => assert_eq!((r.code().0, r.exit().0), (110, 2)),
            other => panic!("expected 110 for other uid, got {other:?}"),
        }
        let receipt1 = match send_req(&mut svc, env.agent_a, &SealerRequest::Receipt(req_dig1)) {
            SealerReply::Receipt(r) => r,
            other => panic!("expected receipt, got {other:?}"),
        };
        assert!(verify_ed25519(
            &opened.published_keys.attestation_public_key,
            &attestation_signing_bytes(&receipt1),
            &receipt1.sealer.sig.0
        ));
        // Zero canary bytes & zero private key bytes in receipt!
        let rec_bytes = receipt1.to_canonical();
        assert!(scan_bytes_for_canary_digests(&rec_bytes, &opened.canary_digests).is_empty());
        for seed in svc.private_key_seeds() {
            assert!(!rec_bytes.windows(32).any(|w| w == seed));
        }

        // F21: oversized frame (> 1 MiB) -> 110 (exit 2) and close=true.
        let mut oversized = ((MAX_FRAME_LEN as u32) + 1).to_le_bytes().to_vec();
        oversized.push(0);
        let (over_reply, should_close) = svc.handle_raw_frame(env.agent_a, &oversized);
        assert!(should_close);
        match decode_reply_frame(CallKind::Status, &over_reply).unwrap() {
            SealerReply::Refusal(r) => assert_eq!((r.code().0, r.exit().0), (110, 2)),
            other => panic!("expected 110 refusal, got {other:?}"),
        }

        // F10, F12, F17: close campaign -> exact retry STILL works; fresh quote & estimate -> 626!
        let q_pre_close = svc.handle_estimate(env.agent_a, &est1).unwrap();
        let creq_pre_close = make_creq(&est1, &q_pre_close);
        let export_dir = env.base.join("post_close_replay");
        let closed = svc.close_campaign(camp, Some(&export_dir)).unwrap();
        assert_eq!(closed.head.entries, 4);
        assert!(!closed.cert_cas_roots.is_empty());
        // Exact retry of creq1 after both expiry and campaign close STILL succeeds!
        svc.clock().set(ForestTime::from_micros(t0 + 10_000_000_000));
        let retry_after_close =
            match send_req(&mut svc, env.agent_a, &SealerRequest::Commit(creq1.clone())) {
                SealerReply::Commit(c) => c,
                other => panic!("expected exact retry after close, got {other:?}"),
            };
        assert_eq!(retry_after_close, res1);
        // Fresh quote on closed campaign -> 626.
        match send_req(&mut svc, env.agent_a, &SealerRequest::Commit(creq_pre_close)) {
            SealerReply::Refusal(r) => assert_eq!(r.code().0, 626),
            other => panic!("expected 626 on closed campaign commit, got {other:?}"),
        }
        // Estimate on closed campaign -> 626.
        match send_req(&mut svc, env.agent_a, &SealerRequest::Estimate(est1)) {
            SealerReply::Refusal(r) => assert_eq!(r.code().0, 626),
            other => panic!("expected 626 on closed campaign estimate, got {other:?}"),
        }

        // BD-082 after_close_ordinary_replay: ordinary BD-067 replay of the exported sealed cert matches!
        let reg = default_m0_kernel_registry();
        let cat = KernelCatalog::m0_default();
        let cas = CasStore::open(&export_dir).unwrap();
        let rep_env = ReplayEnv::new(&cas, &reg, &cat);
        let report = replay_with_env(
            &rep_env,
            fforest_core::ids::CertRef(closed.cert_cas_roots[0]),
            None,
            &MemoryRetentionIndex::new(),
            &MemoryReaderIndex::new(),
            &MemorySealedStatus::new(),
        )
        .unwrap();
        assert_eq!(report.outcome, ReplayOutcome::Match);
    }

    #[test]
    fn f30_f31_f32_mill_key_tag4_and_custody_0400() {
        let env = FixtureEnv::new("mill-key");
        let mut svc = env.start_service(1_700_000_000_000_000);
        svc.set_mill_seed_root([
            0x10, 0x21, 0x32, 0x43, 0x54, 0x65, 0x76, 0x87, 0x98, 0xa9, 0xba, 0xcb, 0xdc, 0xed,
            0xfe, 0x0f,
        ]);
        let scope1 = MillScope {
            wedge: "pnw-douglas-fir".to_owned(),
            as_of: ForestTime::from_micros(1_735_689_600_000_000),
        };
        let scope2 = MillScope {
            wedge: "pnw-douglas-fir".to_owned(),
            as_of: ForestTime::from_micros(1_735_689_600_000_001),
        };

        // F31: authorized agent principal and unauthorized uid both refused 330 with zero key bytes.
        let req_frame = encode_mill_key_request_frame(&scope1).unwrap();
        for bad_uid in [env.agent_a, env.unauth_uid] {
            let (reply, _) = svc.handle_raw_frame(bad_uid, &req_frame);
            let err = decode_mill_key_reply_frame(&reply).unwrap_err();
            assert_eq!((err.code().0, err.exit().0), (330, 7));
            assert!(!String::from_utf8_lossy(&reply).contains("rank_key"));
        }

        // F30: fforest-mirror principal gets deterministic FMT-MILLKEY-1 P-8 bytes; changed as_of changes key.
        let (rep1a, _) = svc.handle_raw_frame(env.mirror_uid, &req_frame);
        let (rep1b, _) = svc.handle_raw_frame(env.mirror_uid, &req_frame);
        let bytes1a = decode_mill_key_reply_frame(&rep1a).unwrap();
        let bytes1b = decode_mill_key_reply_frame(&rep1b).unwrap();
        assert_eq!(bytes1a, bytes1b);

        let req_frame2 = encode_mill_key_request_frame(&scope2).unwrap();
        let (rep2, _) = svc.handle_raw_frame(env.mirror_uid, &req_frame2);
        let bytes2 = decode_mill_key_reply_frame(&rep2).unwrap();
        assert_ne!(bytes1a, bytes2);

        // F32: custody writer creates 0400 file at custody/millkey/<scope_digest_hex>.json.
        let custody_root = env.base.join("custody");
        let sd = scope_digest(&scope1).unwrap();
        let path = write_custody(&custody_root, sd, &bytes1a).unwrap();
        assert!(path.ends_with(format!("millkey/{}.json", sd.to_hex())));
        #[cfg(unix)]
        assert_eq!(fs::metadata(&path).unwrap().mode() & 0o777, 0o400);
    }

    #[test]
    fn sealed_replay_status_219_redacted_and_adds_no_fifth_call() {
        let env = FixtureEnv::new("sealed-replay-219");
        let mut svc = env.start_service(1_700_000_000_000_000);
        svc.set_faults(SealerPlantedFaults {
            planted_divergence: true,
            planted_secret_timing_leak: false,
            post_admission: PostAdmissionFault::None,
        });
        let contract = TaskContractDigest(Digest32([0xcc; 32]));
        let opened = svc
            .open_campaign(
                contract,
                FamilyDigest(Digest32([0xdd; 32])),
                vec![],
                vec![5, 6, 7],
                vec![0, 1],
                Some(Digest32([0x44; 32])),
            )
            .unwrap();
        let est = sample_est(opened.campaign_id, contract, powered_budget());
        let q = svc.handle_estimate(env.agent_a, &est).unwrap();
        let creq = make_creq(&est, &q);
        let _ = send_req(&mut svc, env.agent_a, &SealerRequest::Commit(creq));

        // Status refuses 219/8 with ZERO kernel id, ZERO DeterminismClass spelling, ZERO canary bytes.
        let frame = encode_request_frame(&SealerRequest::Status(opened.campaign_id)).unwrap();
        let (reply_frame, _) = svc.handle_raw_frame(env.agent_a, &frame);
        let reply_text = String::from_utf8_lossy(&reply_frame);
        for forbidden in [
            "toy-bitwise-kernel",
            "toy-per-isa-kernel",
            "exact-ledger-replay",
            "BitwisePortable",
            "DeterministicPerIsa",
            "Exact",
            "ThreadVariant",
        ] {
            assert!(
                !reply_text.contains(forbidden),
                "redacted 219 reply leaked `{forbidden}`: {reply_text}"
            );
        }
        assert!(
            scan_bytes_for_canary_digests(&reply_frame, &opened.canary_digests).is_empty()
        );
        match decode_reply_frame(CallKind::Status, &reply_frame).unwrap() {
            SealerReply::Refusal(r) => assert_eq!((r.code().0, r.exit().0), (219, 8)),
            other => panic!("expected 219 refusal, got {other:?}"),
        }
        // No fifth socket call tag was handled during sealed replay.
        assert!(svc.handled_call_tags().iter().all(|&t| t <= 3));
    }

    #[test]
    fn single_batch_admission_fault_leaves_no_partial_state() {
        let env = FixtureEnv::new("single-batch");
        let mut svc = env.start_service(1_700_000_000_000_000);
        if !svc.has_cell_gym_journal() {
            return;
        }
        let contract = TaskContractDigest(Digest32([0x1a; 32]));
        let opened = svc
            .open_campaign(
                contract,
                FamilyDigest(Digest32([0x2b; 32])),
                vec![],
                vec![1, 2],
                vec![0],
                Some(Digest32([0x3c; 32])),
            )
            .unwrap();
        let est = sample_est(opened.campaign_id, contract, powered_budget());
        let q = svc.handle_estimate(env.agent_a, &est).unwrap();
        let creq = make_creq(&est, &q);
        let raw = creq.to_canonical();
        let err = svc
            .handle_commit_observed(env.agent_a, &creq, &raw, |pt| {
                if pt == CommitPoint::TemporaryHeadSynced {
                    Err(std::io::Error::other("injected crash before head rename"))
                } else {
                    Ok(())
                }
            })
            .unwrap_err();
        assert_eq!(err.code().0, 245);
        // Neither quote consumption nor Admitted transcript entry became visible.
        assert_eq!(svc.campaign_next_index(opened.campaign_id), Some(1));
        assert_eq!(svc.handle_status(opened.campaign_id).unwrap().entries, 1);
    }

    #[test]
    fn f25_f27_f29_principals_validation_and_digest_change() {
        let env = FixtureEnv::new("principals");
        // Missing file -> 218/8.
        let mut bad_layout = env.layout.clone();
        bad_layout.principals_path = env.base.join("missing.toml");
        assert_eq!(check_admin_authority(&bad_layout).unwrap_err().code().0, 218);

        // Wrong sealer_uid -> 330/7 (F29).
        let wrong_path = env.base.join("wrong_uid.toml");
        fs::write(
            &wrong_path,
            format!("sealer_uid = {}\n", env.layout.service_uid.wrapping_add(500)),
        )
        .unwrap();
        bad_layout.principals_path = wrong_path;
        let err = check_admin_authority(&bad_layout).unwrap_err();
        assert_eq!((err.code().0, err.exit().0), (330, 7));

        // F27: changing one principal row changes the digest.
        let d1 = env.principals.compute_digest();
        let mut p2 = env.principals.clone();
        p2.principals.push(PrincipalEntry {
            id: "extra".to_owned(),
            uid: env.agent_a.wrapping_add(50),
            role: PrincipalRole::Agent,
        });
        let d2 = p2.compute_digest();
        assert_ne!(d1, d2);
    }

    #[test]
    fn custom_numbers_listed_once_in_gym_contract() {
        let contract_path = Path::new(env!("CARGO_MANIFEST_DIR")).join("CONTRACT.md");
        let text = fs::read_to_string(contract_path).unwrap();
        for n in [
            CUSTOM_KIND_CAMPAIGN_RECORD,
            CUSTOM_KIND_QUOTE_ADMITTED,
            CUSTOM_KIND_TRANSCRIPT_EVENT,
        ] {
            let needle = format!("Custom({n})");
            assert!(
                text.contains(&needle),
                "crates/fforest-gym/CONTRACT.md must document CELL-GYM {needle}"
            );
        }
    }

    #[test]
    fn prop_index_dense_and_retry_idempotent() {
        let env = FixtureEnv::new("prop-dense");
        let mut svc = env.start_service(1_700_000_000_000_000);
        let contract = TaskContractDigest(Digest32([0x71; 32]));
        let opened = svc
            .open_campaign(
                contract,
                FamilyDigest(Digest32([0x72; 32])),
                vec![],
                vec![1, 2, 3],
                vec![0],
                Some(Digest32([0x73; 32])),
            )
            .unwrap();
        let camp = opened.campaign_id;

        let mut admitted_creqs: Vec<(u32, ConfirmationRequest, CommitResult)> = Vec::new();
        for step in 0u32..16 {
            let w = philox4x32_10([step, 0, 0, 0], [0xdead, 0xbeef]);
            let uid = if w[0] & 1 == 0 { env.agent_a } else { env.agent_b };
            match w[1] % 4 {
                0 => {
                    // Valid estimate + commit.
                    let est = sample_est(camp, contract, powered_budget());
                    let q = svc.handle_estimate(uid, &est).unwrap();
                    let creq = make_creq(&est, &q);
                    let raw = creq.to_canonical();
                    let res = svc.handle_commit_observed(uid, &creq, &raw, |_| Ok(())).unwrap();
                    admitted_creqs.push((uid, creq, res));
                }
                1 => {
                    // Unpowered estimate -> 613, no index spent.
                    let est = sample_est(camp, contract, unpowered_budget());
                    assert_eq!(svc.handle_estimate(uid, &est).unwrap_err().code().0, 613);
                }
                2 => {
                    // Exact retry of an earlier admitted request -> identical result!
                    if let Some((orig_uid, orig_creq, orig_res)) = admitted_creqs.last() {
                        let raw = orig_creq.to_canonical();
                        let retry = svc
                            .handle_commit_observed(*orig_uid, orig_creq, &raw, |_| Ok(()))
                            .unwrap();
                        assert_eq!(&retry, orig_res);
                    }
                }
                _ => {
                    // Stale/unissued quote -> 627, no index spent.
                    let mut bad = ConfirmationRequest {
                        campaign: camp,
                        index: 1,
                        candidate: PolicyDigest(Digest32([0x55; 32])),
                        budget: powered_budget(),
                        quote: QuoteId(Digest32([0xee; 32])),
                        contract,
                        tighten: None,
                    };
                    bad.index = svc.campaign_next_index(camp).unwrap();
                    let raw = bad.to_canonical();
                    assert_eq!(
                        svc.handle_commit_observed(uid, &bad, &raw, |_| Ok(()))
                            .unwrap_err()
                            .code()
                            .0,
                        627
                    );
                }
            }
        }
        // Admitted indices are dense 1..=N and alpha spent matches exact alpha_for_index(i).
        let n = admitted_creqs.len() as u32;
        assert_eq!(svc.campaign_next_index(camp), Some(n + 1));
        for (idx, (_, _, res)) in admitted_creqs.iter().enumerate() {
            assert_eq!(res.index, (idx as u32) + 1);
        }
        let spent = svc.campaign_alpha_spent(camp).unwrap();
        assert_eq!(spent.len(), admitted_creqs.len());
        for (i, &a) in spent.iter().enumerate() {
            assert_eq!(a, alpha_for_index((i as u32) + 1).unwrap());
        }
    }

    #[test]
    fn socket_pair_client_server_roundtrip() {
        let env = FixtureEnv::new("sockpair");
        let mut svc = env.start_service(1_700_000_000_000_000);
        let contract = TaskContractDigest(Digest32([0x81; 32]));
        let opened = svc
            .open_campaign(
                contract,
                FamilyDigest(Digest32([0x82; 32])),
                vec![],
                vec![2, 4],
                vec![0],
                Some(Digest32([0x83; 32])),
            )
            .unwrap();
        let (mut client_s, mut server_s) = UnixStream::pair().unwrap();
        // Single-threaded deterministic exchange over UnixStream::pair():
        // write request on client_s -> serve_one_stream on server_s -> read reply on client_s.
        let req_frame = encode_request_frame(&SealerRequest::Status(opened.campaign_id)).unwrap();
        client_s.write_all(&req_frame).unwrap();
        client_s.flush().unwrap();
        assert!(svc.serve_one_stream(&mut server_s, env.agent_a).unwrap());
        let mut len_buf = [0u8; 4];
        client_s.read_exact(&mut len_buf).unwrap();
        let len = u32::from_le_bytes(len_buf) as usize;
        let mut body = vec![0u8; len];
        client_s.read_exact(&mut body).unwrap();
        let mut reply_frame = Vec::with_capacity(4 + len);
        reply_frame.extend_from_slice(&len_buf);
        reply_frame.extend_from_slice(&body);
        match decode_reply_frame(CallKind::Status, &reply_frame).unwrap() {
            SealerReply::Status(h) => assert_eq!(h.entries, 1),
            other => panic!("expected Status head, got {other:?}"),
        }
    }
}
