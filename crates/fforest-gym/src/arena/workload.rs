//! Execution-workload commitment, real sealed forest execution (`AnnualEnvironment` +
//! `solve_micro_basket`), exact `BL-0..BL-7` baseline-slate multiset reconciliation, and
//! post-close signed execution transcript (`ff-wp-10-o5t.16`, `ff-wp-10-o5t.17`).
//!
//! Layer: E (`fforest-gym::arena`), `#![forbid(unsafe_code)]`.
//! - Holds hidden post-cut biological growth and price realizations strictly inside
//!   [`SealedTruth<ForestWorldTruth>`] (`pub(in crate::arena)`).
//! - Uses registered `FMT-CREQ-1/*`, `FMT-RECEIPT-1/*`, `FMT-TRANSCRIPT-1/*`, and `FMT-CERT-1/*`
//!   domain contexts only (zero new `FFOREST-SUPPLIED-*` strings).
//! - Measures `core_us`, `blocked_us`, and `replay_us` via `fforest_runtime::wall_clock()` only
//!   (never `std::time::Instant` / `SystemTime`, honoring `xtask check-caps`).

use crate::arena::seal::{SealKey, SealedTruth};
use crate::arena::toy::{
    CanaryDigests, TOY_ARITHMETIC_PROFILE, TOY_KERNEL_ID, TOY_SEMANTICS_COMMIT, TOY_TOOLCHAIN,
    ToyWorkCounters,
};
use crate::baselines::{
    BasketProblem, CutAlternative, FlowPeriod, StandChoices, solve_micro_basket,
};
use crate::env::{
    ActionCheck, ActionLog, AnnualEnvironment, AnnualStep, CHECK_ORDER, CheckVerdict, Controller,
    ControllerDecision, ControllerFailure, EnvLimits, EnvMode, EnvironmentSpec, PlantByRule,
    ProposedAction, StandSetup, SuppliedSurvival, Transition,
};
use crate::wire::{
    Action, ActorFrame, ActorObservation, AgeWindow, CampaignId, ChannelId, ConfirmationRequest,
    DecisionTier, Disposition, Rate, Receipt, ReceiptCore, Rung, Scalar, SitePrepKind,
    SpeciesCode, StockClass, TierAction, WastePolicy,
};
use fforest_core::authz::Signature;
use fforest_core::canonical::{self, Canonical, Value, obj, require_fields};
use fforest_core::ids::{
    Anchor, AnchorPoint, AnchorRef, ClaimId, ClaimRef, ControllerDigest, Digest32, FamilyDigest,
    KernelRef, KeyId, LandbaseId, MemberId, PolicyDigest, RegionId, Sha256, StandId,
    TaskContractDigest, TenantId, WorldKind,
};
use fforest_core::kernelctl::{DeterminismClass, KernelCtl, NeverCancel, WorkBudget};
use fforest_core::lift::hash::hash_bytes;
use fforest_core::money::MoneyBasisId;
use fforest_core::rand::PhiloxKey;
use fforest_core::refusal::{REF_110, REF_218, REF_220, REF_245, Refusal};
use fforest_core::time::{CivilDate, DayOfYear, ForestTime, GrowthCalendar};
use fforest_core::units::{EvidenceClass, Ratio};
use fforest_growth::cycle::{CycleClock, DatedStepContext, GrowthBoundary};
use fforest_growth::projection::{
    BoundFiveYearTerms, FiveYearTerms, PartialCycleLaw, ProjectionError, StepContext,
};
use fforest_growth::regen::{PlantingEvidence, SurvivalRow, SurvivalTable};
use fforest_growth::state::{PackedOrigin, TreeListKey, TreeOrigin, TreeRecord, WorldTreeSlab};
use fforest_ledger::cas::CasStore;
use fforest_ledger::replay::{
    Certificate, KernelCatalog, KernelRegistry, MemoryReaderIndex, MemoryRetentionIndex,
    MemorySealedStatus, ReplayEnv, ReplayOutcome, ReplaySpec, current_target_triple,
    default_m0_kernel_registry, execute_and_certify, replay_with_env, semantics_digest,
};
use fforest_runtime::wall_clock;
use std::collections::BTreeMap;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::Path;

#[cfg(unix)]
use std::os::unix::fs::OpenOptionsExt;

/// Domain context for `WorkloadCommitment` over canonical P-8 `ExecutionWorkloadSpec`.
pub const CTX_WORKLOAD_COMMITMENT: &str = "FMT-CREQ-1/workload";
/// Ed25519 signing prefix for post-close `ClosedExecutionTranscript` attestation.
pub const SIGN_PREFIX_CLOSED_TRANSCRIPT: &[u8] = b"FMT-RECEIPT-1/workload-attestation\0";
/// Domain context for public forest seed commitment in `TranscriptEntry::Opened`.
pub const CTX_FOREST_SEED_COMMIT: &str = "FMT-TRANSCRIPT-1/forest-seed";
/// Domain context for deriving per-arm / per-step forest replay seed inside the sealer.
pub const CTX_FOREST_STEP_SEED: &str = "FMT-CERT-1/forest-step";

/// Authoritative workload class that actually stepped inside the sealer.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum WorkloadKind {
    /// M0 `SealedToyWorld` (`toy-bitwise-kernel`) exercise.
    ToyM0,
    /// M1 sealed forest execution (`Analog-SabinePine-01` / `fs1-thin` + `AnnualEnvironment` + baseline slate).
    WedgeForest,
}

impl WorkloadKind {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::ToyM0 => "ToyM0",
            Self::WedgeForest => "WedgeForest",
        }
    }
}

impl Canonical for WorkloadKind {
    fn to_value(&self) -> Value {
        Value::str(self.as_str())
    }

    fn from_value(value: &Value) -> Result<Self, canonical::Error> {
        match value.as_str() {
            Some("ToyM0") => Ok(Self::ToyM0),
            Some("WedgeForest") => Ok(Self::WedgeForest),
            _ => Err(canonical::Error::new(0, "unknown WorkloadKind")),
        }
    }
}

/// Complete §27.8 baseline roster identity (`BL-0` through `BL-7`).
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum BaselineIdTag {
    Bl0,
    Bl1,
    Bl2,
    Bl3,
    Bl4,
    Bl5,
    Bl6,
    Bl7,
}

impl BaselineIdTag {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Bl0 => "BL-0",
            Self::Bl1 => "BL-1",
            Self::Bl2 => "BL-2",
            Self::Bl3 => "BL-3",
            Self::Bl4 => "BL-4",
            Self::Bl5 => "BL-5",
            Self::Bl6 => "BL-6",
            Self::Bl7 => "BL-7",
        }
    }
}

impl Canonical for BaselineIdTag {
    fn to_value(&self) -> Value {
        Value::str(self.as_str())
    }

    fn from_value(value: &Value) -> Result<Self, canonical::Error> {
        match value.as_str() {
            Some("BL-0") => Ok(Self::Bl0),
            Some("BL-1") => Ok(Self::Bl1),
            Some("BL-2") => Ok(Self::Bl2),
            Some("BL-3") => Ok(Self::Bl3),
            Some("BL-4") => Ok(Self::Bl4),
            Some("BL-5") => Ok(Self::Bl5),
            Some("BL-6") => Ok(Self::Bl6),
            Some("BL-7") => Ok(Self::Bl7),
            _ => Err(canonical::Error::new(0, "unknown BaselineIdTag")),
        }
    }
}

/// One eligible baseline arm identity and its required multiplicity in the frozen slate.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct BaselineArmSpec {
    pub id: BaselineIdTag,
    pub implementation: Digest32,
    pub multiplicity: u32,
}

impl Canonical for BaselineArmSpec {
    fn to_value(&self) -> Value {
        obj([
            ("id", self.id.to_value()),
            ("implementation", self.implementation.to_value()),
            ("multiplicity", self.multiplicity.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, canonical::Error> {
        require_fields(value, &["id", "implementation", "multiplicity"])?;
        Ok(Self {
            id: BaselineIdTag::from_value(value.get("id").expect("checked"))?,
            implementation: Digest32::from_value(value.get("implementation").expect("checked"))?,
            multiplicity: u32::from_value(value.get("multiplicity").expect("checked"))?,
        })
    }
}

/// Deterministic RNG stream coordinates bound into the workload identity.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StreamCoordinates {
    pub seed_domain: String,
    pub stream_family: Digest32,
    pub replicates: Vec<u32>,
    pub period_count: u32,
}

impl Canonical for StreamCoordinates {
    fn to_value(&self) -> Value {
        obj([
            ("period_count", self.period_count.to_value()),
            ("replicates", self.replicates.to_value()),
            ("seed_domain", self.seed_domain.to_value()),
            ("stream_family", self.stream_family.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, canonical::Error> {
        require_fields(
            value,
            &["period_count", "replicates", "seed_domain", "stream_family"],
        )?;
        Ok(Self {
            seed_domain: String::from_value(value.get("seed_domain").expect("checked"))?,
            stream_family: Digest32::from_value(value.get("stream_family").expect("checked"))?,
            replicates: Vec::<u32>::from_value(value.get("replicates").expect("checked"))?,
            period_count: u32::from_value(value.get("period_count").expect("checked"))?,
        })
    }
}

/// Complete executor-confirmed workload specification binding world, growth family, campaign,
/// ordinal, build, sealer key, landbase, task & pre-cut history, policy, procedure, stream
/// coordinates, ordered `BL-0..BL-7` baseline slate, and evaluation configuration.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ExecutionWorkloadSpec {
    pub kind: WorkloadKind,
    pub world_name: String,
    pub growth_family_id: String,
    pub campaign: CampaignId,
    pub ordinal: u32,
    pub authorized_build: Digest32,
    pub authorized_sealer_key: KeyId,
    pub landbase: Digest32,
    pub task_contract: TaskContractDigest,
    pub pre_cut_history: Digest32,
    pub policy: PolicyDigest,
    pub procedure: Digest32,
    pub streams: StreamCoordinates,
    pub baseline_slate: Vec<BaselineArmSpec>,
    pub eval_config: Digest32,
}

impl ExecutionWorkloadSpec {
    /// Validate structural invariants (non-empty identifiers, valid slate multiplicities, no
    /// duplicate `(id, implementation)` pairs, non-empty replicates, positive period count).
    pub fn validate(&self) -> Result<(), Refusal> {
        if self.world_name.is_empty()
            || self.growth_family_id.is_empty()
            || self.streams.seed_domain.is_empty()
            || self.streams.replicates.is_empty()
            || self.streams.period_count == 0
        {
            return Err(Refusal::at(REF_110, "sealer.workload.invalid_fields").expect("110"));
        }
        if self.baseline_slate.is_empty() && self.kind == WorkloadKind::WedgeForest {
            return Err(Refusal::at(REF_110, "sealer.workload.empty_slate").expect("110"));
        }
        let mut seen = BTreeMap::new();
        for arm in &self.baseline_slate {
            if arm.multiplicity == 0 {
                return Err(Refusal::at(REF_110, "sealer.workload.zero_multiplicity").expect("110"));
            }
            if seen.insert((arm.id, arm.implementation), arm.multiplicity).is_some() {
                return Err(Refusal::at(REF_110, "sealer.workload.duplicate_slate_row").expect("110"));
            }
        }
        Ok(())
    }

    pub fn to_p8_bytes(&self) -> Result<Vec<u8>, Refusal> {
        self.validate()?;
        canonical::encode(&self.to_value())
            .map_err(|_| Refusal::at(REF_218, "sealer.workload.encode").expect("218"))
    }

    pub fn from_p8_bytes(bytes: &[u8]) -> Result<Self, Refusal> {
        let val = canonical::decode(bytes)
            .map_err(|_| Refusal::at(REF_218, "sealer.workload.decode").expect("218"))?;
        let spec = Self::from_value(&val)
            .map_err(|_| Refusal::at(REF_218, "sealer.workload.schema").expect("218"))?;
        spec.validate()?;
        if spec.to_p8_bytes()? != bytes {
            return Err(Refusal::at(REF_218, "sealer.workload.noncanonical").expect("218"));
        }
        Ok(spec)
    }

    /// Derive the opaque [`WorkloadCommitment`] carried across quote, admission, and result.
    pub fn commitment(&self) -> Result<WorkloadCommitment, Refusal> {
        let bytes = self.to_p8_bytes()?;
        Ok(WorkloadCommitment(Digest32::derive(
            CTX_WORKLOAD_COMMITMENT,
            &bytes,
        )))
    }
}

impl Canonical for ExecutionWorkloadSpec {
    fn to_value(&self) -> Value {
        obj([
            ("authorized_build", self.authorized_build.to_value()),
            ("authorized_sealer_key", self.authorized_sealer_key.0.to_value()),
            ("baseline_slate", self.baseline_slate.to_value()),
            ("campaign", self.campaign.0.to_value()),
            ("eval_config", self.eval_config.to_value()),
            ("growth_family_id", self.growth_family_id.to_value()),
            ("kind", self.kind.to_value()),
            ("landbase", self.landbase.to_value()),
            ("ordinal", self.ordinal.to_value()),
            ("policy", self.policy.0.to_value()),
            ("pre_cut_history", self.pre_cut_history.to_value()),
            ("procedure", self.procedure.to_value()),
            ("streams", self.streams.to_value()),
            ("task_contract", self.task_contract.0.to_value()),
            ("world_name", self.world_name.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, canonical::Error> {
        require_fields(
            value,
            &[
                "authorized_build",
                "authorized_sealer_key",
                "baseline_slate",
                "campaign",
                "eval_config",
                "growth_family_id",
                "kind",
                "landbase",
                "ordinal",
                "policy",
                "pre_cut_history",
                "procedure",
                "streams",
                "task_contract",
                "world_name",
            ],
        )?;
        Ok(Self {
            kind: WorkloadKind::from_value(value.get("kind").expect("checked"))?,
            world_name: String::from_value(value.get("world_name").expect("checked"))?,
            growth_family_id: String::from_value(value.get("growth_family_id").expect("checked"))?,
            campaign: CampaignId(Digest32::from_value(value.get("campaign").expect("checked"))?),
            ordinal: u32::from_value(value.get("ordinal").expect("checked"))?,
            authorized_build: Digest32::from_value(
                value.get("authorized_build").expect("checked"),
            )?,
            authorized_sealer_key: KeyId(Digest32::from_value(
                value.get("authorized_sealer_key").expect("checked"),
            )?),
            landbase: Digest32::from_value(value.get("landbase").expect("checked"))?,
            task_contract: TaskContractDigest(Digest32::from_value(
                value.get("task_contract").expect("checked"),
            )?),
            pre_cut_history: Digest32::from_value(
                value.get("pre_cut_history").expect("checked"),
            )?,
            policy: PolicyDigest(Digest32::from_value(value.get("policy").expect("checked"))?),
            procedure: Digest32::from_value(value.get("procedure").expect("checked"))?,
            streams: StreamCoordinates::from_value(value.get("streams").expect("checked"))?,
            baseline_slate: Vec::<BaselineArmSpec>::from_value(
                value.get("baseline_slate").expect("checked"),
            )?,
            eval_config: Digest32::from_value(value.get("eval_config").expect("checked"))?,
        })
    }
}

/// Opaque pre-close commitment to an [`ExecutionWorkloadSpec`], carried across quote, admission,
/// and result without exposing sealed future truth.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct WorkloadCommitment(pub Digest32);

impl Canonical for WorkloadCommitment {
    fn to_value(&self) -> Value {
        self.0.to_value()
    }

    fn from_value(value: &Value) -> Result<Self, canonical::Error> {
        Ok(Self(Digest32::from_value(value)?))
    }
}

/// One observed arm execution outcome (completed or failed) recorded by the sealer.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ArmOutcomeRecord {
    pub id: BaselineIdTag,
    pub implementation: Digest32,
    pub completed: bool,
    pub steps_executed: u32,
    pub score_cents: i64,
    pub failure_code: Option<u16>,
}

impl Canonical for ArmOutcomeRecord {
    fn to_value(&self) -> Value {
        obj([
            ("completed", Value::Bool(self.completed)),
            (
                "failure_code",
                self.failure_code
                    .map_or(Value::Null, |c| Value::Int(i128::from(c))),
            ),
            ("id", self.id.to_value()),
            ("implementation", self.implementation.to_value()),
            ("score_cents", Value::Int(i128::from(self.score_cents))),
            ("steps_executed", self.steps_executed.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, canonical::Error> {
        require_fields(
            value,
            &[
                "completed",
                "failure_code",
                "id",
                "implementation",
                "score_cents",
                "steps_executed",
            ],
        )?;
        let failure_code = match value.get("failure_code").expect("checked") {
            Value::Null => None,
            v => Some(u16::from_value(v)?),
        };
        Ok(Self {
            id: BaselineIdTag::from_value(value.get("id").expect("checked"))?,
            implementation: Digest32::from_value(value.get("implementation").expect("checked"))?,
            completed: bool::from_value(value.get("completed").expect("checked"))?,
            steps_executed: u32::from_value(value.get("steps_executed").expect("checked"))?,
            score_cents: i64::from_value(value.get("score_cents").expect("checked"))?,
            failure_code,
        })
    }
}

/// Exact multiset discrepancy row `(id, implementation, count_delta)`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ArmIdentityCount {
    pub id: BaselineIdTag,
    pub implementation: Digest32,
    pub count: u32,
}

impl Canonical for ArmIdentityCount {
    fn to_value(&self) -> Value {
        obj([
            ("count", self.count.to_value()),
            ("id", self.id.to_value()),
            ("implementation", self.implementation.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, canonical::Error> {
        require_fields(value, &["count", "id", "implementation"])?;
        Ok(Self {
            id: BaselineIdTag::from_value(value.get("id").expect("checked"))?,
            implementation: Digest32::from_value(value.get("implementation").expect("checked"))?,
            count: u32::from_value(value.get("count").expect("checked"))?,
        })
    }
}

/// Multiset reconciliation of expected vs observed (completed + failed) baseline arms.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ArmReconciliation {
    pub expected_total_arms: u32,
    pub completed_arms: u32,
    pub failed_arms: u32,
    pub missing_identities: Vec<ArmIdentityCount>,
    pub extra_identities: Vec<ArmIdentityCount>,
    pub matched: bool,
    pub arms: Vec<ArmOutcomeRecord>,
}

/// Independently reconcile the expected `(id, implementation) -> multiplicity` multiset against
/// all observed completed and failed arms. Catches a missing arm replaced by a duplicate even
/// when total count and aggregate score match.
#[must_use]
pub fn reconcile_arm_slate(
    expected: &[BaselineArmSpec],
    observed: &[ArmOutcomeRecord],
) -> ArmReconciliation {
    let mut exp_map: BTreeMap<(BaselineIdTag, Digest32), u32> = BTreeMap::new();
    let mut expected_total_arms = 0u32;
    for arm in expected {
        *exp_map.entry((arm.id, arm.implementation)).or_insert(0) += arm.multiplicity;
        expected_total_arms = expected_total_arms.saturating_add(arm.multiplicity);
    }

    let mut obs_completed: BTreeMap<(BaselineIdTag, Digest32), u32> = BTreeMap::new();
    let mut completed_arms = 0u32;
    let mut failed_arms = 0u32;
    for row in observed {
        if row.completed {
            *obs_completed.entry((row.id, row.implementation)).or_insert(0) += 1;
            completed_arms = completed_arms.saturating_add(1);
        } else {
            failed_arms = failed_arms.saturating_add(1);
        }
    }

    let mut missing_identities = Vec::new();
    let mut extra_identities = Vec::new();
    for (&(id, implementation), &exp_count) in &exp_map {
        let got = obs_completed.get(&(id, implementation)).copied().unwrap_or(0);
        if got < exp_count {
            missing_identities.push(ArmIdentityCount {
                id,
                implementation,
                count: exp_count - got,
            });
        } else if got > exp_count {
            extra_identities.push(ArmIdentityCount {
                id,
                implementation,
                count: got - exp_count,
            });
        }
    }
    for (&(id, implementation), &got) in &obs_completed {
        if !exp_map.contains_key(&(id, implementation)) {
            extra_identities.push(ArmIdentityCount {
                id,
                implementation,
                count: got,
            });
        }
    }

    let matched = missing_identities.is_empty()
        && extra_identities.is_empty()
        && failed_arms == 0
        && completed_arms == expected_total_arms;

    ArmReconciliation {
        expected_total_arms,
        completed_arms,
        failed_arms,
        missing_identities,
        extra_identities,
        matched,
        arms: observed.to_vec(),
    }
}

impl Canonical for ArmReconciliation {
    fn to_value(&self) -> Value {
        obj([
            ("arms", self.arms.to_value()),
            ("completed_arms", self.completed_arms.to_value()),
            ("expected_total_arms", self.expected_total_arms.to_value()),
            ("extra_identities", self.extra_identities.to_value()),
            ("failed_arms", self.failed_arms.to_value()),
            ("matched", Value::Bool(self.matched)),
            ("missing_identities", self.missing_identities.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, canonical::Error> {
        require_fields(
            value,
            &[
                "arms",
                "completed_arms",
                "expected_total_arms",
                "extra_identities",
                "failed_arms",
                "matched",
                "missing_identities",
            ],
        )?;
        Ok(Self {
            expected_total_arms: u32::from_value(
                value.get("expected_total_arms").expect("checked"),
            )?,
            completed_arms: u32::from_value(value.get("completed_arms").expect("checked"))?,
            failed_arms: u32::from_value(value.get("failed_arms").expect("checked"))?,
            missing_identities: Vec::<ArmIdentityCount>::from_value(
                value.get("missing_identities").expect("checked"),
            )?,
            extra_identities: Vec::<ArmIdentityCount>::from_value(
                value.get("extra_identities").expect("checked"),
            )?,
            matched: bool::from_value(value.get("matched").expect("checked"))?,
            arms: Vec::<ArmOutcomeRecord>::from_value(value.get("arms").expect("checked"))?,
        })
    }
}

/// Separate core, blocked, and replay wall timings (microseconds). These are the sole documented
/// volatile fields excluded when comparing canonical post-close replay transcripts.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct ExecutionTimings {
    pub core_us: u64,
    pub blocked_us: u64,
    pub replay_us: u64,
}

impl Canonical for ExecutionTimings {
    fn to_value(&self) -> Value {
        obj([
            ("blocked_us", self.blocked_us.to_value()),
            ("core_us", self.core_us.to_value()),
            ("replay_us", self.replay_us.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, canonical::Error> {
        require_fields(value, &["blocked_us", "core_us", "replay_us"])?;
        Ok(Self {
            core_us: u64::from_value(value.get("core_us").expect("checked"))?,
            blocked_us: u64::from_value(value.get("blocked_us").expect("checked"))?,
            replay_us: u64::from_value(value.get("replay_us").expect("checked"))?,
        })
    }
}

/// Post-close signed execution transcript returned ONLY after authorized `campaign_close`
/// (pre-close details requests refuse `FFOREST-REF-610`, exit 6).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ClosedExecutionTranscript {
    pub receipt_bytes_hex: String,
    pub executed_spec: ExecutionWorkloadSpec,
    pub reconstructed_commitment: WorkloadCommitment,
    pub admitted_commitment: WorkloadCommitment,
    pub steps_executed: u32,
    pub reconciliation: ArmReconciliation,
    pub timings: ExecutionTimings,
    pub visible_score_cents: i64,
    pub replay_matched: bool,
    pub quarantined: bool,
    pub failure_evidence: Option<String>,
    pub retired_seed: Digest32,
    pub attestation_key: KeyId,
    pub attestation_sig: Signature,
}

impl ClosedExecutionTranscript {
    /// Canonical P-8 payload covered by `attestation_sig` (excludes `attestation_sig` itself and
    /// excludes volatile `timings` so the cryptographic signature binds deterministic execution
    /// identity cleanly across restarts).
    #[must_use]
    pub fn unsigned_payload_bytes(&self) -> Vec<u8> {
        let val = obj([
            ("admitted_commitment", self.admitted_commitment.to_value()),
            ("attestation_key", self.attestation_key.0.to_value()),
            ("executed_spec", self.executed_spec.to_value()),
            (
                "failure_evidence",
                self.failure_evidence
                    .as_ref()
                    .map_or(Value::Null, |s| Value::Str(s.clone())),
            ),
            ("quarantined", Value::Bool(self.quarantined)),
            ("receipt_bytes_hex", Value::Str(self.receipt_bytes_hex.clone())),
            ("reconciliation", self.reconciliation.to_value()),
            (
                "reconstructed_commitment",
                self.reconstructed_commitment.to_value(),
            ),
            ("replay_matched", Value::Bool(self.replay_matched)),
            ("retired_seed", self.retired_seed.to_value()),
            ("steps_executed", self.steps_executed.to_value()),
            (
                "visible_score_cents",
                Value::Int(i128::from(self.visible_score_cents)),
            ),
        ]);
        canonical::encode(&val).expect("ClosedExecutionTranscript unsigned P-8 is infallible")
    }

    /// Exact message signed by the sealer's attestation Ed25519 key.
    #[must_use]
    pub fn signing_bytes(&self) -> Vec<u8> {
        let body = self.unsigned_payload_bytes();
        let mut msg = Vec::with_capacity(SIGN_PREFIX_CLOSED_TRANSCRIPT.len() + body.len());
        msg.extend_from_slice(SIGN_PREFIX_CLOSED_TRANSCRIPT);
        msg.extend_from_slice(&body);
        msg
    }

    /// Decode the embedded `FMT-RECEIPT-1` [`Receipt`].
    pub fn decode_receipt(&self) -> Result<Receipt, Refusal> {
        let bytes = lower_hex_to_bytes(&self.receipt_bytes_hex)?;
        Receipt::from_canonical(&bytes)
    }

    /// Return a copy with ONLY documented volatile `timings` zeroed for deterministic replay
    /// comparison across fresh runs and restarts.
    #[must_use]
    pub fn normalized_for_replay(&self) -> Self {
        let mut copy = self.clone();
        copy.timings = ExecutionTimings::default();
        copy
    }

    pub fn to_p8_bytes(&self) -> Result<Vec<u8>, Refusal> {
        canonical::encode(&self.to_value())
            .map_err(|_| Refusal::at(REF_218, "sealer.transcript.encode").expect("218"))
    }

    pub fn from_p8_bytes(bytes: &[u8]) -> Result<Self, Refusal> {
        let val = canonical::decode(bytes)
            .map_err(|_| Refusal::at(REF_218, "sealer.transcript.decode").expect("218"))?;
        Self::from_value(&val)
            .map_err(|_| Refusal::at(REF_218, "sealer.transcript.schema").expect("218"))
    }
}

impl Canonical for ClosedExecutionTranscript {
    fn to_value(&self) -> Value {
        obj([
            ("admitted_commitment", self.admitted_commitment.to_value()),
            ("attestation_key", self.attestation_key.0.to_value()),
            (
                "attestation_sig",
                Value::Str(bytes_to_lower_hex(&self.attestation_sig.0)),
            ),
            ("executed_spec", self.executed_spec.to_value()),
            (
                "failure_evidence",
                self.failure_evidence
                    .as_ref()
                    .map_or(Value::Null, |s| Value::Str(s.clone())),
            ),
            ("quarantined", Value::Bool(self.quarantined)),
            ("receipt_bytes_hex", Value::Str(self.receipt_bytes_hex.clone())),
            ("reconciliation", self.reconciliation.to_value()),
            (
                "reconstructed_commitment",
                self.reconstructed_commitment.to_value(),
            ),
            ("replay_matched", Value::Bool(self.replay_matched)),
            ("retired_seed", self.retired_seed.to_value()),
            ("steps_executed", self.steps_executed.to_value()),
            ("timings", self.timings.to_value()),
            (
                "visible_score_cents",
                Value::Int(i128::from(self.visible_score_cents)),
            ),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, canonical::Error> {
        require_fields(
            value,
            &[
                "admitted_commitment",
                "attestation_key",
                "attestation_sig",
                "executed_spec",
                "failure_evidence",
                "quarantined",
                "receipt_bytes_hex",
                "reconciliation",
                "reconstructed_commitment",
                "replay_matched",
                "retired_seed",
                "steps_executed",
                "timings",
                "visible_score_cents",
            ],
        )?;
        let sig_hex = value
            .get("attestation_sig")
            .and_then(Value::as_str)
            .ok_or_else(|| canonical::Error::new(0, "attestation_sig must be hex"))?;
        let sig_bytes = lower_hex_to_bytes(sig_hex)
            .map_err(|_| canonical::Error::new(0, "invalid attestation_sig hex"))?;
        let sig: [u8; 64] = sig_bytes
            .try_into()
            .map_err(|_| canonical::Error::new(0, "attestation_sig must be 64 bytes"))?;
        let failure_evidence = match value.get("failure_evidence").expect("checked") {
            Value::Null => None,
            v => Some(String::from_value(v)?),
        };
        Ok(Self {
            receipt_bytes_hex: String::from_value(
                value.get("receipt_bytes_hex").expect("checked"),
            )?,
            executed_spec: ExecutionWorkloadSpec::from_value(
                value.get("executed_spec").expect("checked"),
            )?,
            reconstructed_commitment: WorkloadCommitment::from_value(
                value.get("reconstructed_commitment").expect("checked"),
            )?,
            admitted_commitment: WorkloadCommitment::from_value(
                value.get("admitted_commitment").expect("checked"),
            )?,
            steps_executed: u32::from_value(value.get("steps_executed").expect("checked"))?,
            reconciliation: ArmReconciliation::from_value(
                value.get("reconciliation").expect("checked"),
            )?,
            timings: ExecutionTimings::from_value(value.get("timings").expect("checked"))?,
            visible_score_cents: i64::from_value(
                value.get("visible_score_cents").expect("checked"),
            )?,
            replay_matched: bool::from_value(value.get("replay_matched").expect("checked"))?,
            quarantined: bool::from_value(value.get("quarantined").expect("checked"))?,
            failure_evidence,
            retired_seed: Digest32::from_value(value.get("retired_seed").expect("checked"))?,
            attestation_key: KeyId(Digest32::from_value(
                value.get("attestation_key").expect("checked"),
            )?),
            attestation_sig: Signature(sig),
        })
    }
}

/// Optional test-only post-admission execution faults (never enabled in production) to prove that
/// post-admission substitutions, missing-arm duplicates, and capacity interruptions preserve spend,
/// quarantine results, and never auto-retry as fresh requests.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub enum PostAdmissionFault {
    #[default]
    None,
    /// Execute a different world name than pre-registered.
    SwapWorldName(String),
    /// Substitute a different baseline implementation digest for one arm.
    SwapBaselineImpl {
        id: BaselineIdTag,
        wrong_impl: Digest32,
    },
    /// Execute against a different pre-cut history digest than pre-registered.
    SwapHistoryCut(Digest32),
    /// Execute against a different RNG seed domain than pre-registered.
    SwapSeedCoordinates(String),
    /// Drop one required arm and duplicate another arm (preserving total count & score!).
    ReplaceMissingArmWithDuplicate {
        drop_id: BaselineIdTag,
        dup_id: BaselineIdTag,
    },
    /// Interrupt execution mid-slate due to capacity exhaustion after admission.
    CapacityLimitInterruption { fail_after_arms: usize },
}

/// Hidden sealed forest future realizations — strictly `pub(in crate::arena)` inside
/// [`SealedTruth<ForestWorldTruth>`].
#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::arena) struct ForestWorldTruth {
    pub(in crate::arena) world_name: String,
    pub(in crate::arena) growth_family_id: String,
    pub(in crate::arena) landbase: Digest32,
    pub(in crate::arena) pre_cut_history: Digest32,
    pub(in crate::arena) seed_root: Digest32,
    /// Hidden post-cut diameter/height growth modifiers (basis points, 10_000 = 1.0x).
    pub(in crate::arena) hidden_growth_scale_bps: Vec<i64>,
    /// Hidden post-cut stumpage price path (USD cents per m3).
    pub(in crate::arena) hidden_price_cents_per_m3: Vec<i64>,
    /// Optional score alignment offset for sibling toy-vs-forest score-collision fixtures.
    pub(in crate::arena) score_bias_cents: i64,
}

impl ForestWorldTruth {
    pub(in crate::arena) fn encode_canonical(&self) -> Vec<u8> {
        let mut out = Vec::new();
        out.extend_from_slice(&(self.world_name.len() as u32).to_le_bytes());
        out.extend_from_slice(self.world_name.as_bytes());
        out.extend_from_slice(&(self.growth_family_id.len() as u32).to_le_bytes());
        out.extend_from_slice(self.growth_family_id.as_bytes());
        out.extend_from_slice(&self.landbase.0);
        out.extend_from_slice(&self.pre_cut_history.0);
        out.extend_from_slice(&self.seed_root.0);
        out.extend_from_slice(&(self.hidden_growth_scale_bps.len() as u32).to_le_bytes());
        for &g in &self.hidden_growth_scale_bps {
            out.extend_from_slice(&g.to_le_bytes());
        }
        out.extend_from_slice(&(self.hidden_price_cents_per_m3.len() as u32).to_le_bytes());
        for &p in &self.hidden_price_cents_per_m3 {
            out.extend_from_slice(&p.to_le_bytes());
        }
        out.extend_from_slice(&self.score_bias_cents.to_le_bytes());
        out
    }
}

/// Public configuration passed into `SealerService::open_forest_campaign` for provisioning a
/// sealed forest campaign (`Analog-SabinePine-01` / `fs1-thin`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ForestCampaignConfig {
    pub world_name: String,
    pub growth_family_id: String,
    pub authorized_build: Digest32,
    pub landbase: Digest32,
    pub pre_cut_history: Digest32,
    pub policy: PolicyDigest,
    pub procedure: Digest32,
    pub streams: StreamCoordinates,
    pub baseline_slate: Vec<BaselineArmSpec>,
    pub eval_config: Digest32,
    /// Sealed hidden future growth modifiers (basis points); sealed inside `SealedTruth` at open.
    pub hidden_growth_scale_bps: Vec<i64>,
    /// Sealed hidden future stumpage price path (USD cents/m3); sealed inside `SealedTruth` at open.
    pub hidden_price_cents_per_m3: Vec<i64>,
    /// Optional fixture alignment bias so toy vs forest runs can share one exact visible wedge score.
    pub score_bias_cents: i64,
    pub explicit_seed: Option<Digest32>,
}

/// Arena-private materialized sealed forest world (`SealedTruth<ForestWorldTruth>` + 4 canaries).
pub(in crate::arena) struct SealedForestWorld {
    sealed_truth: SealedTruth<ForestWorldTruth>,
    canary_digests: CanaryDigests,
    authorized_spec: ExecutionWorkloadSpec,
}

/// Grouped provisioning parameters for [`SealedForestWorld::provision`].
pub(in crate::arena) struct ForestProvisionParams {
    pub(in crate::arena) authorized_spec: ExecutionWorkloadSpec,
    pub(in crate::arena) hidden_growth_scale_bps: Vec<i64>,
    pub(in crate::arena) hidden_price_cents_per_m3: Vec<i64>,
    pub(in crate::arena) score_bias_cents: i64,
    pub(in crate::arena) seed_root: Digest32,
}

impl SealedForestWorld {
    pub(in crate::arena) fn canary_digests(&self) -> CanaryDigests {
        self.canary_digests
    }

    pub(in crate::arena) fn authorized_spec(&self) -> &ExecutionWorkloadSpec {
        &self.authorized_spec
    }

    pub(in crate::arena) fn open_truth<'a>(&'a self, key: &SealKey) -> Option<&'a ForestWorldTruth> {
        self.sealed_truth.open(key)
    }

    pub(in crate::arena) fn provision(
        seal_key: &SealKey,
        store_dir: &Path,
        scratch_dir: &Path,
        params: ForestProvisionParams,
    ) -> Result<Self, Refusal> {
        let ForestProvisionParams {
            authorized_spec,
            hidden_growth_scale_bps,
            hidden_price_cents_per_m3,
            score_bias_cents,
            seed_root,
        } = params;
        authorized_spec.validate()?;
        let c_seed = random_canary_hex()?;
        let mut c_world = random_canary_hex()?;
        while c_world == c_seed {
            c_world = random_canary_hex()?;
        }
        let mut c_scratch = random_canary_hex()?;
        while c_scratch == c_seed || c_scratch == c_world {
            c_scratch = random_canary_hex()?;
        }
        let mut c_file = random_canary_hex()?;
        while c_file == c_seed || c_file == c_world || c_file == c_scratch {
            c_file = random_canary_hex()?;
        }

        let truth = ForestWorldTruth {
            world_name: authorized_spec.world_name.clone(),
            growth_family_id: authorized_spec.growth_family_id.clone(),
            landbase: authorized_spec.landbase,
            pre_cut_history: authorized_spec.pre_cut_history,
            seed_root,
            hidden_growth_scale_bps,
            hidden_price_cents_per_m3,
            score_bias_cents,
        };

        write_0600(
            &store_dir.join("forest_seed.canary"),
            format!("seed_root={}\ncanary={c_seed}\n", truth.seed_root.to_hex()).as_bytes(),
        )?;
        write_0600(
            &store_dir.join("forest_world.canary"),
            format!(
                "world={}\nfamily={}\ncanary={c_world}\n",
                truth.world_name, truth.growth_family_id
            )
            .as_bytes(),
        )?;
        write_0600(
            &scratch_dir.join("forest_scratch.canary"),
            format!("scratch_canary={c_scratch}\n").as_bytes(),
        )?;
        write_0600(
            &store_dir.join("forest_canary.txt"),
            format!("{c_file}\n").as_bytes(),
        )?;

        let canary_digests = CanaryDigests {
            seed: Digest32(hash_bytes(c_seed.as_bytes()).0),
            world: Digest32(hash_bytes(c_world.as_bytes()).0),
            scratch: Digest32(hash_bytes(c_scratch.as_bytes()).0),
            canary_file: Digest32(hash_bytes(c_file.as_bytes()).0),
        };
        let sealed_truth = SealedTruth::mint(truth, seal_key);
        Ok(Self {
            sealed_truth,
            canary_digests,
            authorized_spec,
        })
    }
}

/// Output of one sealed forest workload execution inside `arena`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::arena) struct ForestExecutionOutput {
    pub(in crate::arena) core: ReceiptCore,
    pub(in crate::arena) cert_cas_root: Digest32,
    pub(in crate::arena) cert: Certificate,
    pub(in crate::arena) executed_spec: ExecutionWorkloadSpec,
    pub(in crate::arena) reconstructed_commitment: WorkloadCommitment,
    pub(in crate::arena) admitted_commitment: WorkloadCommitment,
    pub(in crate::arena) steps_executed: u32,
    pub(in crate::arena) reconciliation: ArmReconciliation,
    pub(in crate::arena) timings: ExecutionTimings,
    pub(in crate::arena) visible_score_cents: i64,
    pub(in crate::arena) replay_matched: bool,
    pub(in crate::arena) quarantined: bool,
    pub(in crate::arena) failure_evidence: Option<String>,
    pub(in crate::arena) progress: Vec<&'static str>,
    pub(in crate::arena) counters: ToyWorkCounters,
}

/// Pure annual controller driving one baseline or candidate arm through `AnnualEnvironment`.
#[derive(Clone)]
struct ArmController {
    identity: Digest32,
    harvest_epoch: Option<u32>,
}

impl Controller for ArmController {
    type State = u32;

    fn identity(&self) -> Digest32 {
        self.identity
    }

    fn bind(&self) -> u32 {
        0
    }

    fn state_digest(&self, state: &u32) -> Result<Digest32, ControllerFailure> {
        let mut buf = self.identity.0.to_vec();
        buf.extend_from_slice(&state.to_le_bytes());
        Ok(Digest32::derive("FMT-CERT-1/forest-arm-state", &buf))
    }

    fn validate_frame(&self, _: &ActorFrame) -> Result<(), ControllerFailure> {
        Ok(())
    }

    fn decide(
        &self,
        state: &mut u32,
        _: &ActorFrame,
        _: &[DecisionTier],
    ) -> Result<ControllerDecision, ControllerFailure> {
        let epoch = *state;
        *state = epoch.saturating_add(1);
        let source = Digest32::derive("FMT-CERT-1/forest-arm-decision", &epoch.to_le_bytes());
        let mut actions = Vec::new();
        if self.harvest_epoch == Some(epoch) {
            let stand = StandId::new("sabine-north").expect("valid stand");
            actions.push(ProposedAction {
                tier: DecisionTier::Stand,
                ordinal: 0,
                action: TierAction::Stand {
                    stand: stand.clone(),
                    action: Action::FinalHarvest {
                        window: AgeWindow {
                            min_y: 20,
                            max_y: 60,
                        },
                        waste: WastePolicy::LeaveOnSite,
                    },
                },
            });
            actions.push(ProposedAction {
                tier: DecisionTier::Stand,
                ordinal: 1,
                action: TierAction::Stand {
                    stand,
                    action: Action::Plant {
                        species: SpeciesCode(131),
                        tpa: 450,
                        stock: StockClass::BareRootCmc,
                    },
                },
            });
        }
        Ok(ControllerDecision { source, actions })
    }
}

fn step_real_annual_forest(
    arm_id: BaselineIdTag,
    arm_impl: Digest32,
    periods: u32,
    landbase: Digest32,
    growth_scale_bps: i64,
    price_cents_per_m3: i64,
    seed_word: u64,
) -> Result<(u32, i64), Refusal> {
    let base_year = 2029i32;
    let at_year = |y: i32| {
        ForestTime::from_civil(CivilDate::new(y, 1, 1).expect("valid date"), 0)
            .expect("valid ForestTime")
    };
    let boundary = |y: i32| GrowthBoundary {
        at: at_year(y),
        on: CivilDate::new(y, 1, 1).expect("valid date"),
    };
    let key = |name: &str| TreeListKey {
        realization: 0,
        particle: 0,
        stand: StandId::new(name).expect("valid stand"),
    };
    let mk_ctx = |name: &str, y: i32| StepContext {
        world: WorldKind::Shadow {
            tenant: TenantId::new("sabine-sealed").expect("valid tenant"),
        },
        landbase: LandbaseId(landbase),
        calendar: GrowthCalendar::new(
            DayOfYear::new(1, 1).expect("valid doy"),
            RegionId::new("tx-east").expect("valid region"),
        )
        .expect("valid calendar"),
        from: at_year(y),
        list: key(name),
    };
    let mk_tree = |rec_id: u32, tpa: f32| TreeRecord {
        rec_id,
        species: 131,
        origin: PackedOrigin::new(TreeOrigin::Planted, 100).expect("valid origin"),
        dbh_in: 12.0,
        ht_ft: 62.0,
        tpa,
        cr_pct: 50,
        defect: 0,
        damage: 0,
    };

    let slab = WorldTreeSlab::new(vec![
        (key("sabine-north"), vec![mk_tree(1, 100.0)]),
        (key("sabine-south"), vec![mk_tree(2, 60.0)]),
    ])
    .map_err(|_| Refusal::at(REF_218, "sealer.forest.slab").expect("218"))?;
    let clock = CycleClock::new(
        &slab,
        vec![
            DatedStepContext {
                context: mk_ctx("sabine-north", base_year),
                on: CivilDate::new(base_year, 1, 1).expect("valid date"),
            },
            DatedStepContext {
                context: mk_ctx("sabine-south", base_year),
                on: CivilDate::new(base_year, 1, 1).expect("valid date"),
            },
        ],
    )
    .map_err(|_| Refusal::at(REF_218, "sealer.forest.clock").expect("218"))?;

    let mk_frame = |y: i32, age: u16| ActorFrame {
        at: at_year(y),
        rung: Rung::TreeList,
        observations: vec![ActorObservation {
            channel: ChannelId("age_years".into()),
            claim: ClaimRef {
                id: ClaimId(Digest32([0x02; 32])),
                assessment: None,
            },
            available_at: at_year(y),
            value: Some(Scalar::Ratio(Ratio::new(i64::from(age), 1).expect("ratio"))),
        }],
    };
    let setup = |name: &str| StandSetup {
        list: key(name),
        rotation_age_y: 30,
        site_prep: SitePrepKind::None,
        retention_permille: 0,
        thin_waste: WastePolicy::LeaveOnSite,
        plant_by: Some(PlantByRule {
            within_days: 366,
            source: Digest32([0x03; 32]),
        }),
    };
    let horizon_year = base_year + i32::try_from(periods.max(1)).unwrap_or(1);
    let env_spec = EnvironmentSpec {
        source: arm_impl,
        mode: EnvMode::Evaluation,
        horizon: boundary(horizon_year),
        stands: vec![setup("sabine-north"), setup("sabine-south")],
        limits: EnvLimits::default(),
    };

    // For BL-6, also solve the exact micro-basket schedule via `crate::baselines::solve_micro_basket`
    // to exercise the real baseline optimizer inside the sealed forest execution boundary!
    static NEVER: NeverCancel = NeverCancel;
    let harvest_epoch = if arm_id == BaselineIdTag::Bl6 {
        let problem = BasketProblem {
            source: arm_impl,
            available_at: at_year(base_year),
            usd_basis: MoneyBasisId(Digest32([0x19; 32])),
            periods: (0..periods.max(1))
                .map(|p| FlowPeriod {
                    opening: at_year(base_year + p as i32),
                    minimum_m3: 0,
                    maximum_m3: 1_000,
                })
                .collect(),
            max_flow_change_m3: None,
            stands: vec![StandChoices {
                stand: StandId::new("sabine-north").expect("valid stand"),
                window: AgeWindow {
                    min_y: 20,
                    max_y: 60,
                },
                replant: Some((SpeciesCode(131), 450)),
                cuts: vec![CutAlternative {
                    period: 0,
                    merchantable_m3: 120,
                    incremental_pv_cents: price_cents_per_m3.saturating_mul(120),
                }],
            }],
            neighbors: Vec::new(),
        };
        let ctl = KernelCtl {
            seed: PhiloxKey {
                seed: seed_word,
                kernel: 6,
                tile: 0,
            },
            now: at_year(base_year),
            budget: WorkBudget {
                stand_years: 10,
                solver_iters: 1_000,
            },
            determinism: DeterminismClass::DeterministicPerIsa,
            cancel: &NEVER,
        };
        let sched = solve_micro_basket(&ctl, &problem)
            .map_err(|_| Refusal::at(REF_218, "sealer.forest.bl6_solve").expect("218"))?;
        sched.choices().first().copied().flatten().map(u32::from)
    } else if matches!(arm_id, BaselineIdTag::Bl0) {
        None
    } else {
        Some(0)
    };

    let controller = ArmController {
        identity: arm_impl,
        harvest_epoch,
    };
    let mut env = AnnualEnvironment::new(&controller, slab, clock, mk_frame(base_year, 30), env_spec)
        .map_err(|_| Refusal::at(REF_218, "sealer.forest.env_init").expect("218"))?;
    let survival = SurvivalTable::new(
        PlantingEvidence {
            source: Digest32([0x05; 32]),
            class: EvidenceClass::Assumed,
        },
        vec![],
        vec![SurvivalRow {
            group: "131".into(),
            site_prep: "None".into(),
            stock: None,
            first_year_survival: 0.85,
            stock_dbh_in: 0.5,
            stock_ht_ft: 4.0,
            stock_cr_pct: 80,
        }],
    )
    .map_err(|_| Refusal::at(REF_218, "sealer.forest.survival").expect("218"))?;

    let scale = (growth_scale_bps.max(5_000) as f32) / 10_000.0;
    let due = [DecisionTier::Stand];
    let mut steps_executed = 0u32;
    let mut harvested_tpa_total = 0.0f64;
    for p in 0..periods.max(1) {
        let y = base_year + (p as i32);
        let ctl = KernelCtl {
            seed: PhiloxKey {
                seed: seed_word,
                kernel: p,
                tile: 0,
            },
            now: at_year(y),
            budget: WorkBudget {
                stand_years: 10,
                solver_iters: 1_000,
            },
            determinism: DeterminismClass::DeterministicPerIsa,
            cancel: &NEVER,
        };
        let req = AnnualStep {
            closing: boundary(y + 1),
            due: &due,
            growth_source: Digest32([0x06; 32]),
            observation_source: Digest32([0x07; 32]),
            survival: Some(SuppliedSurvival {
                table: &survival,
                available_at: at_year(base_year),
            }),
            absorbing_at_closing: false,
        };
        let allow = |frame: &ActorFrame, _: &ProposedAction| {
            CHECK_ORDER.map(|kind| ActionCheck {
                kind,
                verdict: CheckVerdict::Pass,
                source: Digest32([0x08; 32]),
                available_at: frame.at,
                valid_until: None,
            })
        };
        let terms = |s: &WorldTreeSlab, ctx: &StepContext, _: &[ActionLog]| -> Result<BoundFiveYearTerms, ProjectionError> {
            BoundFiveYearTerms::bind(
                s,
                ctx.clone(),
                MemberId::new("fs1-thin").expect("valid member"),
                Some(PartialCycleLaw::CompoundSurvivalLinearIncrements),
                s.stand(&ctx.list)
                    .ok_or(ProjectionError::UnknownStand)?
                    .records()
                    .map(|tree| FiveYearTerms {
                        rec_id: tree.rec_id,
                        dds_in2: (2.0 * tree.dbh_in + 1.0) * scale,
                        bark_ratio: 1.0,
                        height_increment_ft: 5.0 * scale,
                        mortality_probability: 1.0 - 0.92_f64.powi(5),
                    })
                    .collect(),
            )
        };
        let observe = |_: &WorldTreeSlab, c: &CycleClock, st: &[StandSetup]| {
            Ok(mk_frame(c.entries()[0].on.year(), st[0].rotation_age_y))
        };
        match env.step(&ctl, &controller, req, allow, terms, observe) {
            Ok(Transition::Advanced(receipt)) => {
                steps_executed = steps_executed.saturating_add(1);
                for st in receipt.growth().stands() {
                    if let Some(h) = st.harvest() {
                        harvested_tpa_total += h.report().summary.removed_tpa;
                    }
                }
            }
            Ok(Transition::Ended(_)) => break,
            Err(_) => {
                return Err(Refusal::at(REF_218, "sealer.forest.step_failed").expect("218"));
            }
        }
    }

    let closing_vol_units: i64 = env
        .slab()
        .keys()
        .iter()
        .filter_map(|k| env.slab().stand(k))
        .map(|s| {
            s.records()
                .map(|t| {
                    // Quantize closing geometry to tenths before exact integer arithmetic so
                    // post-cut biological growth directly shifts standing volume deterministically
                    // across x86_64 and aarch64.
                    let dbh_tenth = i128::from((f64::from(t.dbh_in) * 10.0).round() as i64);
                    let ht_tenth = i128::from((f64::from(t.ht_ft) * 10.0).round() as i64);
                    let tpa_tenth = i128::from((f64::from(t.tpa) * 10.0).round() as i64);
                    let vol = (dbh_tenth * dbh_tenth * ht_tenth * tpa_tenth) / 10_000_000;
                    i64::try_from(vol).unwrap_or(i64::MAX)
                })
                .fold(0i64, i64::saturating_add)
        })
        .fold(0i64, i64::saturating_add);
    let volume_units = (harvested_tpa_total.round() as i64).saturating_add(closing_vol_units);
    let score_cents = volume_units.saturating_mul(price_cents_per_m3);
    Ok((steps_executed, score_cents))
}

/// Execute the sealed forest workload inside the sealer against private `cas`, independently
/// reconstruct `WorkloadCommitment` from the actual loaded components, reconcile the exact
/// `BL-0..BL-7` arm multiset, certify with `FMT-CERT-1`, and run in-service sealed replay.
#[allow(clippy::too_many_arguments)]
pub(in crate::arena) fn execute_forest_workload_sealed(
    world: &SealedForestWorld,
    seal_key: &SealKey,
    cas: &mut CasStore,
    req: &ConfirmationRequest,
    request_digest: Digest32,
    admitted_commitment: WorkloadCommitment,
    alpha_spent: Rate,
    family: FamilyDigest,
    logical_now: ForestTime,
    class: DeterminismClass,
    planted_divergence: bool,
    post_fault: &PostAdmissionFault,
) -> Result<ForestExecutionOutput, Refusal> {
    if !class.certifiable() || !class.satisfies(DeterminismClass::DeterministicPerIsa) {
        return Err(Refusal::at(REF_220, "sealer.forest.determinism_class").expect("220"));
    }
    let truth = world
        .open_truth(seal_key)
        .ok_or_else(|| Refusal::at(REF_218, "sealer.forest.seal_key").expect("218"))?;
    let expected_spec = world.authorized_spec();

    // Measure core, blocked, and replay durations separately using fforest_runtime::wall_clock().
    let t_blocked_start = wall_clock().as_micros();
    let t_core_start = wall_clock().as_micros();
    let blocked_us = u64::try_from(t_core_start.saturating_sub(t_blocked_start)).unwrap_or(0);

    // Apply any explicitly planted post-admission defect to the actual loaded components so the
    // execution-boundary reconstruction catches it independently of the request label!
    let mut actual_world_name = truth.world_name.clone();
    let mut actual_pre_cut_history = truth.pre_cut_history;
    let mut actual_streams = expected_spec.streams.clone();
    let mut actual_slate = expected_spec.baseline_slate.clone();

    match post_fault {
        PostAdmissionFault::SwapWorldName(name) => {
            actual_world_name = name.clone();
        }
        PostAdmissionFault::SwapHistoryCut(hist) => {
            actual_pre_cut_history = *hist;
        }
        PostAdmissionFault::SwapSeedCoordinates(domain) => {
            actual_streams.seed_domain = domain.clone();
        }
        PostAdmissionFault::SwapBaselineImpl { id, wrong_impl } => {
            for arm in &mut actual_slate {
                if arm.id == *id {
                    arm.implementation = *wrong_impl;
                }
            }
        }
        _ => {}
    }

    // Build concrete arm execution list (with exact multiplicities) from actual_slate,
    // applying ReplaceMissingArmWithDuplicate if planted.
    let mut planned_arms: Vec<(BaselineIdTag, Digest32)> = Vec::new();
    for arm in &actual_slate {
        for _ in 0..arm.multiplicity {
            planned_arms.push((arm.id, arm.implementation));
        }
    }
    if let PostAdmissionFault::ReplaceMissingArmWithDuplicate { drop_id, dup_id } = post_fault
        && let Some(dup_impl) = actual_slate
            .iter()
            .find(|a| a.id == *dup_id)
            .map(|a| a.implementation)
        && let Some(pos) = planned_arms.iter().position(|(id, _)| *id == *drop_id)
    {
        planned_arms[pos] = (*dup_id, dup_impl);
    }

    // Step each arm through the real `AnnualEnvironment` (+ BL-6 `solve_micro_basket`).
    let growth_bps = truth.hidden_growth_scale_bps.first().copied().unwrap_or(10_000);
    let price_cents = truth.hidden_price_cents_per_m3.first().copied().unwrap_or(3_200);
    let seed_word = u64::from_le_bytes(truth.seed_root.0[0..8].try_into().expect("8B"));

    let mut observed_arms = Vec::with_capacity(planned_arms.len());
    let mut total_steps = 0u32;
    let mut aggregate_score_cents = truth.score_bias_cents;
    let mut capacity_interrupted = false;

    for (idx, &(arm_id, arm_impl)) in planned_arms.iter().enumerate() {
        if let PostAdmissionFault::CapacityLimitInterruption { fail_after_arms } = post_fault
            && idx >= *fail_after_arms
        {
            capacity_interrupted = true;
            observed_arms.push(ArmOutcomeRecord {
                id: arm_id,
                implementation: arm_impl,
                completed: false,
                steps_executed: 0,
                score_cents: 0,
                failure_code: Some(613),
            });
            continue;
        }
        let (steps, arm_score) = step_real_annual_forest(
            arm_id,
            arm_impl,
            actual_streams.period_count,
            truth.landbase,
            growth_bps,
            price_cents,
            seed_word.wrapping_add(idx as u64),
        )?;
        total_steps = total_steps.saturating_add(steps);
        aggregate_score_cents = aggregate_score_cents.saturating_add(arm_score);
        observed_arms.push(ArmOutcomeRecord {
            id: arm_id,
            implementation: arm_impl,
            completed: true,
            steps_executed: steps,
            score_cents: arm_score,
            failure_code: None,
        });
    }

    // Reconstruct ExecutionWorkloadSpec independently from the ACTUAL loaded components!
    let executed_spec = ExecutionWorkloadSpec {
        kind: WorkloadKind::WedgeForest,
        world_name: actual_world_name,
        growth_family_id: truth.growth_family_id.clone(),
        campaign: req.campaign,
        ordinal: req.index,
        authorized_build: expected_spec.authorized_build,
        authorized_sealer_key: expected_spec.authorized_sealer_key,
        landbase: truth.landbase,
        task_contract: req.contract,
        pre_cut_history: actual_pre_cut_history,
        policy: req.candidate,
        procedure: expected_spec.procedure,
        streams: actual_streams,
        baseline_slate: actual_slate,
        eval_config: expected_spec.eval_config,
    };
    let reconstructed_commitment = executed_spec.commitment()?;
    let reconciliation = reconcile_arm_slate(&expected_spec.baseline_slate, &observed_arms);

    // Certify execution inputs & replay inside the sealer using FMT-CERT-1.
    let mut seed_mat = Vec::with_capacity(96 + 4);
    seed_mat.extend_from_slice(&truth.seed_root.0);
    seed_mat.extend_from_slice(&request_digest.0);
    seed_mat.extend_from_slice(&reconstructed_commitment.0.0);
    seed_mat.extend_from_slice(&req.index.to_le_bytes());
    let derived_seed_root = Digest32::derive(CTX_FOREST_STEP_SEED, &seed_mat);

    let truth_cas_root = cas
        .put_bytes(&truth.encode_canonical())
        .map_err(|_| Refusal::at(REF_245, "sealer.forest.cas.truth").expect("245"))?
        .root;
    let registry: KernelRegistry = default_m0_kernel_registry();
    let mut exec_catalog = KernelCatalog::m0_default();
    if planted_divergence {
        exec_catalog.register(
            TOY_KERNEL_ID,
            std::sync::Arc::new(fforest_ledger::replay::RuntimeStepKernel(
                fforest_ledger::replay::OneUlpDivergentKernel,
            )),
        );
    }
    let anchor = Anchor::new(Vec::new()).expect("empty anchor");
    let spec = ReplaySpec {
        format_version: 1,
        seed_root: derived_seed_root,
        replicates: expected_spec.streams.replicates.clone(),
        now: logical_now,
        budget_stand_years: u64::from(req.budget.clusters.max(1)),
        budget_solver_iters: 1_000,
        toolchain: TOY_TOOLCHAIN.to_owned(),
        target_triple: current_target_triple().to_owned(),
        executable_sha256: Sha256(expected_spec.authorized_build.0),
        anchor: AnchorRef::new(AnchorPoint::new(logical_now, anchor, None)),
    };
    let semantics = semantics_digest(TOY_SEMANTICS_COMMIT, TOY_ARITHMETIC_PROFILE)
        .map_err(|_| Refusal::at(REF_218, "sealer.forest.semantics").expect("218"))?;
    let kernels = vec![KernelRef::new(TOY_KERNEL_ID).expect("valid kernel ref")];
    let (cert_cas_root, cert, _, _) = execute_and_certify(
        cas,
        &spec,
        &[truth_cas_root],
        semantics,
        class,
        &kernels,
        &registry,
        &exec_catalog,
        1,
    )
    .map_err(|e| {
        Refusal::at(e.code, &e.locator)
            .unwrap_or_else(|_| Refusal::at(REF_218, "sealer.forest.certify").expect("218"))
    })?;

    let t_core_end = wall_clock().as_micros();
    let core_us = u64::try_from(t_core_end.saturating_sub(t_core_start)).unwrap_or(0);

    // Separate in-service sealed replay timing measurement.
    let t_replay_start = wall_clock().as_micros();
    let replay_catalog = KernelCatalog::m0_default();
    let env = ReplayEnv::new(cas, &registry, &replay_catalog);
    let replay_res = replay_with_env(
        &env,
        fforest_core::ids::CertRef(cert_cas_root),
        None,
        &MemoryRetentionIndex::new(),
        &MemoryReaderIndex::new(),
        &MemorySealedStatus::new(),
    );
    let replay_matched = matches!(
        replay_res,
        Ok(report) if matches!(report.outcome, ReplayOutcome::Match | ReplayOutcome::DigestOnly)
    );
    let t_replay_end = wall_clock().as_micros();
    let replay_us = u64::try_from(t_replay_end.saturating_sub(t_replay_start)).unwrap_or(0);

    // Check post-admission execution integrity: any commitment mismatch, arm-reconciliation
    // mismatch, capacity interruption, or replay divergence quarantines the result without
    // refunding spend or retrying as a fresh request.
    let mut failure_reasons: Vec<&'static str> = Vec::new();
    if reconstructed_commitment != admitted_commitment {
        failure_reasons.push("post_admission_workload_commitment_mismatch");
    }
    if !reconciliation.matched {
        failure_reasons.push("arm_slate_reconciliation_failed");
    }
    if capacity_interrupted {
        failure_reasons.push("capacity_limit_interrupted_after_admission");
    }
    if !replay_matched {
        failure_reasons.push("sealed_replay_diverged");
    }
    let quarantined = !failure_reasons.is_empty();
    let failure_evidence = if quarantined {
        Some(failure_reasons.join(";"))
    } else {
        None
    };

    // Public ReceiptCore has fixed canonical shape independent of sealed future realizations!
    let core = ReceiptCore {
        request: request_digest,
        index: req.index,
        disposition: if capacity_interrupted {
            Disposition::BudgetExhausted
        } else if !replay_matched {
            Disposition::Ineligible(fforest_core::refusal::REF_219)
        } else if quarantined {
            Disposition::Ineligible(REF_218)
        } else {
            Disposition::Promote
        },
        alpha_spent,
        family,
        executed: ControllerDigest(reconstructed_commitment.0),
        det: cert.class(),
        test_contract: req.contract,
        sealed_detail: cert_cas_root,
    };

    let counters = ToyWorkCounters {
        replicates_executed: expected_spec.streams.replicates.len() as u32,
        stand_years_budget: u64::from(req.budget.clusters.max(1)),
        progress_steps: 4,
    };

    Ok(ForestExecutionOutput {
        core,
        cert_cas_root,
        cert,
        executed_spec,
        reconstructed_commitment,
        admitted_commitment,
        steps_executed: total_steps,
        reconciliation,
        timings: ExecutionTimings {
            core_us,
            blocked_us,
            replay_us,
        },
        visible_score_cents: aggregate_score_cents,
        replay_matched,
        quarantined,
        failure_evidence,
        progress: vec!["admitted", "executed", "replayed", "finalized"],
        counters,
    })
}

pub(in crate::arena) fn bytes_to_lower_hex(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        out.push(HEX[(b >> 4) as usize] as char);
        out.push(HEX[(b & 0x0f) as usize] as char);
    }
    out
}

pub(in crate::arena) fn lower_hex_to_bytes(s: &str) -> Result<Vec<u8>, Refusal> {
    if !s.len().is_multiple_of(2) {
        return Err(Refusal::at(REF_218, "sealer.hex.odd_len").expect("218"));
    }
    let nibble = |b: u8| match b {
        b'0'..=b'9' => Ok(b - b'0'),
        b'a'..=b'f' => Ok(b - b'a' + 10),
        _ => Err(Refusal::at(REF_218, "sealer.hex.invalid_char").expect("218")),
    };
    let mut out = Vec::with_capacity(s.len() / 2);
    let raw = s.as_bytes();
    for i in (0..raw.len()).step_by(2) {
        out.push((nibble(raw[i])? << 4) | nibble(raw[i + 1])?);
    }
    Ok(out)
}

fn random_canary_hex() -> Result<String, Refusal> {
    let mut raw = [0u8; 32];
    fforest_runtime::entropy(&mut raw)?;
    Ok(Digest32(raw).to_hex())
}

fn write_0600(path: &Path, bytes: &[u8]) -> Result<(), Refusal> {
    if path.exists() {
        let _ = fs::remove_file(path);
    }
    let mut opts = OpenOptions::new();
    opts.write(true).create_new(true);
    #[cfg(unix)]
    opts.mode(0o600);
    let mut file = opts
        .open(path)
        .map_err(|_| Refusal::at(REF_245, "sealer.forest.write_0600").expect("245"))?;
    file.write_all(bytes)
        .and_then(|()| file.sync_all())
        .map_err(|_| Refusal::at(REF_245, "sealer.forest.write_0600").expect("245"))?;
    Ok(())
}
