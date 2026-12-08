//! Supplied annual policy-to-forest transitions (partial BD-231/233).
//!
//! One transaction advances controller state, live trees, stand clocks and
//! regeneration obligations. Actor decisions receive only the current admitted
//! frame. Growth, observation and guard providers are trusted pure inputs; this
//! module is neither a sealed process nor a Real-world authority boundary.

mod actions;
pub mod commerce;
pub mod continuation;
pub mod harvest_resources;
mod record;
pub mod requirements;

use crate::wire::{ActorFrame, DecisionTier, TierAction};
use fforest_core::{
    ids::{Digest32, WorldKind},
    kernelctl::{DeterminismClass, KernelCtl, KernelStop, WorkBudget},
    refusal::{
        self, REF_110, REF_111, REF_118, REF_210, REF_218, REF_242, REF_308, REF_330, REF_701,
        Refusal, RefusalCode,
    },
    time::ForestTime,
};
use fforest_growth::{
    cycle::{
        CycleBatchReport, CycleClock, CycleError, CycleLimits, GrowthBoundary, advance_cycle_batch,
    },
    projection::{BoundFiveYearTerms, StepContext},
    regen::SurvivalTable,
    state::{TreeListKey, WorldTreeSlab},
};
use std::{collections::BTreeSet, fmt};

/// Pure actor interface; it has no world, horizon, growth terms or control seed.
/// Native implementations are trusted discovery code; cloning State must fork
/// all mutable controller state. The checked DAG adapter
/// in `policy` implements the same boundary without a layer back-edge.
pub trait Controller {
    type State: Clone;
    fn identity(&self) -> Digest32;
    fn bind(&self) -> Self::State;
    fn state_digest(&self, state: &Self::State) -> Result<Digest32, ControllerFailure>;
    fn validate_frame(&self, frame: &ActorFrame) -> Result<(), ControllerFailure>;
    fn decide(
        &self,
        state: &mut Self::State,
        frame: &ActorFrame,
        due: &[DecisionTier],
    ) -> Result<ControllerDecision, ControllerFailure>;
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ControllerFailure {
    pub code: RefusalCode,
    pub field: &'static str,
    pub detail: &'static str,
}
impl ControllerFailure {
    /// Convert this controller failure into a deterministic, catalogue-backed
    /// S0 [`Refusal`] with its exact spine exit code (never exit 1).
    pub fn to_refusal(&self) -> Refusal {
        let seg = sanitize_locator_segment(self.field);
        let where_ = format!("gym.env.controller.{seg}.ref{:03}", self.code.0);
        if refusal::row(self.code).is_some() && !self.code.is_retired() && self.code != REF_330 {
            return Refusal::at(self.code, where_).expect("owned controller refusal");
        }
        let fallback = if self.code.0 == 624 { REF_111 } else { REF_110 };
        Refusal::at(fallback, where_).expect("owned M0 controller fallback refusal")
    }
}

fn sanitize_locator_segment(raw: &str) -> String {
    let cleaned: String = raw
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '_' || c == '-' {
                c
            } else {
                '_'
            }
        })
        .collect();
    if cleaned.is_empty() {
        "field".to_owned()
    } else {
        cleaned
    }
}

impl fmt::Display for ControllerFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} at {}: {}", self.code, self.field, self.detail)
    }
}
impl std::error::Error for ControllerFailure {}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ProposedAction {
    pub tier: DecisionTier,
    /// Stable controller-local ordinal; preserves declaration order in a tier.
    pub ordinal: u32,
    pub action: TierAction,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ControllerDecision {
    pub source: Digest32,
    pub actions: Vec<ProposedAction>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EnvMode {
    Discovery,
    Evaluation,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EndKind {
    ExternalTruncation,
    AbsorbingEnd,
}
impl EndKind {
    /// An external horizon retains continuation; only absorption removes it.
    pub fn keeps_bootstrap(self) -> bool {
        self == Self::ExternalTruncation
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CheckKind {
    Units,
    GreenUp,
    Smz,
    Aac,
    Capacity,
    Cash,
    Authority,
}
pub const CHECK_ORDER: [CheckKind; 7] = [
    CheckKind::Units,
    CheckKind::GreenUp,
    CheckKind::Smz,
    CheckKind::Aac,
    CheckKind::Capacity,
    CheckKind::Cash,
    CheckKind::Authority,
];
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CheckVerdict {
    Pass,
    Fail,
    Indeterminate,
}
/// One supplied rule/evidence result. All seven checks are explicit; absent,
/// stale or indeterminate authority/feasibility is never treated as permission.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ActionCheck {
    pub kind: CheckKind,
    pub verdict: CheckVerdict,
    pub source: Digest32,
    pub available_at: ForestTime,
    pub valid_until: Option<ForestTime>,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ActionLog {
    pub proposed: ProposedAction,
    pub checks: Vec<ActionCheck>,
    /// True only if the entire annual transaction publishes successfully.
    pub applied: bool,
    pub refusal: Option<RefusalCode>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PlantByRule {
    pub within_days: u32,
    pub source: Digest32,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StandSetup {
    pub list: TreeListKey,
    /// Management rotation age at the opening. Physical cohort ages remain in
    /// packed tree metadata. Planting starts the new management rotation.
    pub rotation_age_y: u16,
    pub site_prep: crate::wire::SitePrepKind,
    pub retention_permille: u16,
    pub thin_waste: crate::wire::WastePolicy,
    pub plant_by: Option<PlantByRule>,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PlantByStatus {
    Open,
    Satisfied { at: ForestTime, planting: Digest32 },
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PlantByObligation {
    pub id: Digest32,
    pub list: TreeListKey,
    pub created_at: ForestTime,
    pub due_at: ForestTime,
    pub source: Digest32,
    pub status: PlantByStatus,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct EnvLimits {
    pub max_stands: usize,
    pub max_records: usize,
    pub max_actions: usize,
    pub max_obligations: usize,
    pub max_epochs: u32,
    pub max_step_bytes: usize,
}
impl Default for EnvLimits {
    fn default() -> Self {
        Self {
            max_stands: 4096,
            max_records: 1_000_000,
            max_actions: 4096,
            max_obligations: 65_536,
            max_epochs: 4096,
            max_step_bytes: 16 * 1024 * 1024,
        }
    }
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EnvironmentSpec {
    pub source: Digest32,
    pub mode: EnvMode,
    /// Supplied annual boundary. No action is evaluated at this boundary:
    /// decisions occupy [opening, horizon), with a final observation at H.
    pub horizon: GrowthBoundary,
    pub stands: Vec<StandSetup>,
    pub limits: EnvLimits,
}

#[derive(Clone, Copy)]
pub struct SuppliedSurvival<'a> {
    pub table: &'a SurvivalTable,
    pub available_at: ForestTime,
}
pub struct AnnualStep<'a> {
    pub closing: GrowthBoundary,
    pub due: &'a [DecisionTier],
    /// Immutable supplied model/observation recipe identities, bound into trace.
    pub growth_source: Digest32,
    pub observation_source: Digest32,
    pub survival: Option<SuppliedSurvival<'a>>,
    /// Trusted environment input, never an actor intent. Useful for supplied
    /// absorbing fixtures; this does not implement land sales or cash proceeds.
    pub absorbing_at_closing: bool,
}

struct Snapshot<S> {
    slab: WorldTreeSlab,
    clock: CycleClock,
    controller: S,
    controller_digest: Digest32,
    stands: Vec<StandSetup>,
    obligations: Vec<PlantByObligation>,
    observation: ActorFrame,
    at: GrowthBoundary,
    epochs: u32,
    ended: Option<EndKind>,
    trace: Digest32,
    commerce: Option<commerce::CommerceState>,
    harvest_resources: Option<harvest_resources::HarvestResourceState>,
}
impl<S: Clone> Clone for Snapshot<S> {
    fn clone(&self) -> Self {
        let slab = WorldTreeSlab::new(
            self.slab
                .keys()
                .iter()
                .map(|key| {
                    (
                        key.clone(),
                        self.slab.stand(key).expect("slab key").records().collect(),
                    )
                })
                .collect(),
        )
        .expect("copy of validated private slab");
        Self {
            slab,
            clock: self.clock.clone(),
            controller: self.controller.clone(),
            controller_digest: self.controller_digest,
            stands: self.stands.clone(),
            obligations: self.obligations.clone(),
            observation: self.observation.clone(),
            at: self.at,
            epochs: self.epochs,
            ended: self.ended,
            trace: self.trace,
            commerce: self.commerce.clone(),
            harvest_resources: self.harvest_resources.clone(),
        }
    }
}
impl<S> fmt::Debug for Snapshot<S> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Snapshot")
            .field("slab", &self.slab.digest())
            .field("controller", &self.controller_digest)
            .field("at", &self.at)
            .field("epochs", &self.epochs)
            .field("ended", &self.ended)
            .field("trace", &self.trace)
            .finish()
    }
}

/// An immutable view for trusted observation providers. In an annual callback
/// it describes the complete staged closing transaction, before publication.
/// Only the ActorFrame explicitly returned by the provider reaches the actor.
#[derive(Clone, Copy)]
pub struct ObservationState<'a> {
    boundary: GrowthBoundary,
    slab: &'a WorldTreeSlab,
    clock: &'a CycleClock,
    stands: &'a [StandSetup],
    commerce: Option<&'a commerce::CommerceState>,
    harvest_resources: Option<&'a harvest_resources::HarvestResourceState>,
}
impl<'a> ObservationState<'a> {
    pub fn boundary(&self) -> GrowthBoundary {
        self.boundary
    }
    pub fn slab(&self) -> &'a WorldTreeSlab {
        self.slab
    }
    pub fn clock(&self) -> &'a CycleClock {
        self.clock
    }
    pub fn stands(&self) -> &'a [StandSetup] {
        self.stands
    }
    pub fn commerce(&self) -> Option<&'a commerce::CommerceState> {
        self.commerce
    }
    pub fn harvest_resources(&self) -> Option<&'a harvest_resources::HarvestResourceState> {
        self.harvest_resources
    }
}
impl<S> Snapshot<S> {
    fn observation_state(&self) -> ObservationState<'_> {
        ObservationState {
            boundary: self.at,
            slab: &self.slab,
            clock: &self.clock,
            stands: &self.stands,
            commerce: self.commerce.as_ref(),
            harvest_resources: self.harvest_resources.as_ref(),
        }
    }
}
#[derive(Clone, Debug)]
pub struct AnnualEnvironment<S> {
    spec: EnvironmentSpec,
    policy: Digest32,
    binding: Digest32,
    opening_observation: Digest32,
    continuation: Option<std::sync::Arc<continuation::ContinuationHandoff>>,
    state: Snapshot<S>,
}
/// Opaque, in-process discovery checkpoint. It includes the complete physical
/// and controller state, open/satisfied obligations, final frame and trace root.
/// This is not the persisted FMT-GYMTRACE-1 format or a runtime checkpoint.
#[derive(Clone, Debug)]
pub struct Checkpoint<S> {
    binding: Digest32,
    policy: Digest32,
    state: Snapshot<S>,
    digest: Digest32,
}
impl<S> Checkpoint<S> {
    pub fn digest(&self) -> Digest32 {
        self.digest
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum EnvInitError {
    EmptyWorld,
    Roster,
    ClockBinding,
    MixedBoundary,
    World,
    InvalidStand,
    InvalidHorizon,
    Limit(&'static str),
    Observation(ControllerFailure),
    Encoding,
}

impl EnvInitError {
    /// Convert this environment initialization error into a deterministic,
    /// catalogue-backed S0 [`Refusal`] with its exact spine exit code (never exit 1).
    pub fn to_refusal(&self) -> Refusal {
        match self {
            Self::EmptyWorld => {
                Refusal::at(REF_110, "gym.env.init.empty_world").expect("owned refusal")
            }
            Self::Roster => Refusal::at(REF_110, "gym.env.init.roster").expect("owned refusal"),
            Self::ClockBinding => {
                Refusal::at(REF_110, "gym.env.init.clock_binding").expect("owned refusal")
            }
            Self::MixedBoundary => {
                Refusal::at(REF_110, "gym.env.init.mixed_boundary").expect("owned refusal")
            }
            Self::World => Refusal::at(REF_308, "gym.env.init.world").expect("owned refusal"),
            Self::InvalidStand => {
                Refusal::at(REF_110, "gym.env.init.invalid_stand").expect("owned refusal")
            }
            Self::InvalidHorizon => {
                Refusal::at(REF_110, "gym.env.init.invalid_horizon").expect("owned refusal")
            }
            Self::Limit(_) => Refusal::at(REF_111, "gym.env.init.limit").expect("owned refusal"),
            Self::Observation(err) => err.to_refusal(),
            Self::Encoding => Refusal::at(REF_218, "gym.env.init.encoding").expect("owned refusal"),
        }
    }
}

#[derive(Debug)]
pub enum StepFailure<E> {
    Controller(ControllerFailure),
    Invalid(&'static str),
    Resource(&'static str),
    Infeasible {
        code: RefusalCode,
        detail: &'static str,
    },
    RegenerationOverdue {
        obligation: Digest32,
        due_at: ForestTime,
    },
    Growth(CycleError<E>),
    Observation(ControllerFailure),
    Stopped(KernelStop),
    Encoding,
}
#[derive(Debug)]
pub struct StepError<E> {
    pub failure: StepFailure<E>,
    /// Proposed intents remain inspectable on refusal. No entry is applied
    /// when any guard, model, observation or final cancellation check fails.
    pub actions: Vec<ActionLog>,
}
impl<E> StepError<E> {
    pub fn code(&self) -> Option<RefusalCode> {
        match &self.failure {
            StepFailure::Controller(e) | StepFailure::Observation(e) => Some(e.code),
            StepFailure::Invalid(_) => Some(RefusalCode(612)),
            StepFailure::Resource(_) => Some(RefusalCode(624)),
            StepFailure::Infeasible { code, .. } => Some(*code),
            StepFailure::RegenerationOverdue { .. } => Some(RefusalCode(141)),
            _ => None,
        }
    }

    /// Convert this step failure into a deterministic, catalogue-backed S0
    /// [`Refusal`] with its exact spine exit code (never exit 1).
    pub fn to_refusal(&self) -> Refusal {
        match &self.failure {
            StepFailure::Controller(err) | StepFailure::Observation(err) => err.to_refusal(),
            StepFailure::Invalid(_) => {
                Refusal::at(REF_110, "gym.env.step.invalid.ref612").expect("owned refusal")
            }
            StepFailure::Resource(_) => {
                Refusal::at(REF_111, "gym.env.step.resource.ref624").expect("owned refusal")
            }
            StepFailure::Infeasible { code, .. } => {
                let where_ = format!("gym.env.step.infeasible.ref{:03}", code.0);
                if refusal::row(*code).is_some() && !code.is_retired() && *code != REF_330 {
                    Refusal::at(*code, where_).expect("owned infeasible refusal")
                } else {
                    Refusal::at(REF_210, where_).expect("owned fallback refusal")
                }
            }
            StepFailure::RegenerationOverdue { .. } => {
                let code = RefusalCode(141);
                let where_ = "gym.env.step.regeneration_overdue.ref141";
                if refusal::row(code).is_some() && !code.is_retired() {
                    Refusal::at(code, where_).expect("owned regen refusal")
                } else {
                    Refusal::at(REF_118, where_).expect("owned fallback refusal")
                }
            }
            StepFailure::Growth(_) => {
                Refusal::at(REF_701, "gym.env.step.growth").expect("owned refusal")
            }
            StepFailure::Stopped(KernelStop::Refused(r)) => r.clone(),
            StepFailure::Stopped(
                KernelStop::Cancelled { .. } | KernelStop::BudgetExhausted { .. },
            ) => Refusal::at(REF_242, "gym.env.step.stopped").expect("owned refusal"),
            StepFailure::Encoding => {
                Refusal::at(REF_218, "gym.env.step.encoding").expect("owned refusal")
            }
        }
    }
}

#[derive(Debug)]
pub struct StepReceipt {
    environment: Digest32,
    opening: Digest32,
    closing: Digest32,
    decision: Digest32,
    actions: Vec<ActionLog>,
    growth: CycleBatchReport,
    commerce: Option<commerce::CommercialStepReceipt>,
    harvest_resources: Option<harvest_resources::HarvestResourceReceipt>,
    observation: ActorFrame,
    ended: Option<EndKind>,
    remaining: WorkBudget,
    bytes: Vec<u8>,
    digest: Digest32,
    trace: Digest32,
}
impl StepReceipt {
    /// Initial environment identity already bound into the supplied step bytes.
    pub fn environment_binding(&self) -> Digest32 {
        self.environment
    }
    pub fn opening(&self) -> Digest32 {
        self.opening
    }
    pub fn closing(&self) -> Digest32 {
        self.closing
    }
    pub fn decision(&self) -> Digest32 {
        self.decision
    }
    pub fn actions(&self) -> &[ActionLog] {
        &self.actions
    }
    pub fn growth(&self) -> &CycleBatchReport {
        &self.growth
    }
    pub fn commerce(&self) -> Option<&commerce::CommercialStepReceipt> {
        self.commerce.as_ref()
    }
    pub fn harvest_resources(&self) -> Option<&harvest_resources::HarvestResourceReceipt> {
        self.harvest_resources.as_ref()
    }
    pub fn observation(&self) -> &ActorFrame {
        &self.observation
    }
    pub fn end(&self) -> Option<EndKind> {
        self.ended
    }
    pub fn remaining_budget(&self) -> WorkBudget {
        self.remaining
    }
    pub fn supplied_bytes(&self) -> &[u8] {
        &self.bytes
    }
    pub fn digest(&self) -> Digest32 {
        self.digest
    }
    pub fn trace_root(&self) -> Digest32 {
        self.trace
    }
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FinalObservation {
    pub end: EndKind,
    pub observation: ActorFrame,
    pub trace_root: Digest32,
}
#[derive(Debug)]
#[allow(clippy::large_enum_variant)]
pub enum Transition {
    Advanced(StepReceipt),
    Ended(FinalObservation),
}

impl<S: Clone> AnnualEnvironment<S> {
    pub fn new<C: Controller<State = S>>(
        controller: &C,
        slab: WorldTreeSlab,
        clock: CycleClock,
        observation: ActorFrame,
        mut spec: EnvironmentSpec,
    ) -> Result<Self, EnvInitError> {
        if slab.keys().is_empty() {
            return Err(EnvInitError::EmptyWorld);
        }
        let defaults = EnvLimits::default();
        if spec.limits.max_stands > defaults.max_stands
            || spec.limits.max_records > defaults.max_records
            || spec.limits.max_actions > defaults.max_actions
            || spec.limits.max_obligations > defaults.max_obligations
            || spec.limits.max_epochs > defaults.max_epochs
            || spec.limits.max_step_bytes > defaults.max_step_bytes
        {
            return Err(EnvInitError::Limit(
                "declared limits exceed the supported ceiling",
            ));
        }
        if slab.keys().len() > spec.limits.max_stands {
            return Err(EnvInitError::Limit("stands"));
        }
        if record_count(&slab) > spec.limits.max_records {
            return Err(EnvInitError::Limit("records"));
        }
        if clock.slab_digest() != slab.digest() {
            return Err(EnvInitError::ClockBinding);
        }
        spec.stands.sort_unstable_by(|a, b| a.list.cmp(&b.list));
        if spec.stands.iter().map(|s| &s.list).ne(slab.keys().iter())
            || clock
                .entries()
                .iter()
                .map(|s| &s.context.list)
                .ne(slab.keys().iter())
        {
            return Err(EnvInitError::Roster);
        }
        let first = &clock.entries()[0];
        if matches!(
            first.context.world,
            WorldKind::Real { .. } | WorldKind::Replay { .. }
        ) {
            return Err(EnvInitError::World);
        }
        // Actor stand names are unambiguous in this annual world. Replicate
        // realizations belong in separate environments, not duplicate names.
        let mut names = BTreeSet::new();
        for (stand, boundary) in spec.stands.iter().zip(clock.entries()) {
            if !names.insert(stand.list.stand.clone())
                || stand.retention_permille > 1000
                || stand.plant_by.as_ref().is_some_and(|p| p.within_days == 0)
            {
                return Err(EnvInitError::InvalidStand);
            }
            if boundary.on != first.on
                || boundary.context.from != first.context.from
                || boundary.context.calendar != first.context.calendar
            {
                return Err(EnvInitError::MixedBoundary);
            }
        }
        let at = GrowthBoundary {
            at: first.context.from,
            on: first.on,
        };
        let years = spec
            .horizon
            .on
            .year()
            .checked_sub(at.on.year())
            .ok_or(EnvInitError::InvalidHorizon)?;
        if years <= 0
            || years as u32 > spec.limits.max_epochs
            || spec.horizon.at <= at.at
            || spec.horizon.on
                != first
                    .context
                    .calendar
                    .year_boundary()
                    .in_year(spec.horizon.on.year())
        {
            return Err(EnvInitError::InvalidHorizon);
        }
        admit_frame(controller, &observation, at.at).map_err(EnvInitError::Observation)?;
        let opening_observation =
            record::opening_observation(&observation).map_err(|_| EnvInitError::Encoding)?;
        let policy_state = controller.bind();
        let controller_digest = controller
            .state_digest(&policy_state)
            .map_err(EnvInitError::Observation)?;
        let policy = controller.identity();
        let mut state = Snapshot {
            slab,
            clock,
            controller: policy_state,
            controller_digest,
            stands: spec.stands.clone(),
            obligations: Vec::new(),
            observation,
            at,
            epochs: 0,
            ended: None,
            trace: Digest32::default(),
            commerce: None,
            harvest_resources: None,
        };
        let binding = record::binding(&spec, policy, &state).map_err(|_| EnvInitError::Encoding)?;
        state.trace = binding;
        Ok(Self {
            spec,
            policy,
            binding,
            opening_observation,
            continuation: None,
            state,
        })
    }
    pub fn slab(&self) -> &WorldTreeSlab {
        &self.state.slab
    }
    pub fn clock(&self) -> &CycleClock {
        &self.state.clock
    }
    pub fn controller_state(&self) -> &S {
        &self.state.controller
    }
    pub fn observation(&self) -> &ActorFrame {
        &self.state.observation
    }
    /// Explicit driver view of the current published state, including the
    /// original opening. It neither modifies nor adds channels to ActorFrame.
    pub fn observation_state(&self) -> ObservationState<'_> {
        self.state.observation_state()
    }
    /// Canonical commitment to the actual initial actor frame, independent of
    /// policy identity. Later action-dependent observations may differ.
    pub fn opening_observation(&self) -> Digest32 {
        self.opening_observation
    }
    /// Opaque proof that this environment starts from an actual completed
    /// episode. It remains attached throughout the reference continuation.
    pub fn continuation(&self) -> Option<&continuation::ContinuationHandoff> {
        self.continuation.as_deref()
    }
    pub fn stands(&self) -> &[StandSetup] {
        &self.state.stands
    }
    pub fn obligations(&self) -> &[PlantByObligation] {
        &self.state.obligations
    }
    pub fn boundary(&self) -> GrowthBoundary {
        self.state.at
    }
    pub fn end(&self) -> Option<EndKind> {
        self.state.ended
    }
    pub fn trace_root(&self) -> Digest32 {
        self.state.trace
    }
    pub fn binding(&self) -> Digest32 {
        self.binding
    }
    /// The frozen episode setup, including initial stand management state.
    pub fn specification(&self) -> &EnvironmentSpec {
        &self.spec
    }
    pub fn policy_identity(&self) -> Digest32 {
        self.policy
    }

    pub fn checkpoint(&self) -> Result<Checkpoint<S>, RefusalCode> {
        if self.spec.mode != EnvMode::Discovery {
            return Err(RefusalCode(622));
        }
        let digest = record::checkpoint(self.binding, self.policy, &self.state)
            .map_err(|_| RefusalCode(612))?;
        Ok(Checkpoint {
            binding: self.binding,
            policy: self.policy,
            state: self.state.clone(),
            digest,
        })
    }
    pub fn restore<C: Controller<State = S>>(
        &mut self,
        controller: &C,
        checkpoint: &Checkpoint<S>,
    ) -> Result<(), RefusalCode> {
        if self.spec.mode != EnvMode::Discovery {
            return Err(RefusalCode(622));
        }
        if checkpoint.binding != self.binding
            || checkpoint.policy != self.policy
            || controller.identity() != self.policy
            || controller
                .state_digest(&checkpoint.state.controller)
                .map_err(|e| e.code)?
                != checkpoint.state.controller_digest
            || checkpoint.state.clock.slab_digest() != checkpoint.state.slab.digest()
            || record::checkpoint(self.binding, self.policy, &checkpoint.state)
                .map_err(|_| RefusalCode(612))?
                != checkpoint.digest
        {
            return Err(RefusalCode(612));
        }
        self.state = checkpoint.state.clone();
        Ok(())
    }

    /// Execute one complete annual transaction. Providers must be pure: rollback
    /// covers owned environment state, not external side effects in callbacks.
    /// The caller can carry the returned remaining budget to its next step.
    pub fn step<C, E, A, G, O>(
        &mut self,
        ctl: &KernelCtl<'_>,
        controller: &C,
        request: AnnualStep<'_>,
        admit: A,
        growth: G,
        mut observe: O,
    ) -> Result<Transition, StepError<E>>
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
        self.step_observed(ctl, controller, request, None, admit, growth, |state| {
            observe(state.slab(), state.clock(), state.stands())
        })
    }

    /// Execute one annual transaction whose observer can read all owned
    /// closing state. An attached commercial book still requires explicit
    /// commercial input. Resource availability is never added to actor channels
    /// implicitly: the returned ActorFrame passes the usual schema/time checks.
    #[allow(clippy::too_many_arguments)]
    pub fn step_observed<C, E, A, G, O>(
        &mut self,
        ctl: &KernelCtl<'_>,
        controller: &C,
        request: AnnualStep<'_>,
        commerce: Option<commerce::CommercialStepInput<'_>>,
        admit: A,
        growth: G,
        observe: O,
    ) -> Result<Transition, StepError<E>>
    where
        C: Controller<State = S>,
        A: FnMut(&ActorFrame, &ProposedAction) -> [ActionCheck; 7],
        G: FnMut(&WorldTreeSlab, &StepContext, &[ActionLog]) -> Result<BoundFiveYearTerms, E>,
        O: FnMut(ObservationState<'_>) -> Result<ActorFrame, ControllerFailure>,
    {
        self.step_with_batch_admission(
            ctl,
            controller,
            request,
            commerce,
            admit,
            |_, _, _, _| Ok(None),
            growth,
            observe,
        )
    }

    /// The optional batch guard reads the exact decoded physical requests. It
    /// runs against the unchanged opening before any harvest or growth commits.
    /// The ordinary step API retains its original per-action admission order.
    #[allow(clippy::too_many_arguments)]
    fn step_with_batch_admission<C, E, A, B, G, O>(
        &mut self,
        ctl: &KernelCtl<'_>,
        controller: &C,
        request: AnnualStep<'_>,
        commerce_input: Option<commerce::CommercialStepInput<'_>>,
        mut admit: A,
        mut batch_admit: B,
        mut growth: G,
        mut observe: O,
    ) -> Result<Transition, StepError<E>>
    where
        C: Controller<State = S>,
        A: FnMut(&ActorFrame, &ProposedAction) -> [ActionCheck; 7],
        B: FnMut(
            &Self,
            &[ActionLog],
            &[fforest_growth::cycle::AnnualCycleRequest<'_>],
            &mut fforest_core::kernelctl::WorkMeter<'_>,
        ) -> Result<Option<requirements::RequiredBatch>, StepFailure<E>>,
        G: FnMut(&WorldTreeSlab, &StepContext, &[ActionLog]) -> Result<BoundFiveYearTerms, E>,
        O: FnMut(ObservationState<'_>) -> Result<ActorFrame, ControllerFailure>,
    {
        if let Some(end) = self.state.ended {
            return Ok(Transition::Ended(FinalObservation {
                end,
                observation: self.state.observation.clone(),
                trace_root: self.state.trace,
            }));
        }
        let mut logs = Vec::new();
        let result = (|| {
            let mut meter = ctl.meter();
            meter.checkpoint().map_err(StepFailure::Stopped)?;
            if controller.identity() != self.policy {
                return Err(StepFailure::Invalid("controller identity"));
            }
            if ctl.now != self.state.at.at {
                return Err(StepFailure::Invalid("logical opening time"));
            }
            if !DeterminismClass::DeterministicPerIsa.satisfies(ctl.determinism) {
                return Err(StepFailure::Invalid(
                    "native growth cannot claim stronger determinism",
                ));
            }
            if self.state.epochs >= self.spec.limits.max_epochs {
                return Err(StepFailure::Resource("epochs"));
            }
            if request.closing.at > self.spec.horizon.at
                || request.closing.on > self.spec.horizon.on
                || request.closing.at <= ctl.now
                || request.closing.on.year()
                    != self
                        .state
                        .at
                        .on
                        .year()
                        .checked_add(1)
                        .ok_or(StepFailure::Invalid("civil year overflow"))?
                || request.closing.on
                    != self.state.clock.entries()[0]
                        .context
                        .calendar
                        .year_boundary()
                        .in_year(request.closing.on.year())
                || ((request.closing.on == self.spec.horizon.on)
                    != (request.closing.at == self.spec.horizon.at))
            {
                return Err(StepFailure::Invalid(
                    "closing must be the next annual boundary within the horizon",
                ));
            }
            if request.due.is_empty()
                || request.due.len() > 3
                || request.due.iter().collect::<BTreeSet<_>>().len() != request.due.len()
            {
                return Err(StepFailure::Invalid("due tiers"));
            }
            if self.state.clock.slab_digest() != self.state.slab.digest() {
                return Err(StepFailure::Invalid(
                    "physical state changed outside its clock",
                ));
            }
            if controller
                .state_digest(&self.state.controller)
                .map_err(StepFailure::Controller)?
                != self.state.controller_digest
            {
                return Err(StepFailure::Invalid(
                    "controller state changed outside its snapshot",
                ));
            }
            let charge = WorkBudget {
                stand_years: self.state.stands.len() as u64,
                solver_iters: 0,
            };
            meter.charge(charge).map_err(StepFailure::Stopped)?;
            if let Some(book) = &self.state.commerce {
                meter
                    .step_solver_iters(book.retained_work())
                    .map_err(StepFailure::Stopped)?;
            }
            if let Some(book) = &self.state.harvest_resources {
                meter
                    .step_solver_iters(book.retained_work())
                    .map_err(StepFailure::Stopped)?;
            }
            let opening = record::snapshot(&self.state).map_err(|_| StepFailure::Encoding)?;
            let mut staged = self.state.clone();
            let mut decision = controller
                .decide(&mut staged.controller, &staged.observation, request.due)
                .map_err(StepFailure::Controller)?;
            meter.checkpoint().map_err(StepFailure::Stopped)?;
            if decision.actions.len() > self.spec.limits.max_actions {
                return Err(StepFailure::Resource("actions"));
            }
            decision.actions.sort_by_key(|a| (a.tier, a.ordinal));
            if decision
                .actions
                .windows(2)
                .any(|p| (p[0].tier, p[0].ordinal) == (p[1].tier, p[1].ordinal))
                || decision
                    .actions
                    .iter()
                    .any(|a| !request.due.contains(&a.tier))
            {
                return Err(StepFailure::Invalid("action tier or duplicate ordinal"));
            }
            logs = decision
                .actions
                .into_iter()
                .map(|proposed| ActionLog {
                    proposed,
                    checks: Vec::new(),
                    applied: false,
                    refusal: None,
                })
                .collect();
            for log in &mut logs {
                meter.checkpoint().map_err(StepFailure::Stopped)?;
                // Abstention has no physical effect and requests no authority.
                if matches!(log.proposed.action, TierAction::Abstain { .. }) {
                    continue;
                }
                log.checks = admit(&staged.observation, &log.proposed).into();
                actions::check_guards(log, ctl.now)?;
                meter.checkpoint().map_err(StepFailure::Stopped)?;
            }
            let commerce = commerce::prepare(
                &mut staged,
                &mut logs,
                decision.source,
                request.closing,
                commerce_input,
                &mut meter,
            )
            .map_err(commerce::CommerceError::step_failure)?;
            let prepared = actions::prepare(
                &mut staged,
                &mut logs,
                decision.source,
                request.closing,
                request.survival,
                self.spec.limits,
            )?;
            meter.checkpoint().map_err(StepFailure::Stopped)?;
            let child_ctl = KernelCtl {
                budget: charge,
                ..*ctl
            };
            let requests = prepared.requests(
                &staged.clock,
                &staged.stands,
                request.closing,
                request.survival,
            )?;
            let harvest_resources = harvest_resources::prepare(
                &mut staged,
                &mut logs,
                &requests,
                request.closing,
                &mut meter,
            )
            .map_err(harvest_resources::HarvestResourceError::step_failure)?;
            if let Some(batch) = batch_admit(self, &logs, &requests, &mut meter)? {
                if batch.checks.len() != logs.len() {
                    return Err(StepFailure::Invalid("batch guard action roster"));
                }
                for (log, required) in logs.iter_mut().zip(&batch.checks) {
                    if matches!(log.proposed.action, TierAction::Abstain { .. }) {
                        continue;
                    }
                    requirements::merge_checks(&mut log.checks, required);
                }
                let mut refused = None;
                for log in &mut logs {
                    if let Err(error) = actions::check_guards(log, ctl.now) {
                        if refused.is_none() {
                            refused = Some(error);
                        }
                    }
                    meter.checkpoint().map_err(StepFailure::Stopped)?;
                }
                if let Some(error) = refused {
                    return Err(error);
                }
            }
            let cycle = advance_cycle_batch(
                &child_ctl,
                &mut staged.slab,
                &mut staged.clock,
                requests,
                CycleLimits {
                    max_world_lists: self.spec.limits.max_stands,
                    max_world_records: self.spec.limits.max_records,
                    max_requested_stands: self.spec.limits.max_stands,
                    max_new_cohorts: self.spec.limits.max_records,
                },
                |slab, context| growth(slab, context, &logs),
            )
            .map_err(StepFailure::Growth)?;
            meter.checkpoint().map_err(StepFailure::Stopped)?;
            harvest_resources::confirm(harvest_resources.as_ref(), &cycle, &mut meter)
                .map_err(harvest_resources::HarvestResourceError::step_failure)?;
            actions::finish(
                &mut staged,
                &prepared,
                &cycle,
                request.closing,
                self.spec.limits,
            )?;
            staged.at = request.closing;
            staged.epochs += 1;
            staged.controller_digest = controller
                .state_digest(&staged.controller)
                .map_err(StepFailure::Controller)?;
            staged.observation =
                observe(staged.observation_state()).map_err(StepFailure::Observation)?;
            admit_frame(controller, &staged.observation, staged.at.at)
                .map_err(StepFailure::Observation)?;
            staged.ended = if request.absorbing_at_closing {
                Some(EndKind::AbsorbingEnd)
            } else if staged.at == self.spec.horizon {
                Some(EndKind::ExternalTruncation)
            } else {
                None
            };
            let closing = record::snapshot(&staged).map_err(|_| StepFailure::Encoding)?;
            for log in &mut logs {
                log.applied = true;
            }
            let bytes = record::step(
                self.binding,
                self.policy,
                self.state.trace,
                opening,
                closing,
                decision.source,
                &logs,
                &cycle,
                &staged,
                &request,
                commerce.as_ref(),
                harvest_resources.as_ref(),
                ctl,
            )
            .map_err(|_| StepFailure::Encoding)?;
            if bytes.len() > self.spec.limits.max_step_bytes {
                return Err(StepFailure::Resource("step receipt bytes"));
            }
            let digest = Digest32::derive("FFOREST-SUPPLIED-ENV-1/step", &bytes);
            let mut chain = Vec::with_capacity(64);
            chain.extend_from_slice(&self.state.trace.0);
            chain.extend_from_slice(&digest.0);
            staged.trace = Digest32::derive("FFOREST-SUPPLIED-ENV-1/trace", &chain);
            let receipt = StepReceipt {
                environment: self.binding,
                opening,
                closing,
                decision: decision.source,
                actions: logs.clone(),
                growth: cycle,
                commerce,
                harvest_resources,
                observation: staged.observation.clone(),
                ended: staged.ended,
                remaining: meter.remaining(),
                bytes,
                digest,
                trace: staged.trace,
            };
            meter.checkpoint().map_err(StepFailure::Stopped)?;
            self.state = staged;
            Ok(Transition::Advanced(receipt))
        })();
        result.map_err(|failure| {
            for log in &mut logs {
                log.applied = false;
            }
            StepError {
                failure,
                actions: logs,
            }
        })
    }
}

fn record_count(slab: &WorldTreeSlab) -> usize {
    slab.keys()
        .iter()
        .map(|k| slab.stand(k).expect("slab key").records().len())
        .sum()
}
fn admit_frame<C: Controller>(
    controller: &C,
    frame: &ActorFrame,
    at: ForestTime,
) -> Result<(), ControllerFailure> {
    if frame.at != at {
        return Err(ControllerFailure {
            code: RefusalCode(108),
            field: "observation.at",
            detail: "frame must describe the current boundary",
        });
    }
    if frame.observations.len() > 4096 {
        return Err(ControllerFailure {
            code: RefusalCode(624),
            field: "observations",
            detail: "channel bound exceeded",
        });
    }
    let mut names = BTreeSet::new();
    for observation in &frame.observations {
        if observation.channel.0.is_empty()
            || observation.channel.0.len() > 1024
            || observation.channel.0.chars().any(char::is_control)
            || matches!(&observation.value, Some(crate::wire::Scalar::Id(v)) if v.len() > 1024)
            || matches!(&observation.value, Some(crate::wire::Scalar::Money(v)) if v.unit.code.len() > 1024)
        {
            return Err(ControllerFailure {
                code: RefusalCode(624),
                field: "observations",
                detail: "actor frame text exceeds its bound",
            });
        }
        if !names.insert(&observation.channel) {
            return Err(ControllerFailure {
                code: RefusalCode(612),
                field: "observations",
                detail: "duplicate actor channel",
            });
        }
        if observation.available_at > at {
            return Err(ControllerFailure {
                code: RefusalCode(108),
                field: "observations",
                detail: "future-known observation",
            });
        }
    }
    controller.validate_frame(frame)
}

#[cfg(test)]
mod refusal_adapter_tests {
    use super::*;

    #[test]
    fn every_env_init_and_step_error_maps_to_owned_refusal() {
        let cf612 = ControllerFailure {
            code: RefusalCode(612),
            field: "observations",
            detail: "duplicate",
        };
        let cf108 = ControllerFailure {
            code: RefusalCode(108),
            field: "observations",
            detail: "lookahead",
        };
        assert_eq!(cf108.to_refusal().code(), RefusalCode(108));

        let init_cases = [
            EnvInitError::EmptyWorld,
            EnvInitError::Roster,
            EnvInitError::ClockBinding,
            EnvInitError::MixedBoundary,
            EnvInitError::World,
            EnvInitError::InvalidStand,
            EnvInitError::InvalidHorizon,
            EnvInitError::Limit("stands"),
            EnvInitError::Observation(cf612.clone()),
            EnvInitError::Encoding,
        ];
        for err in init_cases {
            let r = err.to_refusal();
            let entry = refusal::row(r.code()).expect("catalogue row exists");
            assert_eq!(r.exit(), entry.exit);
            assert_ne!(r.exit().0, 1);
            assert!(!r.code().is_retired());
        }

        let step_cases: [StepError<()>; 8] = [
            StepError {
                failure: StepFailure::Controller(cf612.clone()),
                actions: Vec::new(),
            },
            StepError {
                failure: StepFailure::Invalid("bad"),
                actions: Vec::new(),
            },
            StepError {
                failure: StepFailure::Resource("budget"),
                actions: Vec::new(),
            },
            StepError {
                failure: StepFailure::Infeasible {
                    code: RefusalCode(620),
                    detail: "guard",
                },
                actions: Vec::new(),
            },
            StepError {
                failure: StepFailure::RegenerationOverdue {
                    obligation: Digest32([9; 32]),
                    due_at: ForestTime::from_micros(0),
                },
                actions: Vec::new(),
            },
            StepError {
                failure: StepFailure::Observation(cf108),
                actions: Vec::new(),
            },
            StepError {
                failure: StepFailure::Stopped(KernelStop::BudgetExhausted { at_step: 1 }),
                actions: Vec::new(),
            },
            StepError {
                failure: StepFailure::Encoding,
                actions: Vec::new(),
            },
        ];
        for err in step_cases {
            let r = err.to_refusal();
            let entry = refusal::row(r.code()).expect("catalogue row exists");
            assert_eq!(r.exit(), entry.exit);
            assert_ne!(r.exit().0, 1);
            assert!(!r.code().is_retired());
        }
    }
}
