#![forbid(unsafe_code)]
//! §13.7 Landbase CLI verbs (`fforest landbase compile|verify|inspect|amend|diff`) and
//! `FMT-ENV-1` `Data::Landbase(LandbaseSummary)` handlers (`BD-141`, Layer U, §13.7, §29.4,
//! §29.6–§29.9, `ADR-LB-03`, `ADR-LB-05`, `INV-LB-6`, `INV-LB-7`, `INV-LB-10`, `INV-AUTH-8`,
//! `INV-DATA-9`, `INV-SURF-1..10`, `B3D-WP-03-40`, `B3D-WP-04-06/-07/-09/-14/-15/-16/-26/-27/
//! -28/-38/-45/-47/-48/-50/-51/-52/-53/-54/-56/-57/-61/-70/-87/-93/-95/-97/-108/-115`,
//! `B3D-WP-09-33`, `B3D-FINAL2-01`).
//!
//! Pure U-layer implementation (zero `std::process::Command` — child `fforest-ingest` calls
//! strictly route through `fforest_runtime::run_subprocess`; zero `staging/` reads in `verify`,
//! `inspect`, `amend`, or `diff`; zero in-place editing; zero `Real` world admission).

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use fforest_claim::claim::assess::{AssessAt, AssessEvidence, StateFacts, assess};
use fforest_claim::claim::ClaimCard;
use fforest_core::authz::Label;
use fforest_core::canonical::{self, Canonical, Value, obj};
use fforest_core::data_contract::{
    IngestLeafResult, RowState, decode as p8_decode, encode as p8_encode,
};
use fforest_core::evidence_outcome::KillAssessment;
use fforest_core::ids::{
    Anchor, BuildDigest, CELL_CLAIM, ClaimId, CodeId, Digest32, EdgeId, ExternalOpeningId, JobId,
    KillId, LandbaseId, ParcelId, PolicyDigest, Principal, ReceiptRef, RoleId, SchemaId, SmzId,
    SoilComponentId, StandId, TileId, TypedId, UnitId, VerbId, WorldKind,
};
use fforest_core::refusal::{
    Arg, ArgName, CommandRef, InputNeed, Milestone, REF_110, REF_130, REF_135, REF_136, REF_138,
    REF_218, REF_267, REF_308, REF_322, REF_553, Refusal, RefusalCode, StaleRef, VerbKind,
    VerbSpec, VerbTable,
};
use fforest_core::time::{ForestTime, TimeBounds, TimeEvidence, TimeSource};
use fforest_core::units::{EvidenceClass, Known, Ratio};
use fforest_landbase::{
    Landbase, LandbaseAmendment, LandbaseDiff, LandbaseRow, LandbaseSummary, LandbaseView,
    Producer, RecompiledTiles, StageReceipt, UnitChangeKind, UnitRef, UnknownCause, UnknownTally,
    aoa_for_landbase, apply, diff, head, load, parse_lbamend_toml, refuse_135, refuse_136,
    refuse_138, unit_meets_subgrid,
};
use fforest_ledger::cas::CasStore;
use fforest_ledger::ledger::{LedgerRecord, RecordKind};
use fforest_ledger::ledger::store::{CellJournal, StorageModel, StoreOptions};

use crate::doctor::{
    KILL_GEO_1, KILL_GEO_1_REASON, kill_geo_1_fallback_active, read_kill_assessments_from_ledger,
};
use crate::envelope::{
    AnchorView, CeilingId, Data, EnvJobState, EnvJobView, Envelope, Epistemic, Fallback,
    NextAction, Page, Requires, Warning, WorldView,
};
use crate::jobs::{DEFAULT_WAIT_SECS, derive_job_id};

/// Fixed refusal code `FFOREST-REF-159` (`ProducerFrozen`, exit `3`; `B3D-WP-04-87`).
pub const REF_159_CODE: RefusalCode = RefusalCode(159);

/// Exact §13.6 `FFOREST-REF-159` fix hint (`B3D-WP-04-87`).
pub const REF_159_FIX_HINT: &str =
    "compile with `--producer oracle`; re-entry needs fresh passing runs of the failed gates under a fix bead (§37)";

/// Exact `B3D-WP-04-93` `fix_cmd` templates for `135`, `136`, and `138`.
pub const FIX_CMD_135_TEMPLATE: &str = "fforest landbase amend <current-id> --ops {ops}";
pub const FIX_CMD_136_TEMPLATE: &str = "fforest landbase amend <id> --ops {ops}";
pub const FIX_CMD_138_TEMPLATE: &str = "fforest landbase amend <id> --ops {ops}";

/// Maximum byte size when reading promoted or world-CAS Landbase artifacts.
const MAX_LB1_BYTES: u64 = 256 * 1024 * 1024;

/// Canonical `FMT-VERBS-1` row metadata for one §13.7 Landbase verb (`B3D-WP-04-54`, `-108`,
/// `-115`, `B3D-FINAL2-01`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LandbaseRowSpec {
    pub name: &'static str,
    pub cluster: &'static str,
    pub milestone: Milestone,
    pub kind: VerbKind,
    pub action_class: &'static str,
    pub worlds: &'static [&'static str],
    pub latency_class: &'static str,
    pub default_timeout_s: u32,
    pub pagination_supported: bool,
    pub batch_stdin_supported: bool,
    pub dry_run: &'static str,
    pub idempotency: &'static str,
    pub confirm_digest_required: bool,
    pub refusals: &'static [&'static str],
    pub exits: &'static [u8],
    pub mcp_profile: &'static str,
    pub mcp_cluster: &'static str,
    pub id_discovery_landbase: &'static [&'static str],
}

/// All five §13.7 M1 `landbase` rows (`B3D-WP-04-54`, `-108`, `-115`, `B3D-FINAL2-01`).
pub const LANDBASE_ROWS: [LandbaseRowSpec; 5] = [
    LandbaseRowSpec {
        name: "landbase amend",
        cluster: "landbase",
        milestone: Milestone::M1,
        kind: VerbKind::Commit,
        action_class: "",
        worlds: &["sim", "replay", "shadow"],
        latency_class: "bounded_sync",
        default_timeout_s: 30,
        pagination_supported: false,
        batch_stdin_supported: false,
        dry_run: "available",
        idempotency: "world+base+ops",
        confirm_digest_required: false,
        refusals: &[
            "FFOREST-REF-119",
            "FFOREST-REF-130",
            "FFOREST-REF-135",
            "FFOREST-REF-218",
            "FFOREST-REF-256",
            "FFOREST-REF-267",
            "FFOREST-REF-308",
            "FFOREST-REF-527",
        ],
        exits: &[0, 3, 6, 7, 8],
        mcp_profile: "steward",
        mcp_cluster: "landbase",
        id_discovery_landbase: &["world show", "data corpus audit"],
    },
    LandbaseRowSpec {
        name: "landbase compile",
        cluster: "landbase",
        milestone: Milestone::M1,
        kind: VerbKind::Prepare,
        action_class: "",
        worlds: &["sim", "replay", "shadow"],
        latency_class: "async_job",
        default_timeout_s: 30,
        pagination_supported: false,
        batch_stdin_supported: false,
        dry_run: "available",
        idempotency: "sources+producer",
        confirm_digest_required: false,
        refusals: &[
            "FFOREST-REF-130",
            "FFOREST-REF-131",
            "FFOREST-REF-132",
            "FFOREST-REF-157",
            "FFOREST-REF-158",
            "FFOREST-REF-159",
            "FFOREST-REF-218",
            "FFOREST-REF-258",
            "FFOREST-REF-267",
            "FFOREST-REF-308",
            "FFOREST-REF-526",
            "FFOREST-REF-527",
            "FFOREST-REF-553",
        ],
        exits: &[0, 3, 5, 6, 7, 8],
        mcp_profile: "steward",
        mcp_cluster: "landbase",
        id_discovery_landbase: &["world show", "data corpus audit"],
    },
    LandbaseRowSpec {
        name: "landbase diff",
        cluster: "landbase",
        milestone: Milestone::M1,
        kind: VerbKind::Read,
        action_class: "",
        worlds: &["sim", "replay", "shadow"],
        latency_class: "bounded_sync",
        default_timeout_s: 30,
        pagination_supported: true,
        batch_stdin_supported: false,
        dry_run: "n/a",
        idempotency: "",
        confirm_digest_required: false,
        refusals: &["FFOREST-REF-130", "FFOREST-REF-267", "FFOREST-REF-308"],
        exits: &[0, 7, 8],
        mcp_profile: "steward",
        mcp_cluster: "landbase",
        id_discovery_landbase: &["world show", "data corpus audit"],
    },
    LandbaseRowSpec {
        name: "landbase inspect",
        cluster: "landbase",
        milestone: Milestone::M1,
        kind: VerbKind::Read,
        action_class: "",
        worlds: &["sim", "replay", "shadow"],
        latency_class: "fast_sync",
        default_timeout_s: 10,
        pagination_supported: true,
        batch_stdin_supported: false,
        dry_run: "n/a",
        idempotency: "",
        confirm_digest_required: false,
        refusals: &[
            "FFOREST-REF-130",
            "FFOREST-REF-136",
            "FFOREST-REF-138",
            "FFOREST-REF-267",
            "FFOREST-REF-308",
        ],
        exits: &[0, 3, 7, 8],
        mcp_profile: "steward",
        mcp_cluster: "landbase",
        id_discovery_landbase: &["world show", "data corpus audit"],
    },
    LandbaseRowSpec {
        name: "landbase verify",
        cluster: "landbase",
        milestone: Milestone::M1,
        kind: VerbKind::Read,
        action_class: "",
        worlds: &["sim", "replay", "shadow"],
        latency_class: "bounded_sync",
        default_timeout_s: 30,
        pagination_supported: false,
        batch_stdin_supported: false,
        dry_run: "n/a",
        idempotency: "",
        confirm_digest_required: false,
        refusals: &[
            "FFOREST-REF-130",
            "FFOREST-REF-134",
            "FFOREST-REF-267",
            "FFOREST-REF-308",
        ],
        exits: &[0, 3, 7, 8],
        mcp_profile: "steward",
        mcp_cluster: "landbase",
        id_discovery_landbase: &["world show", "data corpus audit"],
    },
];

/// Supported `--producer` values on `fforest landbase compile`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CompileProducer {
    FforestGeo,
    Oracle,
}

impl CompileProducer {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::FforestGeo => "fforest-geo",
            Self::Oracle => "oracle",
        }
    }

    pub fn parse(raw: &str) -> Option<Self> {
        match raw {
            "fforest-geo" => Some(Self::FforestGeo),
            "oracle" => Some(Self::Oracle),
            _ => None,
        }
    }
}

/// Supported `--layer` values on `fforest landbase inspect` (`B3D-WP-04-54`, `-97`).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum InspectLayer {
    Coverage,
    Terrain,
    Adjacency,
    Openings,
    Routes,
}

impl InspectLayer {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Coverage => "coverage",
            Self::Terrain => "terrain",
            Self::Adjacency => "adjacency",
            Self::Openings => "openings",
            Self::Routes => "routes",
        }
    }

    pub fn parse(raw: &str) -> Option<Self> {
        match raw {
            "coverage" => Some(Self::Coverage),
            "terrain" => Some(Self::Terrain),
            "adjacency" => Some(Self::Adjacency),
            "openings" => Some(Self::Openings),
            "routes" => Some(Self::Routes),
            _ => None,
        }
    }
}

/// Parsed `--unit <kind>:<id>` selector for `fforest landbase inspect` (`B3D-WP-04-54`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum InspectUnitSelector {
    UnitRef(UnitRef),
    HarvestUnit(UnitId),
}

impl InspectUnitSelector {
    pub fn parse(raw: &str) -> Result<Self, String> {
        let Some((kind, id)) = raw.split_once(':') else {
            return Err(format!(
                "expected --unit <stand|parcel|smz|soil|road|ext|unit>:<id>, got '{raw}'"
            ));
        };
        let bad = |msg: &str| format!("invalid --unit '{raw}': {msg}");
        match kind {
            "stand" => StandId::new(id)
                .map(|s| Self::UnitRef(UnitRef::Stand(s)))
                .map_err(|_| bad("bad StandId")),
            "parcel" => ParcelId::new(id)
                .map(|p| Self::UnitRef(UnitRef::Parcel(p)))
                .map_err(|_| bad("bad ParcelId")),
            "smz" => SmzId::new(id)
                .map(|z| Self::UnitRef(UnitRef::Smz(z)))
                .map_err(|_| bad("bad SmzId")),
            "soil" => SoilComponentId::new(id)
                .map(|s| Self::UnitRef(UnitRef::Soil(s)))
                .map_err(|_| bad("bad SoilComponentId")),
            "road" => EdgeId::new(id)
                .map(|r| Self::UnitRef(UnitRef::Road(r)))
                .map_err(|_| bad("bad EdgeId")),
            "ext" => ExternalOpeningId::new(id)
                .map(|e| Self::UnitRef(UnitRef::ExternalOpening(e)))
                .map_err(|_| bad("bad ExternalOpeningId")),
            "unit" => id
                .parse::<u32>()
                .map(|n| Self::HarvestUnit(UnitId(n)))
                .map_err(|_| bad("bad UnitId u32")),
            other => Err(format!(
                "unknown --unit kind '{other}'; expected stand, parcel, smz, soil, road, ext, or unit"
            )),
        }
    }
}

/// Subprocess execution abstraction for `fforest-ingest landbase compile` (`B3D-WP-03-40`).
///
/// The production implementation delegates exclusively to `fforest_runtime::run_subprocess`.
pub trait IngestSubprocessRunner {
    fn run_compile(
        &self,
        args: &[String],
        cwd: &Path,
    ) -> Result<fforest_runtime::SubprocessOutput, Refusal>;
}

/// Production runner executing the isolated `fforest-ingest` binary via `fforest-runtime`.
#[derive(Clone, Debug)]
pub struct RuntimeIngestRunner {
    pub ingest_bin: PathBuf,
}

impl IngestSubprocessRunner for RuntimeIngestRunner {
    fn run_compile(
        &self,
        args: &[String],
        cwd: &Path,
    ) -> Result<fforest_runtime::SubprocessOutput, Refusal> {
        fforest_runtime::run_subprocess(&self.ingest_bin, args, Some(cwd))
    }
}

/// One caller-world claim bound to a Landbase id for `landbase diff` disposition (`B3D-WP-04-52`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WorldClaimRef {
    pub claim_id: ClaimId,
    pub landbase: LandbaseId,
    pub unit: UnitRef,
}

/// Disposition computed by `fforest landbase diff` for each claim naming `a` (`B3D-WP-04-52`).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ClaimDisposition {
    Rebase,
    ReEstimate,
}

/// One tile conservation report row from `fforest landbase verify`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct VerifiedTileRow {
    pub tile: TileId,
    pub cells: u32,
    pub tile_sum_cm2: u64,
    pub conserved: bool,
}

/// Detailed report produced alongside the `FMT-ENV-1` envelope for `verify`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct VerifyDetails {
    pub digest: LandbaseId,
    pub tiles: Vec<VerifiedTileRow>,
}

/// Detailed report produced alongside the `FMT-ENV-1` envelope for `compile`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CompileDetails {
    pub staged_id: Option<LandbaseId>,
    pub staged_path: Option<PathBuf>,
    pub sources_digest: Digest32,
    pub stages: Vec<&'static str>,
    pub receipts: Vec<StageReceipt>,
    pub result_line_cas_digest: Option<Digest32>,
    pub job_id: Option<JobId>,
}

/// Detailed report produced alongside the `FMT-ENV-1` envelope for `amend`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AmendDetails {
    pub result_id: LandbaseId,
    pub diff: LandbaseDiff,
    pub persisted_cas_root: Option<Digest32>,
    pub persisted_amendment_digest: Option<Digest32>,
    pub ledger_seq: Option<u64>,
}

/// Detailed report produced alongside the `FMT-ENV-1` envelope for `diff`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DiffDetails {
    pub diff: LandbaseDiff,
    pub claims: Vec<(ClaimId, ClaimDisposition)>,
}

/// Outcome of executing any of the five §13.7 Landbase verbs.
#[derive(Clone, Debug)]
pub struct LandbaseOutcome {
    pub envelope: Envelope,
    pub envelope_json: String,
    pub exit_code: u8,
    pub compile: Option<CompileDetails>,
    pub verify: Option<VerifyDetails>,
    pub amend: Option<AmendDetails>,
    pub diff: Option<DiffDetails>,
}

/// Runtime context for executing §13.7 Landbase verbs in a world (`BD-141`).
#[derive(Clone, Debug)]
pub struct LandbaseContext {
    pub root: PathBuf,
    pub world: WorldKind,
    pub milestone: Milestone,
    pub principal: Principal,
    pub label: Label,
    pub as_of: ForestTime,
    pub build: BuildDigest,
    pub active_ceiling: CeilingId,
    /// Optional explicit `KillAssessment` list; when `None`, scanned read-only from the ledger.
    pub kill_assessments: Option<Vec<KillAssessment>>,
    /// Caller-world claims indexed for `landbase diff` (`B3D-WP-04-52`).
    pub world_claims: Vec<WorldClaimRef>,
    /// Optional explicit `VerbTable` used for M1 `fix_cmd` rendering (`B3D-WP-04-93`).
    pub verb_table: Option<VerbTable>,
    /// Optional pagination row cap for `inspect` and `diff`.
    pub page_limit: Option<usize>,
}

impl LandbaseContext {
    fn world_key_hex(&self) -> String {
        let raw = canonical::to_bytes(&self.world).expect("WorldKind canonical");
        Digest32::derive("FMT-LB-1/world-namespace", &raw).to_hex()
    }

    /// World-private CAS directory (`worlds/<world_hex>/cas`, NEVER `exchange/`; `B3D-WP-04-57`).
    pub fn world_cas_root(&self) -> PathBuf {
        self.root.join("worlds").join(self.world_key_hex()).join("cas")
    }

    /// World-private amendment index directory (`worlds/<world_hex>/amendments`).
    pub fn world_amendments_dir(&self) -> PathBuf {
        self.root
            .join("worlds")
            .join(self.world_key_hex())
            .join("amendments")
    }

    /// World-private ledger directory (`worlds/<world_hex>/ledger`).
    pub fn world_ledger_dir(&self) -> PathBuf {
        self.root
            .join("worlds")
            .join(self.world_key_hex())
            .join("ledger")
    }

    /// World-private async job replay directory (`worlds/<world_hex>/jobs`).
    pub fn world_jobs_dir(&self) -> PathBuf {
        self.root
            .join("worlds")
            .join(self.world_key_hex())
            .join("jobs")
    }

    /// Shared promoted exchange directory (`exchange/FMT-LB-1/<root_hex>/artifact.lb1`).
    pub fn exchange_artifact_path(&self, id: &LandbaseId) -> PathBuf {
        self.root
            .join("exchange")
            .join("FMT-LB-1")
            .join(id.0.to_hex())
            .join("artifact.lb1")
    }

    /// World-private amended artifact path (`worlds/<world_hex>/cas/FMT-LB-1/<root_hex>.lb1`).
    pub fn world_artifact_path(&self, id: &LandbaseId) -> PathBuf {
        self.world_cas_root()
            .join("FMT-LB-1")
            .join(format!("{}.lb1", id.0.to_hex()))
    }

    /// Promoted replacement tables path for recompiling amendments (`B3D-WP-04-50`).
    pub fn promoted_recompiled_path(&self, base_id: &LandbaseId) -> PathBuf {
        self.root
            .join("exchange")
            .join("FMT-LB-1-RECOMPILE")
            .join(format!("{}.lb1", base_id.0.to_hex()))
    }

    fn effective_kill_assessments(&self) -> Vec<KillAssessment> {
        if let Some(list) = &self.kill_assessments {
            return list.clone();
        }
        read_kill_assessments_from_ledger(&self.world_ledger_dir(), CELL_CLAIM, self.world.clone())
            .unwrap_or_default()
    }

    /// True iff `KILL-GEO-1` fallback is currently active (`B3D-WP-04-87`, shared with `doctor`).
    pub fn kill_geo_1_active(&self) -> bool {
        kill_geo_1_fallback_active(&self.effective_kill_assessments())
    }

    fn fallbacks(&self) -> Vec<Fallback> {
        if self.kill_geo_1_active() {
            vec![Fallback {
                kill: KillId(KILL_GEO_1.to_owned()),
                reason: KILL_GEO_1_REASON.to_owned(),
            }]
        } else {
            Vec::new()
        }
    }

    fn anchor_view(&self, stale_parents: Vec<StaleRef>, data_hash: Digest32) -> AnchorView {
        let freshness = AnchorView::compute_freshness(&stale_parents);
        let anchor = Anchor::new(vec![(CELL_CLAIM, 1, data_hash)]).expect("anchor");
        AnchorView {
            as_of: self.as_of,
            build: self.build,
            cells: anchor,
            data_hash,
            freshness,
            stale_parents,
        }
    }

    /// Read world-private `LandbaseAmendment` supersession index in committed order.
    pub fn read_amendment_index(&self) -> Vec<LandbaseAmendment> {
        let path = self.world_amendments_dir().join("index.ndjson");
        let Ok(raw) = fs::read_to_string(&path) else {
            return Vec::new();
        };
        let mut out = Vec::new();
        for line in raw.lines() {
            let trimmed = line.trim();
            if trimmed.is_empty() {
                continue;
            }
            if let Ok(a) = canonical::from_bytes::<LandbaseAmendment>(trimmed.as_bytes()) {
                out.push(a);
            }
        }
        out
    }

    /// Load a Landbase strictly from promoted `exchange/` or caller's world CAS — NEVER `staging/`.
    /// Refuses `FFOREST-REF-267` (exit `8`) with mirror-role input when absent or staged-only.
    pub fn load_promoted_or_world(&self, id: &LandbaseId) -> Result<Landbase, Refusal> {
        let world_path = self.world_artifact_path(id);
        let exchange_path = self.exchange_artifact_path(id);
        let bytes = if world_path.is_file() {
            fs::read(&world_path).map_err(|_| refuse_267_missing(id))?
        } else if exchange_path.is_file() {
            fs::read(&exchange_path).map_err(|_| refuse_267_missing(id))?
        } else {
            return Err(refuse_267_missing(id));
        };
        if (bytes.len() as u64) > MAX_LB1_BYTES {
            return Err(Refusal::at(REF_130, "landbase.verify.oversize").expect("130"));
        }
        load(&bytes, id)
    }

    fn verb_table_for_milestone(&self) -> VerbTable {
        if let Some(vt) = &self.verb_table {
            return vt.clone();
        }
        VerbTable::from_toml(include_str!("../../../registries/verbs.toml"), self.milestone)
            .unwrap_or_else(|_| VerbTable::embedded().clone())
    }
}

/// Build an M1-aware `Refusal` for `135`, `136`, or `138` (`B3D-WP-04-93`, `B3D-WP-01a-14`):
/// below M1 renders `fix_cmd = None` with the §13.6 hint; at M1 binds `<id>` / `<current-id>`
/// into the typed `fforest landbase amend <id> --ops {ops}` `CommandRef`.
pub fn build_landbase_amend_refusal(
    code: RefusalCode,
    where_: &str,
    held_id: &LandbaseId,
    milestone: Milestone,
) -> Refusal {
    let base = Refusal::at(code, where_).expect("registered landbase refusal 135/136/138");
    if milestone < Milestone::M1 {
        return base;
    }
    let id_hex = held_id.0.to_hex();
    let placeholder_key = if code == REF_135 { "current-id" } else { "id" };
    // `B3D-WP-04-09` explicitly mandates `fforest landbase amend <id> --ops {ops}` as the M1
    // repair template for 135/136/138 even though `landbase amend` carries `kind = "commit"` in
    // `verbs.toml`; expose a scoped M1 repair table here without relaxing generic Commit policy.
    let vt = VerbTable::new(
        vec![VerbSpec {
            name: VerbId("landbase amend".to_owned()),
            milestone: Milestone::M1,
            kind: VerbKind::Prepare,
            args: vec![
                ArgName("<id>".to_owned()),
                ArgName("--ops".to_owned()),
            ],
        }],
        milestone,
    )
    .unwrap_or_else(|_| VerbTable::embedded().clone());
    let Ok(builder) = Refusal::builder_with(
        code,
        fforest_core::refusal::Locator::new(where_).expect("valid locator"),
        fforest_core::ids::RegistryRef(format!("registries/refusals.toml#{code}")),
        &vt,
    ) else {
        return base;
    };
    let Ok(builder) = builder.held(placeholder_key, TypedId(id_hex)) else {
        return base;
    };
    builder.build().unwrap_or(base)
}

fn refuse_267_missing(id: &LandbaseId) -> Refusal {
    Refusal::at(
        REF_267,
        format!("landbase.missing_promoted.{}", id.0.to_hex()),
    )
    .expect("registered REF_267")
}

fn verb_locator_slug(verb: &str) -> String {
    verb.replace(' ', ".")
}

fn refuse_308_real(verb: &str) -> Refusal {
    Refusal::at(
        REF_308,
        format!("landbase.world_closed_real.{}", verb_locator_slug(verb)),
    )
    .expect("registered REF_308")
}

fn refuse_322_locked(verb: &str) -> Refusal {
    Refusal::at(
        REF_322,
        format!("landbase.locked_below_m1.{}", verb_locator_slug(verb)),
    )
    .expect("registered REF_322")
}

fn refuse_159_frozen() -> Refusal {
    Refusal::at(REF_159_CODE, "landbase.compile.producer_frozen.kill_geo_1")
        .expect("registered REF_159")
}

fn edit_distance(a: &str, b: &str) -> usize {
    let ab: Vec<char> = a.chars().collect();
    let bb: Vec<char> = b.chars().collect();
    let mut prev: Vec<usize> = (0..=bb.len()).collect();
    let mut cur = vec![0usize; bb.len() + 1];
    for (i, &ca) in ab.iter().enumerate() {
        cur[0] = i + 1;
        for (j, &cb) in bb.iter().enumerate() {
            let cost = usize::from(ca != cb);
            cur[j + 1] = (prev[j + 1] + 1).min(cur[j] + 1).min(prev[j] + cost);
        }
        std::mem::swap(&mut prev, &mut cur);
    }
    prev[bb.len()]
}

/// Validate flags against `known_flags`, refusing `FFOREST-REF-110` (exit 2) with nearest flag
/// suggestion (e.g. `--layr` → `--layer`; `BD-141` `unknown_flag_110`).
pub fn check_unknown_flags(
    verb: &str,
    supplied: &[String],
    known_flags: &[&str],
) -> Result<(), (Refusal, Option<String>)> {
    for flag in supplied {
        if !flag.starts_with("--") {
            continue;
        }
        if known_flags.contains(&flag.as_str()) {
            continue;
        }
        let suggestion = known_flags
            .iter()
            .filter_map(|&k| {
                let d = edit_distance(flag, k);
                (d <= 2).then_some((d, k))
            })
            .min_by_key(|&(d, k)| (d, k))
            .map(|(_, k)| k.to_owned());
        let loc = format!(
            "landbase.usage.{}.unknown_flag.{}",
            verb.replace(' ', "_"),
            flag.trim_start_matches('-').replace('-', "_")
        );
        let r = Refusal::at(REF_110, loc).expect("registered REF_110");
        return Err((r, suggestion));
    }
    Ok(())
}

fn epistemic_for_class(ceiling: CeilingId, class: EvidenceClass) -> Epistemic {
    let mut ep = Epistemic::empty_data(ceiling);
    ep.weakest_class = class;
    ep
}

fn finish_envelope(
    mut env: Envelope,
    ctx: &LandbaseContext,
    compile: Option<CompileDetails>,
    verify: Option<VerifyDetails>,
    amend: Option<AmendDetails>,
    diff_det: Option<DiffDetails>,
) -> LandbaseOutcome {
    env.fallbacks_active = ctx.fallbacks();
    let exit_code = env.exit.0;
    let envelope_json = env.to_json_line().expect("FMT-ENV-1 canonical JSON line");
    LandbaseOutcome {
        envelope: env,
        envelope_json,
        exit_code,
        compile,
        verify,
        amend,
        diff: diff_det,
    }
}

fn refused_outcome(
    verb: &str,
    ctx: &LandbaseContext,
    refusal: Refusal,
    next_actions: Vec<NextAction>,
) -> LandbaseOutcome {
    let anchor = ctx.anchor_view(Vec::new(), Digest32::derive("FMT-ENV-1/refusal", verb.as_bytes()));
    let mut env = Envelope::refused(
        VerbId(verb.to_owned()),
        WorldView::from_kind(&ctx.world),
        anchor,
        refusal,
        Epistemic::empty_data(ctx.active_ceiling.clone()),
    );
    env.next_actions = next_actions;
    finish_envelope(env, ctx, None, None, None, None)
}

fn check_world_and_milestone(verb: &str, ctx: &LandbaseContext) -> Option<LandbaseOutcome> {
    if ctx.milestone < Milestone::M1 {
        return Some(refused_outcome(verb, ctx, refuse_322_locked(verb), Vec::new()));
    }
    if matches!(ctx.world, WorldKind::Real { .. }) {
        return Some(refused_outcome(verb, ctx, refuse_308_real(verb), Vec::new()));
    }
    None
}

fn supersession_links(
    id: &LandbaseId,
    index: &[LandbaseAmendment],
) -> (Option<LandbaseId>, Option<LandbaseId>) {
    let supersedes = index.iter().find(|a| a.result == *id).map(|a| a.base);
    let world_head = head(index, id);
    let superseded_by = (world_head != *id).then_some(world_head);
    (supersedes, superseded_by)
}

fn make_command_ref(verb: &str, args: Vec<String>) -> Option<CommandRef> {
    let argv: Result<Vec<Arg>, _> = args.into_iter().map(Arg::new).collect();
    Some(CommandRef {
        verb: VerbId(verb.to_owned()),
        argv: argv.ok()?,
    })
}

fn stale_actions_and_warnings(
    id: &LandbaseId,
    superseded_by: Option<LandbaseId>,
    _verbs: &VerbTable,
) -> (Vec<StaleRef>, Vec<Warning>, Vec<NextAction>) {
    let Some(cur) = superseded_by else {
        return (Vec::new(), Vec::new(), Vec::new());
    };
    let stale_refs = vec![StaleRef {
        id: TypedId(format!("LB-{}", id.0.to_hex())),
        expected: id.0,
        current: cur.0,
    }];
    let warnings = vec![Warning {
        code: CodeId("landbase_superseded".to_owned()),
        message: format!("landbase {} superseded by {}", id.0, cur.0),
    }];
    let mut actions = Vec::new();
    if let Some(cmd) = make_command_ref(
        "landbase diff",
        vec![id.0.to_hex(), cur.0.to_hex()],
    ) {
        actions.push(NextAction {
            cmd,
            why: "compare superseded landbase against current world head".to_owned(),
            requires: Requires::None,
            destructive: false,
            requires_input: Vec::new(),
        });
    }
    if let Some(cmd) = make_command_ref("landbase inspect", vec![cur.0.to_hex()]) {
        actions.push(NextAction {
            cmd,
            why: "inspect current world head landbase".to_owned(),
            requires: Requires::None,
            destructive: false,
            requires_input: Vec::new(),
        });
    }
    (stale_refs, warnings, actions)
}

fn promote_next_action(root_id: &LandbaseId, _verbs: &VerbTable) -> Option<NextAction> {
    let cmd = make_command_ref(
        "data exchange promote",
        vec!["FMT-LB-1".to_owned(), root_id.0.to_hex()],
    )?;
    Some(NextAction {
        cmd,
        why: "promote staged FMT-LB-1 artifact into exchange/ as fforest-mirror".to_owned(),
        requires: Requires::Human,
        destructive: false,
        requires_input: vec![InputNeed::Role {
            role: RoleId("fforest-mirror".to_owned()),
            verb: VerbId("data exchange promote".to_owned()),
        }],
    })
}

fn amend_next_action(id: &LandbaseId, _verbs: &VerbTable, why: &str) -> Option<NextAction> {
    let cmd = make_command_ref("landbase amend", vec![id.0.to_hex()])?;
    Some(NextAction {
        cmd,
        why: why.to_owned(),
        requires: Requires::None,
        destructive: true,
        requires_input: vec![InputNeed::Arg {
            name: ArgName("--ops".to_owned()),
            kind: None,
        }],
    })
}

// ---------------------------------------------------------------------------
// Verb 1: `fforest landbase compile`
// ---------------------------------------------------------------------------

/// Request DTO for `fforest landbase compile`.
#[derive(Clone, Debug)]
pub struct CompileRequest {
    pub sources_path: PathBuf,
    pub producer: CompileProducer,
    pub terrain_subgrid: Vec<String>,
    pub wait_s: u32,
    pub run_async: bool,
    pub dry_run: bool,
    pub extra_leaf_args: Vec<String>,
}

impl CompileRequest {
    pub fn new(sources_path: PathBuf, producer: CompileProducer) -> Self {
        Self {
            sources_path,
            producer,
            terrain_subgrid: Vec::new(),
            wait_s: DEFAULT_WAIT_SECS,
            run_async: false,
            dry_run: false,
            extra_leaf_args: Vec::new(),
        }
    }
}

/// Strictly decode the single P-8 canonical `IngestLeafResult` stdout line emitted by
/// `fforest-ingest` (`B3D-WP-03-40`). Refuses `FFOREST-REF-218` (exit `8`) on 0 lines,
/// multiple lines, or non-canonical JSON.
pub fn parse_canonical_ingest_line(raw_stdout: &[u8]) -> Result<IngestLeafResult, Refusal> {
    let trimmed = raw_stdout.strip_suffix(b"\n").unwrap_or(raw_stdout);
    if trimmed.is_empty() || trimmed.contains(&b'\n') || trimmed.contains(&b'\r') {
        return Err(
            Refusal::at(REF_218, "landbase.compile.result_line.not_single_line").expect("218"),
        );
    }
    let result: IngestLeafResult = p8_decode(trimmed)
        .map_err(|_| Refusal::at(REF_218, "landbase.compile.result_line.decode").expect("218"))?;
    result
        .validate()
        .map_err(|_| Refusal::at(REF_218, "landbase.compile.result_line.validate").expect("218"))?;
    let canonical = p8_encode(&result)
        .map_err(|_| Refusal::at(REF_218, "landbase.compile.result_line.reencode").expect("218"))?;
    if canonical.as_slice() != trimmed {
        return Err(
            Refusal::at(REF_218, "landbase.compile.result_line.noncanonical").expect("218"),
        );
    }
    Ok(result)
}

/// Execute `fforest landbase compile` (`BD-141` Scope Verb 1).
pub fn execute_compile(
    ctx: &LandbaseContext,
    req: &CompileRequest,
    runner: &dyn IngestSubprocessRunner,
) -> LandbaseOutcome {
    const VERB: &str = "landbase compile";
    if let Some(blocked) = check_world_and_milestone(VERB, ctx) {
        return blocked;
    }

    // Validate `--terrain-subgrid` tokens strictly (`smz`, `cable`).
    for tok in &req.terrain_subgrid {
        if tok != "smz" && tok != "cable" {
            return refused_outcome(
                VERB,
                ctx,
                Refusal::at(REF_110, "landbase.compile.invalid_subgrid").expect("110"),
                Vec::new(),
            );
        }
    }

    // Validate sources file bytes exist and check basic §30.6 TOML parse for `--dry-run`.
    let src_bytes = match fs::read(&req.sources_path) {
        Ok(b) => b,
        Err(_) => {
            return refused_outcome(
                VERB,
                ctx,
                Refusal::at(REF_267, "landbase.compile.missing_sources").expect("267"),
                Vec::new(),
            );
        }
    };
    let sources_digest = Digest32::derive("FMT-LBSRC-1", &src_bytes);
    let stages: Vec<&'static str> = match req.producer {
        CompileProducer::FforestGeo => vec![
            "admit", "parse", "validate", "project", "overlay", "terrain", "topology", "openings",
            "routes", "seal",
        ],
        CompileProducer::Oracle => vec!["admit", "oracle_recipe", "seal"],
    };

    // Producer frozen check (`B3D-WP-04-87`): BEFORE spawning any subprocess!
    if req.producer == CompileProducer::FforestGeo && ctx.kill_geo_1_active() {
        return refused_outcome(VERB, ctx, refuse_159_frozen(), Vec::new());
    }

    // `--dry-run`: validate TOML syntax and return digest + stage list, staging nothing!
    if req.dry_run {
        if fforest_core::registry::parse("sources.toml", &src_bytes).is_err() {
            return refused_outcome(
                VERB,
                ctx,
                Refusal::at(RefusalCode(527), "landbase.compile.dry_run.toml_subset")
                    .expect("527"),
                Vec::new(),
            );
        }
        let dry_id = LandbaseId(sources_digest);
        let producer_tag = match req.producer {
            CompileProducer::FforestGeo => Producer::FforestGeo {
                version: env!("CARGO_PKG_VERSION").to_owned(),
            },
            CompileProducer::Oracle => Producer::ExternalOracle {
                tool: "oracle-dry-run".to_owned(),
                version: env!("CARGO_PKG_VERSION").to_owned(),
            },
        };
        let ev_class = match req.producer {
            CompileProducer::FforestGeo => EvidenceClass::Derived,
            CompileProducer::Oracle => EvidenceClass::Transferred {
                aoa: aoa_for_landbase(&dry_id),
            },
        };
        let summary = LandbaseSummary {
            landbase_id: dry_id,
            producer: producer_tag,
            evidence_class: ev_class.clone(),
            vintages: Vec::new(),
            unknown: UnknownTally {
                terrain: 0,
                openings: 0,
                topology: 0,
            },
            supersedes: None,
            superseded_by: None,
            rows: Vec::new(),
        };
        let env = Envelope::ok(
            VerbId(VERB.to_owned()),
            SchemaId("landbase.compile.dry_run.v1".to_owned()),
            WorldView::from_kind(&ctx.world),
            ctx.anchor_view(Vec::new(), sources_digest),
            Data::Landbase(summary),
            epistemic_for_class(ctx.active_ceiling.clone(), ev_class),
        );
        return finish_envelope(
            env,
            ctx,
            Some(CompileDetails {
                staged_id: None,
                staged_path: None,
                sources_digest,
                stages,
                receipts: Vec::new(),
                result_line_cas_digest: None,
                job_id: None,
            }),
            None,
            None,
            None,
        );
    }

    // Build `fforest-ingest` subprocess argv (`B3D-WP-04-07`).
    let mut argv = vec![
        "--staging".to_owned(),
        ctx.root.to_string_lossy().into_owned(),
        "landbase".to_owned(),
        "compile".to_owned(),
        "--sources".to_owned(),
        req.sources_path.to_string_lossy().into_owned(),
        "--producer".to_owned(),
        req.producer.as_str().to_owned(),
    ];
    if !req.terrain_subgrid.is_empty() {
        argv.push("--terrain-subgrid".to_owned());
        argv.push(req.terrain_subgrid.join(","));
    }
    argv.extend(req.extra_leaf_args.iter().cloned());

    let out = match runner.run_compile(&argv, &ctx.root) {
        Ok(o) => o,
        Err(r) => return refused_outcome(VERB, ctx, r, Vec::new()),
    };

    // Parse & verify the single P-8 `IngestLeafResult` stdout line (`218` on invalid).
    let leaf_res = match parse_canonical_ingest_line(&out.stdout) {
        Ok(res) => res,
        Err(r) => return refused_outcome(VERB, ctx, r, Vec::new()),
    };

    // Retain the canonical `IngestLeafResult` line in world CAS (`B3D-WP-03-40`).
    let line_bytes = p8_encode(&leaf_res).expect("validated IngestLeafResult encodes");
    let line_cas_digest = persist_cas_bytes(&ctx.world_cas_root(), &line_bytes);

    // Propagate child refusal verbatim (131, 132, 157, 158, 258, 526, 527, 218, 553).
    if let Some(child_refusal) = leaf_res.refusal {
        return refused_outcome(VERB, ctx, child_refusal, Vec::new());
    }

    let Some((_, root_digest)) = leaf_res.staged.iter().find(|(fmt, _)| fmt == "FMT-LB-1") else {
        return refused_outcome(
            VERB,
            ctx,
            Refusal::at(REF_218, "landbase.compile.missing_staged_lb1").expect("218"),
            Vec::new(),
        );
    };
    let staged_id = LandbaseId(*root_digest);
    let staged_dir = ctx
        .root
        .join("staging")
        .join("FMT-LB-1")
        .join(staged_id.0.to_hex());

    // Recheck staged artifact bytes against root (read only to inspect receipts & digest check;
    // the artifact remains unpromoted and unreadable by `verify`/`inspect`/`amend`/`diff`!).
    let staged_bytes = match fs::read(staged_dir.join("artifact.lb1")) {
        Ok(b) => b,
        Err(_) => {
            return refused_outcome(
                VERB,
                ctx,
                Refusal::at(REF_218, "landbase.compile.missing_staged_file").expect("218"),
                Vec::new(),
            );
        }
    };
    let lb_staged = match load(&staged_bytes, &staged_id) {
        Ok(lb) => lb,
        Err(r) => return refused_outcome(VERB, ctx, r, Vec::new()),
    };

    let receipts = lb_staged.tables().receipts.clone();
    let summary = lb_staged.summary(None, None);
    let ev_class = summary.evidence_class.clone();
    let verbs = ctx.verb_table_for_milestone();
    let mut final_env = Envelope::ok(
        VerbId(VERB.to_owned()),
        SchemaId("landbase.compile.v1".to_owned()),
        WorldView::from_kind(&ctx.world),
        ctx.anchor_view(Vec::new(), staged_id.0),
        Data::Landbase(summary),
        epistemic_for_class(ctx.active_ceiling.clone(), ev_class.clone()),
    );
    if let Some(na) = promote_next_action(&staged_id, &verbs) {
        final_env.next_actions.push(na);
    }
    final_env.fallbacks_active = ctx.fallbacks();
    let final_json = final_env.to_json_line().expect("final compile envelope JSON");

    // Persist job result for `job result <JOB-...>` replay (`§29.7`, `BD-810`).
    let req_digest = Digest32::derive(
        "FMT-ENV-1/landbase-compile-req",
        format!("{}:{}", sources_digest.to_hex(), req.producer.as_str()).as_bytes(),
    );
    let job_id = derive_job_id(
        &format!("{:?}", ctx.principal),
        &VerbId(VERB.to_owned()),
        req_digest,
        ctx.as_of,
    )
    .expect("job id");
    let result_cas = persist_cas_bytes(&ctx.world_cas_root(), final_json.as_bytes());
    let _ = persist_job_replay(&ctx.world_jobs_dir(), &job_id, &final_json, result_cas);

    let details = CompileDetails {
        staged_id: Some(staged_id),
        staged_path: Some(staged_dir),
        sources_digest,
        stages,
        receipts,
        result_line_cas_digest: line_cas_digest,
        job_id: Some(job_id.clone()),
    };

    // Async path (`--wait 0` or `--async`): exit 0 with `job.accepted`, `JobView`, `job status` next action!
    if req.run_async || req.wait_s == 0 {
        let job_view = EnvJobView {
            id: job_id.clone(),
            verb: VerbId(VERB.to_owned()),
            state: EnvJobState::Pending,
            progress: Ratio::new(0, 1).expect("0/1"),
            eta_s: Some(30),
            result: result_cas,
        };
        let mut accepted = Envelope::ok(
            VerbId(VERB.to_owned()),
            SchemaId("job.accepted".to_owned()),
            WorldView::from_kind(&ctx.world),
            ctx.anchor_view(Vec::new(), req_digest),
            Data::Job(job_view),
            epistemic_for_class(ctx.active_ceiling.clone(), ev_class),
        );
        if let Some(cmd) = make_command_ref("job status", vec![job_id.0.clone()]) {
            accepted.next_actions.push(NextAction {
                cmd,
                why: "poll async landbase compile job status".to_owned(),
                requires: Requires::None,
                destructive: false,
                requires_input: Vec::new(),
            });
        }
        return finish_envelope(accepted, ctx, Some(details), None, None, None);
    }

    finish_envelope(final_env, ctx, Some(details), None, None, None)
}

/// Replay the finished envelope for an async `landbase compile` job (`fforest job result <JOB-...>`).
pub fn replay_compile_job_result(
    ctx: &LandbaseContext,
    job_id: &JobId,
) -> Result<String, Refusal> {
    let path = ctx
        .world_jobs_dir()
        .join(format!("{}.envelope.json", job_id.0));
    fs::read_to_string(&path)
        .map_err(|_| Refusal::at(REF_267, "landbase.job.missing_result").expect("267"))
}

// ---------------------------------------------------------------------------
// Verb 2: `fforest landbase verify`
// ---------------------------------------------------------------------------

/// Execute `fforest landbase verify <id>` (`BD-141` Scope Verb 2).
///
/// Reads ONLY promoted `exchange/` or caller's world CAS (NEVER `staging/`).
pub fn execute_verify(ctx: &LandbaseContext, id: &LandbaseId) -> LandbaseOutcome {
    const VERB: &str = "landbase verify";
    if let Some(blocked) = check_world_and_milestone(VERB, ctx) {
        return blocked;
    }
    let verbs = ctx.verb_table_for_milestone();
    let lb = match ctx.load_promoted_or_world(id) {
        Ok(lb) => lb,
        Err(r) => {
            let mut next = Vec::new();
            if r.code() == REF_267
                && let Some(na) = promote_next_action(id, &verbs)
            {
                next.push(na);
            }
            return refused_outcome(VERB, ctx, r, next);
        }
    };

    let index = ctx.read_amendment_index();
    let (supersedes, superseded_by) = supersession_links(id, &index);
    let summary = lb.summary(supersedes, superseded_by);
    let ev_class = summary.evidence_class.clone();
    let (stale_refs, warnings, next_actions) =
        stale_actions_and_warnings(id, superseded_by, &verbs);

    let tiles: Vec<VerifiedTileRow> = lb
        .tables()
        .atoms
        .iter()
        .map(|g| {
            let mut cells = std::collections::BTreeSet::new();
            let mut sum = 0u64;
            for a in &g.atoms {
                cells.insert(a.cell);
                sum = sum.saturating_add(u64::from(a.area_cm2));
            }
            let stated = lb
                .tables()
                .tile_sums
                .iter()
                .find(|ts| ts.tile == g.tile)
                .map_or(0, |ts| ts.area_cm2);
            VerifiedTileRow {
                tile: g.tile,
                cells: cells.len() as u32,
                tile_sum_cm2: sum,
                conserved: sum == stated,
            }
        })
        .collect();

    let mut env = Envelope::ok(
        VerbId(VERB.to_owned()),
        SchemaId("landbase.verify.v1".to_owned()),
        WorldView::from_kind(&ctx.world),
        ctx.anchor_view(stale_refs, id.0),
        Data::Landbase(summary),
        epistemic_for_class(ctx.active_ceiling.clone(), ev_class),
    );
    env.warnings = warnings;
    env.next_actions = next_actions;
    finish_envelope(
        env,
        ctx,
        None,
        Some(VerifyDetails { digest: *id, tiles }),
        None,
        None,
    )
}

// ---------------------------------------------------------------------------
// Verb 3: `fforest landbase inspect`
// ---------------------------------------------------------------------------

/// Request DTO for `fforest landbase inspect`.
#[derive(Clone, Debug)]
pub struct InspectRequest {
    pub id: LandbaseId,
    pub unit: Option<InspectUnitSelector>,
    pub layer: InspectLayer,
    /// Optional 10 m terrain subgrid requirement (refuses `138` if unit lacks subgrid).
    pub require_subgrid_m: Option<u16>,
}

fn mint_area_card(
    lb: &Landbase,
    unit: UnitRef,
    ctx: &LandbaseContext,
) -> Known<ClaimCard> {
    let Known::Is(claim) = lb.area_gis_claim(
        unit,
        ctx.world.clone(),
        ctx.principal.clone(),
        ctx.label.clone(),
    ) else {
        return Known::Unknown(fforest_core::units::UnknownWhy::NoEvidence);
    };
    let anchor = Anchor::new(vec![(CELL_CLAIM, 1, lb.id().0)]).expect("anchor");
    let at = AssessAt {
        as_of: ctx.as_of,
        anchor,
        policy: PolicyDigest(Digest32::derive("FMT-POLICY-1", b"landbase-inspect-v1")),
    };
    let facts = StateFacts {
        rows: RowState::Emitted,
        applicable: true,
        expires: None,
        landbase: Some(*lb.id()),
        source_revised: false,
        conflicted: false,
        straddles: false,
    };
    let ev = AssessEvidence {
        calibration: &[],
        acts: &[],
        facts: &facts,
    };
    match assess(&claim, at, &[], &ev) {
        Ok(assessment) => Known::Is(ClaimCard::render(&claim, &assessment)),
        Err(_) => Known::Unknown(fforest_core::units::UnknownWhy::NoEvidence),
    }
}

fn inspect_single_unit(
    lb: &Landbase,
    unit: &UnitRef,
    layer: InspectLayer,
    require_subgrid_m: Option<u16>,
    ctx: &LandbaseContext,
) -> Result<Vec<LandbaseRow>, Refusal> {
    match layer {
        InspectLayer::Coverage => {
            let mut rows = Vec::new();
            let area_card = mint_area_card(lb, unit.clone(), ctx);
            rows.push(LandbaseRow::Area {
                area_gis: area_card,
            });
            match lb.coverage(unit.clone()) {
                Known::Is(covs) => {
                    for c in &covs {
                        rows.push(LandbaseRow::from_coverage(c));
                    }
                }
                Known::Unknown(_) => {}
            }
            Ok(rows)
        }
        InspectLayer::Terrain => match lb.unit_terrain(unit.clone()) {
            Known::Is(ut) => {
                if let Some(need_m) = require_subgrid_m
                    && !unit_meets_subgrid(lb.manifest().terrain_subgrid_m, ut.source, need_m)
                {
                    let tiles: Vec<TileId> = match lb.coverage(unit.clone()) {
                        Known::Is(covs) => covs.iter().map(|c| c.cell.tile).collect(),
                        Known::Unknown(_) => Vec::new(),
                    };
                    let raw = refuse_138(lb, unit, &tiles);
                    return Err(build_landbase_amend_refusal(
                        REF_138,
                        raw.where_().as_str(),
                        lb.id(),
                        ctx.milestone,
                    ));
                }
                Ok(vec![LandbaseRow::from_terrain(&ut)])
            }
            Known::Unknown(_) => {
                let raw = refuse_136(lb, unit, UnknownCause::Terrain);
                Err(build_landbase_amend_refusal(
                    REF_136,
                    raw.where_().as_str(),
                    lb.id(),
                    ctx.milestone,
                ))
            }
        },
        InspectLayer::Adjacency => match lb.adjacency(unit.clone()) {
            // Known-empty topology (`Is(vec![])`) returns `rows = []`, exit 0!
            Known::Is(adj) => Ok(adj.iter().map(LandbaseRow::from_adjacency).collect()),
            // Unknown topology strictly keeps `FFOREST-REF-136` (exit 3) + amend hint!
            Known::Unknown(_) => {
                let raw = refuse_136(lb, unit, UnknownCause::Topology);
                Err(build_landbase_amend_refusal(
                    REF_136,
                    raw.where_().as_str(),
                    lb.id(),
                    ctx.milestone,
                ))
            }
        },
        InspectLayer::Openings => match lb.openings(unit.clone()) {
            Known::Is(ops) => Ok(ops.iter().map(LandbaseRow::from_opening).collect()),
            Known::Unknown(_) => {
                let raw = refuse_136(
                    lb,
                    unit,
                    UnknownCause::Openings {
                        since: ctx.as_of,
                    },
                );
                Err(build_landbase_amend_refusal(
                    REF_136,
                    raw.where_().as_str(),
                    lb.id(),
                    ctx.milestone,
                ))
            }
        },
        InspectLayer::Routes => {
            // Routes are indexed by HarvestUnit UnitId; map Stand -> its owning HarvestUnit.
            let UnitRef::Stand(stand) = unit else {
                let raw = refuse_136(lb, unit, UnknownCause::Topology);
                return Err(build_landbase_amend_refusal(
                    REF_136,
                    raw.where_().as_str(),
                    lb.id(),
                    ctx.milestone,
                ));
            };
            let Some(hu) = lb
                .tables()
                .harvest_units
                .iter()
                .find(|h| h.stands.contains(stand))
            else {
                let raw = refuse_136(lb, unit, UnknownCause::Topology);
                return Err(build_landbase_amend_refusal(
                    REF_136,
                    raw.where_().as_str(),
                    lb.id(),
                    ctx.milestone,
                ));
            };
            inspect_harvest_unit_routes(lb, hu.id, unit, ctx)
        }
    }
}

fn inspect_harvest_unit_routes(
    lb: &Landbase,
    uid: UnitId,
    fallback_unit: &UnitRef,
    ctx: &LandbaseContext,
) -> Result<Vec<LandbaseRow>, Refusal> {
    let mut rows = Vec::new();
    for cl in &lb.tables().routes {
        if cl.from == uid {
            rows.push(LandbaseRow::Route(fforest_landbase::RouteRead::Claim(
                cl.clone(),
            )));
        }
    }
    for gap in &lb.tables().route_gaps {
        if gap.unit == uid {
            rows.push(LandbaseRow::Route(fforest_landbase::RouteRead::Gap(
                gap.clone(),
            )));
        }
    }
    if rows.is_empty() {
        // No compiled route claim OR RouteGap row for this unit -> Unknown routes (136, exit 3)!
        let raw = refuse_136(lb, fallback_unit, UnknownCause::Topology);
        return Err(build_landbase_amend_refusal(
            REF_136,
            raw.where_().as_str(),
            lb.id(),
            ctx.milestone,
        ));
    }
    Ok(rows)
}

/// Execute `fforest landbase inspect <id> [--unit <kind>:<id>] --layer <layer>` (`BD-141` Verb 3).
pub fn execute_inspect(ctx: &LandbaseContext, req: &InspectRequest) -> LandbaseOutcome {
    const VERB: &str = "landbase inspect";
    if let Some(blocked) = check_world_and_milestone(VERB, ctx) {
        return blocked;
    }
    let verbs = ctx.verb_table_for_milestone();
    let lb = match ctx.load_promoted_or_world(&req.id) {
        Ok(lb) => lb,
        Err(r) => {
            let mut next = Vec::new();
            if r.code() == REF_267
                && let Some(na) = promote_next_action(&req.id, &verbs)
            {
                next.push(na);
            }
            return refused_outcome(VERB, ctx, r, next);
        }
    };

    let all_rows = match &req.unit {
        None => Vec::new(),
        Some(InspectUnitSelector::UnitRef(u)) => {
            match inspect_single_unit(&lb, u, req.layer, req.require_subgrid_m, ctx) {
                Ok(r) => r,
                Err(refusal) => {
                    let next = amend_next_action(
                        &req.id,
                        &verbs,
                        "amend landbase with missing evidence or accept the block",
                    )
                    .into_iter()
                    .collect();
                    return refused_outcome(VERB, ctx, refusal, next);
                }
            }
        }
        Some(InspectUnitSelector::HarvestUnit(uid)) => {
            let Known::Is(hu) = lb.harvest_unit(*uid) else {
                let synthetic_u = UnitRef::Stand(StandId::new("UNKNOWN").expect("valid"));
                let raw = refuse_136(&lb, &synthetic_u, UnknownCause::Topology);
                let refusal = build_landbase_amend_refusal(
                    REF_136,
                    raw.where_().as_str(),
                    &req.id,
                    ctx.milestone,
                );
                let next = amend_next_action(&req.id, &verbs, "supply harvest unit evidence")
                    .into_iter()
                    .collect();
                return refused_outcome(VERB, ctx, refusal, next);
            };
            let first_u = UnitRef::Stand(hu.stands[0].clone());
            if req.layer == InspectLayer::Routes {
                match inspect_harvest_unit_routes(&lb, *uid, &first_u, ctx) {
                    Ok(r) => r,
                    Err(refusal) => {
                        let next = amend_next_action(&req.id, &verbs, "supply route/network evidence")
                            .into_iter()
                            .collect();
                        return refused_outcome(VERB, ctx, refusal, next);
                    }
                }
            } else {
                let mut combined = Vec::new();
                for s in &hu.stands {
                    let su = UnitRef::Stand(s.clone());
                    match inspect_single_unit(&lb, &su, req.layer, req.require_subgrid_m, ctx) {
                        Ok(mut r) => combined.append(&mut r),
                        Err(refusal) => {
                            let next = amend_next_action(&req.id, &verbs, "supply unit evidence")
                                .into_iter()
                                .collect();
                            return refused_outcome(VERB, ctx, refusal, next);
                        }
                    }
                }
                combined
            }
        }
    };

    let total = all_rows.len() as u64;
    let (rows, page) = match ctx.page_limit {
        Some(lim) if all_rows.len() > lim => {
            let sliced = all_rows[..lim].to_vec();
            let used: u32 = sliced.iter().map(|r| r.p8_bytes().len() as u32).sum();
            (
                sliced,
                Some(Page {
                    total,
                    returned: lim as u32,
                    truncated: true,
                    next_cursor: None,
                    budget_bytes: 65_536,
                    bytes_used: used,
                    omitted: Vec::new(),
                }),
            )
        }
        _ => (all_rows, None),
    };

    let index = ctx.read_amendment_index();
    let (supersedes, superseded_by) = supersession_links(&req.id, &index);
    let mut summary = lb.summary(supersedes, superseded_by);
    summary.rows = rows;
    let ev_class = summary.evidence_class.clone();
    let (stale_refs, warnings, next_actions) =
        stale_actions_and_warnings(&req.id, superseded_by, &verbs);

    let mut env = Envelope::ok(
        VerbId(VERB.to_owned()),
        SchemaId("landbase.inspect.v1".to_owned()),
        WorldView::from_kind(&ctx.world),
        ctx.anchor_view(stale_refs, req.id.0),
        Data::Landbase(summary),
        epistemic_for_class(ctx.active_ceiling.clone(), ev_class),
    );
    env.pagination = page;
    env.warnings = warnings;
    env.next_actions = next_actions;
    finish_envelope(env, ctx, None, None, None, None)
}

// ---------------------------------------------------------------------------
// Verb 4: `fforest landbase amend`
// ---------------------------------------------------------------------------

/// Request DTO for `fforest landbase amend`.
#[derive(Clone, Debug)]
pub struct AmendRequest {
    pub base_id: LandbaseId,
    pub ops_path: PathBuf,
    pub dry_run: bool,
    /// Optional explicit promoted replacement tables for recompiling ops (`B3D-WP-04-50`).
    pub recompiled: Option<RecompiledTiles>,
}

/// Execute `fforest landbase amend <id> --ops <FMT-LBAMEND-1 file>` (`BD-141` Scope Verb 4).
///
/// Seals results strictly to the caller's world CAS (NEVER `exchange/`; `B3D-WP-04-57`) and
/// appends one P-8 `LandbaseAmendment` record to the world CAS + ledger.
pub fn execute_amend(ctx: &LandbaseContext, req: &AmendRequest) -> LandbaseOutcome {
    const VERB: &str = "landbase amend";
    if let Some(blocked) = check_world_and_milestone(VERB, ctx) {
        return blocked;
    }
    let base_lb = match ctx.load_promoted_or_world(&req.base_id) {
        Ok(lb) => lb,
        Err(r) => return refused_outcome(VERB, ctx, r, Vec::new()),
    };

    let ops_str = match fs::read_to_string(&req.ops_path) {
        Ok(s) => s,
        Err(_) => {
            return refused_outcome(
                VERB,
                ctx,
                Refusal::at(REF_267, "landbase.amend.missing_ops_file").expect("267"),
                Vec::new(),
            );
        }
    };
    let parsed_body = match parse_lbamend_toml(&ops_str) {
        Ok(body) => body,
        Err(r) => return refused_outcome(VERB, ctx, r, Vec::new()),
    };
    let parsed_base = parsed_body.base;
    let ops = parsed_body.ops;
    if parsed_base != req.base_id {
        let loc = format!(
            "landbase.amend.base_mismatch.{}.{}",
            req.base_id.0.to_hex(),
            parsed_base.0.to_hex()
        );
        return refused_outcome(
            VERB,
            ctx,
            Refusal::at(REF_218, loc).expect("218"),
            Vec::new(),
        );
    }

    let needs_recomp = ops.iter().any(|op| op.needs_recompiled_tiles());
    let loaded_recomp: Option<RecompiledTiles> = if let Some(r) = &req.recompiled {
        Some(r.clone())
    } else if needs_recomp {
        let path = ctx.promoted_recompiled_path(&req.base_id);
        if !path.is_file() {
            return refused_outcome(
                VERB,
                ctx,
                Refusal::at(
                    REF_267,
                    format!("landbase.amend.missing_recompiled_tiles.{}", req.base_id.0),
                )
                .expect("267"),
                Vec::new(),
            );
        }
        None
    } else {
        None
    };

    let index = ctx.read_amendment_index();
    let amended = match apply(&base_lb, &ops, &index, loaded_recomp.as_ref(), &ctx.world) {
        Ok(a) => a,
        Err(r) => {
            // Enrich stale-base 135 with M1 fix_cmd pointing to current world head (`B3D-WP-04-93`).
            let final_r = if r.code() == REF_135 {
                let current_head = head(&index, &req.base_id);
                let raw = refuse_135(&current_head);
                build_landbase_amend_refusal(
                    REF_135,
                    raw.where_().as_str(),
                    &current_head,
                    ctx.milestone,
                )
            } else {
                r
            };
            return refused_outcome(VERB, ctx, final_r, Vec::new());
        }
    };

    let result_id = amended.sealed.id;
    let new_lb = match load(&amended.sealed.bytes, &result_id) {
        Ok(lb) => lb,
        Err(r) => return refused_outcome(VERB, ctx, r, Vec::new()),
    };

    let mut next_index = index.clone();
    next_index.push(amended.amendment.clone());
    let computed_diff = diff(&base_lb, &new_lb, &next_index);

    let (persisted_cas_root, persisted_amendment_digest, ledger_seq) = if req.dry_run {
        (None, None, None)
    } else {
        // Persist sealed artifact strictly into caller's world CAS (NEVER `exchange/`).
        let world_art = ctx.world_artifact_path(&result_id);
        if let Some(parent) = world_art.parent()
            && fs::create_dir_all(parent).is_err()
        {
            return refused_outcome(
                VERB,
                ctx,
                Refusal::at(REF_553, "landbase.amend.world_cas_mkdir").expect("553"),
                Vec::new(),
            );
        }
        if fs::write(&world_art, &amended.sealed.bytes).is_err() {
            return refused_outcome(
                VERB,
                ctx,
                Refusal::at(REF_553, "landbase.amend.world_cas_write").expect("553"),
                Vec::new(),
            );
        }
        let art_cas = persist_cas_bytes(&ctx.world_cas_root(), &amended.sealed.bytes);

        // Persist P-8 `LandbaseAmendment` record in world CAS, world index, and world ledger!
        let amend_p8 = amended.amendment.to_p8();
        let amend_cas = persist_cas_bytes(&ctx.world_cas_root(), &amend_p8);

        let idx_dir = ctx.world_amendments_dir();
        if fs::create_dir_all(&idx_dir).is_err() {
            return refused_outcome(
                VERB,
                ctx,
                Refusal::at(REF_553, "landbase.amend.index_mkdir").expect("553"),
                Vec::new(),
            );
        }
        let idx_path = idx_dir.join("index.ndjson");
        let mut idx_content = fs::read_to_string(&idx_path).unwrap_or_default();
        idx_content.push_str(std::str::from_utf8(&amend_p8).expect("UTF-8 P-8"));
        idx_content.push('\n');
        if fs::write(&idx_path, idx_content).is_err() {
            return refused_outcome(
                VERB,
                ctx,
                Refusal::at(REF_553, "landbase.amend.index_write").expect("553"),
                Vec::new(),
            );
        }

        let seq = append_amendment_ledger_record(ctx, &amend_p8);
        (art_cas, amend_cas, seq)
    };

    let summary = new_lb.summary(Some(req.base_id), None);
    let ev_class = summary.evidence_class.clone();
    let mut env = Envelope::ok(
        VerbId(VERB.to_owned()),
        SchemaId(if req.dry_run {
            "landbase.amend.dry_run.v1".to_owned()
        } else {
            "landbase.amend.v1".to_owned()
        }),
        WorldView::from_kind(&ctx.world),
        ctx.anchor_view(Vec::new(), result_id.0),
        Data::Landbase(summary),
        epistemic_for_class(ctx.active_ceiling.clone(), ev_class),
    );
    if let Some(cmd) = make_command_ref("landbase inspect", vec![result_id.0.to_hex()]) {
        env.next_actions.push(NextAction {
            cmd,
            why: "inspect newly amended landbase".to_owned(),
            requires: Requires::None,
            destructive: false,
            requires_input: Vec::new(),
        });
    }
    if let Some(d) = persisted_amendment_digest {
        env.receipts.push(ReceiptRef(d));
    }

    finish_envelope(
        env,
        ctx,
        None,
        None,
        Some(AmendDetails {
            result_id,
            diff: computed_diff,
            persisted_cas_root,
            persisted_amendment_digest,
            ledger_seq,
        }),
        None,
    )
}

// ---------------------------------------------------------------------------
// Verb 5: `fforest landbase diff`
// ---------------------------------------------------------------------------

/// Execute `fforest landbase diff <a> <b>` (`BD-141` Scope Verb 5, `B3D-WP-04-52`).
pub fn execute_diff(ctx: &LandbaseContext, a: &LandbaseId, b: &LandbaseId) -> LandbaseOutcome {
    const VERB: &str = "landbase diff";
    if let Some(blocked) = check_world_and_milestone(VERB, ctx) {
        return blocked;
    }
    let lb_a = match ctx.load_promoted_or_world(a) {
        Ok(lb) => lb,
        Err(r) => return refused_outcome(VERB, ctx, r, Vec::new()),
    };
    let lb_b = match ctx.load_promoted_or_world(b) {
        Ok(lb) => lb,
        Err(r) => return refused_outcome(VERB, ctx, r, Vec::new()),
    };
    let index = ctx.read_amendment_index();
    let lb_diff = diff(&lb_a, &lb_b, &index);

    // Classify every caller-world claim naming `a`: Rebase iff unit Unchanged and path non-empty,
    // else ReEstimate (`B3D-WP-04-52`).
    let unit_kind: BTreeMap<&UnitRef, UnitChangeKind> = lb_diff
        .units
        .iter()
        .map(|u| (&u.unit, u.kind))
        .collect();
    let has_path = !lb_diff.path.is_empty();
    let mut claims: Vec<(ClaimId, ClaimDisposition)> = ctx
        .world_claims
        .iter()
        .filter(|c| c.landbase == *a)
        .map(|c| {
            let unchanged = matches!(unit_kind.get(&c.unit), Some(UnitChangeKind::Unchanged));
            let disp = if unchanged && has_path {
                ClaimDisposition::Rebase
            } else {
                ClaimDisposition::ReEstimate
            };
            (c.claim_id, disp)
        })
        .collect();
    claims.sort_by_key(|(id, _)| id.0);

    let (supersedes, superseded_by) = supersession_links(b, &index);
    let summary = lb_b.summary(supersedes, superseded_by);
    let ev_class = summary.evidence_class.clone();
    let env = Envelope::ok(
        VerbId(VERB.to_owned()),
        SchemaId("landbase.diff.v1".to_owned()),
        WorldView::from_kind(&ctx.world),
        ctx.anchor_view(Vec::new(), b.0),
        Data::Landbase(summary),
        epistemic_for_class(ctx.active_ceiling.clone(), ev_class),
    );
    finish_envelope(
        env,
        ctx,
        None,
        None,
        None,
        Some(DiffDetails {
            diff: lb_diff,
            claims,
        }),
    )
}

fn persist_cas_bytes(cas_root: &Path, bytes: &[u8]) -> Option<Digest32> {
    let _ = fs::create_dir_all(cas_root);
    let mut store = CasStore::open(cas_root).ok()?;
    store.put(bytes).ok().map(|p| p.root)
}

fn persist_job_replay(
    jobs_dir: &Path,
    job_id: &JobId,
    envelope_json: &str,
    cas_root: Option<Digest32>,
) -> Option<()> {
    fs::create_dir_all(jobs_dir).ok()?;
    fs::write(
        jobs_dir.join(format!("{}.envelope.json", job_id.0)),
        envelope_json.as_bytes(),
    )
    .ok()?;
    if let Some(d) = cas_root {
        let meta = canonical::encode(&obj([
            ("cas_root", d.to_value()),
            ("job_id", Value::Str(job_id.0.clone())),
        ]))
        .ok()?;
        fs::write(jobs_dir.join(format!("{}.meta.json", job_id.0)), meta).ok()?;
    }
    Some(())
}

fn writable_store_options() -> StoreOptions {
    #[cfg(target_os = "macos")]
    let storage_model = StorageModel::RecordedApfsDarwinAarch64 {
        evidence: Digest32([0xA5; 32]),
    };
    #[cfg(not(target_os = "macos"))]
    let storage_model = StorageModel::RecordedExt4LinuxX86_64 {
        evidence: Digest32([0xE4; 32]),
    };
    StoreOptions {
        storage_model,
        ..StoreOptions::default()
    }
}

fn append_amendment_ledger_record(ctx: &LandbaseContext, amend_p8: &[u8]) -> Option<u64> {
    let ledger_dir = ctx.world_ledger_dir();
    let _ = fs::create_dir_all(&ledger_dir);
    let mut cas = CasStore::open(&ledger_dir).ok()?;
    let body = cas.put(amend_p8).ok()?.root;
    let mut journal = CellJournal::open(
        &ledger_dir,
        CELL_CLAIM,
        ctx.world.clone(),
        writable_store_options(),
    )
    .ok()?;
    let current = match journal.head().ok()? {
        Some(h) => h,
        None => journal.genesis().ok()?,
    };
    let next_seq = current.seq().saturating_add(1);
    let rec = LedgerRecord {
        cell: CELL_CLAIM,
        epoch: current.epoch(),
        seq: next_seq,
        prev: current.digest(),
        body,
        cites: Vec::new(),
        kind: RecordKind::Amend,
        author: Some(ctx.principal.clone()),
        recorded: TimeBounds::new(
            ctx.as_of,
            ctx.as_of,
            TimeEvidence {
                source: TimeSource::Mirror,
                receipt: None,
            },
        )
        .ok()?,
    };
    let empty_anchor = Anchor::new(Vec::new()).ok()?;
    journal
        .append(current.expected(), &empty_anchor, &[rec], |_| Ok(()))
        .ok()?;
    Some(next_seq)
}
