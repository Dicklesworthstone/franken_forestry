//! Frozen reference execution from an actual annual handoff.
//!
//! The ended source stays ended. A new environment inherits its operational
//! state and uses a predeclared reference controller; no balance, forest,
//! reservation, duty or opening observation is supplied by the caller at H.
mod record;

use super::*;
use commerce::{
    CommerceError, CommercialContinuationTerms, CommercialCredit, FrozenContinuationBook,
};
use fforest_core::kernelctl::WorkMeter;
use std::sync::Arc;

pub const MAX_CONTINUATION_RECORD_BYTES: usize = 16 * 1024 * 1024;

#[derive(Clone, Debug)]
pub struct ContinuationSpec {
    pub source: Digest32,
    pub available_at: ForestTime,
    pub horizon: GrowthBoundary,
    /// An attached source account requires an explicit extension, including an
    /// empty one when existing quotes and excluded carry already cover the tail.
    pub commerce: Option<CommercialContinuationTerms>,
}

/// A reference rule and its commercial premises frozen before the first source
/// decision. Each arm has its own environment binding; equal recipe digests
/// identify the same normalized rule independently of the source policy.
#[derive(Clone, Debug)]
pub struct FrozenContinuation {
    spec: ContinuationSpec,
    parent: Digest32,
    opening: GrowthBoundary,
    from: GrowthBoundary,
    reference_policy: Digest32,
    mode: EnvMode,
    limits: EnvLimits,
    commerce: Option<FrozenContinuationBook>,
    harvest_resources: Option<Digest32>,
    recipe: Digest32,
    bytes: Vec<u8>,
    digest: Digest32,
    remaining: WorkBudget,
}
impl FrozenContinuation {
    pub fn freeze<S: Clone, C: Controller>(
        ctl: &KernelCtl<'_>,
        parent: &AnnualEnvironment<S>,
        reference: &C,
        spec: ContinuationSpec,
    ) -> Result<Self, ContinuationError> {
        let mut meter = ctl.meter();
        meter.checkpoint()?;
        if !DeterminismClass::DeterministicPerIsa.satisfies(ctl.determinism) {
            return Err(invalid(
                220,
                "continuation.determinism",
                "per-ISA forest determinism is required",
            ));
        }
        if parent.state.epochs != 0
            || parent.end().is_some()
            || parent.trace_root() != parent.binding()
            || parent.continuation().is_some()
            || ctl.now != parent.boundary().at
            || spec.available_at > parent.boundary().at
        {
            return Err(invalid(
                108,
                "continuation.freeze",
                "freeze the reference rule in the pristine original episode",
            ));
        }
        if spec.source == Digest32::default() || reference.identity() == Digest32::default() {
            return Err(invalid(
                607,
                "continuation.source",
                "reference policy and source identities are required",
            ));
        }
        let calendar = &parent.clock().entries()[0].context.calendar;
        let years = spec
            .horizon
            .on
            .year()
            .checked_sub(parent.boundary().on.year());
        if spec.horizon.at <= parent.spec.horizon.at
            || spec.horizon.on <= parent.spec.horizon.on
            || spec.horizon.on != calendar.year_boundary().in_year(spec.horizon.on.year())
            || years.is_none_or(|y| y <= 0 || y as u32 > parent.spec.limits.max_epochs)
        {
            return Err(invalid(
                108,
                "continuation.horizon",
                "the future annual horizon must extend H within the original total epoch ceiling",
            ));
        }
        meter.step_solver_iters(1 + parent.stands().len() as u64)?;
        let commerce = match (parent.commerce(), &spec.commerce) {
            (None, None) => None,
            (Some(_), Some(extension)) => Some(FrozenContinuationBook::freeze(
                parent,
                extension,
                spec.horizon,
                &mut meter,
            )?),
            _ => {
                return Err(invalid(
                    607,
                    "continuation.commerce",
                    "future terms must explicitly extend the existing account and cannot create one",
                ));
            }
        };
        let mut frozen = Self {
            spec,
            parent: parent.binding(),
            opening: parent.boundary(),
            from: parent.spec.horizon,
            reference_policy: reference.identity(),
            mode: parent.spec.mode,
            limits: parent.spec.limits,
            commerce,
            harvest_resources: parent.harvest_resources().map(|book| book.binding()),
            recipe: Digest32::default(),
            bytes: Vec::new(),
            digest: Digest32::default(),
            remaining: meter.remaining(),
        };
        frozen.recipe = record::recipe(&frozen)?;
        frozen.bytes = record::plan(&frozen)?;
        frozen.digest = record::digest(&frozen.bytes);
        meter.checkpoint()?;
        Ok(frozen)
    }

    pub fn specification(&self) -> &ContinuationSpec {
        &self.spec
    }
    pub fn reference_policy(&self) -> Digest32 {
        self.reference_policy
    }
    pub fn recipe(&self) -> Digest32 {
        self.recipe
    }
    pub fn digest(&self) -> Digest32 {
        self.digest
    }
    pub fn p8_bytes(&self) -> &[u8] {
        &self.bytes
    }
    pub fn remaining_budget(&self) -> WorkBudget {
        self.remaining
    }

    /// Clone the actual operational handoff into a new reference episode.
    /// This neither restores nor resumes the ended source, in either mode.
    pub fn fork<S: Clone, C: Controller>(
        &self,
        ctl: &KernelCtl<'_>,
        parent: &AnnualEnvironment<S>,
        reference: &C,
    ) -> Result<ContinuationFork<C::State>, ContinuationError> {
        let mut meter = ctl.meter();
        meter.checkpoint()?;
        if !DeterminismClass::DeterministicPerIsa.satisfies(ctl.determinism) {
            return Err(invalid(
                220,
                "continuation.determinism",
                "per-ISA forest determinism is required",
            ));
        }
        if parent.binding() != self.parent
            || parent.continuation().is_some()
            || parent.end() != Some(EndKind::ExternalTruncation)
            || parent.boundary() != self.from
            || ctl.now != self.from.at
            || reference.identity() != self.reference_policy
            || parent.state.clock.slab_digest() != parent.state.slab.digest()
        {
            return Err(invalid(
                218,
                "continuation.handoff",
                "the actual completed source and reference controller must match the frozen plan",
            ));
        }
        charge_state(parent, &mut meter)?;
        let parent_snapshot = snapshot(parent)?;
        admit_frame(reference, parent.observation(), parent.boundary().at)
            .map_err(ContinuationError::Controller)?;
        let controller = reference.bind();
        let controller_digest = reference
            .state_digest(&controller)
            .map_err(ContinuationError::Controller)?;
        let commerce = match (&self.commerce, parent.commerce()) {
            (None, None) => None,
            (Some(plan), Some(actual)) => Some(plan.inherit(actual, &mut meter)?),
            _ => {
                return Err(invalid(
                    218,
                    "continuation.commerce",
                    "source account attachment changed",
                ));
            }
        };
        if parent.harvest_resources().map(|book| book.binding()) != self.harvest_resources {
            return Err(invalid(
                218,
                "continuation.harvest_resources",
                "the actual harvest resources must retain their original frozen terms",
            ));
        }
        let slab = WorldTreeSlab::new(
            parent
                .slab()
                .keys()
                .iter()
                .map(|key| {
                    (
                        key.clone(),
                        parent
                            .slab()
                            .stand(key)
                            .expect("private slab key")
                            .records()
                            .collect(),
                    )
                })
                .collect(),
        )
        .map_err(|_| {
            invalid(
                218,
                "continuation.forest",
                "invalid inherited packed forest",
            )
        })?;
        let source = record::anchor(self, parent, parent_snapshot)?;
        let spec = EnvironmentSpec {
            source,
            mode: self.mode,
            horizon: self.spec.horizon,
            stands: parent.stands().to_vec(),
            limits: self.limits,
        };
        let mut state = Snapshot {
            slab,
            clock: parent.clock().clone(),
            controller,
            controller_digest,
            stands: parent.stands().to_vec(),
            obligations: parent.obligations().to_vec(),
            observation: parent.observation().clone(),
            at: parent.boundary(),
            epochs: 0,
            ended: None,
            trace: Digest32::default(),
            commerce,
            harvest_resources: parent.state.harvest_resources.clone(),
        };
        let opening_observation =
            super::record::opening_observation(&state.observation).map_err(|_| {
                invalid(
                    218,
                    "continuation.observation",
                    "canonical observation encoding",
                )
            })?;
        let binding = super::record::binding(&spec, self.reference_policy, &state)
            .map_err(|_| invalid(218, "continuation.binding", "child environment encoding"))?;
        state.trace = binding;
        let child_opening = super::record::snapshot(&state)
            .map_err(|_| invalid(218, "continuation.snapshot", "child snapshot encoding"))?;
        let mut handoff = ContinuationHandoff {
            parent_binding: parent.binding(),
            parent_policy: parent.policy_identity(),
            parent_trace: parent.trace_root(),
            parent_snapshot,
            parent_opening: self.opening,
            boundary: self.from,
            child_binding: binding,
            child_opening,
            reference_policy: self.reference_policy,
            plan: self.digest,
            recipe: self.recipe,
            horizon: self.spec.horizon,
            available_at: self.spec.available_at,
            inherited_commerce: parent.commerce().map(|book| book.digest()),
            child_commerce: state.commerce.as_ref().map(|book| book.digest()),
            inherited_harvest_resources: parent.harvest_resources().map(|book| book.digest()),
            inherited_credits: parent
                .commerce()
                .map_or_else(Vec::new, |book| book.credited_receipts().cloned().collect()),
            inherited_obligations: parent.obligations().to_vec(),
            bytes: Vec::new(),
            digest: Digest32::default(),
        };
        handoff.bytes = record::handoff(&handoff)?;
        handoff.digest = record::digest(&handoff.bytes);
        let handoff = Arc::new(handoff);
        let environment = AnnualEnvironment {
            spec,
            policy: self.reference_policy,
            binding,
            opening_observation,
            continuation: Some(Arc::clone(&handoff)),
            state,
        };
        meter.checkpoint()?;
        Ok(ContinuationFork {
            environment,
            handoff,
            remaining: meter.remaining(),
        })
    }
}

#[derive(Debug)]
pub struct ContinuationFork<S> {
    environment: AnnualEnvironment<S>,
    handoff: Arc<ContinuationHandoff>,
    remaining: WorkBudget,
}
impl<S> ContinuationFork<S> {
    pub fn environment(&self) -> &AnnualEnvironment<S> {
        &self.environment
    }
    pub fn into_environment(self) -> AnnualEnvironment<S> {
        self.environment
    }
    pub fn receipt(&self) -> &ContinuationHandoff {
        &self.handoff
    }
    pub fn remaining_budget(&self) -> WorkBudget {
        self.remaining
    }
}

/// Constructor-private lineage between an ended source and a new continuation.
/// Bytes describe that relationship; there is no decoder that can create it.
#[derive(Clone, Debug)]
pub struct ContinuationHandoff {
    parent_binding: Digest32,
    parent_policy: Digest32,
    parent_trace: Digest32,
    parent_snapshot: Digest32,
    parent_opening: GrowthBoundary,
    boundary: GrowthBoundary,
    child_binding: Digest32,
    child_opening: Digest32,
    reference_policy: Digest32,
    plan: Digest32,
    recipe: Digest32,
    horizon: GrowthBoundary,
    available_at: ForestTime,
    inherited_commerce: Option<Digest32>,
    child_commerce: Option<Digest32>,
    inherited_harvest_resources: Option<Digest32>,
    inherited_credits: Vec<CommercialCredit>,
    inherited_obligations: Vec<PlantByObligation>,
    bytes: Vec<u8>,
    digest: Digest32,
}
impl ContinuationHandoff {
    pub fn parent_binding(&self) -> Digest32 {
        self.parent_binding
    }
    pub fn parent_policy(&self) -> Digest32 {
        self.parent_policy
    }
    pub fn parent_trace(&self) -> Digest32 {
        self.parent_trace
    }
    pub fn parent_snapshot(&self) -> Digest32 {
        self.parent_snapshot
    }
    pub fn parent_opening(&self) -> GrowthBoundary {
        self.parent_opening
    }
    pub fn boundary(&self) -> GrowthBoundary {
        self.boundary
    }
    pub fn child_binding(&self) -> Digest32 {
        self.child_binding
    }
    pub fn child_opening(&self) -> Digest32 {
        self.child_opening
    }
    pub fn reference_policy(&self) -> Digest32 {
        self.reference_policy
    }
    pub fn plan(&self) -> Digest32 {
        self.plan
    }
    pub fn recipe(&self) -> Digest32 {
        self.recipe
    }
    pub fn horizon(&self) -> GrowthBoundary {
        self.horizon
    }
    pub fn available_at(&self) -> ForestTime {
        self.available_at
    }
    pub fn inherited_commerce(&self) -> Option<Digest32> {
        self.inherited_commerce
    }
    pub fn child_commerce(&self) -> Option<Digest32> {
        self.child_commerce
    }
    /// Exact source resource usage inherited at H, including windows crossing H.
    pub fn inherited_harvest_resources(&self) -> Option<Digest32> {
        self.inherited_harvest_resources
    }
    pub fn inherited_credits(&self) -> &[CommercialCredit] {
        &self.inherited_credits
    }
    pub fn inherited_obligations(&self) -> &[PlantByObligation] {
        &self.inherited_obligations
    }
    pub fn p8_bytes(&self) -> &[u8] {
        &self.bytes
    }
    pub fn digest(&self) -> Digest32 {
        self.digest
    }

    /// Revalidate the actual source during a later value or requirement join.
    /// The caller must pass the remaining logical budget to its next phase.
    pub fn matches_source<S: Clone>(
        &self,
        ctl: &KernelCtl<'_>,
        parent: &AnnualEnvironment<S>,
    ) -> Result<WorkBudget, ContinuationError> {
        let mut meter = ctl.meter();
        meter.checkpoint()?;
        if ctl.now < self.boundary.at
            || parent.binding() != self.parent_binding
            || parent.policy_identity() != self.parent_policy
            || parent.trace_root() != self.parent_trace
            || parent.boundary() != self.boundary
            || parent.end() != Some(EndKind::ExternalTruncation)
            || parent.continuation().is_some()
        {
            return Err(invalid(
                218,
                "continuation.source",
                "foreign, unfinished or differently dated source episode",
            ));
        }
        charge_state(parent, &mut meter)?;
        if snapshot(parent)? != self.parent_snapshot
            || parent.commerce().map(|b| b.digest()) != self.inherited_commerce
            || parent.harvest_resources().map(|book| book.digest())
                != self.inherited_harvest_resources
            || parent.obligations() != self.inherited_obligations
            || parent
                .commerce()
                .map_or(!self.inherited_credits.is_empty(), |book| {
                    book.credited_receipts().ne(self.inherited_credits.iter())
                })
        {
            return Err(invalid(
                218,
                "continuation.source",
                "inherited state differs from the actual source handoff",
            ));
        }
        meter.checkpoint()?;
        Ok(meter.remaining())
    }
}

fn snapshot<S: Clone>(env: &AnnualEnvironment<S>) -> Result<Digest32, ContinuationError> {
    super::record::snapshot(&env.state)
        .map_err(|_| invalid(218, "continuation.snapshot", "source snapshot encoding"))
}
fn charge_state<S: Clone>(
    env: &AnnualEnvironment<S>,
    meter: &mut WorkMeter<'_>,
) -> Result<(), ContinuationError> {
    let rows = record_count(env.slab())
        .checked_add(env.stands().len())
        .and_then(|n| n.checked_add(env.obligations().len().saturating_mul(2)))
        .and_then(|n| n.checked_add(env.observation().observations.len()))
        .and_then(|n| n.checked_add(env.commerce().map_or(0, |b| b.retained_work() as usize)))
        .and_then(|n| {
            n.checked_add(
                env.harvest_resources()
                    .map_or(0, |b| b.retained_work() as usize),
            )
        })
        .and_then(|n| n.checked_add(1))
        .ok_or_else(|| invalid(624, "continuation.work", "inherited state work overflow"))?;
    meter.step_solver_iters(rows as u64)?;
    Ok(())
}

#[derive(Debug)]
pub enum ContinuationError {
    Invalid {
        code: RefusalCode,
        field: &'static str,
        detail: &'static str,
    },
    Controller(ControllerFailure),
    Commerce(CommerceError),
    Stopped(KernelStop),
}
impl ContinuationError {
    pub fn code(&self) -> RefusalCode {
        match self {
            Self::Invalid { code, .. } => *code,
            Self::Controller(e) => e.code,
            Self::Commerce(e) => e.code(),
            Self::Stopped(_) => RefusalCode(624),
        }
    }
}
impl fmt::Display for ContinuationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {self:?}", self.code())
    }
}
impl std::error::Error for ContinuationError {}
impl From<KernelStop> for ContinuationError {
    fn from(value: KernelStop) -> Self {
        Self::Stopped(value)
    }
}
impl From<CommerceError> for ContinuationError {
    fn from(value: CommerceError) -> Self {
        match value {
            CommerceError::Stopped(stop) => Self::Stopped(stop),
            other => Self::Commerce(other),
        }
    }
}
fn invalid(code: u16, field: &'static str, detail: &'static str) -> ContinuationError {
    ContinuationError::Invalid {
        code: RefusalCode(code),
        field,
        detail,
    }
}
