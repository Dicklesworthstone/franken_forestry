//! Frozen supplied harvest requirements checked against complete annual batches.
//! The declarations are assumptions; they do not interpret law or grant authority.
mod continuation;
pub use continuation::{ContinuationRequirements, MAX_CONTINUATION_REQUIREMENT_BYTES};

use super::*;
use crate::wire::Action;
use fforest_core::{
    ids::StandId,
    kernelctl::WorkMeter,
    money::wide::{WideError, WideInt, WorkBudget as ExactBudget},
};
use fforest_growth::{
    cycle::AnnualCycleRequest,
    harvest::{HarvestPrescription, HarvestReport, prepare_harvest},
    state::TreeRecord,
};
use std::{cmp::Ordering, collections::BTreeMap, sync::Arc};
pub const MAX_REQUIREMENT_EDGES: usize = 65_536;
pub const MAX_REQUIREMENT_HISTORY_ROWS: usize = 65_536;
pub const MAX_REQUIREMENT_WORK_ROWS: usize = 4_000_000;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StandAdjacency {
    pub left: StandId,
    pub right: StandId,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HistoricalClearcut {
    pub occurrence: Digest32,
    pub stand: StandId,
    pub at: GrowthBoundary,
}
/// Complete annual-boundary history over [from_year, through). An empty list
/// without a coverage declaration never establishes absence of earlier cuts.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OpeningHarvestHistory {
    pub source: Digest32,
    pub available_at: ForestTime,
    pub from_year: i32,
    pub through: GrowthBoundary,
    pub clearcuts: Vec<HistoricalClearcut>,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ReforestationRule {
    PlantWithinDays(u32),
    NotRequired,
    Unknown,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StandRequirement {
    pub stand: StandId,
    /// Some(0) explicitly imposes no minimum; None means missing evidence.
    pub minimum_residual_ba_permille: Option<u16>,
    pub reforestation: ReforestationRule,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HarvestRequirementSpec {
    pub source: Digest32,
    pub available_at: ForestTime,
    pub green_up_years: u16,
    /// Nonzero final cuts per growth-calendar year across the entire world.
    pub annual_clearcut_limit: u16,
    /// Some(empty) is a complete edgeless topology; None is unknown.
    pub adjacency: Option<Vec<StandAdjacency>>,
    pub opening_history: Option<OpeningHarvestHistory>,
    pub stands: Vec<StandRequirement>,
}
#[derive(Clone, Debug)]
pub struct CheckedHarvestRequirements {
    spec: Arc<HarvestRequirementSpec>,
    environment: Digest32,
    opening: Digest32,
    opening_boundary: GrowthBoundary,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RequirementKind {
    GreenUp,
    AnnualClearcutLimit,
    ResidualBasalArea,
    Reforestation,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RequirementReason {
    MissingAdjacency,
    MissingOpeningHistory,
    IncompleteOpeningHistory,
    AdjacentCut {
        neighbour: StandId,
        year: i32,
    },
    AnnualLimitExceeded {
        cuts: u32,
        limit: u16,
    },
    MissingRetentionRule,
    ResidualBelowMinimum,
    MissingReforestationRule,
    MissingEnforcedPlantBy,
    PlantingDueBeforeNextDecision,
    OutstandingPlanting {
        obligation: Digest32,
        due_at: ForestTime,
    },
    OverduePlanting {
        obligation: Digest32,
        due_at: ForestTime,
    },
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RequirementStatus {
    Compliant,
    NonCompliant {
        code: RefusalCode,
        reason: RequirementReason,
    },
    Indeterminate {
        reason: RequirementReason,
    },
}
impl RequirementStatus {
    pub fn is_compliant(&self) -> bool {
        matches!(self, Self::Compliant)
    }
    fn verdict(&self) -> CheckVerdict {
        match self {
            Self::Compliant => CheckVerdict::Pass,
            Self::NonCompliant { .. } => CheckVerdict::Fail,
            Self::Indeterminate { .. } => CheckVerdict::Indeterminate,
        }
    }
    fn code(&self) -> Option<RefusalCode> {
        match self {
            Self::Compliant => None,
            Self::NonCompliant { code, .. } => Some(*code),
            Self::Indeterminate { .. } => Some(RefusalCode(607)),
        }
    }
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ActionKey {
    pub tier: DecisionTier,
    pub ordinal: u32,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RequirementFinding {
    pub kind: RequirementKind,
    pub stand: StandId,
    pub action: Option<ActionKey>,
    pub status: RequirementStatus,
    /// Pending future planting is unresolved but need not block an earlier step.
    pub blocks_step: bool,
}
/// Exact DBH²*TPA sums scaled by 2^447; the common pi/576 BA factor cancels.
/// Stored residuals include harvest packing effects, with no epsilon waiver.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RetentionProof {
    pub stand: StandId,
    pub harvest: Digest32,
    pub opening_records: Digest32,
    pub residual_records: Digest32,
    pub minimum_permille: u16,
    pub opening_weight: WideInt,
    pub residual_weight: WideInt,
}
#[derive(Clone, Debug)]
struct CutPreview {
    stand: StandId,
    action: ActionKey,
    harvest: Digest32,
    opening_records: Digest32,
    residual_records: Digest32,
    final_cut: bool,
    nonzero: bool,
}
/// One immutable, fully checked assessment. Retaining the diagnostics on
/// either a refusal or a committed step only moves a shared handle.
#[derive(Clone, Debug)]
pub struct HarvestAssessment {
    data: Arc<AssessmentData>,
}
#[derive(Debug)]
struct AssessmentData {
    rules: Arc<HarvestRequirementSpec>,
    environment: Digest32,
    opening: Digest32,
    trace: Digest32,
    at: GrowthBoundary,
    closing: GrowthBoundary,
    actions: Vec<ProposedAction>,
    findings: Vec<RequirementFinding>,
    retention: Vec<RetentionProof>,
    previews: Vec<CutPreview>,
    history: Vec<Digest32>,
    supplied_checks: Vec<Vec<ActionCheck>>,
    exact_work: u64,
    remaining: WorkBudget,
}
impl HarvestAssessment {
    pub fn rules(&self) -> &HarvestRequirementSpec {
        &self.data.rules
    }
    pub fn environment(&self) -> Digest32 {
        self.data.environment
    }
    pub fn opening_trace(&self) -> Digest32 {
        self.data.trace
    }
    pub fn at(&self) -> GrowthBoundary {
        self.data.at
    }
    pub fn closing(&self) -> GrowthBoundary {
        self.data.closing
    }
    pub fn findings(&self) -> &[RequirementFinding] {
        &self.data.findings
    }
    pub fn retention_proofs(&self) -> &[RetentionProof] {
        &self.data.retention
    }
    pub fn permits_step(&self) -> bool {
        self.findings()
            .iter()
            .all(|f| !f.blocks_step || f.status.is_compliant())
    }
    /// Existing annual receipt identities, in execution order.
    pub fn history(&self) -> &[Digest32] {
        &self.data.history
    }
    /// Independent checks before computed stand constraints strengthened them.
    pub fn supplied_checks(&self) -> &[Vec<ActionCheck>] {
        &self.data.supplied_checks
    }
    pub fn exact_work_used(&self) -> u64 {
        self.data.exact_work
    }
    pub fn remaining_budget(&self) -> WorkBudget {
        self.data.remaining
    }
}
/// Constructor-private association of enforced rules and the committed step.
/// A raw all-pass receipt cannot masquerade as guarded history.
#[derive(Debug)]
pub struct GuardedStep {
    step: StepReceipt,
    requirements: HarvestAssessment,
}
impl GuardedStep {
    pub fn step(&self) -> &StepReceipt {
        &self.step
    }
    pub fn requirements(&self) -> &HarvestAssessment {
        &self.requirements
    }
}
#[derive(Debug)]
#[allow(clippy::large_enum_variant)]
pub enum GuardedTransition {
    Advanced(GuardedStep),
    Ended(FinalObservation),
}
#[derive(Debug)]
pub struct GuardedStepError<E> {
    /// Keep the complete failed transaction, including the caller's growth
    /// error, off the successful return path. Move it out with `*error.step`.
    pub step: Box<StepError<E>>,
    pub requirements: Option<HarvestAssessment>,
}
pub struct RequirementContext<'a> {
    pub rules: &'a CheckedHarvestRequirements,
    pub history: &'a [&'a GuardedStep],
    pub exact_work_limit: u64,
}
#[derive(Clone, Debug)]
pub struct RequirementAudit {
    rules: Arc<HarvestRequirementSpec>,
    environment: Digest32,
    trace: Digest32,
    at: GrowthBoundary,
    findings: Vec<RequirementFinding>,
    history: Vec<Digest32>,
    remaining: WorkBudget,
}
impl RequirementAudit {
    pub fn rules(&self) -> &HarvestRequirementSpec {
        &self.rules
    }
    pub fn environment(&self) -> Digest32 {
        self.environment
    }
    pub fn trace_root(&self) -> Digest32 {
        self.trace
    }
    pub fn at(&self) -> GrowthBoundary {
        self.at
    }
    pub fn findings(&self) -> &[RequirementFinding] {
        &self.findings
    }
    pub fn is_compliant(&self) -> bool {
        self.findings.iter().all(|f| f.status.is_compliant())
    }
    pub fn history(&self) -> &[Digest32] {
        &self.history
    }
    pub fn remaining_budget(&self) -> WorkBudget {
        self.remaining
    }
}
#[derive(Debug)]
pub enum RequirementError {
    Invalid {
        code: RefusalCode,
        field: &'static str,
        detail: &'static str,
    },
    Arithmetic(WideError),
    Stopped(KernelStop),
}
impl RequirementError {
    pub fn code(&self) -> RefusalCode {
        match self {
            Self::Invalid { code, .. } => *code,
            Self::Arithmetic(e) => e.code(),
            Self::Stopped(_) => RefusalCode(242),
        }
    }
    fn step_failure<E>(self) -> StepFailure<E> {
        match self {
            Self::Stopped(stop) => StepFailure::Stopped(stop),
            Self::Invalid { code, detail, .. } => StepFailure::Infeasible { code, detail },
            Self::Arithmetic(e) => StepFailure::Infeasible {
                code: e.code(),
                detail: "exact residual-area proof exhausted its arithmetic budget",
            },
        }
    }
}
impl fmt::Display for RequirementError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {self:?}", self.code())
    }
}
impl std::error::Error for RequirementError {}
impl From<KernelStop> for RequirementError {
    fn from(e: KernelStop) -> Self {
        Self::Stopped(e)
    }
}
impl From<WideError> for RequirementError {
    fn from(e: WideError) -> Self {
        Self::Arithmetic(e)
    }
}
fn invalid(code: u16, field: &'static str, detail: &'static str) -> RequirementError {
    RequirementError::Invalid {
        code: RefusalCode(code),
        field,
        detail,
    }
}
fn unknown(reason: RequirementReason) -> RequirementStatus {
    RequirementStatus::Indeterminate { reason }
}
fn failed(reason: RequirementReason) -> RequirementStatus {
    RequirementStatus::NonCompliant {
        code: RefusalCode(606),
        reason,
    }
}

impl CheckedHarvestRequirements {
    pub fn freeze<S: Clone>(
        mut spec: HarvestRequirementSpec,
        env: &AnnualEnvironment<S>,
    ) -> Result<Self, RequirementError> {
        if spec.source == Digest32::default() {
            return Err(invalid(
                607,
                "requirements.source",
                "explicit rule source is missing",
            ));
        }
        if env.state.epochs != 0 || env.end().is_some() || spec.available_at > env.boundary().at {
            return Err(invalid(
                108,
                "requirements.freeze",
                "freeze known rules before the first annual decision",
            ));
        }
        if spec.stands.len() != env.stands().len()
            || spec
                .adjacency
                .as_ref()
                .is_some_and(|a| a.len() > MAX_REQUIREMENT_EDGES)
        {
            return Err(invalid(
                111,
                "requirements.roster",
                "rule roster or adjacency ceiling",
            ));
        }
        spec.stands.sort_by(|a, b| a.stand.cmp(&b.stand));
        let roster: BTreeSet<_> = env.stands().iter().map(|s| s.list.stand.clone()).collect();
        if spec.stands.iter().map(|s| &s.stand).ne(roster.iter())
            || spec.stands.iter().any(|s| {
                s.minimum_residual_ba_permille.is_some_and(|p| p > 1000)
                    || s.reforestation == ReforestationRule::PlantWithinDays(0)
            })
        {
            return Err(invalid(
                110,
                "requirements.stands",
                "one valid explicit rule row is required per stand",
            ));
        }
        if let Some(edges) = &mut spec.adjacency {
            for e in edges.iter_mut() {
                if e.left > e.right {
                    std::mem::swap(&mut e.left, &mut e.right);
                }
                if e.left == e.right || !roster.contains(&e.left) || !roster.contains(&e.right) {
                    return Err(invalid(
                        110,
                        "requirements.adjacency",
                        "self-edge or foreign stand",
                    ));
                }
            }
            edges.sort_by(|a, b| (&a.left, &a.right).cmp(&(&b.left, &b.right)));
            if edges.windows(2).any(|p| p[0] == p[1]) {
                return Err(invalid(
                    110,
                    "requirements.adjacency",
                    "duplicate undirected edge",
                ));
            }
        }
        if let Some(h) = &mut spec.opening_history {
            if h.clearcuts.len() > MAX_REQUIREMENT_HISTORY_ROWS {
                return Err(invalid(
                    111,
                    "requirements.opening_history",
                    "history row ceiling",
                ));
            }
            if h.source == Digest32::default()
                || h.clearcuts
                    .iter()
                    .any(|c| c.occurrence == Digest32::default())
            {
                return Err(invalid(
                    607,
                    "requirements.opening_history",
                    "explicit history or event source is missing",
                ));
            }
            if h.available_at > env.boundary().at
                || h.through != env.boundary()
                || h.from_year > env.boundary().on.year()
            {
                return Err(invalid(
                    108,
                    "requirements.opening_history",
                    "history coverage or availability does not reach opening",
                ));
            }
            let mut ids = BTreeSet::new();
            let mut dates = BTreeSet::new();
            for c in &h.clearcuts {
                if !roster.contains(&c.stand)
                    || !ids.insert(c.occurrence)
                    || !dates.insert((&c.stand, c.at.on.year()))
                    || c.at.at >= env.boundary().at
                    || c.at.on >= env.boundary().on
                    || c.at.on.year() < h.from_year
                    || c.at.on
                        != env.clock().entries()[0]
                            .context
                            .calendar
                            .year_boundary()
                            .in_year(c.at.on.year())
                {
                    return Err(invalid(
                        110,
                        "requirements.opening_history",
                        "invalid, repeated, foreign or out-of-coverage annual clearcut",
                    ));
                }
            }
            h.clearcuts.sort_by(|a, b| {
                (a.at.on, &a.stand, a.occurrence).cmp(&(b.at.on, &b.stand, b.occurrence))
            });
        }
        Ok(Self {
            spec: Arc::new(spec),
            environment: env.binding(),
            opening: snapshot(env)?,
            opening_boundary: env.boundary(),
        })
    }
    /// Normalized immutable declarations; this is an in-memory checked API.
    pub fn rules(&self) -> &HarvestRequirementSpec {
        &self.spec
    }
    pub fn environment(&self) -> Digest32 {
        self.environment
    }

    /// Ending does not discharge obligations. Future open planting stays
    /// Indeterminate, distinct from both compliance and an overdue breach.
    pub fn audit<S: Clone>(
        &self,
        ctl: &KernelCtl<'_>,
        env: &AnnualEnvironment<S>,
        history: &[&GuardedStep],
    ) -> Result<RequirementAudit, RequirementError> {
        if ctl.now != env.boundary().at {
            return Err(invalid(
                108,
                "requirements.time",
                "control must name the current boundary",
            ));
        }
        if !DeterminismClass::DeterministicPerIsa.satisfies(ctl.determinism) {
            return Err(invalid(
                220,
                "requirements.determinism",
                "harvest proofs retain per-ISA preview determinism",
            ));
        }
        let mut meter = ctl.meter();
        meter.step_solver_iters(self.history_work(env, history)? as u64)?;
        self.check_history(env, history, &mut meter)?;
        let mut findings: Vec<_> = history
            .iter()
            .flat_map(|s| {
                s.requirements
                    .findings()
                    .iter()
                    .filter(|f| f.blocks_step)
                    .cloned()
            })
            .collect();
        for o in env.obligations() {
            meter.checkpoint()?;
            let status = match o.status {
                PlantByStatus::Satisfied { at, .. } if at <= o.due_at => {
                    RequirementStatus::Compliant
                }
                PlantByStatus::Open if env.boundary().at <= o.due_at => {
                    unknown(RequirementReason::OutstandingPlanting {
                        obligation: o.id,
                        due_at: o.due_at,
                    })
                }
                _ => RequirementStatus::NonCompliant {
                    code: RefusalCode(141),
                    reason: RequirementReason::OverduePlanting {
                        obligation: o.id,
                        due_at: o.due_at,
                    },
                },
            };
            findings.push(RequirementFinding {
                kind: RequirementKind::Reforestation,
                stand: o.list.stand.clone(),
                action: None,
                status,
                blocks_step: false,
            });
        }
        let report = RequirementAudit {
            rules: Arc::clone(&self.spec),
            environment: self.environment,
            trace: env.trace_root(),
            at: env.boundary(),
            findings,
            history: history.iter().map(|s| s.step.digest()).collect(),
            remaining: meter.remaining(),
        };
        meter.checkpoint()?;
        Ok(report)
    }
    fn history_work<S: Clone>(
        &self,
        env: &AnnualEnvironment<S>,
        history: &[&GuardedStep],
    ) -> Result<usize, RequirementError> {
        if history.len() > 4096
            || env.binding() != self.environment
            || history.len() != env.state.epochs as usize
        {
            return Err(invalid(
                612,
                "requirements.history",
                "complete guarded history for this frozen environment is required",
            ));
        }
        let mut rows = env.stands().len() + env.obligations().len();
        for s in history {
            let equal_spec_work = if Arc::ptr_eq(&s.requirements.data.rules, &self.spec) {
                0
            } else {
                self.spec.stands.len()
                    + self.spec.adjacency.as_ref().map_or(0, Vec::len)
                    + self
                        .spec
                        .opening_history
                        .as_ref()
                        .map_or(0, |h| h.clearcuts.len())
            };
            rows = rows
                .checked_add(
                    1 + s.requirements.findings().len()
                        + s.requirements.data.previews.len()
                        + equal_spec_work,
                )
                .ok_or_else(|| invalid(111, "requirements.history", "history size overflow"))?;
        }
        if rows > MAX_REQUIREMENT_HISTORY_ROWS {
            return Err(invalid(111, "requirements.history", "history row ceiling"));
        }
        Ok(rows)
    }
    fn check_history<S: Clone>(
        &self,
        env: &AnnualEnvironment<S>,
        history: &[&GuardedStep],
        meter: &mut WorkMeter<'_>,
    ) -> Result<(), RequirementError> {
        let (mut trace, mut state, mut boundary) =
            (self.environment, self.opening, self.opening_boundary);
        for g in history {
            meter.checkpoint()?;
            let (s, a) = (&g.step, &g.requirements.data);
            if s.environment != self.environment
                || s.opening != state
                || a.environment != self.environment
                || (!Arc::ptr_eq(&a.rules, &self.spec) && a.rules != self.spec)
                || a.opening != state
                || a.trace != trace
                || a.at != boundary
                || !g.requirements.permits_step()
                || a.actions.iter().ne(s.actions.iter().map(|v| &v.proposed))
                || s.actions.iter().any(|v| !v.applied)
            {
                return Err(invalid(
                    612,
                    "requirements.history",
                    "foreign, omitted, reordered or unguarded annual step",
                ));
            }
            let mut chain = [0_u8; 64];
            chain[..32].copy_from_slice(&trace.0);
            chain[32..].copy_from_slice(&s.digest.0);
            trace = Digest32::derive("FFOREST-SUPPLIED-ENV-1/trace", &chain);
            let cuts: BTreeMap<_, _> = s
                .growth
                .stands()
                .iter()
                .filter_map(|s| s.harvest())
                .map(|c| {
                    let c = c.report();
                    (&c.context.list.stand, c)
                })
                .collect();
            if trace != s.trace
                || cuts.len() != a.previews.len()
                || a.previews.iter().any(|p| {
                    !cuts.get(&p.stand).is_some_and(|c| {
                        c.source == p.harvest
                            && Digest32(c.opening.0) == p.opening_records
                            && Digest32(c.closing.0) == p.residual_records
                            && (c.summary.removed_tpa > 0.0) == p.nonzero
                            && final_harvest_effect(c) == p.final_cut
                    })
                })
            {
                return Err(invalid(
                    612,
                    "requirements.history",
                    "guard evidence does not match the committed physical step",
                ));
            }
            state = s.closing;
            boundary = a.closing;
        }
        if trace != env.trace_root() || state != snapshot(env)? || boundary != env.boundary() {
            return Err(invalid(
                612,
                "requirements.history",
                "guarded history does not reach current state",
            ));
        }
        Ok(())
    }
}
fn snapshot<S: Clone>(env: &AnnualEnvironment<S>) -> Result<Digest32, RequirementError> {
    super::record::snapshot(&env.state)
        .map_err(|_| invalid(218, "requirements.snapshot", "snapshot encoding"))
}

pub(super) struct RequiredBatch {
    pub(super) checks: Vec<[Option<ActionCheck>; 7]>,
}

impl<S: Clone> AnnualEnvironment<S> {
    /// Execute the normal annual transaction with complete-batch harvest
    /// constraints. Independent unit/capacity/cash/authority checks still apply.
    #[allow(clippy::too_many_arguments)]
    pub fn step_with_requirements<C, E, A, G, O>(
        &mut self,
        ctl: &KernelCtl<'_>,
        controller: &C,
        request: AnnualStep<'_>,
        requirements: RequirementContext<'_>,
        admit: A,
        growth: G,
        mut observe: O,
    ) -> Result<GuardedTransition, GuardedStepError<E>>
    where
        C: Controller<State = S>,
        A: FnMut(&ActorFrame, &ProposedAction) -> [ActionCheck; 7],
        G: FnMut(&WorldTreeSlab, &StepContext, &[ActionLog]) -> Result<BoundFiveYearTerms, E>,
        O: FnMut(
            &WorldTreeSlab,
            &CycleClock,
            &[StandSetup],
        ) -> Result<ActorFrame, ControllerFailure>,
    {
        self.step_with_requirements_observed(
            ctl,
            controller,
            request,
            requirements,
            None,
            admit,
            growth,
            |state| observe(state.slab(), state.clock(), state.stands()),
        )
    }

    /// Compose complete harvest requirements with explicit closing-state
    /// observations and optional commercial input. The observer can select
    /// channels from physical resources and cash without bypassing either book.
    #[allow(clippy::too_many_arguments)]
    pub fn step_with_requirements_observed<C, E, A, G, O>(
        &mut self,
        ctl: &KernelCtl<'_>,
        controller: &C,
        request: AnnualStep<'_>,
        requirements: RequirementContext<'_>,
        commerce: Option<commerce::CommercialStepInput<'_>>,
        admit: A,
        growth: G,
        observe: O,
    ) -> Result<GuardedTransition, GuardedStepError<E>>
    where
        C: Controller<State = S>,
        A: FnMut(&ActorFrame, &ProposedAction) -> [ActionCheck; 7],
        G: FnMut(&WorldTreeSlab, &StepContext, &[ActionLog]) -> Result<BoundFiveYearTerms, E>,
        O: FnMut(ObservationState<'_>) -> Result<ActorFrame, ControllerFailure>,
    {
        self.step_with_requirement_admission(
            ctl,
            controller,
            request,
            requirements,
            commerce,
            admit,
            growth,
            observe,
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn step_with_requirement_admission<C, E, A, G, O>(
        &mut self,
        ctl: &KernelCtl<'_>,
        controller: &C,
        request: AnnualStep<'_>,
        requirements: RequirementContext<'_>,
        commerce: Option<commerce::CommercialStepInput<'_>>,
        admit: A,
        growth: G,
        observe: O,
    ) -> Result<GuardedTransition, GuardedStepError<E>>
    where
        C: Controller<State = S>,
        A: FnMut(&ActorFrame, &ProposedAction) -> [ActionCheck; 7],
        G: FnMut(&WorldTreeSlab, &StepContext, &[ActionLog]) -> Result<BoundFiveYearTerms, E>,
        O: FnMut(ObservationState<'_>) -> Result<ActorFrame, ControllerFailure>,
    {
        let mut assessment = None;
        let closing = request.closing;
        let result = self.step_with_batch_admission(
            ctl,
            controller,
            request,
            commerce,
            admit,
            |env, logs, requests, meter| {
                let report = requirements
                    .rules
                    .assess_batch(
                        env,
                        requirements.history,
                        logs,
                        requests,
                        closing,
                        requirements.exact_work_limit,
                        meter,
                    )
                    .map_err(RequirementError::step_failure)?;
                let batch = required_checks(&report, logs);
                let regeneration_failure = report
                    .findings()
                    .iter()
                    .find(|f| {
                        f.kind == RequirementKind::Reforestation
                            && f.blocks_step
                            && !f.status.is_compliant()
                    })
                    .and_then(|f| f.status.code());
                assessment = Some(report);
                if let Some(code) = regeneration_failure {
                    return Err(StepFailure::Infeasible {
                        code,
                        detail: "the transaction lacks enforceable timely planting",
                    });
                }
                Ok(Some(batch))
            },
            growth,
            observe,
        );
        match result {
            Ok(Transition::Advanced(step)) => Ok(GuardedTransition::Advanced(GuardedStep {
                step,
                requirements: assessment.expect("successful guarded step ran batch admission"),
            })),
            Ok(Transition::Ended(end)) => Ok(GuardedTransition::Ended(end)),
            Err(step) => Err(GuardedStepError {
                step: Box::new(step),
                requirements: assessment,
            }),
        }
    }
}
impl CheckedHarvestRequirements {
    #[allow(clippy::too_many_arguments)]
    fn assess_batch<S: Clone>(
        &self,
        env: &AnnualEnvironment<S>,
        history: &[&GuardedStep],
        logs: &[ActionLog],
        requests: &[AnnualCycleRequest<'_>],
        closing: GrowthBoundary,
        exact_work_limit: u64,
        meter: &mut WorkMeter<'_>,
    ) -> Result<HarvestAssessment, RequirementError> {
        let mut rows = self.history_work(env, history)?
            + self.spec.adjacency.as_ref().map_or(0, Vec::len)
            + self
                .spec
                .opening_history
                .as_ref()
                .map_or(0, |h| h.clearcuts.len())
            + logs.len();
        for r in requests.iter().filter(|r| r.harvest.is_some()) {
            let count = env
                .slab()
                .stand(&r.list)
                .ok_or_else(|| invalid(612, "requirements.requests", "foreign harvest list"))?
                .record_ids()
                .len();
            rows = rows
                .checked_add(count)
                .ok_or_else(|| invalid(111, "requirements.work", "preview work overflow"))?;
        }
        if rows > MAX_REQUIREMENT_WORK_ROWS {
            return Err(invalid(
                111,
                "requirements.work",
                "history and preview row ceiling",
            ));
        }
        meter.step_solver_iters(rows as u64)?;
        self.check_history(env, history, meter)?;
        let mut exact = ExactBudget::new(exact_work_limit)?;
        let mut findings = Vec::new();
        let mut retention = Vec::new();
        let mut previews = Vec::new();
        let mut final_cuts = BTreeSet::new();
        let mut planting = BTreeSet::new();
        let mut tightened: BTreeMap<StandId, u32> = BTreeMap::new();
        for log in logs {
            if let TierAction::Stand {
                stand,
                action: Action::Regenerate { within_d, .. },
            } = &log.proposed.action
            {
                tightened
                    .entry(stand.clone())
                    .and_modify(|d| *d = (*d).min(*within_d))
                    .or_insert(*within_d);
            }
        }
        for r in requests {
            meter.checkpoint()?;
            if r.establishment.is_some() {
                planting.insert(r.list.stand.clone());
            }
            let Some(harvest) = &r.harvest else {
                continue;
            };
            let prepared = prepare_harvest(env.slab(), harvest.clone()).map_err(|_| {
                invalid(
                    606,
                    "requirements.harvest",
                    "physical harvest preview refused",
                )
            })?;
            let cut = prepared.preview();
            let stand = &r.list.stand;
            let action = logs.iter().find(|l| matches!(&l.proposed.action,
                TierAction::Stand { stand: s, action: Action::FinalHarvest { .. } | Action::Thin { .. } } if s == stand))
                .ok_or_else(|| invalid(612, "requirements.harvest", "decoded cut lacks its proposed action"))?;
            let key = ActionKey {
                tier: action.proposed.tier,
                ordinal: action.proposed.ordinal,
            };
            let rule = &self.spec.stands[self
                .spec
                .stands
                .binary_search_by(|s| s.stand.cmp(stand))
                .expect("frozen roster")];
            let final_cut = final_harvest_effect(cut);
            let nonzero = cut.summary.removed_tpa > 0.0;
            if final_cut && nonzero {
                final_cuts.insert(stand.clone());
            }
            let status = if !nonzero {
                RequirementStatus::Compliant
            } else {
                match rule.minimum_residual_ba_permille {
                    None => unknown(RequirementReason::MissingRetentionRule),
                    Some(minimum) => {
                        let proof = retention_proof(env.slab(), cut, minimum, &mut exact, meter)?;
                        let actual = proof
                            .residual_weight
                            .mul(&WideInt::from_u128(1000), &mut exact)?;
                        let required = proof
                            .opening_weight
                            .mul(&WideInt::from_u128(u128::from(minimum)), &mut exact)?;
                        let enough = actual.cmp(&required, &mut exact)? != Ordering::Less;
                        retention.push(proof);
                        if enough {
                            RequirementStatus::Compliant
                        } else {
                            failed(RequirementReason::ResidualBelowMinimum)
                        }
                    }
                }
            };
            findings.push(RequirementFinding {
                kind: RequirementKind::ResidualBasalArea,
                stand: stand.clone(),
                action: Some(key.clone()),
                status,
                blocks_step: true,
            });
            if nonzero && final_cut {
                let setup = env
                    .stands()
                    .iter()
                    .find(|s| s.list == r.list)
                    .expect("decoded stand");
                let days = match (
                    setup.plant_by.as_ref().map(|p| p.within_days),
                    tightened.get(stand).copied(),
                ) {
                    (Some(a), Some(b)) => Some(a.min(b)),
                    (a, b) => a.or(b),
                };
                let status = match rule.reforestation {
                    ReforestationRule::Unknown => {
                        unknown(RequirementReason::MissingReforestationRule)
                    }
                    ReforestationRule::PlantWithinDays(_) if r.establishment.is_some() => {
                        // The decoded establishment occurs at this opening;
                        // no future promise is needed for planting done now.
                        RequirementStatus::Compliant
                    }
                    ReforestationRule::PlantWithinDays(limit) if days.is_none_or(|d| d > limit) => {
                        unknown(RequirementReason::MissingEnforcedPlantBy)
                    }
                    _ => {
                        if deadline(env.boundary().at, days)?.is_some_and(|at| at < closing.at)
                            && r.establishment.is_none()
                        {
                            failed(RequirementReason::PlantingDueBeforeNextDecision)
                        } else {
                            RequirementStatus::Compliant
                        }
                    }
                };
                findings.push(RequirementFinding {
                    kind: RequirementKind::Reforestation,
                    stand: stand.clone(),
                    action: Some(key.clone()),
                    status,
                    blocks_step: true,
                });
            }
            previews.push(CutPreview {
                stand: stand.clone(),
                action: key,
                harvest: cut.source,
                opening_records: Digest32(cut.opening.0),
                residual_records: Digest32(cut.closing.0),
                final_cut,
                nonzero,
            });
        }
        let at = env.boundary();
        let mut past: Vec<_> = self
            .spec
            .opening_history
            .as_ref()
            .map_or_else(Vec::new, |h| {
                h.clearcuts
                    .iter()
                    .map(|c| (c.stand.clone(), c.at.on.year()))
                    .collect()
            });
        for step in history {
            for cut in &step.requirements.data.previews {
                if cut.final_cut && cut.nonzero {
                    past.push((cut.stand.clone(), step.requirements.at().on.year()));
                }
            }
        }
        let total_cuts = u32::try_from(
            past.iter().filter(|(_, y)| *y == at.on.year()).count() + final_cuts.len(),
        )
        .map_err(|_| invalid(111, "requirements.annual_limit", "cut count overflow"))?;
        let mut neighbours: BTreeMap<StandId, Vec<StandId>> = BTreeMap::new();
        for edge in self.spec.adjacency.iter().flatten() {
            neighbours
                .entry(edge.left.clone())
                .or_default()
                .push(edge.right.clone());
            neighbours
                .entry(edge.right.clone())
                .or_default()
                .push(edge.left.clone());
        }
        let mut latest = BTreeMap::new();
        for (stand, year) in &past {
            latest
                .entry(stand.clone())
                .and_modify(|y: &mut i32| *y = (*y).max(*year))
                .or_insert(*year);
        }
        for p in previews.iter().filter(|p| p.final_cut && p.nonzero) {
            meter.checkpoint()?;
            findings.push(RequirementFinding {
                kind: RequirementKind::GreenUp,
                stand: p.stand.clone(),
                action: Some(p.action.clone()),
                status: self.green_up(&p.stand, at.on.year(), &neighbours, &latest, &final_cuts),
                blocks_step: true,
            });
            findings.push(RequirementFinding {
                kind: RequirementKind::AnnualClearcutLimit,
                stand: p.stand.clone(),
                action: Some(p.action.clone()),
                status: if total_cuts <= u32::from(self.spec.annual_clearcut_limit) {
                    RequirementStatus::Compliant
                } else {
                    failed(RequirementReason::AnnualLimitExceeded {
                        cuts: total_cuts,
                        limit: self.spec.annual_clearcut_limit,
                    })
                },
                blocks_step: true,
            });
        }
        for o in env
            .obligations()
            .iter()
            .filter(|o| o.status == PlantByStatus::Open)
        {
            meter.checkpoint()?;
            let due = deadline(at.at, tightened.get(&o.list.stand).copied())?
                .map_or(o.due_at, |d| d.min(o.due_at));
            let planted = planting.contains(&o.list.stand);
            let blocks = at.at > due || (due < closing.at && !planted);
            let status = if blocks {
                RequirementStatus::NonCompliant {
                    code: RefusalCode(141),
                    reason: RequirementReason::OverduePlanting {
                        obligation: o.id,
                        due_at: due,
                    },
                }
            } else if planted {
                RequirementStatus::Compliant
            } else {
                unknown(RequirementReason::OutstandingPlanting {
                    obligation: o.id,
                    due_at: due,
                })
            };
            findings.push(RequirementFinding {
                kind: RequirementKind::Reforestation,
                stand: o.list.stand.clone(),
                action: None,
                status,
                blocks_step: blocks,
            });
        }
        let data = AssessmentData {
            rules: Arc::clone(&self.spec),
            environment: self.environment,
            opening: snapshot(env)?,
            trace: env.trace_root(),
            at,
            closing,
            actions: logs.iter().map(|l| l.proposed.clone()).collect(),
            findings,
            retention,
            previews,
            history: history.iter().map(|s| s.step.digest()).collect(),
            supplied_checks: logs.iter().map(|l| l.checks.clone()).collect(),
            exact_work: exact.used(),
            remaining: meter.remaining(),
        };
        meter.checkpoint()?;
        Ok(HarvestAssessment {
            data: Arc::new(data),
        })
    }
    fn green_up(
        &self,
        stand: &StandId,
        year: i32,
        topology: &BTreeMap<StandId, Vec<StandId>>,
        latest: &BTreeMap<StandId, i32>,
        batch: &BTreeSet<StandId>,
    ) -> RequirementStatus {
        if self.spec.green_up_years == 0 {
            return RequirementStatus::Compliant;
        }
        if self.spec.adjacency.is_none() {
            return unknown(RequirementReason::MissingAdjacency);
        }
        let Some(neighbours) = topology.get(stand) else {
            return RequirementStatus::Compliant;
        };
        for n in neighbours {
            if batch.contains(n) {
                return failed(RequirementReason::AdjacentCut {
                    neighbour: n.clone(),
                    year,
                });
            }
        }
        for n in neighbours {
            if let Some(previous) = latest.get(n)
                && i64::from(year) - i64::from(*previous) < i64::from(self.spec.green_up_years)
            {
                return failed(RequirementReason::AdjacentCut {
                    neighbour: n.clone(),
                    year: *previous,
                });
            }
        }
        let from = i64::from(year) - i64::from(self.spec.green_up_years) + 1;
        if from < i64::from(self.opening_boundary.on.year()) {
            match &self.spec.opening_history {
                None => return unknown(RequirementReason::MissingOpeningHistory),
                Some(h) if i64::from(h.from_year) > from => {
                    return unknown(RequirementReason::IncompleteOpeningHistory);
                }
                _ => {}
            }
        }
        RequirementStatus::Compliant
    }
}
fn final_harvest_effect(cut: &HarvestReport) -> bool {
    // Positive thinning targets can still pack down to zero residual stock.
    // Such physical clearings incur the same guards as a labelled final cut.
    matches!(cut.prescription, HarvestPrescription::FinalHarvest { .. })
        || cut.summary.residual_tpa == 0.0
}

fn deadline(at: ForestTime, days: Option<u32>) -> Result<Option<ForestTime>, RequirementError> {
    days.map(|d| {
        at.checked_add_days(i64::from(d)).ok_or_else(|| {
            invalid(
                118,
                "requirements.regeneration",
                "plant-by timestamp overflow",
            )
        })
    })
    .transpose()
}
fn required_checks(report: &HarvestAssessment, logs: &[ActionLog]) -> RequiredBatch {
    RequiredBatch {
        checks: logs
            .iter()
            .map(|log| {
                let key = ActionKey {
                    tier: log.proposed.tier,
                    ordinal: log.proposed.ordinal,
                };
                let mut checks = std::array::from_fn(|_| None);
                for f in report
                    .findings()
                    .iter()
                    .filter(|f| f.action.as_ref() == Some(&key))
                {
                    let (i, kind) = match f.kind {
                        RequirementKind::GreenUp => (1, CheckKind::GreenUp),
                        RequirementKind::ResidualBasalArea => (2, CheckKind::Smz),
                        RequirementKind::AnnualClearcutLimit => (3, CheckKind::Aac),
                        RequirementKind::Reforestation => continue,
                    };
                    checks[i] = Some(ActionCheck {
                        kind,
                        verdict: f.status.verdict(),
                        source: report.rules().source,
                        available_at: report.at().at,
                        valid_until: Some(report.closing().at),
                    });
                }
                checks
            })
            .collect(),
    }
}
pub(super) fn merge_checks(supplied: &mut [ActionCheck], required: &[Option<ActionCheck>; 7]) {
    for (given, computed) in supplied.iter_mut().zip(required) {
        let Some(computed) = computed else {
            continue;
        };
        given.verdict = match (given.verdict, computed.verdict) {
            (CheckVerdict::Fail, _) | (_, CheckVerdict::Fail) => CheckVerdict::Fail,
            (CheckVerdict::Indeterminate, _) | (_, CheckVerdict::Indeterminate) => {
                CheckVerdict::Indeterminate
            }
            _ => CheckVerdict::Pass,
        };
        given.source = computed.source;
        given.available_at = given.available_at.max(computed.available_at);
        given.valid_until = match (given.valid_until, computed.valid_until) {
            (Some(a), Some(b)) => Some(a.min(b)),
            (a, b) => a.or(b),
        };
    }
}
fn retention_proof(
    slab: &WorldTreeSlab,
    cut: &HarvestReport,
    minimum: u16,
    exact: &mut ExactBudget,
    meter: &mut WorkMeter<'_>,
) -> Result<RetentionProof, RequirementError> {
    let stand = slab
        .stand(&cut.context.list)
        .ok_or_else(|| invalid(612, "requirements.retention", "unknown physical list"))?;
    let mut opening = WideInt::from_u128(0);
    let mut residual = WideInt::from_u128(0);
    let mut removals = cut.removals.iter().peekable();
    for (index, row) in stand.records().enumerate() {
        if index % 256 == 0 {
            meter.checkpoint()?;
        }
        let tpa = if removals
            .peek()
            .is_some_and(|r| r.opening.rec_id == row.rec_id)
        {
            removals.next().expect("peeked removal").residual_tpa
        } else {
            row.tpa
        };
        opening = opening.add(&basal_weight(row, row.tpa, exact)?, exact)?;
        residual = residual.add(&basal_weight(row, tpa, exact)?, exact)?;
    }
    Ok(RetentionProof {
        stand: cut.context.list.stand.clone(),
        harvest: cut.source,
        opening_records: Digest32(cut.opening.0),
        residual_records: Digest32(cut.closing.0),
        minimum_permille: minimum,
        opening_weight: opening,
        residual_weight: residual,
    })
}
fn dyadic(v: f32) -> (u32, i32) {
    let bits = v.to_bits();
    let frac = bits & ((1 << 23) - 1);
    let exp = ((bits >> 23) & 0xff) as i32;
    if exp == 0 {
        (frac, -149)
    } else {
        (frac | (1 << 23), exp - 127 - 23)
    }
}
fn basal_weight(row: TreeRecord, tpa: f32, exact: &mut ExactBudget) -> Result<WideInt, WideError> {
    // Slab and harvest validation guarantee finite nonnegative operands.
    // Three binary32 significands fit in 72 bits; exponent range fits WideInt.
    let (d, de) = dyadic(row.dbh_in);
    let (t, te) = dyadic(tpa);
    WideInt::from_u128(u128::from(d) * u128::from(d) * u128::from(t))
        .shl((2 * de + te + 447) as usize, exact)
}
