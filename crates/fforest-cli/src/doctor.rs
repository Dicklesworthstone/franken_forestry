#![forbid(unsafe_code)]
//! §29.5 `fforest doctor --json [--component <c>]` installation health report (`BD-309`, Layer U;
//! `B3D-WP-09-01`, `B3D-WP-09-02`, `B3D-WP-09-60`, `B3D-WP-09-69`, `B3D-WP-09-70`,
//! `B3D-WP-04-87`, `B3D-WP-12-09`, `B3D-WP-12-54`).
//!
//! Pure read-only U-layer health aggregator (`BitwisePortable`, zero `HashMap` iteration):
//! - Reports all 10 §29.5 components in canonical order: `sealer`, `separation`, `real`,
//!   `fa_bridge`, `mcp_sidecar`, `mirrors`, `pins`, `registries`, `clock_anchor`, `rider`.
//! - Fail-closed on sealer and authority-separation probes: any error, timeout, permission error,
//!   or malformed frame produces `unhealthy` / `absent` (never `separated` or `proven`).
//! - Lists `KILL-GYM-SEAL` in `fallbacks_active` whenever `sealer` is `absent`, and lists
//!   `KILL-GEO-1` (`B3D-WP-04-87`) while the latest `KILL-GEO-1` `KillAssessment` in the ledger
//!   is not `ConfirmedUseful`.
//! - Exports [`DOCTOR_VOCABULARY`] and [`render_vocabulary_examples`] as the single source of
//!   truth shared with `BD-308`'s `robot-docs examples` topic (`B3D-WP-09-69`).
//! - Writes nothing to the ledger or working tree; always exits `0` on valid invocations
//!   (and `2` with `FFOREST-REF-110` on unknown `--component`, suggesting edit-distance-1 matches).

use crate::envelope::{
    AnchorView, CeilingId, ComponentHealth, Data, DoctorReport, Envelope, Epistemic, Fallback,
    HealthState, Status, ViewKind, WorldView,
};
use fforest_core::canonical;
use fforest_core::evidence_outcome::{EvidenceOutcome, KillAssessment};
use fforest_core::ids::{
    Anchor, BuildDigest, Digest32, KillId, LedgerCell, SchemaId, VerbId, WorldKind,
};
use fforest_core::lift::hash::hash_bytes;
use fforest_core::refusal::{
    Arg, ArgName, CommandRef, ExitCode, Milestone, REF_110, RefusalCode, VerbKind, VerbSpec,
    VerbTable,
};
use fforest_core::time::ForestTime;
use fforest_gym::arena::probe::{SealerProbe, SealerStatus};
use fforest_ledger::cas::CasStore;
use fforest_ledger::ledger::store::{CellJournal, StoreOptions};
use std::fmt;
use std::fs;
use std::path::Path;

/// Canonical §29.5 component order for `fforest doctor --json`.
pub const COMPONENT_ORDER: [&str; 10] = [
    "sealer",
    "separation",
    "real",
    "fa_bridge",
    "mcp_sidecar",
    "mirrors",
    "pins",
    "registries",
    "clock_anchor",
    "rider",
];

/// Fixed `KILL-GYM-SEAL` kill identifier (§27.20, `B3D-WP-09-69`).
pub const KILL_GYM_SEAL: &str = "KILL-GYM-SEAL";
/// Fixed `KILL-GYM-SEAL` fallback reason text.
pub const KILL_GYM_SEAL_REASON: &str =
    "GATE-SEAL-01 fails: no receipts, discovery/forecast only, scores unsealed";

/// Fixed `KILL-GEO-1` kill identifier (`B3D-WP-04-87`).
pub const KILL_GEO_1: &str = "KILL-GEO-1";
/// Exact `B3D-WP-04-87` fallback reason text shared with `BD-141` landbase envelopes.
pub const KILL_GEO_1_REASON: &str =
    "fforest-geo frozen: oracle-lane Landbases only (ADR-LB-03)";

/// Exact `FFOREST-REF-515` App. I fix text (`COMPREHENSIVE_PLAN_FOR_FRANKEN_FORESTRY.md` §30.9).
pub const REF_515_FIX_HINT: &str = "review stack-lock and isolate incompatible dependencies";

/// Maximum P-8 byte size when scanning CAS bodies for `KillAssessment` records.
const MAX_KILL_ASSESSMENT_BYTES: u64 = 1024 * 1024;

/// Decided `FMT-VERBS-1` row metadata for bare `fforest doctor` (`B3D-WP-09-02`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DoctorRowSpec {
    pub name: &'static str,
    pub cluster: &'static str,
    pub milestone: Milestone,
    pub aliases: &'static [&'static str],
    pub kind: VerbKind,
    pub action_class: &'static str,
    pub worlds: &'static [&'static str],
    pub runs_as: &'static [&'static str],
    pub caveats: &'static [&'static str],
    pub latency_class: &'static str,
    pub default_timeout_s: u32,
    pub pagination_supported: bool,
    pub batch_stdin_supported: bool,
    pub idempotency: &'static str,
    pub dry_run: &'static str,
    pub confirm_digest_required: bool,
    pub input_schema: &'static str,
    pub output_schema: &'static str,
    pub args: &'static [&'static str],
    pub refusals: &'static [&'static str],
    pub exits: &'static [u8],
    pub mcp_profile: &'static str,
}

/// Canonical `B3D-WP-09-02` row specification for `fforest doctor`.
pub const DOCTOR_ROW: DoctorRowSpec = DoctorRowSpec {
    name: "doctor",
    cluster: "doctor",
    milestone: Milestone::M1,
    aliases: &[],
    kind: VerbKind::Read,
    action_class: "",
    worlds: &[],
    runs_as: &[],
    caveats: &[],
    latency_class: "bounded_sync",
    default_timeout_s: 30,
    pagination_supported: false,
    batch_stdin_supported: false,
    idempotency: "none (read)",
    dry_run: "n/a",
    confirm_digest_required: false,
    input_schema: "doctor",
    output_schema: "doctor",
    args: &["--component"],
    refusals: &["FFOREST-REF-110"],
    exits: &[0, 2],
    mcp_profile: "core",
};

/// One row of the `B3D-WP-09-69` internal-condition → doctor-state vocabulary map.
///
/// Exported as a single source of truth shared between `fforest-cli::doctor` and `BD-308`'s
/// generated `robot-docs examples` topic.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct VocabularyEntry {
    pub condition_key: &'static str,
    pub condition_label: &'static str,
    pub component: &'static str,
    pub state: HealthState,
    pub details: &'static str,
    pub fallbacks_active: &'static [&'static str],
    pub recommended_action: Option<&'static str>,
    pub fix_hint: &'static str,
}

/// Canonical `B3D-WP-09-69` vocabulary table (3 required condition rows).
pub const DOCTOR_VOCABULARY: [VocabularyEntry; 3] = [
    VocabularyEntry {
        condition_key: "stopped_sealer",
        condition_label: "stopped sealer (probe `absent`)",
        component: "sealer",
        state: HealthState::Unhealthy,
        details: "absent",
        fallbacks_active: &[KILL_GYM_SEAL],
        recommended_action: None,
        fix_hint: "start fforest-sealer under its own OS user (§27.7)",
    },
    VocabularyEntry {
        condition_key: "stale_generated_verbs",
        condition_label: "stale generated verbs (registry edited without regeneration)",
        component: "registries",
        state: HealthState::Unhealthy,
        details: "generated_stale",
        fallbacks_active: &[],
        recommended_action: None,
        fix_hint: "run xtask gen verbs",
    },
    VocabularyEntry {
        condition_key: "duplicate_runtime",
        condition_label: "duplicate runtime (FFOREST-REF-515 SecondRuntimeId)",
        component: "pins",
        state: HealthState::Unhealthy,
        details: "second_runtime_id",
        fallbacks_active: &[],
        recommended_action: None,
        fix_hint: REF_515_FIX_HINT,
    },
];

/// Render [`DOCTOR_VOCABULARY`] into deterministic lines for `BD-308`'s `robot-docs examples`
/// topic so code and documentation share one exact source (`B3D-WP-09-69`).
#[must_use]
pub fn render_vocabulary_examples() -> Vec<String> {
    let mut lines = Vec::with_capacity(DOCTOR_VOCABULARY.len() + 1);
    lines.push("doctor vocabulary map (B3D-WP-09-69):".to_owned());
    for row in &DOCTOR_VOCABULARY {
        let fb = if row.fallbacks_active.is_empty() {
            "-".to_owned()
        } else {
            row.fallbacks_active.join(",")
        };
        let rec = row.recommended_action.unwrap_or("null");
        lines.push(format!(
            "  {} -> component={} state={} details={} fallbacks=[{}] recommended_action={} fix_hint={}",
            row.condition_label,
            row.component,
            row.state.as_str(),
            row.details,
            fb,
            rec,
            row.fix_hint
        ));
    }
    lines
}

/// Failure kinds for fail-closed sealer or separation probes.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ProbeErrorKind {
    Timeout,
    PermissionDenied,
    MalformedFrame,
    SocketUnreachable,
    PeerUidMismatch,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct DoctorRefusalInner {
    code: RefusalCode,
    exit: ExitCode,
    what: String,
    where_: String,
    fix_cmd: Option<CommandRef>,
    fix_hint: String,
}

/// Structured refusal emitted by `doctor` on invalid usage (`FFOREST-REF-110`, exit `2`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DoctorRefusal {
    inner: Box<DoctorRefusalInner>,
}

impl DoctorRefusal {
    #[must_use]
    pub fn code(&self) -> RefusalCode {
        self.inner.code
    }

    #[must_use]
    pub fn exit(&self) -> ExitCode {
        self.inner.exit
    }

    #[must_use]
    pub fn what(&self) -> &str {
        &self.inner.what
    }

    #[must_use]
    pub fn where_(&self) -> &str {
        &self.inner.where_
    }

    #[must_use]
    pub fn fix_cmd(&self) -> Option<&CommandRef> {
        self.inner.fix_cmd.as_ref()
    }

    #[must_use]
    pub fn fix_hint(&self) -> &str {
        &self.inner.fix_hint
    }

    fn unknown_component(given: &str, closest: Option<&str>) -> Self {
        let (fix_cmd, fix_hint) = match closest {
            Some(c) => (
                Some(CommandRef {
                    verb: VerbId("doctor".to_owned()),
                    argv: vec![Arg("--component".to_owned()), Arg(c.to_owned())],
                }),
                format!("unknown doctor component `{given}`; did you mean `doctor --component {c}`?"),
            ),
            None => (
                Some(CommandRef {
                    verb: VerbId("doctor".to_owned()),
                    argv: Vec::new(),
                }),
                format!(
                    "unknown doctor component `{given}`; valid components: {}",
                    COMPONENT_ORDER.join(", ")
                ),
            ),
        };
        Self {
            inner: Box::new(DoctorRefusalInner {
                code: REF_110,
                exit: ExitCode(2),
                what: format!("unknown doctor component `{given}`"),
                where_: "doctor.--component".to_owned(),
                fix_cmd,
                fix_hint,
            }),
        }
    }
}

impl fmt::Display for DoctorRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} (exit {}) at {}: {}",
            self.inner.code, self.inner.exit.0, self.inner.where_, self.inner.what
        )
    }
}

impl std::error::Error for DoctorRefusal {}

/// M2+ authority-separation adapter input (`B3D-WP-12-09`; M1 always absent).
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SeparationInput {
    /// M1 build: no `fforest-authd`, separation is never proven.
    NotBuiltM1,
    /// M2+ `fforest-authd` probe result (fail closed on any `Err`).
    Adapter(Result<SeparationProof, ProbeErrorKind>),
}

/// Evidence from `fforest-authd` separation probe (`B3D-WP-12-09`).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SeparationProof {
    pub proven: bool,
    pub since: ForestTime,
}

/// Real-world admission state (`§28.4`, `B3D-WP-09-70`).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RealWorldStatus {
    /// Default closed (always closed at M1).
    Closed,
    /// Registered trial open (post-M1 with proven separation).
    TrialOpen { since: ForestTime },
}

/// Optional M2+ MCP sidecar admission adapter (`B3D-WP-12-54`).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum McpSidecarStatus {
    NotUnlocked,
    Admitted { since: ForestTime },
    Unhealthy { since: Option<ForestTime> },
}

/// Optional M4+ FA bridge admission state (`B3D-WP-09-70`).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FaBridgeStatus {
    NotUnlocked,
    Admitted { since: ForestTime },
    Unhealthy { since: Option<ForestTime> },
}

/// Verification status of one `MirrorReceipt` (`B3D-WP-09-70`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MirrorReceiptStatus {
    pub verified: bool,
    pub recorded_at: ForestTime,
}

/// Runtime-id and stack-lock admission state for `pins` (`FF-AS-00`, `FFOREST-REF-515`).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PinsStatus {
    Admitted { since: Option<ForestTime> },
    SecondRuntimeId { since: Option<ForestTime> },
    AdmissionFailed { since: Option<ForestTime> },
}

/// Registry parity check input comparing embedded `verbs.toml` digest to on-disk bytes.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RegistriesParityInput {
    pub embedded_verbs_digest: Digest32,
    pub on_disk_verbs_digest: Digest32,
    pub checked_at: Option<ForestTime>,
}

impl RegistriesParityInput {
    /// Compute parity directly from embedded digest and an on-disk `verbs.toml` file (read-only).
    pub fn from_disk(
        embedded_verbs_digest: Digest32,
        verbs_toml_path: &Path,
        checked_at: Option<ForestTime>,
    ) -> Result<Self, String> {
        let bytes = fs::read(verbs_toml_path)
            .map_err(|e| format!("read {}: {e}", verbs_toml_path.display()))?;
        let on_disk_verbs_digest = Digest32(hash_bytes(&bytes).0);
        Ok(Self {
            embedded_verbs_digest,
            on_disk_verbs_digest,
            checked_at,
        })
    }

    #[must_use]
    pub fn in_sync(&self) -> bool {
        self.embedded_verbs_digest == self.on_disk_verbs_digest
    }
}

/// Clock-anchor status over committed cell heads (`B3D-WP-09-70`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ClockAnchorInput {
    pub latest_anchor_at: Option<ForestTime>,
    pub committed_head_times: Vec<ForestTime>,
}

impl ClockAnchorInput {
    #[must_use]
    pub fn has_unanchored_head(&self) -> bool {
        match self.latest_anchor_at {
            Some(anchor_at) => self.committed_head_times.iter().any(|&h| h > anchor_at),
            None => !self.committed_head_times.is_empty(),
        }
    }
}

/// Parsed `FMT-ORALIC-1` rider decision (`docs/delivery/OPEN-SUB-RIDER.md`).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RiderDecision {
    Pending,
    Hold,
    Cleared,
}

impl RiderDecision {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Hold => "hold",
            Self::Cleared => "cleared",
        }
    }
}

/// Parse the `FMT-ORALIC-1` TOML block inside `docs/delivery/OPEN-SUB-RIDER.md` (read-only).
///
/// Fails closed to [`RiderDecision::Pending`] if the block or `decision` field is absent.
#[must_use]
pub fn parse_open_sub_rider(markdown: &str) -> RiderDecision {
    let mut in_toml = false;
    for raw in markdown.lines() {
        let line = raw.trim();
        if line.starts_with("```toml") {
            in_toml = true;
            continue;
        }
        if in_toml && line.starts_with("```") {
            in_toml = false;
            continue;
        }
        if !in_toml {
            continue;
        }
        if let Some(rest) = line.strip_prefix("decision") {
            let trimmed = rest.trim_start();
            if let Some(after_eq) = trimmed.strip_prefix('=') {
                let val = after_eq.trim().trim_matches('"');
                return match val {
                    "Pending" => RiderDecision::Pending,
                    "Hold" => RiderDecision::Hold,
                    "Cleared" => RiderDecision::Cleared,
                    _ => RiderDecision::Pending,
                };
            }
        }
    }
    RiderDecision::Pending
}

/// Read and parse `docs/delivery/OPEN-SUB-RIDER.md` from disk (read-only; defaults to `Pending`).
#[must_use]
pub fn read_open_sub_rider(path: &Path) -> RiderDecision {
    match fs::read_to_string(path) {
        Ok(content) => parse_open_sub_rider(&content),
        Err(_) => RiderDecision::Pending,
    }
}

/// `B3D-WP-04-87` predicate: true while the latest `KILL-GEO-1` [`KillAssessment`] in ledger
/// order has an outcome other than [`EvidenceOutcome::ConfirmedUseful`] and no later re-entry
/// assessment shows `ConfirmedUseful`.
#[must_use]
pub fn kill_geo_1_fallback_active(assessments: &[KillAssessment]) -> bool {
    let latest = assessments
        .iter()
        .rev()
        .find(|ka| ka.kill.0 == KILL_GEO_1);
    match latest {
        None => false,
        Some(ka) => ka.outcome != EvidenceOutcome::ConfirmedUseful,
    }
}

/// Read-only ledger scan extracting `KillAssessment` records in committed journal order from
/// `base` + `cell` without creating or mutating any files (`B3D-WP-04-87`).
pub fn read_kill_assessments_from_ledger(
    base: &Path,
    cell: LedgerCell,
    world: WorldKind,
) -> Result<Vec<KillAssessment>, String> {
    if !base.is_dir() {
        return Ok(Vec::new());
    }
    let journal = CellJournal::open(base, cell, world, StoreOptions::default())
        .map_err(|e| format!("open cell journal read-only: {e}"))?;
    let records = journal
        .records()
        .map_err(|e| format!("read cell journal records: {e}"))?;
    if records.is_empty() {
        return Ok(Vec::new());
    }
    let cas = CasStore::open(base).map_err(|e| format!("open CAS read-only: {e}"))?;
    let mut out = Vec::new();
    for rec in records {
        if let Ok(bytes) = cas.get(rec.body, MAX_KILL_ASSESSMENT_BYTES)
            && let Ok(ka) = canonical::from_bytes::<KillAssessment>(&bytes)
        {
            out.push(ka);
        }
    }
    Ok(out)
}

/// Complete read-only probe inputs for [`execute_doctor`].
#[derive(Clone, Debug)]
pub struct DoctorInputs {
    pub milestone: Milestone,
    pub active_ceiling: CeilingId,
    pub build_digest: BuildDigest,
    pub build_commit_time: Option<ForestTime>,
    pub anchor: AnchorView,
    pub sealer: Result<SealerProbe, ProbeErrorKind>,
    pub separation: SeparationInput,
    pub real: RealWorldStatus,
    pub fa_bridge: FaBridgeStatus,
    pub mcp_sidecar: McpSidecarStatus,
    pub mirrors: Vec<MirrorReceiptStatus>,
    pub pins: PinsStatus,
    pub registries: RegistriesParityInput,
    pub clock_anchor: ClockAnchorInput,
    pub rider: RiderDecision,
    pub kill_assessments: Vec<KillAssessment>,
    pub recommended_action: Option<CommandRef>,
}

/// Request arguments for `fforest doctor --json [--component <c>]`.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct DoctorRequest {
    pub component: Option<String>,
}

/// Compute Levenshtein edit distance between two ASCII strings.
#[must_use]
fn edit_distance(a: &str, b: &str) -> usize {
    let a_bytes = a.as_bytes();
    let b_bytes = b.as_bytes();
    let mut prev: Vec<usize> = (0..=b_bytes.len()).collect();
    let mut curr = vec![0usize; b_bytes.len() + 1];
    for (i, &ca) in a_bytes.iter().enumerate() {
        curr[0] = i + 1;
        for (j, &cb) in b_bytes.iter().enumerate() {
            let cost = usize::from(ca != cb);
            curr[j + 1] = (prev[j + 1] + 1).min(curr[j] + 1).min(prev[j] + cost);
        }
        std::mem::swap(&mut prev, &mut curr);
    }
    prev[b_bytes.len()]
}

fn closest_component_distance_1(given: &str) -> Option<&'static str> {
    COMPONENT_ORDER
        .iter()
        .copied()
        .find(|&cand| edit_distance(given, cand) == 1)
}

fn build_all_components(inputs: &DoctorInputs) -> (Vec<ComponentHealth>, Vec<Fallback>) {
    let mut components = Vec::with_capacity(COMPONENT_ORDER.len());
    let mut fallbacks = Vec::new();

    // 1. sealer (fail closed on any probe error or Absent -> unhealthy/absent + KILL-GYM-SEAL).
    let sealer_health = match &inputs.sealer {
        Ok(probe) if probe.status == SealerStatus::Separated => ComponentHealth {
            component: "sealer".to_owned(),
            state: HealthState::Healthy,
            since: Some(probe.since),
            details: "separated".to_owned(),
        },
        Ok(probe) => {
            fallbacks.push(Fallback {
                kill: KillId(KILL_GYM_SEAL.to_owned()),
                reason: KILL_GYM_SEAL_REASON.to_owned(),
            });
            ComponentHealth {
                component: "sealer".to_owned(),
                state: HealthState::Unhealthy,
                since: Some(probe.since),
                details: "absent".to_owned(),
            }
        }
        Err(_) => {
            fallbacks.push(Fallback {
                kill: KillId(KILL_GYM_SEAL.to_owned()),
                reason: KILL_GYM_SEAL_REASON.to_owned(),
            });
            ComponentHealth {
                component: "sealer".to_owned(),
                state: HealthState::Unhealthy,
                since: None,
                details: "absent".to_owned(),
            }
        }
    };
    components.push(sealer_health);

    // 2. separation (M1 always unhealthy/absent; M2+ healthy iff proven, fail closed).
    let separation_health = match (&inputs.milestone, &inputs.separation) {
        (Milestone::M0 | Milestone::M1, _) | (_, SeparationInput::NotBuiltM1) => ComponentHealth {
            component: "separation".to_owned(),
            state: HealthState::Unhealthy,
            since: None,
            details: "absent".to_owned(),
        },
        (_, SeparationInput::Adapter(Ok(proof))) if proof.proven => ComponentHealth {
            component: "separation".to_owned(),
            state: HealthState::Healthy,
            since: Some(proof.since),
            details: "proven".to_owned(),
        },
        (_, SeparationInput::Adapter(Ok(proof))) => ComponentHealth {
            component: "separation".to_owned(),
            state: HealthState::Unhealthy,
            since: Some(proof.since),
            details: "absent".to_owned(),
        },
        (_, SeparationInput::Adapter(Err(_))) => ComponentHealth {
            component: "separation".to_owned(),
            state: HealthState::Unhealthy,
            since: None,
            details: "absent".to_owned(),
        },
    };
    components.push(separation_health);

    // 3. real (M1 always closed & healthy; §28.4 default closed).
    let real_health = match (&inputs.milestone, inputs.real) {
        (Milestone::M0 | Milestone::M1, _) | (_, RealWorldStatus::Closed) => ComponentHealth {
            component: "real".to_owned(),
            state: HealthState::Healthy,
            since: inputs.build_commit_time,
            details: "closed".to_owned(),
        },
        (_, RealWorldStatus::TrialOpen { since }) => ComponentHealth {
            component: "real".to_owned(),
            state: HealthState::Healthy,
            since: Some(since),
            details: "trial_open".to_owned(),
        },
    };
    components.push(real_health);

    // 4. fa_bridge (healthy/not_unlocked before M4).
    let fa_health = match (&inputs.milestone, inputs.fa_bridge) {
        (Milestone::M0 | Milestone::M1 | Milestone::M2 | Milestone::M3, _)
        | (_, FaBridgeStatus::NotUnlocked) => ComponentHealth {
            component: "fa_bridge".to_owned(),
            state: HealthState::Healthy,
            since: inputs.build_commit_time,
            details: "not_unlocked".to_owned(),
        },
        (_, FaBridgeStatus::Admitted { since }) => ComponentHealth {
            component: "fa_bridge".to_owned(),
            state: HealthState::Healthy,
            since: Some(since),
            details: "admitted".to_owned(),
        },
        (_, FaBridgeStatus::Unhealthy { since }) => ComponentHealth {
            component: "fa_bridge".to_owned(),
            state: HealthState::Unhealthy,
            since,
            details: "absent".to_owned(),
        },
    };
    components.push(fa_health);

    // 5. mcp_sidecar (healthy/not_unlocked before M2; B3D-WP-12-54 admitted from M2).
    let mcp_health = match (&inputs.milestone, inputs.mcp_sidecar) {
        (Milestone::M0 | Milestone::M1, _) | (_, McpSidecarStatus::NotUnlocked) => ComponentHealth {
            component: "mcp_sidecar".to_owned(),
            state: HealthState::Healthy,
            since: inputs.build_commit_time,
            details: "not_unlocked".to_owned(),
        },
        (_, McpSidecarStatus::Admitted { since }) => ComponentHealth {
            component: "mcp_sidecar".to_owned(),
            state: HealthState::Healthy,
            since: Some(since),
            details: "admitted".to_owned(),
        },
        (_, McpSidecarStatus::Unhealthy { since }) => ComponentHealth {
            component: "mcp_sidecar".to_owned(),
            state: HealthState::Unhealthy,
            since,
            details: "absent".to_owned(),
        },
    };
    components.push(mcp_health);

    // 6. mirrors (unhealthy if any MirrorReceipt fails verification, else healthy).
    let any_mirror_failed = inputs.mirrors.iter().any(|m| !m.verified);
    let newest_verified = inputs
        .mirrors
        .iter()
        .filter(|m| m.verified)
        .map(|m| m.recorded_at)
        .max();
    let newest_failed = inputs
        .mirrors
        .iter()
        .filter(|m| !m.verified)
        .map(|m| m.recorded_at)
        .max();
    let mirrors_health = if any_mirror_failed {
        ComponentHealth {
            component: "mirrors".to_owned(),
            state: HealthState::Unhealthy,
            since: newest_failed,
            details: "verification_failed".to_owned(),
        }
    } else {
        ComponentHealth {
            component: "mirrors".to_owned(),
            state: HealthState::Healthy,
            since: newest_verified,
            details: "verified".to_owned(),
        }
    };
    components.push(mirrors_health);

    // 7. pins (FF-AS-00 admission & 515 SecondRuntimeId).
    let pins_health = match inputs.pins {
        PinsStatus::Admitted { since } => ComponentHealth {
            component: "pins".to_owned(),
            state: HealthState::Healthy,
            since,
            details: "admitted".to_owned(),
        },
        PinsStatus::SecondRuntimeId { since } => ComponentHealth {
            component: "pins".to_owned(),
            state: HealthState::Unhealthy,
            since,
            details: "second_runtime_id".to_owned(),
        },
        PinsStatus::AdmissionFailed { since } => ComponentHealth {
            component: "pins".to_owned(),
            state: HealthState::Unhealthy,
            since,
            details: "admission_failed".to_owned(),
        },
    };
    components.push(pins_health);

    // 8. registries (embedded vs on-disk verbs.toml digest parity).
    let registries_health = if inputs.registries.in_sync() {
        ComponentHealth {
            component: "registries".to_owned(),
            state: HealthState::Healthy,
            since: inputs.registries.checked_at,
            details: "in_sync".to_owned(),
        }
    } else {
        ComponentHealth {
            component: "registries".to_owned(),
            state: HealthState::Unhealthy,
            since: inputs.registries.checked_at,
            details: "generated_stale".to_owned(),
        }
    };
    components.push(registries_health);

    // 9. clock_anchor (degraded when any committed head is newer than latest anchor).
    let clock_health = if inputs.clock_anchor.has_unanchored_head() {
        let newest_head = inputs.clock_anchor.committed_head_times.iter().copied().max();
        ComponentHealth {
            component: "clock_anchor".to_owned(),
            state: HealthState::Degraded,
            since: newest_head,
            details: "unanchored_heads".to_owned(),
        }
    } else {
        ComponentHealth {
            component: "clock_anchor".to_owned(),
            state: HealthState::Healthy,
            since: inputs.clock_anchor.latest_anchor_at,
            details: "anchored".to_owned(),
        }
    };
    components.push(clock_health);

    // 10. rider (non-blocking §30.7; always Healthy; since = None per B3 reading).
    components.push(ComponentHealth {
        component: "rider".to_owned(),
        state: HealthState::Healthy,
        since: None,
        details: inputs.rider.as_str().to_owned(),
    });

    // KILL-GEO-1 fallback (B3D-WP-04-87).
    if kill_geo_1_fallback_active(&inputs.kill_assessments) {
        fallbacks.push(Fallback {
            kill: KillId(KILL_GEO_1.to_owned()),
            reason: KILL_GEO_1_REASON.to_owned(),
        });
    }

    (components, fallbacks)
}

/// Execute `fforest doctor --json [--component <c>]` and return one validated `FMT-ENV-1`
/// [`Envelope`] (`Data::Doctor(DoctorReport)`), or [`DoctorRefusal`] `110/2` on invalid component.
///
/// Doctor is strictly read-only, runs unbound (`ViewKind::Unbound`, `effects_real = false`),
/// and exits `0` regardless of component health states (`B3D-WP-09-02`).
pub fn execute_doctor(
    inputs: &DoctorInputs,
    req: &DoctorRequest,
) -> Result<Envelope, DoctorRefusal> {
    if let Some(ref wanted) = req.component
        && !COMPONENT_ORDER.contains(&wanted.as_str())
    {
        let closest = closest_component_distance_1(wanted);
        return Err(DoctorRefusal::unknown_component(wanted, closest));
    }

    let (all_components, fallbacks_active) = build_all_components(inputs);
    let components = match &req.component {
        Some(wanted) => all_components
            .into_iter()
            .filter(|c| c.component == *wanted)
            .collect(),
        None => all_components,
    };

    let report = DoctorReport {
        components,
        recommended_action: inputs.recommended_action.clone(),
    };
    let world = WorldView::m1(ViewKind::Unbound, None, None, None);
    let epistemic = Epistemic::empty_data(inputs.active_ceiling.clone());
    let mut env = Envelope::ok(
        VerbId("doctor".to_owned()),
        SchemaId("doctor".to_owned()),
        world,
        inputs.anchor.clone(),
        Data::Doctor(report),
        epistemic,
    );
    env.status = Status::Ok;
    env.exit = ExitCode(0);
    env.fallbacks_active = fallbacks_active;
    Ok(env)
}

/// Produce an unanchored deterministic [`AnchorView`] helper for doctor fixtures & probes.
#[must_use]
pub fn static_doctor_anchor(
    as_of: ForestTime,
    build: BuildDigest,
    data_hash: Digest32,
) -> AnchorView {
    AnchorView {
        as_of,
        build,
        cells: Anchor::new(Vec::new()).expect("empty anchor"),
        data_hash,
        freshness: AnchorView::compute_freshness(&[]),
        stale_parents: Vec::new(),
    }
}

/// Minimal `VerbTable` covering `doctor` for `FMT-ENV-1` envelope validation.
#[must_use]
pub fn doctor_verb_table() -> VerbTable {
    VerbTable::new(
        vec![VerbSpec {
            name: VerbId("doctor".to_owned()),
            milestone: Milestone::M1,
            kind: VerbKind::Read,
            args: vec![ArgName("--component".to_owned())],
        }],
        Milestone::M1,
    )
    .expect("doctor verb table")
}

#[cfg(test)]
mod tests {
    use super::*;
    use fforest_core::canonical::Value;
    use fforest_core::ids::{CELL_CLAIM, FamilyDigest, HostId, TruthCommitment, WorldId};
    use fforest_core::time::{TimeBounds, TimeEvidence, TimeSource};
    use fforest_gym::arena::probe::evaluate_predicates;
    use fforest_ledger::ledger::store::StorageModel;
    use fforest_ledger::ledger::{LedgerRecord, RecordKind};
    use std::collections::BTreeMap;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU64, Ordering};

    static NEXT_TMP: AtomicU64 = AtomicU64::new(1);

    fn temp_dir(tag: &str) -> PathBuf {
        let n = NEXT_TMP.fetch_add(1, Ordering::Relaxed);
        let dir = PathBuf::from("target/doctor_test_work").join(format!(
            "fforest_doctor_test_{}_{}_{}",
            tag,
            std::process::id(),
            n
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("mkdir temp");
        dir
    }

    fn writable_options() -> StoreOptions {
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

    fn t(sec: i64) -> ForestTime {
        ForestTime::from_micros(sec * 1_000_000)
    }

    fn separated_probe(since: ForestTime) -> SealerProbe {
        evaluate_predicates(since, true, true, true, true, true)
    }

    fn absent_probe(since: ForestTime) -> SealerProbe {
        evaluate_predicates(since, true, true, false, true, false)
    }

    fn healthy_m1_inputs() -> DoctorInputs {
        let build = BuildDigest(Digest32([0x11; 32]));
        let verbs_digest = Digest32([0x22; 32]);
        DoctorInputs {
            milestone: Milestone::M1,
            active_ceiling: CeilingId("M1".to_owned()),
            build_digest: build,
            build_commit_time: Some(t(1_700_000_000)),
            anchor: static_doctor_anchor(t(1_767_225_600), build, Digest32([0x33; 32])),
            sealer: Ok(separated_probe(t(1_767_220_000))),
            separation: SeparationInput::NotBuiltM1,
            real: RealWorldStatus::Closed,
            fa_bridge: FaBridgeStatus::NotUnlocked,
            mcp_sidecar: McpSidecarStatus::NotUnlocked,
            mirrors: vec![
                MirrorReceiptStatus {
                    verified: true,
                    recorded_at: t(1_767_210_000),
                },
                MirrorReceiptStatus {
                    verified: true,
                    recorded_at: t(1_767_215_000),
                },
            ],
            pins: PinsStatus::Admitted {
                since: Some(t(1_767_200_000)),
            },
            registries: RegistriesParityInput {
                embedded_verbs_digest: verbs_digest,
                on_disk_verbs_digest: verbs_digest,
                checked_at: Some(t(1_767_225_000)),
            },
            clock_anchor: ClockAnchorInput {
                latest_anchor_at: Some(t(1_767_225_000)),
                committed_head_times: vec![t(1_767_220_000), t(1_767_225_000)],
            },
            rider: RiderDecision::Pending,
            kill_assessments: Vec::new(),
            recommended_action: None,
        }
    }

    fn extract_doctor(env: &Envelope) -> &DoctorReport {
        match &env.data {
            Data::Doctor(r) => r,
            other => panic!("expected Data::Doctor, got {other:?}"),
        }
    }

    fn ka(kill: &str, outcome: EvidenceOutcome) -> KillAssessment {
        KillAssessment {
            kill: KillId(kill.to_owned()),
            outcome,
            support: Digest32([0x44; 32]),
            material_band: None,
            additional_evidence_cost: None,
            research_option_value: None,
            disposition: Digest32([0x55; 32]),
            reentry: None,
        }
    }

    #[test]
    fn all_components_in_order() {
        let env = execute_doctor(&healthy_m1_inputs(), &DoctorRequest::default()).expect("doctor");
        let line = env.to_json_line().expect("json");
        assert!(crate::envelope::validate(line.as_bytes(), &doctor_verb_table()).is_ok());
        let rep = extract_doctor(&env);
        let names: Vec<&str> = rep.components.iter().map(|c| c.component.as_str()).collect();
        assert_eq!(names, COMPONENT_ORDER.to_vec());
    }

    #[test]
    fn sealer_separated_healthy() {
        let env = execute_doctor(&healthy_m1_inputs(), &DoctorRequest::default()).expect("doctor");
        let rep = extract_doctor(&env);
        let sealer = &rep.components[0];
        assert_eq!(sealer.component, "sealer");
        assert_eq!(sealer.state, HealthState::Healthy);
        assert_eq!(sealer.details, "separated");
        assert!(env.fallbacks_active.is_empty());
    }

    #[test]
    fn sealer_stopped_absent_unhealthy() {
        let mut inp = healthy_m1_inputs();
        inp.sealer = Ok(absent_probe(t(1_767_221_000)));
        let env = execute_doctor(&inp, &DoctorRequest::default()).expect("doctor");
        assert_eq!(env.exit, ExitCode(0));
        let rep = extract_doctor(&env);
        let sealer = &rep.components[0];
        assert_eq!(sealer.state, HealthState::Unhealthy);
        assert_eq!(sealer.details, "absent");
        assert_eq!(env.fallbacks_active.len(), 1);
        assert_eq!(env.fallbacks_active[0].kill.0, KILL_GYM_SEAL);
        assert_eq!(rep.recommended_action, None);
    }

    #[test]
    fn no_host_separation_absent_real_closed() {
        let env = execute_doctor(&healthy_m1_inputs(), &DoctorRequest::default()).expect("doctor");
        let rep = extract_doctor(&env);
        let sep = rep.components.iter().find(|c| c.component == "separation").expect("sep");
        let real = rep.components.iter().find(|c| c.component == "real").expect("real");
        assert_eq!(sep.state, HealthState::Unhealthy);
        assert_eq!(sep.details, "absent");
        assert_eq!(real.state, HealthState::Healthy);
        assert_eq!(real.details, "closed");
    }

    #[test]
    fn payload_is_doctor_report() {
        let env = execute_doctor(&healthy_m1_inputs(), &DoctorRequest::default()).expect("doctor");
        let line = env.to_json_line().expect("json");
        assert!(crate::envelope::validate(line.as_bytes(), &doctor_verb_table()).is_ok());
        let val = crate::envelope::parse_envelope_json(&line).expect("decode");
        let doctor_obj = val
            .get("data")
            .and_then(|d| d.get("doctor"))
            .expect("data.doctor");
        let comps = doctor_obj
            .get("components")
            .and_then(Value::as_array)
            .expect("components array");
        assert_eq!(comps.len(), 10);
        for c in comps {
            let keys: Vec<&str> = c
                .as_object()
                .expect("component obj")
                .iter()
                .map(|(k, _)| k.as_str())
                .collect();
            assert_eq!(keys, vec!["component", "details", "since", "state"]);
        }
    }

    #[test]
    fn since_from_evidence() {
        let inp = healthy_m1_inputs();
        let env = execute_doctor(&inp, &DoctorRequest::default()).expect("doctor");
        let rep = extract_doctor(&env);
        let by_name: BTreeMap<&str, &ComponentHealth> = rep
            .components
            .iter()
            .map(|c| (c.component.as_str(), c))
            .collect();
        assert_eq!(by_name["sealer"].since, Some(t(1_767_220_000)));
        assert_eq!(by_name["mirrors"].since, Some(t(1_767_215_000)));
        assert_eq!(by_name["real"].since, Some(t(1_700_000_000)));
        assert_eq!(by_name["fa_bridge"].since, Some(t(1_700_000_000)));
        assert_eq!(by_name["mcp_sidecar"].since, Some(t(1_700_000_000)));
        assert_eq!(by_name["separation"].since, None);
        assert_eq!(by_name["rider"].since, None);
    }

    #[test]
    fn mirrors_unverified_receipt_unhealthy() {
        let mut inp = healthy_m1_inputs();
        inp.mirrors.push(MirrorReceiptStatus {
            verified: false,
            recorded_at: t(1_767_219_000),
        });
        let env = execute_doctor(&inp, &DoctorRequest::default()).expect("doctor");
        let rep = extract_doctor(&env);
        let mirrors = rep.components.iter().find(|c| c.component == "mirrors").expect("mirrors");
        assert_eq!(mirrors.state, HealthState::Unhealthy);
        assert_eq!(mirrors.since, Some(t(1_767_219_000)));

        let ok_env = execute_doctor(&healthy_m1_inputs(), &DoctorRequest::default()).expect("ok");
        let ok_mirrors = extract_doctor(&ok_env)
            .components
            .iter()
            .find(|c| c.component == "mirrors")
            .expect("mirrors");
        assert_eq!(ok_mirrors.state, HealthState::Healthy);
    }

    #[test]
    fn registries_digest_mismatch_unhealthy() {
        let mut inp = healthy_m1_inputs();
        inp.registries.on_disk_verbs_digest = Digest32([0x99; 32]);
        let env = execute_doctor(&inp, &DoctorRequest::default()).expect("doctor");
        let rep = extract_doctor(&env);
        let reg = rep
            .components
            .iter()
            .find(|c| c.component == "registries")
            .expect("registries");
        assert_eq!(reg.state, HealthState::Unhealthy);
        assert_eq!(reg.details, "generated_stale");
    }

    #[test]
    fn clock_anchor_unanchored_head_degraded() {
        let mut inp = healthy_m1_inputs();
        inp.clock_anchor.committed_head_times.push(t(1_767_226_000));
        let env = execute_doctor(&inp, &DoctorRequest::default()).expect("doctor");
        let rep = extract_doctor(&env);
        let clk = rep
            .components
            .iter()
            .find(|c| c.component == "clock_anchor")
            .expect("clock_anchor");
        assert_eq!(clk.state, HealthState::Degraded);
        assert_eq!(clk.details, "unanchored_heads");

        let ok_env = execute_doctor(&healthy_m1_inputs(), &DoctorRequest::default()).expect("ok");
        let ok_clk = extract_doctor(&ok_env)
            .components
            .iter()
            .find(|c| c.component == "clock_anchor")
            .expect("clock_anchor");
        assert_eq!(ok_clk.state, HealthState::Healthy);
    }

    #[test]
    fn kill_geo_1_fallback_listed() {
        // 1. None -> empty
        let base_env = execute_doctor(&healthy_m1_inputs(), &DoctorRequest::default()).expect("ok");
        assert!(base_env.fallbacks_active.is_empty());

        // 2. InsufficientEvidence -> listed with exact B3D-WP-04-87 reason text
        let mut inp = healthy_m1_inputs();
        inp.kill_assessments = vec![ka(KILL_GEO_1, EvidenceOutcome::InsufficientEvidence)];
        let env = execute_doctor(&inp, &DoctorRequest::default()).expect("doctor");
        assert_eq!(
            env.fallbacks_active,
            vec![Fallback {
                kill: KillId(KILL_GEO_1.to_owned()),
                reason: KILL_GEO_1_REASON.to_owned(),
            }]
        );

        // 3. Adding a later re-entry ConfirmedUseful clears the fallback
        inp.kill_assessments
            .push(ka(KILL_GEO_1, EvidenceOutcome::ConfirmedUseful));
        let cleared = execute_doctor(&inp, &DoctorRequest::default()).expect("cleared");
        assert!(cleared.fallbacks_active.is_empty());

        // 4. Real on-disk CellJournal + CasStore read-only scan
        let dir = temp_dir("kill_geo_1_ledger");
        let world = WorldKind::Sim {
            world: WorldId(Digest32([0x77; 32])),
            truth: TruthCommitment::new(
                FamilyDigest(Digest32([0x10; 32])),
                Digest32([0x20; 32]),
                Vec::new(),
                HostId("sealer-test".to_owned()),
            )
            .expect("truth"),
        };
        let mut cas = CasStore::open(&dir).expect("cas");
        let ka_bytes = canonical::to_bytes(&ka(KILL_GEO_1, EvidenceOutcome::InsufficientEvidence))
            .expect("p8");
        let body = cas.put(&ka_bytes[..]).expect("put").root;
        let mut journal =
            CellJournal::open(&dir, CELL_CLAIM, world.clone(), writable_options()).expect("j");
        let genesis = journal.genesis().expect("genesis");
        let rec = LedgerRecord {
            cell: CELL_CLAIM,
            epoch: 1,
            seq: 1,
            prev: genesis.digest(),
            body,
            cites: Vec::new(),
            kind: RecordKind::Custom(1),
            author: None,
            recorded: TimeBounds::new(
                t(1_767_220_000),
                t(1_767_220_000),
                TimeEvidence {
                    source: TimeSource::Mirror,
                    receipt: None,
                },
            )
            .expect("tb"),
        };
        let empty_anchor = Anchor::new(Vec::new()).expect("anchor");
        journal
            .append(genesis.expected(), &empty_anchor, &[rec], |_| Ok(()))
            .expect("append");
        let read_back =
            read_kill_assessments_from_ledger(&dir, CELL_CLAIM, world).expect("read back");
        assert!(kill_geo_1_fallback_active(&read_back));
        let _ = fs::remove_dir_all(&dir);
    }

    fn snapshot_tree(root: &Path) -> BTreeMap<PathBuf, [u8; 32]> {
        fn walk(base: &Path, cur: &Path, out: &mut BTreeMap<PathBuf, [u8; 32]>) {
            let mut entries: Vec<PathBuf> = fs::read_dir(cur)
                .expect("read_dir")
                .map(|e| e.expect("entry").path())
                .collect();
            entries.sort();
            for p in entries {
                let rel = p.strip_prefix(base).expect("strip").to_path_buf();
                if p.is_dir() {
                    out.insert(rel, [0u8; 32]);
                    walk(base, &p, out);
                } else {
                    let data = fs::read(&p).expect("read file");
                    out.insert(rel, hash_bytes(&data).0);
                }
            }
        }
        let mut map = BTreeMap::new();
        walk(root, root, &mut map);
        map
    }

    #[test]
    fn doctor_writes_nothing() {
        let dir = temp_dir("writes_nothing");
        let world = WorldKind::Sim {
            world: WorldId(Digest32([0x88; 32])),
            truth: TruthCommitment::new(
                FamilyDigest(Digest32([0x10; 32])),
                Digest32([0x20; 32]),
                Vec::new(),
                HostId("sealer-test".to_owned()),
            )
            .expect("truth"),
        };
        let verbs_path = dir.join("verbs.toml");
        fs::write(&verbs_path, b"version = 1\n").expect("write verbs");
        let rider_path = dir.join("OPEN-SUB-RIDER.md");
        fs::write(&rider_path, "```toml\ndecision = \"Pending\"\n```\n").expect("write rider");
        let mut cas = CasStore::open(&dir).expect("cas");
        let ka_bytes = canonical::to_bytes(&ka(KILL_GEO_1, EvidenceOutcome::InsufficientEvidence))
            .expect("p8");
        let body = cas.put(&ka_bytes[..]).expect("put").root;
        let mut journal =
            CellJournal::open(&dir, CELL_CLAIM, world.clone(), writable_options()).expect("j");
        let genesis = journal.genesis().expect("genesis");
        let rec = LedgerRecord {
            cell: CELL_CLAIM,
            epoch: 1,
            seq: 1,
            prev: genesis.digest(),
            body,
            cites: Vec::new(),
            kind: RecordKind::Custom(1),
            author: None,
            recorded: TimeBounds::new(
                t(1_767_220_000),
                t(1_767_220_000),
                TimeEvidence {
                    source: TimeSource::Mirror,
                    receipt: None,
                },
            )
            .expect("tb"),
        };
        let empty_anchor = Anchor::new(Vec::new()).expect("anchor");
        journal
            .append(genesis.expected(), &empty_anchor, &[rec], |_| Ok(()))
            .expect("append");

        let before = snapshot_tree(&dir);
        let embedded = Digest32(hash_bytes(b"version = 1\n").0);
        let mut inp = healthy_m1_inputs();
        inp.registries = RegistriesParityInput::from_disk(embedded, &verbs_path, Some(t(1_767_225_000)))
            .expect("parity");
        inp.rider = read_open_sub_rider(&rider_path);
        inp.kill_assessments =
            read_kill_assessments_from_ledger(&dir, CELL_CLAIM, world).expect("read");
        let env = execute_doctor(&inp, &DoctorRequest::default()).expect("doctor");
        assert_eq!(env.exit, ExitCode(0));
        let after = snapshot_tree(&dir);
        assert_eq!(before, after, "doctor must not write any files or mutate heads");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn rows_values_decided() {
        assert_eq!(DOCTOR_ROW.name, "doctor");
        assert_eq!(DOCTOR_ROW.cluster, "doctor");
        assert_eq!(DOCTOR_ROW.milestone, Milestone::M1);
        assert!(DOCTOR_ROW.aliases.is_empty());
        assert_eq!(DOCTOR_ROW.kind, VerbKind::Read);
        assert_eq!(DOCTOR_ROW.action_class, "");
        assert!(DOCTOR_ROW.worlds.is_empty());
        assert!(DOCTOR_ROW.runs_as.is_empty());
        assert!(DOCTOR_ROW.caveats.is_empty());
        const {
            assert!(!DOCTOR_ROW.pagination_supported);
            assert!(!DOCTOR_ROW.batch_stdin_supported);
            assert!(!DOCTOR_ROW.confirm_digest_required);
        }
        assert_eq!(DOCTOR_ROW.latency_class, "bounded_sync");
        assert_eq!(DOCTOR_ROW.default_timeout_s, 30);
        assert_eq!(DOCTOR_ROW.idempotency, "none (read)");
        assert_eq!(DOCTOR_ROW.dry_run, "n/a");
        assert_eq!(DOCTOR_ROW.input_schema, "doctor");
        assert_eq!(DOCTOR_ROW.output_schema, "doctor");
        assert_eq!(DOCTOR_ROW.args, &["--component"]);
        assert_eq!(DOCTOR_ROW.refusals, &["FFOREST-REF-110"]);
        assert_eq!(DOCTOR_ROW.exits, &[0, 2]);
        assert_eq!(DOCTOR_ROW.mcp_profile, "core");
    }

    #[test]
    fn rider_open_default() {
        for (raw, want) in [
            ("```toml\ndecision = \"Pending\"\n```\n", "pending"),
            ("```toml\ndecision = \"Hold\"\n```\n", "hold"),
            ("```toml\ndecision = \"Cleared\"\n```\n", "cleared"),
        ] {
            let mut inp = healthy_m1_inputs();
            inp.rider = parse_open_sub_rider(raw);
            let env = execute_doctor(&inp, &DoctorRequest::default()).expect("doctor");
            assert_eq!(env.exit, ExitCode(0));
            let rider = extract_doctor(&env)
                .components
                .iter()
                .find(|c| c.component == "rider")
                .expect("rider");
            assert_eq!(rider.state, HealthState::Healthy);
            assert_eq!(rider.since, None);
            assert_eq!(rider.details, want);
        }
    }

    #[test]
    fn component_filter() {
        let inp = healthy_m1_inputs();
        let env = execute_doctor(
            &inp,
            &DoctorRequest {
                component: Some("pins".to_owned()),
            },
        )
        .expect("pins");
        let rep = extract_doctor(&env);
        assert_eq!(rep.components.len(), 1);
        assert_eq!(rep.components[0].component, "pins");

        let err = execute_doctor(
            &inp,
            &DoctorRequest {
                component: Some("pinz".to_owned()),
            },
        )
        .expect_err("pinz must refuse");
        assert_eq!(err.code(), REF_110);
        assert_eq!(err.exit(), ExitCode(2));
        let fix = err.fix_cmd().expect("fix_cmd");
        assert_eq!(fix.verb.0, "doctor");
        assert_eq!(
            fix.argv,
            vec![Arg("--component".to_owned()), Arg("pins".to_owned())]
        );
    }

    fn assert_matches_vocab(env: &Envelope, row: &VocabularyEntry) {
        assert_eq!(env.exit, ExitCode(0));
        let rep = extract_doctor(env);
        let comp = rep
            .components
            .iter()
            .find(|c| c.component == row.component)
            .expect("component");
        assert_eq!(comp.state, row.state);
        assert_eq!(comp.details, row.details);
        let fb_kills: Vec<&str> = env
            .fallbacks_active
            .iter()
            .map(|f| f.kill.0.as_str())
            .collect();
        assert_eq!(fb_kills, row.fallbacks_active.to_vec());
        assert_eq!(rep.recommended_action, None);
    }

    #[test]
    fn vocabulary_map_stopped_sealer() {
        let mut inp = healthy_m1_inputs();
        inp.sealer = Err(ProbeErrorKind::SocketUnreachable);
        let env = execute_doctor(&inp, &DoctorRequest::default()).expect("doctor");
        assert_matches_vocab(&env, &DOCTOR_VOCABULARY[0]);
    }

    #[test]
    fn vocabulary_map_stale_generated_verbs() {
        let mut inp = healthy_m1_inputs();
        inp.registries.on_disk_verbs_digest = Digest32([0xfe; 32]);
        let env = execute_doctor(&inp, &DoctorRequest::default()).expect("doctor");
        assert_matches_vocab(&env, &DOCTOR_VOCABULARY[1]);
    }

    #[test]
    fn vocabulary_map_duplicate_runtime() {
        let mut inp = healthy_m1_inputs();
        inp.pins = PinsStatus::SecondRuntimeId {
            since: Some(t(1_767_224_000)),
        };
        let env = execute_doctor(&inp, &DoctorRequest::default()).expect("doctor");
        assert_matches_vocab(&env, &DOCTOR_VOCABULARY[2]);
    }

    #[test]
    fn vocabulary_rendered_in_examples() {
        let rendered = render_vocabulary_examples().join("\n");
        for row in &DOCTOR_VOCABULARY {
            assert!(
                rendered.contains(row.fix_hint),
                "missing fix_hint `{}` in rendered examples",
                row.fix_hint
            );
            assert!(rendered.contains(row.component));
            assert!(rendered.contains(row.details));
        }
    }

    #[test]
    fn unhealthy_mcp_and_fa_absent_at_m1() {
        let mut inp = healthy_m1_inputs();
        inp.mcp_sidecar = McpSidecarStatus::Unhealthy { since: None };
        inp.fa_bridge = FaBridgeStatus::Unhealthy { since: None };
        let env = execute_doctor(&inp, &DoctorRequest::default()).expect("doctor");
        let rep = extract_doctor(&env);
        let fa = rep.components.iter().find(|c| c.component == "fa_bridge").expect("fa");
        let mcp = rep.components.iter().find(|c| c.component == "mcp_sidecar").expect("mcp");
        assert_eq!(fa.state, HealthState::Healthy);
        assert_eq!(fa.details, "not_unlocked");
        assert_eq!(mcp.state, HealthState::Healthy);
        assert_eq!(mcp.details, "not_unlocked");
    }

    // --- Property and metamorphic tests ---

    #[test]
    fn prop_sealer_fail_closed_over_error_kinds() {
        let kinds = [
            ProbeErrorKind::Timeout,
            ProbeErrorKind::PermissionDenied,
            ProbeErrorKind::MalformedFrame,
            ProbeErrorKind::SocketUnreachable,
            ProbeErrorKind::PeerUidMismatch,
        ];
        for err in kinds {
            let mut inp = healthy_m1_inputs();
            inp.sealer = Err(err);
            let env = execute_doctor(&inp, &DoctorRequest::default()).expect("doctor");
            let sealer = &extract_doctor(&env).components[0];
            assert_ne!(sealer.state, HealthState::Healthy, "failed open on {err:?}");
            assert_eq!(sealer.details, "absent");
            assert!(env.fallbacks_active.iter().any(|f| f.kill.0 == KILL_GYM_SEAL));
        }
    }

    #[test]
    fn prop_filter_consistency_metamorphic() {
        let mut inp = healthy_m1_inputs();
        inp.clock_anchor.committed_head_times.push(t(1_767_230_000));
        inp.kill_assessments = vec![ka(KILL_GEO_1, EvidenceOutcome::InsufficientEvidence)];
        let full = execute_doctor(&inp, &DoctorRequest::default()).expect("full");
        let full_rep = extract_doctor(&full);
        for c in COMPONENT_ORDER {
            let filtered = execute_doctor(
                &inp,
                &DoctorRequest {
                    component: Some(c.to_owned()),
                },
            )
            .expect("filtered");
            let f_rep = extract_doctor(&filtered);
            assert_eq!(f_rep.components.len(), 1);
            let expected = full_rep
                .components
                .iter()
                .find(|x| x.component == c)
                .expect("present in full");
            assert_eq!(&f_rep.components[0], expected);
            assert_eq!(filtered.fallbacks_active, full.fallbacks_active);
        }
    }

    #[test]
    fn prop_determinism_20_runs() {
        let inp = healthy_m1_inputs();
        let baseline = execute_doctor(&inp, &DoctorRequest::default())
            .expect("base")
            .to_json_line()
            .expect("json");
        for _ in 0..20 {
            let line = execute_doctor(&inp, &DoctorRequest::default())
                .expect("run")
                .to_json_line()
                .expect("json");
            assert_eq!(line, baseline);
        }
    }
}
