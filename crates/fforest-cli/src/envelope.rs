//! `FMT-ENV-1` envelope with compile-time constant `false` [`NoClaimFlags`], claim-only `Data`
//! (`INV-ENV-2`), composed [`Epistemic`] (`EpistemicFold + DataLaneProvenance`), exact 21-key
//! declaration-order serializer, `Page`/`Cursor`/`Omitted`, `CeilingGuard`, `wrap_p8`, and
//! `GATE-ENV-01` validator (`§11.4`, `§29.6`, `BD-303`, `B3D-WP-09-01`, `B3D-WP-09-03`,
//! `B3D-WP-09-04`, `B3D-WP-09-20`, `B3D-WP-09-30`, `B3D-WP-09-35`, `B3D-WP-09-60`,
//! `B3D-WP-09-72`).
//!
//! Pure U-layer codec and validator (`BitwisePortable`, zero `HashMap` iteration).

pub use fforest_claim::envelope_summary::{
    CalibKind, CeilingId, DISCLAIMER, EpistemicFold, FLAG_KEYS, FamilyKind, NoClaimFlags,
    NonDecisionReason, QuarantinedFlagViolation, UuKind, check_received_flags,
    check_received_flags_quarantined,
};
use fforest_claim::claim::state::{AbsenceClass, KnowledgeState};
use fforest_claim::claim::{Claim, ClaimCard};
use fforest_claim::uu::UuTerm;
use fforest_core::authz::m1_subset::{EffectStateView, MandateView, PlanInvalidated};
use fforest_core::canonical::{self, Canonical, Value};
use fforest_core::data_contract::DataLaneProvenance;
use fforest_core::ids::{
    Anchor, BuildDigest, BuildId, CampaignId, CertRef, ClaimId, CodeId, Digest32, JobId,
    KillId, ReceiptRef, SchemaId, SectionId, SemVer, TenantId, TypedId, VerbId, WorldId,
};
use fforest_core::refusal::{
    ArgName, CommandRef, ExitCode, IdPrefix, InputNeed, REF_110, REF_233, Refusal, RefusalCode,
    RefusalRow, StaleRef, VerbTable, row as lookup_refusal_row,
};
use fforest_core::time::ForestTime;
use fforest_core::units::{Color, EvidenceClass, Ratio};
use fforest_landbase::LandbaseSummary;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

/// Current `FMT-ENV-1` envelope format version (§29.6).
pub const ENVELOPE_VERSION: u16 = 1;

/// Current `FMT-ENV-1` contract semantic version (§29.6: `"1.0.0"`).
pub const CONTRACT_VERSION: SemVer = SemVer {
    major: 1,
    minor: 0,
    patch: 0,
};

/// Exact 21 top-level keys of `FMT-ENV-1` in struct declaration order (§11.4, §29.6).
pub const FMT_ENV_1_KEYS: [&str; 21] = [
    "v",
    "contract_version",
    "event",
    "verb",
    "status",
    "exit",
    "world",
    "mandate",
    "anchor",
    "data",
    "pagination",
    "certificate",
    "fallbacks_active",
    "epistemic",
    "flags",
    "effect_state",
    "refusal",
    "warnings",
    "next_actions",
    "receipts",
    "x-fforest-untrusted",
];

/// Exact 6 keys of `epistemic.provenance` in §33.4 / §29.6 declaration order.
pub const PROVENANCE_KEYS: [&str; 6] = [
    "synthetic",
    "mvc_tier",
    "license_ceiling",
    "confidentiality_join",
    "notice_digest",
    "coverage_gaps",
];

/// Domain-separation context for `Cursor` digests (`B3D-WP-09-03`).
pub const FMT_ENV_CURSOR_DOMAIN: &str = "FMT-ENV-1/cursor";

/// Structural integer field names explicitly exempted from `INV-ENV-2` bare-number bans (`B3D-WP-09-60`).
const STRUCTURAL_INT_FIELDS: &[&str] = &[
    "total",
    "returned",
    "budget_bytes",
    "bytes_used",
    "bytes",
    "value",
    "eta_s",
    "exits",
    "exit",
    "terrain",
    "openings",
    "topology",
    "year",
    "vintage_year",
    "vintages",
    "count",
    "limit",
    "mantissa",
    "scale",
    "unit",
    "at",
    "retry_after_s",
    "alt_exits",
    "as_of",
    "seq",
    "since",
];

/// Composed §11.4 `Epistemic` = `EpistemicFold` + `DataLaneProvenance` (`B3D-WP-01b-11`, `B3D-WP-09-01`).
#[derive(Clone, Debug, PartialEq)]
pub struct Epistemic {
    pub decision_grade: bool,
    pub active_claim_ceiling: CeilingId,
    pub non_decision_reasons: Vec<NonDecisionReason>,
    pub weakest_class: EvidenceClass,
    pub weakest_color: Option<Color>,
    pub states: Vec<KnowledgeState>,
    pub uu: Vec<UuKind>,
    pub calibration: Vec<CalibKind>,
    pub families: Vec<FamilyKind>,
    pub absence: Vec<AbsenceClass>,
    pub provenance: DataLaneProvenance,
}

impl Epistemic {
    /// Compose verbatim from `EpistemicFold` and `DataLaneProvenance` without recomputing
    /// `decision_grade` or `non_decision_reasons` (`B3D-WP-01b-11`).
    pub fn compose(fold: EpistemicFold, provenance: DataLaneProvenance) -> Self {
        Self {
            decision_grade: fold.decision_grade,
            active_claim_ceiling: fold.active_claim_ceiling,
            non_decision_reasons: fold.non_decision_reasons,
            weakest_class: fold.weakest_class,
            weakest_color: fold.weakest_color,
            states: fold.states,
            uu: fold.uu,
            calibration: fold.calibration,
            families: fold.families,
            absence: fold.absence,
            provenance,
        }
    }

    /// Canonical empty-data epistemic summary (`B3D-WP-01b-12`).
    pub fn empty_data(active_ceiling: CeilingId) -> Self {
        Self {
            decision_grade: false,
            active_claim_ceiling: active_ceiling,
            non_decision_reasons: vec![NonDecisionReason::EmptyData],
            weakest_class: EvidenceClass::Assertion,
            weakest_color: None,
            states: vec![],
            uu: vec![],
            calibration: vec![],
            families: vec![],
            absence: vec![],
            provenance: DataLaneProvenance::empty(),
        }
    }
}

/// World view kind in `FMT-ENV-1` (snake_case).
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum ViewKind {
    Sim,
    Replay,
    Shadow,
    Real,
    Unbound,
}

impl ViewKind {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Sim => "sim",
            Self::Replay => "replay",
            Self::Shadow => "shadow",
            Self::Real => "real",
            Self::Unbound => "unbound",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "sim" => Some(Self::Sim),
            "replay" => Some(Self::Replay),
            "shadow" => Some(Self::Shadow),
            "real" => Some(Self::Real),
            "unbound" => Some(Self::Unbound),
            _ => None,
        }
    }
}

/// World binding view inside `FMT-ENV-1` (§11.4).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WorldView {
    pub kind: ViewKind,
    pub instance: Option<WorldId>,
    pub tenant: Option<TenantId>,
    pub campaign: Option<CampaignId>,
    pub effects_real: bool,
}

impl WorldView {
    /// M1 constructor enforcing `effects_real = false` across all world kinds (§28 default closed).
    pub fn m1(
        kind: ViewKind,
        instance: Option<WorldId>,
        tenant: Option<TenantId>,
        campaign: Option<CampaignId>,
    ) -> Self {
        Self {
            kind,
            instance,
            tenant,
            campaign,
            effects_real: false,
        }
    }

    /// Build an M1 `WorldView` (`effects_real = false`) from a S0 [`fforest_core::ids::WorldKind`].
    pub fn from_kind(world: &fforest_core::ids::WorldKind) -> Self {
        match world {
            fforest_core::ids::WorldKind::Sim { world, .. } => {
                Self::m1(ViewKind::Sim, Some(*world), None, None)
            }
            fforest_core::ids::WorldKind::Replay { .. } => {
                Self::m1(ViewKind::Replay, None, None, None)
            }
            fforest_core::ids::WorldKind::Shadow { tenant } => {
                Self::m1(ViewKind::Shadow, None, Some(tenant.clone()), None)
            }
            fforest_core::ids::WorldKind::Real { tenant } => {
                Self::m1(ViewKind::Real, None, Some(tenant.clone()), None)
            }
        }
    }
}

/// Envelope execution status (snake_case).
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum Status {
    Ok,
    Degraded,
    Refused,
}

impl Status {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Ok => "ok",
            Self::Degraded => "degraded",
            Self::Refused => "refused",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "ok" => Some(Self::Ok),
            "degraded" => Some(Self::Degraded),
            "refused" => Some(Self::Refused),
            _ => None,
        }
    }
}

/// Anchor view inside `FMT-ENV-1` (§11.4).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AnchorView {
    pub as_of: ForestTime,
    pub build: BuildDigest,
    pub cells: Anchor,
    pub data_hash: Digest32,
    pub freshness: String,
    pub stale_parents: Vec<StaleRef>,
}

impl AnchorView {
    pub fn compute_freshness(stale_parents: &[StaleRef]) -> String {
        if stale_parents.is_empty() {
            "current".to_owned()
        } else {
            "stale".to_owned()
        }
    }
}

/// Active fallback notice (§11.4).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Fallback {
    pub kill: KillId,
    pub reason: String,
}

/// Fixed sanitized warning (§11.4; never imported bytes).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Warning {
    pub code: CodeId,
    pub message: String,
}

/// Standard warning code emitted when an untrusted display value is truncated at 4,096 bytes
/// (`B3D-WP-09-13`).
pub const WARN_UNTRUSTED_TRUNCATED: &str = "untrusted_truncated";

/// Authorization requirement for a suggested next action (§11.4, `B3D-WP-09-15`).
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum Requires {
    None,
    Human,
    Mandate,
}

impl Requires {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Human => "human",
            Self::Mandate => "mandate",
        }
    }
}

/// Suggested next action (§11.4, ADR-SURF-04).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct NextAction {
    pub cmd: CommandRef,
    pub why: String,
    pub requires: Requires,
    pub destructive: bool,
    pub requires_input: Vec<InputNeed>,
}

/// Quarantined untrusted display map serialized under `"x-fforest-untrusted"` (`INV-AUTH-8`).
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct UntrustedMap(pub BTreeMap<String, String>);

// ---------------------------------------------------------------------------
// §29.5 & §29.8 payload types (B3D-WP-09-60, -30, -35, -03)
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SliceState {
    Computed,
    Timeout,
    Skipped,
}
impl SliceState {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Computed => "computed",
            Self::Timeout => "timeout",
            Self::Skipped => "skipped",
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TriageSlice {
    pub slice: String,
    pub state: SliceState,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum HealthState {
    Healthy,
    Degraded,
    Unhealthy,
}
impl HealthState {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Healthy => "healthy",
            Self::Degraded => "degraded",
            Self::Unhealthy => "unhealthy",
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ComponentHealth {
    pub component: String,
    pub state: HealthState,
    pub since: Option<ForestTime>,
    pub details: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TriageReport {
    pub milestone: CeilingId,
    pub slices: Vec<TriageSlice>,
    pub health: Vec<ComponentHealth>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DoctorReport {
    pub components: Vec<ComponentHealth>,
    pub recommended_action: Option<CommandRef>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Limit {
    pub name: String,
    pub value: u64,
    pub unit: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct VerbEntry {
    pub name: VerbId,
    pub kind: String,
    pub latency_class: String,
    pub input_schema: SchemaId,
    pub output_schema: SchemaId,
    pub args: Vec<ArgName>,
    pub id_discovery: BTreeMap<String, VerbId>,
    pub refusals: Vec<RefusalCode>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CapabilitiesReport {
    pub contract_version: SemVer,
    pub build: BuildDigest,
    pub global_flags: Vec<ArgName>,
    pub env_vars: Vec<String>,
    pub exits: Vec<ExitCode>,
    pub limits: Vec<Limit>,
    pub verbs: Vec<VerbEntry>,
    pub refusals: Vec<RefusalRow>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DocTopic {
    pub topic: String,
    pub lines: Vec<String>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BoundBy {
    Flag,
    Env,
    Session,
}
impl BoundBy {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Flag => "flag",
            Self::Env => "env",
            Self::Session => "session",
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WorldRow {
    pub view: WorldView,
    pub bindable: bool,
    pub bind_as: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WorldBinding {
    pub view: WorldView,
    pub bound_by: Option<BoundBy>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DecodedId {
    pub id: TypedId,
    pub prefix: IdPrefix,
    pub type_name: String,
    pub storage: String,
    pub body: String,
}

/// Content-addressed pagination cursor (`B3D-WP-09-03`).
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct Cursor(pub Digest32);

/// Five-field cursor body stored in CAS and hashed under `FMT-ENV-1/cursor`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CursorBody {
    pub query_digest: Digest32,
    pub anchor: Digest32,
    pub build: BuildDigest,
    pub view: Digest32,
    pub last_key: String,
}

impl CursorBody {
    pub fn digest(&self) -> Result<Cursor, String> {
        let arr = Value::Array(vec![
            self.query_digest.to_value(),
            self.anchor.to_value(),
            self.build.0.to_value(),
            self.view.to_value(),
            Value::Str(self.last_key.clone()),
        ]);
        let bytes = canonical::encode(&arr).map_err(|e| e.to_string())?;
        Ok(Cursor(Digest32::derive(FMT_ENV_CURSOR_DOMAIN, &bytes)))
    }
}

/// In-memory CAS cursor store verifying re-authorization and all 5 cursor fields (`B3D-WP-09-03`).
#[derive(Clone, Debug, Default)]
pub struct CursorStore {
    bodies: BTreeMap<Cursor, CursorBody>,
}

impl CursorStore {
    pub fn store(&mut self, body: CursorBody) -> Result<Cursor, String> {
        let cur = body.digest()?;
        self.bodies.insert(cur, body);
        Ok(cur)
    }

    /// Re-authorize first, then verify cursor body exists and matches `(query, anchor, build, view)`.
    pub fn resume(
        &self,
        authorized: bool,
        cursor: Cursor,
        query_digest: Digest32,
        anchor: Digest32,
        build: BuildDigest,
        view: Digest32,
    ) -> Result<&CursorBody, RefusalCode> {
        if !authorized {
            return Err(RefusalCode(330));
        }
        let Some(body) = self.bodies.get(&cursor) else {
            return Err(REF_110);
        };
        if body.query_digest != query_digest
            || body.anchor != anchor
            || body.build != build
            || body.view != view
        {
            return Err(REF_110);
        }
        Ok(body)
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Omitted {
    pub name: SectionId,
    pub bytes: u32,
    pub drilldown: CommandRef,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Page {
    pub total: u64,
    pub returned: u32,
    pub truncated: bool,
    pub next_cursor: Option<Cursor>,
    pub budget_bytes: u32,
    pub bytes_used: u32,
    pub omitted: Vec<Omitted>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum BriefItem {
    Card(Box<ClaimCard>),
    Stale(StaleRef),
    Ref(CommandRef),
    Action(NextAction),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Section {
    pub id: SectionId,
    pub items: Vec<BriefItem>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Brief {
    pub subject: TypedId,
    pub anchor: AnchorView,
    pub build: BuildId,
    pub view: Digest32,
    pub sections: Vec<Section>,
    pub omitted: Vec<Omitted>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SectionDelta {
    pub id: SectionId,
    pub added: Vec<BriefItem>,
    pub removed: Vec<Digest32>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct BriefDelta {
    pub base: Digest32,
    pub current: Digest32,
    pub sections: Vec<SectionDelta>,
    pub omitted: Vec<Omitted>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WhyStep {
    pub id: ClaimId,
    pub class: EvidenceClass,
    pub path: Vec<ClaimId>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ClaimWhy {
    pub root: ClaimCard,
    pub weakest: WhyStep,
    pub class_rule: String,
    pub color_rule: String,
    pub uu: Vec<UuTerm>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct TraceNode {
    pub id: ClaimId,
    pub class: EvidenceClass,
    pub color: Option<Color>,
    pub state: Option<KnowledgeState>,
    pub parents: Vec<ClaimId>,
    pub redacted: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ClaimTrace {
    pub root: ClaimId,
    pub nodes: Vec<TraceNode>,
}

/// Envelope-level `JobState` & `JobView` (§29.8, snake_case).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EnvJobState {
    Pending,
    Done,
    Failed,
    Cancelled,
}
impl EnvJobState {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Done => "done",
            Self::Failed => "failed",
            Self::Cancelled => "cancelled",
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EnvJobView {
    pub id: JobId,
    pub verb: VerbId,
    pub state: EnvJobState,
    pub progress: Ratio,
    pub eta_s: Option<u32>,
    pub result: Option<Digest32>,
}

/// All 19 typed `Data` payload variants (`§11.4`, `B3D-WP-09-60`).
#[derive(Clone, Debug, PartialEq)]
pub enum Data {
    Claims(Vec<Claim>),
    Cards(Vec<ClaimCard>),
    Landbase(LandbaseSummary),
    Brief(Brief),
    BriefDelta(BriefDelta),
    Why(Box<ClaimWhy>),
    Trace(ClaimTrace),
    Triage(TriageReport),
    Doctor(DoctorReport),
    Capabilities(CapabilitiesReport),
    Doc(DocTopic),
    Worlds(Vec<WorldRow>),
    World(WorldBinding),
    Job(EnvJobView),
    Jobs(Vec<EnvJobView>),
    Decoded(DecodedId),
    RefusalInfo(RefusalRow),
    Plan(PlanInvalidated),
    Empty,
}

impl Data {
    /// Externally-tagged snake_case variant key (or `None` for `Data::Empty`, which encodes as `{}`).
    pub const fn tag_name(&self) -> Option<&'static str> {
        match self {
            Self::Claims(_) => Some("claims"),
            Self::Cards(_) => Some("cards"),
            Self::Landbase(_) => Some("landbase"),
            Self::Brief(_) => Some("brief"),
            Self::BriefDelta(_) => Some("brief_delta"),
            Self::Why(_) => Some("why"),
            Self::Trace(_) => Some("trace"),
            Self::Triage(_) => Some("triage"),
            Self::Doctor(_) => Some("doctor"),
            Self::Capabilities(_) => Some("capabilities"),
            Self::Doc(_) => Some("doc"),
            Self::Worlds(_) => Some("worlds"),
            Self::World(_) => Some("world"),
            Self::Job(_) => Some("job"),
            Self::Jobs(_) => Some("jobs"),
            Self::Decoded(_) => Some("decoded"),
            Self::RefusalInfo(_) => Some("refusal_info"),
            Self::Plan(_) => Some("plan"),
            Self::Empty => None,
        }
    }
}

/// Claim ceiling key (`B3D-WP-09-72`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CeilingKey {
    pub slug: String,
    pub scope: String,
    pub receipt_task: Option<String>,
}

/// Trait implemented by `BD-315` to gate claim ceilings per keyed item (`B3D-WP-09-72`).
pub trait CeilingGuard {
    fn check(&self, key: &CeilingKey) -> Result<(), RefusalCode>;
}

/// Check optional ceiling keys for rendered claims; unkeyed items are never passed to `guard`.
pub fn check_ceiling_keys(
    keys: &[Option<CeilingKey>],
    guard: &dyn CeilingGuard,
) -> Result<(), RefusalCode> {
    for k in keys.iter().flatten() {
        guard.check(k)?;
    }
    Ok(())
}

/// One `FMT-ENV-1` envelope (§11.4, exact 21-key declaration order).
#[derive(Clone, Debug, PartialEq)]
pub struct Envelope {
    pub v: u16,
    pub contract_version: SemVer,
    pub event: SchemaId,
    pub verb: VerbId,
    pub status: Status,
    pub exit: ExitCode,
    pub world: WorldView,
    pub mandate: Option<MandateView>,
    pub anchor: AnchorView,
    pub data: Data,
    pub pagination: Option<Page>,
    pub certificate: Option<CertRef>,
    pub fallbacks_active: Vec<Fallback>,
    pub epistemic: Epistemic,
    pub flags: NoClaimFlags,
    pub effect_state: Option<EffectStateView>,
    pub refusal: Option<Refusal>,
    pub warnings: Vec<Warning>,
    pub next_actions: Vec<NextAction>,
    pub receipts: Vec<ReceiptRef>,
    pub untrusted: UntrustedMap,
}

struct EnvelopeHeader {
    event: SchemaId,
    verb: VerbId,
    status: Status,
    exit: ExitCode,
}

impl Envelope {
    fn build(
        header: EnvelopeHeader,
        world: WorldView,
        anchor: AnchorView,
        data: Data,
        epistemic: Epistemic,
        refusal: Option<Refusal>,
    ) -> Self {
        Self {
            v: ENVELOPE_VERSION,
            contract_version: CONTRACT_VERSION,
            event: header.event,
            verb: header.verb,
            status: header.status,
            exit: header.exit,
            world,
            mandate: None,
            anchor,
            data,
            pagination: None,
            certificate: None,
            fallbacks_active: Vec::new(),
            epistemic,
            flags: NoClaimFlags,
            effect_state: None,
            refusal,
            warnings: Vec::new(),
            next_actions: Vec::new(),
            receipts: Vec::new(),
            untrusted: UntrustedMap::default(),
        }
    }

    pub fn ok(
        verb: VerbId,
        output_schema: SchemaId,
        world: WorldView,
        anchor: AnchorView,
        data: Data,
        epistemic: Epistemic,
    ) -> Self {
        Self::build(
            EnvelopeHeader {
                event: output_schema,
                verb,
                status: Status::Ok,
                exit: ExitCode(0),
            },
            world,
            anchor,
            data,
            epistemic,
            None,
        )
    }

    pub fn degraded(
        verb: VerbId,
        output_schema: SchemaId,
        world: WorldView,
        anchor: AnchorView,
        data: Data,
        epistemic: Epistemic,
    ) -> Self {
        Self::build(
            EnvelopeHeader {
                event: output_schema,
                verb,
                status: Status::Degraded,
                exit: ExitCode(4),
            },
            world,
            anchor,
            data,
            epistemic,
            None,
        )
    }

    pub fn refused(
        verb: VerbId,
        world: WorldView,
        anchor: AnchorView,
        refusal: Refusal,
        epistemic: Epistemic,
    ) -> Self {
        let exit = refusal.exit();
        Self::build(
            EnvelopeHeader {
                event: SchemaId("refusal.v1".to_owned()),
                verb,
                status: Status::Refused,
                exit,
            },
            world,
            anchor,
            Data::Empty,
            epistemic,
            Some(refusal),
        )
    }

    pub fn job_accepted(
        verb: VerbId,
        world: WorldView,
        anchor: AnchorView,
        view: EnvJobView,
        epistemic: Epistemic,
    ) -> Self {
        Self::build(
            EnvelopeHeader {
                event: SchemaId("job.accepted".to_owned()),
                verb,
                status: Status::Ok,
                exit: ExitCode(0),
            },
            world,
            anchor,
            Data::Job(view),
            epistemic,
            None,
        )
    }

    pub fn batch_summary(
        verb: VerbId,
        world: WorldView,
        anchor: AnchorView,
        data: Data,
        epistemic: Epistemic,
    ) -> Self {
        Self::build(
            EnvelopeHeader {
                event: SchemaId("batch.summary".to_owned()),
                verb,
                status: Status::Ok,
                exit: ExitCode(0),
            },
            world,
            anchor,
            data,
            epistemic,
            None,
        )
    }

    /// Encode this envelope as one compact LF-terminated JSON line in exact 21-key `FMT-ENV-1` order
    /// (`B3D-WP-09-20 (3)`). Identical for `--json` and `--ndjson`.
    pub fn to_json_line(&self) -> Result<String, String> {
        let mut s = String::with_capacity(512);
        s.push('{');
        push_kv_raw(&mut s, "v", &self.v.to_string(), true);
        push_kv_str(
            &mut s,
            "contract_version",
            &format!(
                "{}.{}.{}",
                self.contract_version.major,
                self.contract_version.minor,
                self.contract_version.patch
            ),
            false,
        );
        push_kv_str(&mut s, "event", &self.event.0, false);
        push_kv_str(&mut s, "verb", &self.verb.0, false);
        push_kv_str(&mut s, "status", self.status.as_str(), false);
        push_kv_raw(&mut s, "exit", &self.exit.0.to_string(), false);
        push_kv_raw(&mut s, "world", &encode_world_view(&self.world), false);
        push_kv_raw(
            &mut s,
            "mandate",
            &match &self.mandate {
                Some(m) => encode_canonical(&m.to_value())?,
                None => "null".to_owned(),
            },
            false,
        );
        push_kv_raw(&mut s, "anchor", &encode_anchor_view(&self.anchor)?, false);
        push_kv_raw(&mut s, "data", &encode_data(&self.data)?, false);
        push_kv_raw(
            &mut s,
            "pagination",
            &match &self.pagination {
                Some(p) => encode_page(p)?,
                None => "null".to_owned(),
            },
            false,
        );
        push_kv_raw(
            &mut s,
            "certificate",
            &match &self.certificate {
                Some(c) => json_str(&c.0.to_hex()),
                None => "null".to_owned(),
            },
            false,
        );
        let fb: Vec<String> = self
            .fallbacks_active
            .iter()
            .map(|f| {
                format!(
                    "{{\"kill\":{},\"reason\":{}}}",
                    json_str(&f.kill.0),
                    json_str(&f.reason)
                )
            })
            .collect();
        push_kv_raw(&mut s, "fallbacks_active", &format!("[{}]", fb.join(",")), false);
        push_kv_raw(&mut s, "epistemic", &encode_epistemic(&self.epistemic)?, false);
        let flags_str =
            String::from_utf8(self.flags.encode_json()).map_err(|e| e.to_string())?;
        push_kv_raw(&mut s, "flags", &flags_str, false);
        push_kv_raw(
            &mut s,
            "effect_state",
            &match &self.effect_state {
                Some(es) => format!(
                    "{{\"occurrence\":{},\"state\":{},\"attested_by\":{}}}",
                    json_str(&es.occurrence.0.to_hex()),
                    encode_canonical(&es.state.to_value())?,
                    json_str(&es.attested_by.0)
                ),
                None => "null".to_owned(),
            },
            false,
        );
        push_kv_raw(
            &mut s,
            "refusal",
            &match &self.refusal {
                Some(r) => encode_canonical(&r.to_value())?,
                None => "null".to_owned(),
            },
            false,
        );
        let ws: Vec<String> = self
            .warnings
            .iter()
            .map(|w| {
                format!(
                    "{{\"code\":{},\"message\":{}}}",
                    json_str(&w.code.0),
                    json_str(&w.message)
                )
            })
            .collect();
        push_kv_raw(&mut s, "warnings", &format!("[{}]", ws.join(",")), false);
        let nas: Vec<String> = self
            .next_actions
            .iter()
            .map(encode_next_action)
            .collect::<Result<_, _>>()?;
        push_kv_raw(&mut s, "next_actions", &format!("[{}]", nas.join(",")), false);
        let rcs: Vec<String> = self.receipts.iter().map(|r| json_str(&r.0.to_hex())).collect();
        push_kv_raw(&mut s, "receipts", &format!("[{}]", rcs.join(",")), false);
        let mut ut_parts = Vec::new();
        for (k, v) in &self.untrusted.0 {
            ut_parts.push(format!("{}:{}", json_str(k), json_str(v)));
        }
        push_kv_raw(
            &mut s,
            "x-fforest-untrusted",
            &format!("{{{}}}", ut_parts.join(",")),
            false,
        );
        s.push_str("}\n");
        Ok(s)
    }

    /// Render a human-readable TTY report whose last line is the §11.4 [`DISCLAIMER`] verbatim.
    pub fn render_tty(&self) -> String {
        format!(
            "fforest {} [{}] (exit {})\n{}\n",
            self.verb.0,
            self.status.as_str(),
            self.exit.0,
            DISCLAIMER
        )
    }
}

/// Wrap canonical P-8 leaf bytes (e.g. `fforest-ledger::forecast_registry::verbs`) into a typed
/// `FMT-ENV-1` envelope (`B3D-WP-08-58`); a decode failure returns exit 8 finding.
pub fn wrap_p8_doc(
    verb: VerbId,
    output_schema: SchemaId,
    world: WorldView,
    anchor: AnchorView,
    p8_bytes: &[u8],
    epistemic: Epistemic,
) -> Result<Envelope, EnvFinding> {
    let val = canonical::decode(p8_bytes).map_err(|e| EnvFinding {
        code: Some(RefusalCode(218)),
        exit: 8,
        path: "p8_leaf".to_owned(),
        message: format!("failed to decode canonical P-8 leaf bytes: {e}"),
    })?;
    let topic = DocTopic {
        topic: verb.0.clone(),
        lines: vec![
            String::from_utf8(
                canonical::encode(&val).map_err(|e| EnvFinding::schema("p8_leaf", e.to_string()))?,
            )
            .map_err(|e| EnvFinding::schema("p8_leaf", e.to_string()))?,
        ],
    };
    Ok(Envelope::ok(
        verb,
        output_schema,
        world,
        anchor,
        Data::Doc(topic),
        epistemic,
    ))
}

/// Apply `--budget-bytes` clipping to a slice of `DocTopic` lines, populating `Page` (`truncated`,
/// `bytes_used`, `omitted`) and next-page `next_actions` (`B3D-WP-09-03`).
pub fn clip_lines_to_budget(
    lines: &[String],
    budget_bytes: u32,
    count_only: bool,
    drilldown: CommandRef,
    cursor_opt: Option<Cursor>,
) -> (Vec<String>, Page, Vec<NextAction>) {
    let total = lines.len() as u64;
    if count_only {
        return (
            Vec::new(),
            Page {
                total,
                returned: 0,
                truncated: false,
                next_cursor: None,
                budget_bytes,
                bytes_used: 0,
                omitted: Vec::new(),
            },
            Vec::new(),
        );
    }
    let mut kept = Vec::new();
    let mut used = 0u32;
    let mut omitted_bytes = 0u32;
    for line in lines {
        let len = u32::try_from(line.len()).unwrap_or(u32::MAX);
        if used.saturating_add(len) <= budget_bytes {
            kept.push(line.clone());
            used = used.saturating_add(len);
        } else {
            omitted_bytes = omitted_bytes.saturating_add(len);
        }
    }
    let truncated = kept.len() < lines.len();
    let mut omitted = Vec::new();
    let mut next_actions = Vec::new();
    if truncated {
        omitted.push(Omitted {
            name: SectionId("claims".to_owned()),
            bytes: omitted_bytes,
            drilldown: drilldown.clone(),
        });
        next_actions.push(NextAction {
            cmd: drilldown,
            why: "fetch remaining clipped items".to_owned(),
            requires: Requires::None,
            destructive: false,
            requires_input: Vec::new(),
        });
    }
    let page = Page {
        total,
        returned: kept.len() as u32,
        truncated,
        next_cursor: if truncated { cursor_opt } else { None },
        budget_bytes,
        bytes_used: used,
        omitted,
    };
    (kept, page, next_actions)
}

/// One validation finding emitted by [`validate`] (`GATE-ENV-01`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EnvFinding {
    pub code: Option<RefusalCode>,
    pub exit: u8,
    pub path: String,
    pub message: String,
}

impl EnvFinding {
    fn schema(path: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            code: None,
            exit: 8,
            path: path.into(),
            message: message.into(),
        }
    }

    fn flag_233(detail: impl Into<String>) -> Self {
        Self {
            code: Some(REF_233),
            exit: 8,
            path: "flags".to_owned(),
            message: detail.into(),
        }
    }
}

impl fmt::Display for EnvFinding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.code {
            Some(c) => write!(f, "{} (exit {}) [{}]: {}", c, self.exit, self.path, self.message),
            None => write!(f, "FMT-ENV-1 violation [{}]: {}", self.path, self.message),
        }
    }
}

/// Summary of a validated `FMT-ENV-1` envelope returned by [`validate`].
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ValidatedEnvelopeMeta {
    pub v: u16,
    pub verb: String,
    pub status: Status,
    pub exit: ExitCode,
    pub event: String,
    pub flags: NoClaimFlags,
}

/// `GATE-ENV-01` validator enforcing all 7 `BD-303` rules on serialized `FMT-ENV-1` JSON bytes.
pub fn validate(bytes: &[u8], verbs: &VerbTable) -> Result<ValidatedEnvelopeMeta, Vec<EnvFinding>> {
    let mut findings = Vec::new();
    let text = match std::str::from_utf8(bytes) {
        Ok(s) => s.trim(),
        Err(e) => {
            return Err(vec![EnvFinding::schema("utf8", e.to_string())]);
        }
    };

    // Rule 1: top-level keys in exact FMT-ENV-1 declaration order with no extras.
    let top_keys = match extract_top_level_object_keys(text) {
        Ok(k) => k,
        Err(msg) => return Err(vec![EnvFinding::schema("root", msg)]),
    };
    let expected_keys: Vec<&str> = FMT_ENV_1_KEYS.to_vec();
    let observed_refs: Vec<&str> = top_keys.iter().map(String::as_str).collect();
    if observed_refs != expected_keys {
        findings.push(EnvFinding::schema(
            "root",
            format!(
                "top-level key order mismatch: expected {:?}, got {:?}",
                expected_keys, observed_refs
            ),
        ));
    }

    let doc = match parse_envelope_json(text) {
        Ok(v) => v,
        Err(e) => {
            findings.push(EnvFinding::schema("json", e));
            return Err(findings);
        }
    };

    // Rule 2 (G-ENV-1): every no-claim flag strictly false; else FFOREST-REF-233 exit 8 quarantined.
    if let Some(flags_val) = doc.get("flags") {
        match canonical::encode(flags_val) {
            Ok(flag_bytes) => {
                if let Err(q) = check_received_flags_quarantined(&flag_bytes) {
                    findings.push(EnvFinding::flag_233(format!(
                        "G-ENV-1 quarantined flag violation: {:?}",
                        q.refusal.code()
                    )));
                }
            }
            Err(e) => findings.push(EnvFinding::flag_233(e.to_string())),
        }
    } else {
        findings.push(EnvFinding::flag_233("missing flags object"));
    }

    // Rule 3: exit in {0, 2..=9} (never 1!), consistent with status and refusal row exit.
    let status = doc
        .get("status")
        .and_then(Value::as_str)
        .and_then(Status::parse);
    let exit_i = match doc.get("exit") {
        Some(Value::Int(n)) => u8::try_from(*n).ok(),
        _ => None,
    };
    let exit = match exit_i.and_then(|e| ExitCode::new(e).ok()) {
        Some(ec) => ec,
        None => {
            findings.push(EnvFinding::schema(
                "exit",
                format!("exit must be in {{0,2..=9}} (never 1), got {exit_i:?}"),
            ));
            ExitCode(8)
        }
    };
    if let Some(st) = status {
        match st {
            Status::Ok if exit.0 != 0 => findings.push(EnvFinding::schema(
                "exit",
                format!("status=ok requires exit=0, got {}", exit.0),
            )),
            Status::Degraded if exit.0 != 4 => findings.push(EnvFinding::schema(
                "exit",
                format!("status=degraded requires exit=4, got {}", exit.0),
            )),
            Status::Refused => {
                // Rule 4: refusal.code must name a live registries/refusals.toml row & match exit.
                match doc.get("refusal") {
                    Some(ref_val @ Value::Object(_)) => {
                        let code_str = ref_val.get("code").and_then(Value::as_str).unwrap_or("");
                        match RefusalCode::parse(code_str) {
                            Ok(rc) if !rc.is_retired() => {
                                if let Some(row) = lookup_refusal_row(rc) {
                                    let valid_exit = row.exit == exit
                                        || row.alt_exits.contains(&exit);
                                    if !valid_exit {
                                        findings.push(EnvFinding::schema(
                                            "exit",
                                            format!(
                                                "refusal {} expects exit {}, got {}",
                                                rc, row.exit.0, exit.0
                                            ),
                                        ));
                                    }
                                } else {
                                    findings.push(EnvFinding::schema(
                                        "refusal.code",
                                        format!("refusal {rc} not live in catalogue"),
                                    ));
                                }
                            }
                            _ => findings.push(EnvFinding::schema(
                                "refusal.code",
                                format!("unknown or retired refusal code '{code_str}'"),
                            )),
                        }
                        // Rule 5: check fix_cmd & alternatives against VerbTable.
                        if let Some(fc) = ref_val.get("fix_cmd")
                            && !matches!(fc, Value::Null)
                        {
                            validate_command_ref_value(fc, "refusal.fix_cmd", verbs, &mut findings);
                        }
                        if let Some(Value::Array(alts)) = ref_val.get("alternatives") {
                            for (i, alt) in alts.iter().enumerate() {
                                validate_command_ref_value(
                                    alt,
                                    &format!("refusal.alternatives[{i}]"),
                                    verbs,
                                    &mut findings,
                                );
                            }
                        }
                    }
                    _ => findings.push(EnvFinding::schema(
                        "refusal",
                        "status=refused requires refusal object",
                    )),
                }
            }
            _ => {}
        }
    } else {
        findings.push(EnvFinding::schema("status", "missing or invalid status"));
    }

    // Rule 5 continued: next_actions CommandRef validation.
    if let Some(Value::Array(nas)) = doc.get("next_actions") {
        for (i, na) in nas.iter().enumerate() {
            if let Some(cmd) = na.get("cmd") {
                validate_command_ref_value(
                    cmd,
                    &format!("next_actions[{i}].cmd"),
                    verbs,
                    &mut findings,
                );
            }
        }
    }

    // Rule 6 (INV-ENV-2): no bare numbers in data outside Claims/Cards or structural integer fields.
    if let Some(data_val) = doc.get("data") {
        validate_data_no_bare_numbers(data_val, &mut findings);
    } else {
        findings.push(EnvFinding::schema("data", "missing data object"));
    }

    // Rule 7: epistemic.provenance has its six keys in exact declaration order.
    match extract_nested_object_keys(text, "epistemic", "provenance") {
        Ok(prov_keys) => {
            let expected: Vec<&str> = PROVENANCE_KEYS.to_vec();
            let observed: Vec<&str> = prov_keys.iter().map(String::as_str).collect();
            if observed != expected {
                findings.push(EnvFinding::schema(
                    "epistemic.provenance",
                    format!(
                        "provenance key order mismatch: expected {:?}, got {:?}",
                        expected, observed
                    ),
                ));
            }
        }
        Err(msg) => findings.push(EnvFinding::schema("epistemic.provenance", msg)),
    }

    if !findings.is_empty() {
        return Err(findings);
    }

    let v = match doc.get("v") {
        Some(Value::Int(n)) => u16::try_from(*n).unwrap_or(0),
        _ => 0,
    };
    let verb = doc
        .get("verb")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_owned();
    let event = doc
        .get("event")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_owned();

    Ok(ValidatedEnvelopeMeta {
        v,
        verb,
        status: status.expect("checked"),
        exit,
        event,
        flags: NoClaimFlags,
    })
}

fn validate_command_ref_value(
    val: &Value,
    path: &str,
    verbs: &VerbTable,
    findings: &mut Vec<EnvFinding>,
) {
    let Some(verb_s) = val.get("verb").and_then(Value::as_str) else {
        findings.push(EnvFinding::schema(path, "CommandRef missing string 'verb'"));
        return;
    };
    let Some(vspec) = verbs.get(verb_s) else {
        findings.push(EnvFinding::schema(
            path,
            format!("unregistered CommandRef verb '{verb_s}'"),
        ));
        return;
    };
    let Some(Value::Array(argv)) = val.get("argv") else {
        findings.push(EnvFinding::schema(path, "CommandRef missing array 'argv'"));
        return;
    };
    let known_flags: BTreeSet<&str> = vspec.args.iter().map(|a| a.0.as_str()).collect();
    for tok in argv {
        let Some(s) = tok.as_str() else {
            findings.push(EnvFinding::schema(path, "CommandRef argv must contain strings"));
            continue;
        };
        if s.starts_with("--")
            && !known_flags.contains(s)
            && !matches!(s, "--json" | "--ndjson" | "--world" | "--color" | "--view" | "--card")
        {
            findings.push(EnvFinding::schema(
                path,
                format!("unknown flag '{s}' for verb '{verb_s}'"),
            ));
        }
    }
}

fn validate_data_no_bare_numbers(data: &Value, findings: &mut Vec<EnvFinding>) {
    let Value::Object(map) = data else {
        findings.push(EnvFinding::schema("data", "data must be an object"));
        return;
    };
    if map.is_empty() {
        return; // Data::Empty == {}
    }
    if map.len() != 1 {
        findings.push(EnvFinding::schema(
            "data",
            "non-empty data must be externally tagged with exactly one snake_case variant key",
        ));
        return;
    }
    let (tag, payload) = map.iter().next().expect("len == 1");
    // Claims and ClaimCards carry verified/typed measurands under FMT-CLAIM-1.
    if matches!(tag.as_str(), "claims" | "cards") {
        return;
    }
    scan_value_for_bare_numbers(payload, &format!("data.{tag}"), false, findings);
}

fn scan_value_for_bare_numbers(
    val: &Value,
    path: &str,
    in_claim_or_card: bool,
    findings: &mut Vec<EnvFinding>,
) {
    if in_claim_or_card {
        return;
    }
    match val {
        Value::Int(_) | Value::BigInt(_) | Value::BigUInt(_) | Value::Float(_) => {
            findings.push(EnvFinding::schema(
                path,
                "INV-ENV-2 violation: bare number outside Claim/ClaimCard or structural field",
            ));
        }
        Value::Array(items) => {
            for (i, item) in items.iter().enumerate() {
                scan_value_for_bare_numbers(item, &format!("{path}[{i}]"), false, findings);
            }
        }
        Value::Object(map) => {
            // An ExactQty object has exactly mantissa/scale/unit; Claim/ClaimCard has id + class + state;
            // CellId has discrete grid indices col/row/tile{x,y} (not physical measurands).
            let has = |k: &str| map.iter().any(|(key, _)| key == k);
            let is_exact_qty = map.len() == 3 && has("mantissa") && has("scale") && has("unit");
            let is_claim_like = has("id") && has("class") && has("state");
            let is_tile_id = |v: &Value| {
                matches!(
                    v,
                    Value::Object(tm)
                        if tm.len() == 2
                            && tm.iter().any(|(tk, tv)| tk == "x" && matches!(tv, Value::Int(_)))
                            && tm.iter().any(|(tk, tv)| tk == "y" && matches!(tv, Value::Int(_)))
                )
            };
            let is_cell_id = map.len() == 3
                && map.iter().any(|(ck, cv)| ck == "col" && matches!(cv, Value::Int(_)))
                && map.iter().any(|(ck, cv)| ck == "row" && matches!(cv, Value::Int(_)))
                && map.iter().any(|(ck, cv)| ck == "tile" && is_tile_id(cv));
            if is_exact_qty || is_claim_like || is_cell_id {
                return;
            }
            let is_route_claim = has("distance")
                && has("to")
                && map
                    .iter()
                    .any(|(rk, rv)| rk == "kind" && rv.as_str() == Some("Claim"));
            for (k, v) in map {
                if STRUCTURAL_INT_FIELDS.contains(&k.as_str()) {
                    if let Value::Array(arr) = v {
                        if arr.iter().all(|x| matches!(x, Value::Int(_))) {
                            continue;
                        }
                    } else if matches!(v, Value::Int(_) | Value::Null) {
                        continue;
                    }
                }
                if k == "from" && is_route_claim && matches!(v, Value::Int(_)) {
                    continue;
                }
                if k == "opened_at"
                    && matches!(
                        v,
                        Value::Object(om)
                            if om.len() == 1
                                && om[0].0 == "Is"
                                && matches!(om[0].1, Value::Int(_))
                    )
                {
                    continue;
                }
                if k == "cells"
                    && let Value::Array(arr) = v
                    && arr.iter().all(|row| {
                        matches!(
                            row,
                            Value::Array(cols)
                                if cols.len() == 3
                                    && matches!(cols[0], Value::Int(_))
                                    && matches!(cols[1], Value::Int(_))
                                    && matches!(cols[2], Value::Str(_))
                        )
                    })
                {
                    continue;
                }
                let child_in_claim = matches!(k.as_str(), "card" | "root" | "area_gis");
                scan_value_for_bare_numbers(v, &format!("{path}.{k}"), child_in_claim, findings);
            }
        }
        Value::Null | Value::Bool(_) | Value::Str(_) => {}
    }
}

// ---------------------------------------------------------------------------
// Declaration-order JSON encoder & lightweight key-order scanner
// ---------------------------------------------------------------------------

fn json_str(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn push_kv_raw(buf: &mut String, key: &str, raw_val: &str, first: bool) {
    if !first {
        buf.push(',');
    }
    buf.push_str(&json_str(key));
    buf.push(':');
    buf.push_str(raw_val);
}

fn push_kv_str(buf: &mut String, key: &str, val: &str, first: bool) {
    push_kv_raw(buf, key, &json_str(val), first);
}

fn encode_canonical(val: &Value) -> Result<String, String> {
    let bytes = canonical::encode(val).map_err(|e| e.to_string())?;
    String::from_utf8(bytes).map_err(|e| e.to_string())
}

fn encode_world_view(w: &WorldView) -> String {
    format!(
        "{{\"kind\":{},\"instance\":{},\"tenant\":{},\"campaign\":{},\"effects_real\":{}}}",
        json_str(w.kind.as_str()),
        w.instance.as_ref().map_or("null".to_owned(), |id| json_str(&id.0.to_hex())),
        w.tenant.as_ref().map_or("null".to_owned(), |id| json_str(&id.0)),
        w.campaign.as_ref().map_or("null".to_owned(), |id| json_str(&id.0.to_hex())),
        w.effects_real
    )
}

fn encode_anchor_view(a: &AnchorView) -> Result<String, String> {
    Ok(format!(
        "{{\"as_of\":{},\"build\":{},\"cells\":{},\"data_hash\":{},\"freshness\":{},\"stale_parents\":{}}}",
        a.as_of.as_micros(),
        json_str(&a.build.0.to_hex()),
        encode_canonical(&a.cells.to_value())?,
        json_str(&a.data_hash.to_hex()),
        json_str(&a.freshness),
        encode_canonical(&a.stale_parents.to_value())?
    ))
}

fn encode_epistemic(e: &Epistemic) -> Result<String, String> {
    let reasons: Vec<String> = e
        .non_decision_reasons
        .iter()
        .map(|r| json_str(r.as_str()))
        .collect();
    let states: Vec<String> = e
        .states
        .iter()
        .map(|s| json_str(knowledge_state_snake(*s)))
        .collect();
    let uu: Vec<String> = e.uu.iter().map(|u| json_str(u.as_str())).collect();
    let calib: Vec<String> = e.calibration.iter().map(|c| json_str(c.as_str())).collect();
    let fam: Vec<String> = e.families.iter().map(|f| json_str(family_kind_name(*f))).collect();
    let abs: Vec<String> = e.absence.iter().map(|a| json_str(absence_class_name(*a))).collect();
    let prov = String::from_utf8(
        e.provenance
            .to_envelope_json()
            .map_err(|r| format!("{:?}", r.code()))?,
    )
    .map_err(|err| err.to_string())?;
    let weakest_class = encode_canonical(&e.weakest_class.to_value())?;
    let weakest_color = match &e.weakest_color {
        Some(c) => encode_canonical(&c.to_value())?,
        None => "null".to_owned(),
    };

    Ok(format!(
        "{{\"decision_grade\":{},\"active_claim_ceiling\":{},\"non_decision_reasons\":[{}],\"weakest_class\":{},\"weakest_color\":{},\"states\":[{}],\"uu\":[{}],\"calibration\":[{}],\"families\":[{}],\"absence\":[{}],\"provenance\":{}}}",
        e.decision_grade,
        json_str(&e.active_claim_ceiling.0),
        reasons.join(","),
        weakest_class,
        weakest_color,
        states.join(","),
        uu.join(","),
        calib.join(","),
        fam.join(","),
        abs.join(","),
        prov
    ))
}

fn knowledge_state_snake(s: KnowledgeState) -> &'static str {
    match s {
        KnowledgeState::Known => "known",
        KnowledgeState::Estimated => "estimated",
        KnowledgeState::Unknown => "unknown",
        KnowledgeState::Conflicted => "conflicted",
        KnowledgeState::Stale => "stale",
        KnowledgeState::NotObservable => "not_observable",
        KnowledgeState::Redacted => "redacted",
        KnowledgeState::Indeterminate => "indeterminate",
        KnowledgeState::NotApplicable => "not_applicable",
    }
}

fn family_kind_name(f: FamilyKind) -> &'static str {
    match f {
        FamilyKind::World => "World",
        FamilyKind::Contract => "Contract",
        FamilyKind::Counterfactual => "Counterfactual",
        FamilyKind::PopulationEffect => "PopulationEffect",
        FamilyKind::ModelContrast => "ModelContrast",
    }
}

fn absence_class_name(a: AbsenceClass) -> &'static str {
    match a {
        AbsenceClass::A0 => "A0",
        AbsenceClass::A1 => "A1",
        AbsenceClass::A2 => "A2",
        AbsenceClass::A3 => "A3",
        AbsenceClass::A4 => "A4",
    }
}

fn encode_page(p: &Page) -> Result<String, String> {
    let om: Vec<String> = p
        .omitted
        .iter()
        .map(|o| {
            Ok(format!(
                "{{\"name\":{},\"bytes\":{},\"drilldown\":{}}}",
                json_str(&o.name.0),
                o.bytes,
                encode_canonical(&o.drilldown.to_value())?
            ))
        })
        .collect::<Result<_, String>>()?;
    Ok(format!(
        "{{\"total\":{},\"returned\":{},\"truncated\":{},\"next_cursor\":{},\"budget_bytes\":{},\"bytes_used\":{},\"omitted\":[{}]}}",
        p.total,
        p.returned,
        p.truncated,
        p.next_cursor
            .map_or("null".to_owned(), |c| json_str(&c.0.to_hex())),
        p.budget_bytes,
        p.bytes_used,
        om.join(",")
    ))
}

fn encode_next_action(na: &NextAction) -> Result<String, String> {
    Ok(format!(
        "{{\"cmd\":{},\"why\":{},\"requires\":{},\"destructive\":{},\"requires_input\":{}}}",
        encode_canonical(&na.cmd.to_value())?,
        json_str(&na.why),
        json_str(na.requires.as_str()),
        na.destructive,
        encode_canonical(&na.requires_input.to_value())?
    ))
}

fn encode_job_view(j: &EnvJobView) -> String {
    format!(
        "{{\"id\":{},\"verb\":{},\"state\":{},\"progress\":{},\"eta_s\":{},\"result\":{}}}",
        json_str(&j.id.0),
        json_str(&j.verb.0),
        json_str(j.state.as_str()),
        json_str(&format!("{}/{}", j.progress.num(), j.progress.den())),
        j.eta_s.map_or("null".to_owned(), |v| v.to_string()),
        j.result.map_or("null".to_owned(), |d| json_str(&d.to_hex()))
    )
}

fn encode_data(data: &Data) -> Result<String, String> {
    let Some(tag) = data.tag_name() else {
        return Ok("{}".to_owned());
    };
    let inner = match data {
        Data::Claims(cs) => {
            let items: Vec<String> = cs
                .iter()
                .map(|c| {
                    let bytes = fforest_claim::claim::codec::encode_v2(c)
                        .map_err(|r| format!("{:?}", r.code()))?;
                    String::from_utf8(bytes).map_err(|e| e.to_string())
                })
                .collect::<Result<_, _>>()?;
            format!("[{}]", items.join(","))
        }
        Data::Cards(cs) => {
            let items: Vec<String> = cs
                .iter()
                .map(|c| String::from_utf8(c.p8_bytes()).map_err(|e| e.to_string()))
                .collect::<Result<_, _>>()?;
            format!("[{}]", items.join(","))
        }
        Data::Landbase(lb) => String::from_utf8(lb.p8_bytes()).map_err(|e| e.to_string())?,
        Data::Brief(b) => {
            let sections: Vec<String> = b
                .sections
                .iter()
                .map(|s| {
                    let items: Vec<String> = s
                        .items
                        .iter()
                        .map(encode_brief_item)
                        .collect::<Result<_, _>>()?;
                    Ok(format!(
                        "{{\"id\":{},\"items\":[{}]}}",
                        json_str(&s.id.0),
                        items.join(",")
                    ))
                })
                .collect::<Result<_, String>>()?;
            let omitted: Vec<String> = b
                .omitted
                .iter()
                .map(encode_omitted)
                .collect::<Result<_, String>>()?;
            format!(
                "{{\"subject\":{},\"anchor\":{},\"build\":{},\"view\":{},\"sections\":[{}],\"omitted\":[{}]}}",
                json_str(&b.subject.0),
                encode_anchor_view(&b.anchor)?,
                json_str(&b.build.0.to_hex()),
                json_str(&b.view.to_hex()),
                sections.join(","),
                omitted.join(",")
            )
        }
        Data::BriefDelta(d) => {
            let sections: Vec<String> = d
                .sections
                .iter()
                .map(|s| {
                    let added: Vec<String> = s
                        .added
                        .iter()
                        .map(encode_brief_item)
                        .collect::<Result<_, _>>()?;
                    let removed: Vec<String> = s
                        .removed
                        .iter()
                        .map(|r| json_str(&r.to_hex()))
                        .collect();
                    Ok(format!(
                        "{{\"id\":{},\"added\":[{}],\"removed\":[{}]}}",
                        json_str(&s.id.0),
                        added.join(","),
                        removed.join(",")
                    ))
                })
                .collect::<Result<_, String>>()?;
            let omitted: Vec<String> = d
                .omitted
                .iter()
                .map(encode_omitted)
                .collect::<Result<_, String>>()?;
            format!(
                "{{\"base\":{},\"current\":{},\"sections\":[{}],\"omitted\":[{}]}}",
                json_str(&d.base.to_hex()),
                json_str(&d.current.to_hex()),
                sections.join(","),
                omitted.join(",")
            )
        }
        Data::Why(w) => format!(
            "{{\"root\":{},\"class_rule\":{},\"color_rule\":{}}}",
            String::from_utf8(w.root.p8_bytes()).map_err(|e| e.to_string())?,
            json_str(&w.class_rule),
            json_str(&w.color_rule)
        ),
        Data::Trace(t) => format!(
            "{{\"root\":{},\"nodes_count\":{}}}",
            json_str(&t.root.0.to_hex()),
            t.nodes.len()
        ),
        Data::Triage(t) => {
            let slices: Vec<String> = t
                .slices
                .iter()
                .map(|s| format!("{{\"slice\":{},\"state\":{}}}", json_str(&s.slice), json_str(s.state.as_str())))
                .collect();
            let health: Vec<String> = t
                .health
                .iter()
                .map(|h| {
                    format!(
                        "{{\"component\":{},\"state\":{},\"details\":{}}}",
                        json_str(&h.component),
                        json_str(h.state.as_str()),
                        json_str(&h.details)
                    )
                })
                .collect();
            format!(
                "{{\"milestone\":{},\"slices\":[{}],\"health\":[{}]}}",
                json_str(&t.milestone.0),
                slices.join(","),
                health.join(",")
            )
        }
        Data::Doctor(d) => {
            let comps: Vec<String> = d
                .components
                .iter()
                .map(|h| {
                    format!(
                        "{{\"component\":{},\"details\":{},\"since\":{},\"state\":{}}}",
                        json_str(&h.component),
                        json_str(&h.details),
                        h.since.map_or("null".to_owned(), |t| t.as_micros().to_string()),
                        json_str(h.state.as_str())
                    )
                })
                .collect();
            format!(
                "{{\"components\":[{}],\"recommended_action\":{}}}",
                comps.join(","),
                match &d.recommended_action {
                    Some(c) => encode_canonical(&c.to_value())?,
                    None => "null".to_owned(),
                }
            )
        }
        Data::Capabilities(c) => {
            let global_flags: Vec<String> = c
                .global_flags
                .iter()
                .map(|f| json_str(f.as_str()))
                .collect();
            let env_vars: Vec<String> = c.env_vars.iter().map(|v| json_str(v)).collect();
            let exits: Vec<String> = c.exits.iter().map(|e| e.0.to_string()).collect();
            let limits: Vec<String> = c
                .limits
                .iter()
                .map(|l| {
                    format!(
                        "{{\"name\":{},\"value\":{},\"unit\":{}}}",
                        json_str(&l.name),
                        l.value,
                        json_str(&l.unit)
                    )
                })
                .collect();
            let verbs: Vec<String> = c
                .verbs
                .iter()
                .map(|v| {
                    let args: Vec<String> = v.args.iter().map(|a| json_str(a.as_str())).collect();
                    let id_disc: Vec<String> = v
                        .id_discovery
                        .iter()
                        .map(|(k, vv)| format!("{}:{}", json_str(k), json_str(vv.as_str())))
                        .collect();
                    let refs: Vec<String> = v
                        .refusals
                        .iter()
                        .map(|rc| json_str(&rc.to_string()))
                        .collect();
                    format!(
                        "{{\"name\":{},\"kind\":{},\"latency_class\":{},\"input_schema\":{},\"output_schema\":{},\"args\":[{}],\"id_discovery\":{{{}}},\"refusals\":[{}]}}",
                        json_str(v.name.as_str()),
                        json_str(&v.kind),
                        json_str(&v.latency_class),
                        json_str(&v.input_schema.0),
                        json_str(&v.output_schema.0),
                        args.join(","),
                        id_disc.join(","),
                        refs.join(",")
                    )
                })
                .collect();
            let refusals: Vec<String> = c
                .refusals
                .iter()
                .map(|r| {
                    let alts: Vec<String> = r.alternatives.iter().map(|a| json_str(a)).collect();
                    let alt_exits: Vec<String> =
                        r.alt_exits.iter().map(|e| e.0.to_string()).collect();
                    let retired: Vec<String> =
                        r.retired_by.iter().map(|rc| json_str(&rc.to_string())).collect();
                    format!(
                        "{{\"code\":{},\"name\":{},\"exit\":{},\"retryable\":{},\"retry_after_s\":{},\"owner\":{},\"fix_cmd\":{},\"docs\":{},\"what\":{},\"fix_hint\":{},\"alternatives\":[{}],\"alt_exits\":[{}],\"retired_by\":[{}]}}",
                        json_str(&r.code.to_string()),
                        json_str(&r.name),
                        r.exit.0,
                        r.retryable,
                        r.retry_after_s.map_or("null".to_owned(), |s| s.to_string()),
                        json_str(&r.owner),
                        r.fix_cmd.as_ref().map_or("null".to_owned(), |s| json_str(s)),
                        json_str(&r.docs.0),
                        json_str(&r.what),
                        json_str(&r.fix_hint),
                        alts.join(","),
                        alt_exits.join(","),
                        retired.join(",")
                    )
                })
                .collect();
            format!(
                "{{\"contract_version\":{},\"build\":{},\"global_flags\":[{}],\"env_vars\":[{}],\"exits\":[{}],\"limits\":[{}],\"verbs\":[{}],\"refusals\":[{}]}}",
                json_str(&format!("{}.{}.{}", c.contract_version.major, c.contract_version.minor, c.contract_version.patch)),
                json_str(&c.build.0.to_hex()),
                global_flags.join(","),
                env_vars.join(","),
                exits.join(","),
                limits.join(","),
                verbs.join(","),
                refusals.join(",")
            )
        }
        Data::Doc(d) => {
            let lines: Vec<String> = d.lines.iter().map(|l| json_str(l)).collect();
            format!("{{\"topic\":{},\"lines\":[{}]}}", json_str(&d.topic), lines.join(","))
        }
        Data::Worlds(ws) => {
            let items: Vec<String> = ws
                .iter()
                .map(|w| {
                    format!(
                        "{{\"view\":{},\"bindable\":{},\"bind_as\":{}}}",
                        encode_world_view(&w.view),
                        w.bindable,
                        json_str(&w.bind_as)
                    )
                })
                .collect();
            format!("[{}]", items.join(","))
        }
        Data::World(wb) => format!(
            "{{\"view\":{},\"bound_by\":{}}}",
            encode_world_view(&wb.view),
            wb.bound_by.map_or("null".to_owned(), |b| json_str(b.as_str()))
        ),
        Data::Job(j) => encode_job_view(j),
        Data::Jobs(js) => {
            let items: Vec<String> = js.iter().map(encode_job_view).collect();
            format!("[{}]", items.join(","))
        }
        Data::Decoded(d) => format!(
            "{{\"id\":{},\"prefix\":{},\"type_name\":{},\"storage\":{},\"body\":{}}}",
            json_str(&d.id.0),
            json_str(&d.prefix.0),
            json_str(&d.type_name),
            json_str(&d.storage),
            json_str(&d.body)
        ),
        Data::RefusalInfo(r) => format!(
            "{{\"code\":{},\"exit\":{},\"what\":{},\"fix_hint\":{}}}",
            json_str(&r.code.to_string()),
            r.exit.0,
            json_str(&r.what),
            json_str(&r.fix_hint)
        ),
        Data::Plan(p) => encode_canonical(&p.to_value())?,
        Data::Empty => unreachable!(),
    };
    Ok(format!("{{{}:{}}}", json_str(tag), inner))
}

fn encode_omitted(o: &Omitted) -> Result<String, String> {
    Ok(format!(
        "{{\"name\":{},\"bytes\":{},\"drilldown\":{}}}",
        json_str(&o.name.0),
        o.bytes,
        encode_canonical(&o.drilldown.to_value())?
    ))
}

fn encode_brief_item(item: &BriefItem) -> Result<String, String> {
    match item {
        BriefItem::Card(c) => Ok(format!(
            "{{\"card\":{}}}",
            String::from_utf8(c.p8_bytes()).map_err(|e| e.to_string())?
        )),
        BriefItem::Stale(s) => Ok(format!(
            "{{\"stale\":{}}}",
            encode_canonical(&s.to_value())?
        )),
        BriefItem::Ref(r) => Ok(format!(
            "{{\"ref\":{}}}",
            encode_canonical(&r.to_value())?
        )),
        BriefItem::Action(a) => Ok(format!("{{\"action\":{}}}", encode_next_action(a)?)),
    }
}

/// Parse strict declaration-order JSON (preserving object key order for `FMT-ENV-1`) while
/// rejecting duplicate keys, invalid escapes, raw controls, leading zeros, non-finite numbers,
/// excessive nesting (> 128), and trailing bytes.
pub fn parse_envelope_json(text: &str) -> Result<Value, String> {
    struct EnvJsonParser<'a> {
        bytes: &'a [u8],
        text: &'a str,
        pos: usize,
    }

    impl<'a> EnvJsonParser<'a> {
        fn skip_ws(&mut self) {
            while self.pos < self.bytes.len()
                && matches!(self.bytes[self.pos], b' ' | b'\t' | b'\r' | b'\n')
            {
                self.pos += 1;
            }
        }

        fn peek(&self) -> Option<u8> {
            self.bytes.get(self.pos).copied()
        }

        fn expect(&mut self, byte: u8) -> Result<(), String> {
            if self.peek() == Some(byte) {
                self.pos += 1;
                Ok(())
            } else {
                Err(format!("byte {}: expected '{}'", self.pos, byte as char))
            }
        }

        fn parse_value(&mut self, depth: usize) -> Result<Value, String> {
            self.skip_ws();
            match self.peek() {
                Some(b'n') => self.parse_literal("null", Value::Null),
                Some(b't') => self.parse_literal("true", Value::Bool(true)),
                Some(b'f') => self.parse_literal("false", Value::Bool(false)),
                Some(b'"') => self.parse_string().map(Value::Str),
                Some(b'[') => self.parse_array(depth),
                Some(b'{') => self.parse_object(depth),
                Some(b'-' | b'0'..=b'9') => self.parse_number(),
                _ => Err(format!("byte {}: expected JSON value", self.pos)),
            }
        }

        fn parse_literal(&mut self, word: &str, val: Value) -> Result<Value, String> {
            if self.text[self.pos..].starts_with(word) {
                self.pos += word.len();
                Ok(val)
            } else {
                Err(format!("byte {}: expected {word}", self.pos))
            }
        }

        fn parse_hex4(&mut self) -> Result<u16, String> {
            if self.pos + 4 > self.bytes.len() {
                return Err(format!("byte {}: truncated \\u escape", self.pos));
            }
            let slice = &self.text[self.pos..self.pos + 4];
            let v = u16::from_str_radix(slice, 16)
                .map_err(|_| format!("byte {}: invalid \\u escape", self.pos))?;
            self.pos += 4;
            Ok(v)
        }

        fn parse_string(&mut self) -> Result<String, String> {
            self.expect(b'"')?;
            let mut out = String::new();
            while self.pos < self.bytes.len() {
                let b = self.bytes[self.pos];
                match b {
                    b'"' => {
                        self.pos += 1;
                        return Ok(out);
                    }
                    b'\\' => {
                        self.pos += 1;
                        let esc = self
                            .peek()
                            .ok_or_else(|| format!("byte {}: truncated escape", self.pos))?;
                        self.pos += 1;
                        match esc {
                            b'"' => out.push('"'),
                            b'\\' => out.push('\\'),
                            b'/' => out.push('/'),
                            b'b' => out.push('\u{08}'),
                            b'f' => out.push('\u{0c}'),
                            b'n' => out.push('\n'),
                            b'r' => out.push('\r'),
                            b't' => out.push('\t'),
                            b'u' => {
                                let code = self.parse_hex4()?;
                                if (0xD800..=0xDBFF).contains(&code) {
                                    if !self.text[self.pos..].starts_with("\\u") {
                                        return Err(format!(
                                            "byte {}: unpaired high surrogate",
                                            self.pos
                                        ));
                                    }
                                    self.pos += 2;
                                    let low = self.parse_hex4()?;
                                    if !(0xDC00..=0xDFFF).contains(&low) {
                                        return Err(format!(
                                            "byte {}: invalid low surrogate",
                                            self.pos
                                        ));
                                    }
                                    let cp = 0x10000
                                        + ((u32::from(code) - 0xD800) << 10)
                                        + (u32::from(low) - 0xDC00);
                                    let ch = char::from_u32(cp).ok_or_else(|| {
                                        format!("byte {}: invalid unicode scalar", self.pos)
                                    })?;
                                    out.push(ch);
                                } else {
                                    let ch = char::from_u32(u32::from(code)).ok_or_else(|| {
                                        format!("byte {}: unpaired surrogate", self.pos)
                                    })?;
                                    out.push(ch);
                                }
                            }
                            _ => return Err(format!("byte {}: invalid escape", self.pos)),
                        }
                    }
                    c if c < 0x20 => {
                        return Err(format!("byte {}: unescaped control character", self.pos));
                    }
                    _ => {
                        let rest = &self.text[self.pos..];
                        let ch = rest
                            .chars()
                            .next()
                            .ok_or_else(|| format!("byte {}: invalid UTF-8", self.pos))?;
                        out.push(ch);
                        self.pos += ch.len_utf8();
                    }
                }
            }
            Err(format!("byte {}: unterminated string", self.pos))
        }

        fn parse_array(&mut self, depth: usize) -> Result<Value, String> {
            if depth >= canonical::MAX_DEPTH {
                return Err(format!("byte {}: nesting exceeds limit", self.pos));
            }
            self.expect(b'[')?;
            self.skip_ws();
            let mut items = Vec::new();
            if self.peek() == Some(b']') {
                self.pos += 1;
                return Ok(Value::Array(items));
            }
            loop {
                items.push(self.parse_value(depth + 1)?);
                self.skip_ws();
                match self.peek() {
                    Some(b',') => self.pos += 1,
                    Some(b']') => {
                        self.pos += 1;
                        return Ok(Value::Array(items));
                    }
                    _ => return Err(format!("byte {}: expected ',' or ']'", self.pos)),
                }
            }
        }

        fn parse_object(&mut self, depth: usize) -> Result<Value, String> {
            if depth >= canonical::MAX_DEPTH {
                return Err(format!("byte {}: nesting exceeds limit", self.pos));
            }
            self.expect(b'{')?;
            self.skip_ws();
            let mut items = Vec::new();
            let mut seen = BTreeSet::new();
            if self.peek() == Some(b'}') {
                self.pos += 1;
                return Ok(Value::Object(items));
            }
            loop {
                self.skip_ws();
                let key_at = self.pos;
                let key = self.parse_string()?;
                if !seen.insert(key.clone()) {
                    return Err(format!("byte {key_at}: duplicate object key '{key}'"));
                }
                self.skip_ws();
                self.expect(b':')?;
                let val = self.parse_value(depth + 1)?;
                items.push((key, val));
                self.skip_ws();
                match self.peek() {
                    Some(b',') => self.pos += 1,
                    Some(b'}') => {
                        self.pos += 1;
                        return Ok(Value::Object(items));
                    }
                    _ => return Err(format!("byte {}: expected ',' or '}}'", self.pos)),
                }
            }
        }

        fn digits(&mut self) -> usize {
            let start = self.pos;
            while matches!(self.peek(), Some(b'0'..=b'9')) {
                self.pos += 1;
            }
            self.pos - start
        }

        fn parse_number(&mut self) -> Result<Value, String> {
            let start = self.pos;
            if self.peek() == Some(b'-') {
                self.pos += 1;
            }
            let int_start = self.pos;
            let n = self.digits();
            if n == 0 {
                return Err(format!("byte {}: expected digit", self.pos));
            }
            if n > 1 && self.bytes[int_start] == b'0' {
                return Err(format!("byte {int_start}: leading zero in number"));
            }
            let mut integral = true;
            if self.peek() == Some(b'.') {
                integral = false;
                self.pos += 1;
                if self.digits() == 0 {
                    return Err(format!("byte {}: missing fraction digits", self.pos));
                }
            }
            if matches!(self.peek(), Some(b'e' | b'E')) {
                integral = false;
                self.pos += 1;
                if matches!(self.peek(), Some(b'+' | b'-')) {
                    self.pos += 1;
                }
                if self.digits() == 0 {
                    return Err(format!("byte {}: missing exponent digits", self.pos));
                }
            }
            let tok = &self.text[start..self.pos];
            if integral
                && let Ok(i) = tok.parse::<i128>()
                && (i128::from(i64::MIN)..=i128::from(u64::MAX)).contains(&i)
            {
                return Ok(Value::Int(i));
            }
            let x: f64 = tok
                .parse()
                .map_err(|_| format!("byte {start}: unparseable number"))?;
            if !x.is_finite() {
                return Err(format!("byte {start}: non-finite number"));
            }
            Ok(Value::Float(x))
        }
    }

    let mut p = EnvJsonParser {
        bytes: text.as_bytes(),
        text,
        pos: 0,
    };
    let val = p.parse_value(0)?;
    p.skip_ws();
    if p.pos != p.bytes.len() {
        return Err(format!("byte {}: trailing bytes after JSON value", p.pos));
    }
    Ok(val)
}

/// Extract the exact ordered list of keys from a JSON object string (preserving source order).
fn extract_top_level_object_keys(src: &str) -> Result<Vec<String>, String> {
    let b = src.as_bytes();
    let mut i = skip_ws(b, 0);
    if b.get(i) != Some(&b'{') {
        return Err("expected JSON object".to_owned());
    }
    i += 1;
    let mut keys = Vec::new();
    i = skip_ws(b, i);
    if b.get(i) == Some(&b'}') {
        return Ok(keys);
    }
    loop {
        i = skip_ws(b, i);
        let (k, next_i) = read_json_string(b, i)?;
        keys.push(k);
        i = skip_ws(b, next_i);
        if b.get(i) != Some(&b':') {
            return Err("expected ':' after object key".to_owned());
        }
        i = skip_ws(b, i + 1);
        i = skip_json_value(b, i)?;
        i = skip_ws(b, i);
        match b.get(i) {
            Some(&b',') => i += 1,
            Some(&b'}') => return Ok(keys),
            _ => return Err("expected ',' or '}' in JSON object".to_owned()),
        }
    }
}

fn extract_nested_object_keys(src: &str, outer_key: &str, inner_key: &str) -> Result<Vec<String>, String> {
    let outer_slice = extract_object_field_slice(src, outer_key)?;
    let inner_slice = extract_object_field_slice(outer_slice, inner_key)?;
    extract_top_level_object_keys(inner_slice)
}

fn extract_object_field_slice<'a>(src: &'a str, target: &str) -> Result<&'a str, String> {
    let b = src.as_bytes();
    let mut i = skip_ws(b, 0);
    if b.get(i) != Some(&b'{') {
        return Err("expected JSON object".to_owned());
    }
    i += 1;
    i = skip_ws(b, i);
    if b.get(i) == Some(&b'}') {
        return Err(format!("missing field '{target}'"));
    }
    loop {
        i = skip_ws(b, i);
        let (k, next_i) = read_json_string(b, i)?;
        i = skip_ws(b, next_i);
        if b.get(i) != Some(&b':') {
            return Err("expected ':'".to_owned());
        }
        let val_start = skip_ws(b, i + 1);
        let val_end = skip_json_value(b, val_start)?;
        if k == target {
            return Ok(&src[val_start..val_end]);
        }
        i = skip_ws(b, val_end);
        match b.get(i) {
            Some(&b',') => i += 1,
            Some(&b'}') => return Err(format!("missing field '{target}'")),
            _ => return Err("malformed JSON object".to_owned()),
        }
    }
}

fn skip_ws(b: &[u8], mut i: usize) -> usize {
    while i < b.len() && matches!(b[i], b' ' | b'\t' | b'\r' | b'\n') {
        i += 1;
    }
    i
}

fn read_json_string(b: &[u8], mut i: usize) -> Result<(String, usize), String> {
    if b.get(i) != Some(&b'"') {
        return Err("expected '\"'".to_owned());
    }
    i += 1;
    let start = i;
    while i < b.len() {
        match b[i] {
            b'"' => {
                let s = std::str::from_utf8(&b[start..i]).map_err(|e| e.to_string())?;
                return Ok((s.to_owned(), i + 1));
            }
            b'\\' => i += 2,
            _ => i += 1,
        }
    }
    Err("unterminated JSON string".to_owned())
}

fn skip_json_value(b: &[u8], mut i: usize) -> Result<usize, String> {
    i = skip_ws(b, i);
    match b.get(i) {
        Some(&b'"') => Ok(read_json_string(b, i)?.1),
        Some(&b'{') => {
            i += 1;
            let mut depth = 1usize;
            while i < b.len() && depth > 0 {
                match b[i] {
                    b'"' => i = read_json_string(b, i)?.1,
                    b'{' => {
                        depth += 1;
                        i += 1;
                    }
                    b'}' => {
                        depth -= 1;
                        i += 1;
                    }
                    _ => i += 1,
                }
            }
            if depth == 0 {
                Ok(i)
            } else {
                Err("unclosed '{'".to_owned())
            }
        }
        Some(&b'[') => {
            i += 1;
            let mut depth = 1usize;
            while i < b.len() && depth > 0 {
                match b[i] {
                    b'"' => i = read_json_string(b, i)?.1,
                    b'[' => {
                        depth += 1;
                        i += 1;
                    }
                    b']' => {
                        depth -= 1;
                        i += 1;
                    }
                    _ => i += 1,
                }
            }
            if depth == 0 {
                Ok(i)
            } else {
                Err("unclosed '['".to_owned())
            }
        }
        Some(_) => {
            while i < b.len() && !matches!(b[i], b',' | b'}' | b']' | b' ' | b'\t' | b'\r' | b'\n')
            {
                i += 1;
            }
            Ok(i)
        }
        None => Err("unexpected EOF in JSON value".to_owned()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use fforest_core::authz::Label;
    use fforest_core::authz::m1_subset::{EffectState, SendOutcome, derive_occurrence_id};
    use fforest_core::canonical::obj;
    use fforest_core::data_contract::{LicenceTierKey, MvcTier};
    use fforest_core::ids::{EstimatorId, LedgerCell, ServiceId};
    use fforest_core::refusal::{Arg, Milestone, REF_214, VerbKind, VerbSpec};

    fn fixture_verbs() -> VerbTable {
        VerbTable::new(
            vec![
                VerbSpec {
                    name: VerbId("triage".to_owned()),
                    milestone: Milestone::M0,
                    kind: VerbKind::Read,
                    args: vec![ArgName::new("--json").unwrap()],
                },
                VerbSpec {
                    name: VerbId("world list".to_owned()),
                    milestone: Milestone::M0,
                    kind: VerbKind::Read,
                    args: vec![ArgName::new("--json").unwrap()],
                },
                VerbSpec {
                    name: VerbId("effect request-authority".to_owned()),
                    milestone: Milestone::M1,
                    kind: VerbKind::Read,
                    args: vec![ArgName::new("<id>").unwrap(), ArgName::new("--card").unwrap()],
                },
            ],
            Milestone::M2,
        )
        .unwrap()
    }

    fn sample_anchor() -> AnchorView {
        let cells = Anchor::new(vec![(LedgerCell::new(1).unwrap(), 7, Digest32([0x11; 32]))]).unwrap();
        AnchorView {
            as_of: ForestTime::from_micros(1_767_225_600_000_000),
            build: BuildDigest(Digest32([0x22; 32])),
            cells,
            data_hash: Digest32([0x33; 32]),
            freshness: "current".to_owned(),
            stale_parents: vec![],
        }
    }

    fn sample_world() -> WorldView {
        WorldView::m1(ViewKind::Sim, Some(WorldId(Digest32([0x44; 32]))), None, None)
    }

    #[test]
    fn key_order_matches_fmt_env_1() {
        let env = Envelope::ok(
            VerbId("triage".to_owned()),
            SchemaId("triage.v1".to_owned()),
            sample_world(),
            sample_anchor(),
            Data::Empty,
            Epistemic::empty_data(CeilingId::new("M1").unwrap()),
        );
        let line = env.to_json_line().unwrap();
        let keys = extract_top_level_object_keys(line.trim()).unwrap();
        assert_eq!(
            keys.iter().map(String::as_str).collect::<Vec<_>>(),
            FMT_ENV_1_KEYS.to_vec()
        );
        validate(line.as_bytes(), &fixture_verbs()).unwrap();
    }

    #[test]
    fn flags_serialize_six_false() {
        let raw = String::from_utf8(NoClaimFlags.encode_json()).unwrap();
        let keys = extract_top_level_object_keys(&raw).unwrap();
        assert_eq!(
            keys.iter().map(String::as_str).collect::<Vec<_>>(),
            FLAG_KEYS.to_vec()
        );
        assert!(check_received_flags(raw.as_bytes()).is_ok());
    }

    #[test]
    fn true_flag_refuses_233() {
        let env = Envelope::ok(
            VerbId("triage".to_owned()),
            SchemaId("triage.v1".to_owned()),
            sample_world(),
            sample_anchor(),
            Data::Empty,
            Epistemic::empty_data(CeilingId::new("M1").unwrap()),
        );
        let tampered = env
            .to_json_line()
            .unwrap()
            .replace("\"carbon_verification_claim\":false", "\"carbon_verification_claim\":true");
        let errs = validate(tampered.as_bytes(), &fixture_verbs()).unwrap_err();
        assert!(errs.iter().any(|e| e.code == Some(REF_233) && e.exit == 8));
    }

    #[test]
    fn section_29_6_example_validates() {
        let refusal = Refusal::at(REF_214, "effect").unwrap();
        let ep = Epistemic {
            decision_grade: false,
            active_claim_ceiling: CeilingId::new("M2").unwrap(),
            non_decision_reasons: vec![NonDecisionReason::WorldNotReal],
            weakest_class: EvidenceClass::ModelledUncalibrated,
            weakest_color: Some(Color::Estimated {
                estimator: EstimatorId::new("fia.est.v1").unwrap(),
                dispersion: None,
            }),
            states: vec![KnowledgeState::Estimated],
            uu: vec![UuKind::FlipMargin],
            calibration: vec![CalibKind::Uncalibrated],
            families: vec![FamilyKind::World],
            absence: vec![],
            provenance: DataLaneProvenance {
                synthetic: true,
                mvc_tier: Some(MvcTier::Mvc0Wedge),
                license_ceiling: Some(LicenceTierKey::T1),
                confidentiality_join: Label::public(),
                notice_digest: None,
                coverage_gaps: vec![],
            },
        };
        let mut env = Envelope::refused(
            VerbId("triage".to_owned()),
            sample_world(),
            sample_anchor(),
            refusal,
            ep,
        );
        env.effect_state = Some(EffectStateView {
            occurrence: derive_occurrence_id(&Value::str("sim:w1"), "k1").unwrap(),
            state: EffectState::Prepared,
            attested_by: ServiceId::new("fforest-effects").unwrap(),
        });
        let line = env.to_json_line().unwrap();
        assert!(line.contains("\"v\":1"));
        assert!(line.contains("\"contract_version\":\"1.0.0\""));
        assert!(line.contains("\"status\":\"refused\""));
        assert!(line.contains("\"state\":\"prepared\""));
        assert!(line.contains("\"attested_by\":\"fforest-effects\""));
        validate(line.as_bytes(), &fixture_verbs()).unwrap();
    }

    #[test]
    fn epistemic_composes_fold_plus_provenance() {
        let fold = EpistemicFold {
            decision_grade: false,
            active_claim_ceiling: CeilingId::new("M1").unwrap(),
            non_decision_reasons: vec![NonDecisionReason::WorldNotReal],
            weakest_class: EvidenceClass::Derived,
            weakest_color: Some(Color::Estimated {
                estimator: EstimatorId::new("fia.est.v1").unwrap(),
                dispersion: None,
            }),
            states: vec![KnowledgeState::Estimated],
            uu: vec![UuKind::FlipMargin],
            calibration: vec![CalibKind::Uncalibrated],
            families: vec![FamilyKind::World],
            absence: vec![],
        };
        let prov = DataLaneProvenance::empty();
        let ep = Epistemic::compose(fold.clone(), prov.clone());
        assert_eq!(ep.decision_grade, fold.decision_grade);
        assert_eq!(ep.active_claim_ceiling, fold.active_claim_ceiling);
        assert_eq!(ep.non_decision_reasons, fold.non_decision_reasons);
        assert_eq!(ep.provenance, prov);
    }

    #[test]
    fn empty_data_epistemic() {
        let ep = Epistemic::empty_data(CeilingId::new("M1").unwrap());
        assert!(!ep.decision_grade);
        assert_eq!(ep.non_decision_reasons, vec![NonDecisionReason::EmptyData]);
        assert_eq!(ep.weakest_class, EvidenceClass::Assertion);
        assert!(ep.weakest_color.is_none());
        assert_eq!(ep.provenance, DataLaneProvenance::empty());
    }

    #[test]
    fn bare_number_in_data_rejected() {
        let env = Envelope::ok(
            VerbId("triage".to_owned()),
            SchemaId("triage.v1".to_owned()),
            sample_world(),
            sample_anchor(),
            Data::Empty,
            Epistemic::empty_data(CeilingId::new("M1").unwrap()),
        );
        let bad = env
            .to_json_line()
            .unwrap()
            .replace("\"data\":{}", "\"data\":{\"landbase\":{\"area_cm2\":12345}}");
        let errs = validate(bad.as_bytes(), &fixture_verbs()).unwrap_err();
        assert!(errs.iter().any(|e| e.message.contains("INV-ENV-2")));

        // Bare coordinates/Is/from outside exact structural shapes remain rejected.
        for payload in [
            "\"data\":{\"landbase\":{\"x\":10}}",
            "\"data\":{\"landbase\":{\"area\":{\"Is\":42}}}",
            "\"data\":{\"landbase\":{\"from\":7}}",
        ] {
            let injected = env.to_json_line().unwrap().replace("\"data\":{}", payload);
            let errs = validate(injected.as_bytes(), &fixture_verbs()).unwrap_err();
            assert!(
                errs.iter().any(|e| e.message.contains("INV-ENV-2")),
                "expected INV-ENV-2 rejection for {payload}"
            );
        }
    }

    #[test]
    fn fix_cmd_unregistered_verb_and_unknown_arg_rejected() {
        let env = Envelope::refused(
            VerbId("triage".to_owned()),
            sample_world(),
            sample_anchor(),
            Refusal::at(REF_214, "effect").unwrap(),
            Epistemic::empty_data(CeilingId::new("M1").unwrap()),
        );
        let base = env.to_json_line().unwrap();
        let bad_verb = base.replace(
            "\"fix_cmd\":null",
            "\"fix_cmd\":{\"verb\":\"not-a-verb\",\"argv\":[]}",
        );
        assert!(validate(bad_verb.as_bytes(), &fixture_verbs()).is_err());

        let bad_arg = base.replace(
            "\"fix_cmd\":null",
            "\"fix_cmd\":{\"verb\":\"triage\",\"argv\":[\"--bogus-flag\"]}",
        );
        assert!(validate(bad_arg.as_bytes(), &fixture_verbs()).is_err());
    }

    #[test]
    fn refusal_code_must_exist() {
        let env = Envelope::refused(
            VerbId("triage".to_owned()),
            sample_world(),
            sample_anchor(),
            Refusal::at(REF_214, "effect").unwrap(),
            Epistemic::empty_data(CeilingId::new("M1").unwrap()),
        );
        let bad = env
            .to_json_line()
            .unwrap()
            .replace("FFOREST-REF-214", "FFOREST-REF-999");
        assert!(validate(bad.as_bytes(), &fixture_verbs()).is_err());
    }

    #[test]
    fn exit_status_consistency() {
        let env = Envelope::ok(
            VerbId("triage".to_owned()),
            SchemaId("triage.v1".to_owned()),
            sample_world(),
            sample_anchor(),
            Data::Empty,
            Epistemic::empty_data(CeilingId::new("M1").unwrap()),
        );
        let base = env.to_json_line().unwrap();
        assert!(validate(base.replace("\"exit\":0", "\"exit\":7").as_bytes(), &fixture_verbs()).is_err());
        assert!(validate(base.replace("\"exit\":0", "\"exit\":1").as_bytes(), &fixture_verbs()).is_err());
    }

    #[test]
    fn indeterminate_exits_0_or_4() {
        let mut ep = Epistemic::empty_data(CeilingId::new("M1").unwrap());
        ep.states = vec![KnowledgeState::Indeterminate];
        let ok = Envelope::ok(
            VerbId("triage".to_owned()),
            SchemaId("triage.v1".to_owned()),
            sample_world(),
            sample_anchor(),
            Data::Empty,
            ep.clone(),
        );
        assert_eq!(ok.exit, ExitCode(0));
        let deg = Envelope::degraded(
            VerbId("triage".to_owned()),
            SchemaId("triage.v1".to_owned()),
            sample_world(),
            sample_anchor(),
            Data::Empty,
            ep,
        );
        assert_eq!(deg.exit, ExitCode(4));
        assert_ne!(ok.exit, ExitCode(9));
        assert_ne!(deg.exit, ExitCode(9));
    }

    #[test]
    fn effects_real_false_at_m1() {
        for kind in [
            ViewKind::Sim,
            ViewKind::Replay,
            ViewKind::Shadow,
            ViewKind::Real,
            ViewKind::Unbound,
        ] {
            let w = WorldView::m1(kind, None, None, None);
            assert!(!w.effects_real);
        }
    }

    #[test]
    fn untrusted_key_name_and_tty_disclaimer() {
        let mut env = Envelope::ok(
            VerbId("triage".to_owned()),
            SchemaId("triage.v1".to_owned()),
            sample_world(),
            sample_anchor(),
            Data::Empty,
            Epistemic::empty_data(CeilingId::new("M1").unwrap()),
        );
        env.untrusted.0.insert("note".to_owned(), "raw".to_owned());
        let line = env.to_json_line().unwrap();
        assert!(line.ends_with('\n'));
        assert!(line.contains("\"x-fforest-untrusted\":{\"note\":\"raw\"}"));
        let tty = env.render_tty();
        assert_eq!(tty.lines().last(), Some(DISCLAIMER));
    }

    #[test]
    fn event_values_and_structural_integers() {
        let j = EnvJobView {
            id: JobId("JOB-0123456789abcdef".to_owned()),
            verb: VerbId("triage".to_owned()),
            state: EnvJobState::Pending,
            progress: Ratio::new(1, 2).unwrap(),
            eta_s: Some(15),
            result: None,
        };
        let acc = Envelope::job_accepted(
            VerbId("triage".to_owned()),
            sample_world(),
            sample_anchor(),
            j,
            Epistemic::empty_data(CeilingId::new("M1").unwrap()),
        );
        assert_eq!(acc.event.0, "job.accepted");
        let line = acc.to_json_line().unwrap();
        validate(line.as_bytes(), &fixture_verbs()).unwrap();

        let batch = Envelope::batch_summary(
            VerbId("triage".to_owned()),
            sample_world(),
            sample_anchor(),
            Data::Empty,
            Epistemic::empty_data(CeilingId::new("M1").unwrap()),
        );
        assert_eq!(batch.event.0, "batch.summary");
    }

    #[test]
    fn cursor_context_clip_and_ceiling_guard() {
        let mut store = CursorStore::default();
        let body = CursorBody {
            query_digest: Digest32([1; 32]),
            anchor: Digest32([2; 32]),
            build: BuildDigest(Digest32([3; 32])),
            view: Digest32([4; 32]),
            last_key: "JOB-0001".to_owned(),
        };
        let cur = store.store(body.clone()).unwrap();
        assert_eq!(
            store.resume(false, cur, Digest32([1; 32]), Digest32([2; 32]), BuildDigest(Digest32([3; 32])), Digest32([4; 32])),
            Err(RefusalCode(330))
        );
        assert_eq!(
            store.resume(true, Cursor(Digest32([0xff; 32])), Digest32([1; 32]), Digest32([2; 32]), BuildDigest(Digest32([3; 32])), Digest32([4; 32])),
            Err(REF_110)
        );
        assert_eq!(
            store.resume(true, cur, Digest32([9; 32]), Digest32([2; 32]), BuildDigest(Digest32([3; 32])), Digest32([4; 32])),
            Err(REF_110)
        );
        assert_eq!(
            store.resume(true, cur, Digest32([1; 32]), Digest32([2; 32]), BuildDigest(Digest32([3; 32])), Digest32([4; 32])),
            Ok(&body)
        );

        let lines = vec!["aaaa".to_owned(), "bbbb".to_owned(), "cccc".to_owned()];
        let drill = CommandRef {
            verb: VerbId("triage".to_owned()),
            argv: vec![Arg::new("--json").unwrap()],
        };
        let (kept, page, nas) = clip_lines_to_budget(&lines, 8, false, drill.clone(), Some(cur));
        assert_eq!(kept.len(), 2);
        assert!(page.truncated);
        assert_eq!(page.bytes_used, 8);
        assert_eq!(page.omitted.len(), 1);
        assert_eq!(nas.len(), 1);

        let (kept_cnt, page_cnt, _) = clip_lines_to_budget(&lines, 8, true, drill, Some(cur));
        assert!(kept_cnt.is_empty());
        assert_eq!(page_cnt.total, 3);

        struct BlockSlug;
        impl CeilingGuard for BlockSlug {
            fn check(&self, key: &CeilingKey) -> Result<(), RefusalCode> {
                if key.slug == "policy-beats-slate" {
                    Err(RefusalCode(620))
                } else {
                    Ok(())
                }
            }
        }
        assert!(check_ceiling_keys(&[None], &BlockSlug).is_ok());
        assert_eq!(
            check_ceiling_keys(
                &[Some(CeilingKey {
                    slug: "policy-beats-slate".to_owned(),
                    scope: "m1".to_owned(),
                    receipt_task: None,
                })],
                &BlockSlug
            ),
            Err(RefusalCode(620))
        );
    }

    #[test]
    fn wrap_p8_leaf_bytes_and_send_outcome_snake() {
        let p8 = canonical::encode(&obj([("status", Value::str("ok"))])).unwrap();
        let env = wrap_p8_doc(
            VerbId("triage".to_owned()),
            SchemaId("triage.v1".to_owned()),
            sample_world(),
            sample_anchor(),
            &p8,
            Epistemic::empty_data(CeilingId::new("M1").unwrap()),
        )
        .unwrap();
        let line = env.to_json_line().unwrap();
        validate(line.as_bytes(), &fixture_verbs()).unwrap();
        assert_eq!(SendOutcome::ConfirmedSent.as_snake_str(), "confirmed_sent");
        assert_eq!(SendOutcome::ConfirmedNotSent.as_snake_str(), "confirmed_not_sent");
    }
}
