//! Owned physical harvest allowances, checked against complete annual batches.
//! Frozen supplied acreage and limits are assumptions, not legal or volume claims.
mod record;

use super::*;
use fforest_core::{
    canonical::{self, Canonical},
    ids::StandId,
    kernelctl::WorkMeter,
    money::wide::{DEFAULT_WORK_LIMIT, WideError, WideFrac, WorkBudget as ExactBudget},
    time::TimeInterval,
    units::{MeasUnit, MeasuredQty, QuantityKind, Ratio, UnitRegistry},
};
use fforest_growth::{
    cycle::AnnualCycleRequest,
    harvest::{ExactHarvestUse, prepare_harvest},
};
use std::{collections::BTreeMap, sync::Arc};

pub const MAX_HARVEST_RESOURCES: usize = 256;
pub const MAX_HARVEST_RESOURCE_WINDOWS: usize = 4096;
pub const MAX_HARVEST_RESOURCE_MEMBERSHIPS: usize = 65_536;
pub const MAX_HARVEST_RESOURCE_BYTES: usize = 16 * 1024 * 1024;

/// Both metrics are exact physical consequences of the stored cutting result.
/// Treated area is the whole declared stand for any nonzero cut, including a
/// thinning. Neither metric is merchantable volume or a cut-polygon footprint.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum HarvestMetric {
    RepresentedStems,
    TreatedStandArea,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum HarvestResourceKind {
    Capacity,
    /// A supplied stem/treated-area allowance, joined to CheckKind::Aac.
    Allowance,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HarvestStandArea {
    pub stand: StandId,
    pub acres: MeasuredQty,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HarvestResourceWindow {
    pub id: Digest32,
    pub window: TimeInterval,
    /// Stems or acres according to this resource's explicit metric.
    pub limit: Ratio,
    /// Required when the window began before the original episode opening.
    /// Future/current-opening windows may omit this or state an explicit zero.
    pub opening_used: Option<Ratio>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HarvestResource {
    pub id: Digest32,
    pub kind: HarvestResourceKind,
    pub metric: HarvestMetric,
    pub stands: Vec<StandId>,
    pub windows: Vec<HarvestResourceWindow>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HarvestResourceSpec {
    pub source: Digest32,
    pub available_at: ForestTime,
    /// Complete roster. Every stand has a positive, exact registered acre value.
    pub stand_areas: Vec<HarvestStandArea>,
    /// Every stand belongs to at least one resource. All applicable resources
    /// need a current window when that stand actually loses trees.
    pub resources: Vec<HarvestResource>,
}

#[derive(Clone, Debug)]
struct FrozenResources {
    spec: HarvestResourceSpec,
    quantities: UnitRegistry,
    memberships: BTreeMap<StandId, Vec<usize>>,
    window_limits: BTreeMap<Digest32, Ratio>,
    binding: Digest32,
}

/// Private usage is changed only inside the environment's staged transaction.
#[derive(Clone, Debug)]
pub struct HarvestResourceState {
    frozen: Arc<FrozenResources>,
    used: BTreeMap<Digest32, WideFrac>,
    at: ForestTime,
    digest: Digest32,
}

impl HarvestResourceState {
    pub fn binding(&self) -> Digest32 {
        self.frozen.binding
    }
    pub fn digest(&self) -> Digest32 {
        self.digest
    }
    pub fn at(&self) -> ForestTime {
        self.at
    }
    pub fn specification(&self) -> &HarvestResourceSpec {
        &self.frozen.spec
    }
    pub fn used(&self, window: Digest32) -> Option<&WideFrac> {
        self.used.get(&window)
    }
    /// The active half-open interval for this resource at this book's boundary.
    /// Unknown resources, gaps, expired windows and future-only windows return
    /// None; a later window never silently supplies current capacity.
    pub fn current_window(&self, resource: Digest32) -> Option<&HarvestResourceWindow> {
        let resources = &self.frozen.spec.resources;
        let resource = &resources[resources
            .binary_search_by_key(&resource, |row| row.id)
            .ok()?];
        let index = resource
            .windows
            .partition_point(|window| window.window.end() <= self.at);
        resource
            .windows
            .get(index)
            .filter(|window| window.window.contains(self.at))
    }
    /// Exact accounting remainder for one frozen window, including historical
    /// and future rows. This does not assert current availability: use
    /// current_window first when selecting an actor's current-capacity channel.
    /// Unknown window identities return None; no narrowing or rounding occurs.
    pub fn remaining(
        &self,
        window: Digest32,
        work_limit: u64,
    ) -> Result<Option<WideFrac>, HarvestResourceError> {
        ExactBudget::new(work_limit)?;
        let lookup_work = 2 * (usize::BITS - self.used.len().leading_zeros()) as u64 + 2;
        let exact_limit = work_limit.checked_sub(lookup_work).ok_or_else(|| {
            invalid(
                242,
                "harvest_resources.remaining",
                "resource lookup exceeds its bounded work allowance",
            )
        })?;
        let mut exact = ExactBudget::new(exact_limit)?;
        let Some(limit) = self.frozen.window_limits.get(&window) else {
            return Ok(None);
        };
        let used = &self.used[&window];
        Ok(Some(WideFrac::from_ratio(*limit).sub(used, &mut exact)?))
    }
    pub fn stand_acres(&self, stand: &StandId) -> Option<&MeasuredQty> {
        self.frozen
            .spec
            .stand_areas
            .binary_search_by(|area| area.stand.cmp(stand))
            .ok()
            .map(|i| &self.frozen.spec.stand_areas[i].acres)
    }
    /// Known constraints whose intervals have not ended, including future rows.
    pub fn outstanding_windows(&self, at: ForestTime) -> usize {
        self.frozen
            .spec
            .resources
            .iter()
            .flat_map(|resource| &resource.windows)
            .filter(|window| window.window.end() > at)
            .count()
    }
    pub(super) fn retained_work(&self) -> u64 {
        self.used
            .values()
            .map(|value| {
                1 + 4 * (value.numerator().limb_count() + value.denominator().limb_count()) as u64
            })
            .sum()
    }

    fn state_byte_bound(&self) -> usize {
        self.used.values().fold(512usize, |bytes, value| {
            bytes.saturating_add(256).saturating_add(
                16usize.saturating_mul(
                    value.numerator().limb_count() + value.denominator().limb_count(),
                ),
            )
        })
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HarvestResourceCharge {
    pub resource: Digest32,
    pub window: Digest32,
    pub stand: StandId,
    pub tier: DecisionTier,
    pub ordinal: u32,
    pub metric: HarvestMetric,
    pub amount: WideFrac,
    pub harvest_use: Digest32,
}

/// Constructor-private association of physical previews and committed usage.
#[derive(Debug)]
pub struct HarvestResourceReceipt {
    opening_book: Digest32,
    closing_book: Digest32,
    at: ForestTime,
    through: ForestTime,
    proofs: Vec<ExactHarvestUse>,
    charges: Vec<HarvestResourceCharge>,
    bytes: Vec<u8>,
    digest: Digest32,
}
impl HarvestResourceReceipt {
    pub fn opening_book(&self) -> Digest32 {
        self.opening_book
    }
    pub fn closing_book(&self) -> Digest32 {
        self.closing_book
    }
    pub fn at(&self) -> ForestTime {
        self.at
    }
    pub fn through(&self) -> ForestTime {
        self.through
    }
    pub fn proofs(&self) -> &[ExactHarvestUse] {
        &self.proofs
    }
    pub fn charges(&self) -> &[HarvestResourceCharge] {
        &self.charges
    }
    pub fn p8_bytes(&self) -> &[u8] {
        &self.bytes
    }
    pub fn digest(&self) -> Digest32 {
        self.digest
    }
}

#[derive(Debug)]
pub enum HarvestResourceError {
    Invalid {
        code: RefusalCode,
        field: &'static str,
        detail: &'static str,
    },
    Stopped(KernelStop),
}
impl HarvestResourceError {
    pub fn code(&self) -> RefusalCode {
        match self {
            Self::Invalid { code, .. } => *code,
            Self::Stopped(_) => RefusalCode(242),
        }
    }
    pub(super) fn step_failure<E>(self) -> StepFailure<E> {
        match self {
            Self::Invalid { code, detail, .. } => StepFailure::Infeasible { code, detail },
            Self::Stopped(stop) => StepFailure::Stopped(stop),
        }
    }
}
impl fmt::Display for HarvestResourceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {self:?}", self.code())
    }
}
impl std::error::Error for HarvestResourceError {}
impl From<KernelStop> for HarvestResourceError {
    fn from(value: KernelStop) -> Self {
        Self::Stopped(value)
    }
}
impl From<WideError> for HarvestResourceError {
    fn from(value: WideError) -> Self {
        invalid(
            value.code().0,
            "harvest_resources.arithmetic",
            "exact resource arithmetic exceeded its bound or is invalid",
        )
    }
}
fn invalid(code: u16, field: &'static str, detail: &'static str) -> HarvestResourceError {
    HarvestResourceError::Invalid {
        code: RefusalCode(code),
        field,
        detail,
    }
}

fn resource_index(kind: HarvestResourceKind) -> usize {
    match kind {
        HarvestResourceKind::Capacity => 4,
        HarvestResourceKind::Allowance => 3,
    }
}

fn context_byte_bound(context: &StepContext) -> Result<usize, HarvestResourceError> {
    let mut labels = 0usize;
    let mut bounded = |value: &str| -> Result<(), HarvestResourceError> {
        if value.len() > 1024 {
            return Err(invalid(
                624,
                "harvest_resources.context",
                "world or calendar metadata exceeds its bound",
            ));
        }
        labels += value.len();
        Ok(())
    };
    bounded(context.list.stand.as_str())?;
    bounded(context.calendar.region().as_str())?;
    let classes = match &context.world {
        WorldKind::Sim { truth, .. } => {
            if truth.sealed_classes().len() > 256 {
                return Err(invalid(
                    624,
                    "harvest_resources.context",
                    "world class roster exceeds its bound",
                ));
            }
            bounded(truth.sealer().as_str())?;
            for class in truth.sealed_classes() {
                bounded(class.id())?;
            }
            truth.sealed_classes().len()
        }
        WorldKind::Shadow { tenant } | WorldKind::Real { tenant } => {
            bounded(tenant.as_str())?;
            0
        }
        WorldKind::Replay { .. } => 0,
    };
    // Covers fixed fields and all eight Replay rows; labels may JSON-escape.
    Ok(4096 + 6 * labels + 128 * classes)
}

fn admit_byte_bound(bytes: usize, work_limit: u64) -> Result<(), HarvestResourceError> {
    if bytes > MAX_HARVEST_RESOURCE_BYTES {
        return Err(invalid(
            624,
            "harvest_resources.roster",
            "resource declaration exceeds its canonical byte ceiling",
        ));
    }
    if bytes as u64 > work_limit {
        return Err(invalid(
            242,
            "harvest_resources.work",
            "resource declaration exceeds its bounded work allowance",
        ));
    }
    Ok(())
}

impl<S: Clone> AnnualEnvironment<S> {
    /// Freeze this complete resource regime before the original first decision.
    /// Future continuation windows belong here; a fork cannot replace the book.
    pub fn with_harvest_resources(
        mut self,
        spec: HarvestResourceSpec,
        quantities: &UnitRegistry,
        work_limit: u64,
    ) -> Result<Self, HarvestResourceError> {
        if self.state.epochs != 0
            || self.state.ended.is_some()
            || self.state.harvest_resources.is_some()
            || self.state.trace != self.binding
            || self.continuation.is_some()
        {
            return Err(invalid(
                612,
                "harvest_resources.attach",
                "physical resource terms attach only to a pristine original environment",
            ));
        }
        let book = HarvestResourceState::freeze(&self, spec, quantities, work_limit)?;
        self.state.harvest_resources = Some(book);
        self.binding =
            super::record::binding(&self.spec, self.policy, &self.state).map_err(|_| {
                invalid(
                    218,
                    "harvest_resources.binding",
                    "invalid environment binding",
                )
            })?;
        self.state.trace = self.binding;
        Ok(self)
    }
    pub fn harvest_resources(&self) -> Option<&HarvestResourceState> {
        self.state.harvest_resources.as_ref()
    }
}

impl HarvestResourceState {
    fn freeze<S: Clone>(
        env: &AnnualEnvironment<S>,
        mut spec: HarvestResourceSpec,
        registry: &UnitRegistry,
        work_limit: u64,
    ) -> Result<Self, HarvestResourceError> {
        ExactBudget::new(work_limit)?;
        let opening = env.boundary().at;
        if spec.source == Digest32::default() {
            return Err(invalid(
                607,
                "harvest_resources.source",
                "an explicit resource source is required",
            ));
        }
        if spec.available_at > opening {
            return Err(invalid(
                108,
                "harvest_resources.source",
                "resource evidence is unavailable at the original opening",
            ));
        }
        if spec.stand_areas.len() != env.stands().len()
            || spec.resources.is_empty()
            || spec.resources.len() > MAX_HARVEST_RESOURCES
        {
            return Err(invalid(
                624,
                "harvest_resources.roster",
                "resource or complete stand-area roster is outside its bound",
            ));
        }
        let mut rows = spec.stand_areas.len() + spec.resources.len();
        let mut windows = 0usize;
        let mut memberships = 0usize;
        let mut input_bound = 1024usize;
        for entry in env.clock().entries() {
            input_bound = input_bound.saturating_add(context_byte_bound(&entry.context)?);
            admit_byte_bound(input_bound, work_limit)?;
        }
        for area in &spec.stand_areas {
            if area.stand.as_str().len() > 1024
                || area.acres.measurand().method.as_str().len() > 1024
            {
                return Err(invalid(
                    624,
                    "harvest_resources.area",
                    "stand or area metadata exceeds its bound",
                ));
            }
            input_bound = input_bound.saturating_add(
                4096 + 6
                    * (area.stand.as_str().len() + area.acres.measurand().method.as_str().len())
                    + 16 * (area.acres.fraction().numerator().limb_count()
                        + area.acres.fraction().denominator().limb_count()),
            );
            admit_byte_bound(input_bound, work_limit)?;
        }
        for resource in &spec.resources {
            memberships = memberships.saturating_add(resource.stands.len());
            windows = windows.saturating_add(resource.windows.len());
            if windows > MAX_HARVEST_RESOURCE_WINDOWS
                || memberships > MAX_HARVEST_RESOURCE_MEMBERSHIPS
            {
                return Err(invalid(
                    624,
                    "harvest_resources.roster",
                    "resource declarations exceed their row ceiling",
                ));
            }
            if resource.stands.is_empty() || resource.windows.is_empty() {
                return Err(invalid(
                    607,
                    "harvest_resources.resource",
                    "every resource needs explicit stand membership and dated windows",
                ));
            }
            input_bound =
                input_bound.saturating_add(1024 + resource.windows.len().saturating_mul(1024));
            admit_byte_bound(input_bound, work_limit)?;
            for stand in &resource.stands {
                if stand.as_str().len() > 1024 {
                    return Err(invalid(
                        624,
                        "harvest_resources.resource",
                        "stand membership metadata exceeds its bound",
                    ));
                }
                input_bound = input_bound.saturating_add(64 + 6 * stand.as_str().len());
                admit_byte_bound(input_bound, work_limit)?;
            }
        }
        if windows > MAX_HARVEST_RESOURCE_WINDOWS
            || memberships > MAX_HARVEST_RESOURCE_MEMBERSHIPS
            || input_bound > MAX_HARVEST_RESOURCE_BYTES
        {
            return Err(invalid(
                624,
                "harvest_resources.roster",
                "resource declarations exceed their row or byte ceiling",
            ));
        }
        rows += windows + memberships;
        let initial_work = rows as u64 + input_bound as u64;
        let arithmetic_limit = work_limit.checked_sub(initial_work).ok_or_else(|| {
            invalid(
                242,
                "harvest_resources.work",
                "resource admission exceeds its bounded work allowance",
            )
        })?;
        let mut exact = ExactBudget::new(arithmetic_limit)?;
        let quantities = UnitRegistry::embedded().map_err(|_| {
            invalid(
                109,
                "harvest_resources.units",
                "embedded acre definition is unavailable",
            )
        })?;
        if registry.row(MeasUnit(9)) != quantities.row(MeasUnit(9)) {
            return Err(invalid(
                109,
                "harvest_resources.units",
                "the registered acre definition differs from the packed-growth convention",
            ));
        }
        spec.stand_areas.sort_by(|a, b| a.stand.cmp(&b.stand));
        let stand_names: BTreeSet<_> = env.stands().iter().map(|s| &s.list.stand).collect();
        if spec
            .stand_areas
            .iter()
            .map(|a| &a.stand)
            .ne(stand_names.iter().copied())
        {
            return Err(invalid(
                612,
                "harvest_resources.areas",
                "area roster must cover every environment stand exactly once",
            ));
        }
        for area in &spec.stand_areas {
            let acres = &area.acres;
            if acres.has_binary64_origin()
                || acres.unit() != MeasUnit(9)
                || acres.measurand().kind != QuantityKind::Area
                || !acres.measurand().bases.is_empty()
                || acres.fraction().is_zero()
                || acres.fraction().is_negative()
            {
                return Err(invalid(
                    107,
                    "harvest_resources.area",
                    "stand areas must be exact positive registered acres without basis substitution",
                ));
            }
            let rebound = MeasuredQty::from_fraction(
                acres.fraction().clone(),
                acres.unit(),
                acres.measurand().clone(),
                &quantities,
            )
            .map_err(|_| {
                invalid(
                    109,
                    "harvest_resources.area",
                    "area measurement definition is not admitted",
                )
            })?;
            if rebound != *acres {
                return Err(invalid(
                    109,
                    "harvest_resources.area",
                    "area immutable unit or measurement definition changed",
                ));
            }
        }
        spec.resources.sort_by_key(|r| r.id);
        let mut resource_ids = BTreeSet::new();
        let mut window_ids = BTreeSet::new();
        let mut member_index: BTreeMap<StandId, Vec<usize>> = BTreeMap::new();
        let mut window_limits = BTreeMap::new();
        let mut used = BTreeMap::new();
        for (index, resource) in spec.resources.iter_mut().enumerate() {
            if resource.id == Digest32::default() || !resource_ids.insert(resource.id) {
                return Err(invalid(
                    612,
                    "harvest_resources.id",
                    "resource identities must be nonzero and unique",
                ));
            }
            resource.stands.sort();
            if resource.stands.windows(2).any(|pair| pair[0] == pair[1])
                || resource.stands.iter().any(|s| !stand_names.contains(s))
            {
                return Err(invalid(
                    612,
                    "harvest_resources.membership",
                    "resource stand membership is duplicated or foreign",
                ));
            }
            for stand in &resource.stands {
                member_index.entry(stand.clone()).or_default().push(index);
            }
            resource
                .windows
                .sort_by_key(|w| (w.window.start(), w.window.end(), w.id));
            if resource
                .windows
                .windows(2)
                .any(|pair| pair[0].window.end() > pair[1].window.start())
            {
                return Err(invalid(
                    612,
                    "harvest_resources.windows",
                    "a resource's dated windows cannot overlap",
                ));
            }
            for window in &resource.windows {
                if window.id == Digest32::default()
                    || !window_ids.insert(window.id)
                    || window.limit.num() < 0
                {
                    return Err(invalid(
                        612,
                        "harvest_resources.window",
                        "window identities must be unique and limits nonnegative",
                    ));
                }
                if window.window.end() <= opening {
                    return Err(invalid(
                        108,
                        "harvest_resources.window",
                        "resource windows must extend beyond the original opening",
                    ));
                }
                let prior = match window.opening_used {
                    Some(value) if value.num() < 0 => {
                        return Err(invalid(
                            110,
                            "harvest_resources.opening",
                            "opening usage cannot be negative",
                        ));
                    }
                    None if window.window.start() < opening => {
                        return Err(invalid(
                            607,
                            "harvest_resources.opening",
                            "a previously opened window needs explicit cumulative opening usage",
                        ));
                    }
                    Some(value) if window.window.start() >= opening && value != Ratio::ZERO => {
                        return Err(invalid(
                            108,
                            "harvest_resources.opening",
                            "a future or newly opened window cannot have prior use",
                        ));
                    }
                    Some(value) => value,
                    None => Ratio::ZERO,
                };
                let prior = WideFrac::from_ratio(prior);
                if prior
                    .cmp(&WideFrac::from_ratio(window.limit), &mut exact)?
                    .is_gt()
                {
                    return Err(invalid(
                        606,
                        "harvest_resources.opening",
                        "declared opening usage already exceeds the resource limit",
                    ));
                }
                used.insert(window.id, prior);
                window_limits.insert(window.id, window.limit);
            }
        }
        if member_index.keys().ne(stand_names.iter().copied()) {
            return Err(invalid(
                607,
                "harvest_resources.coverage",
                "every stand needs at least one declared physical resource",
            ));
        }
        let binding = record::binding(&spec, env)?;
        let mut result = Self {
            frozen: Arc::new(FrozenResources {
                spec,
                quantities,
                memberships: member_index,
                window_limits,
                binding,
            }),
            used,
            at: opening,
            digest: Digest32::default(),
        };
        result.digest = record::state(&result)?;
        Ok(result)
    }
}

/// Only called on the private staged state. Missing data and joint violations
/// publish neither usage nor physical/cash/controller changes.
pub(super) fn prepare<S>(
    staged: &mut Snapshot<S>,
    logs: &mut [ActionLog],
    requests: &[AnnualCycleRequest<'_>],
    closing: GrowthBoundary,
    meter: &mut WorkMeter<'_>,
) -> Result<Option<HarvestResourceReceipt>, HarvestResourceError> {
    let Some(book) = staged.harvest_resources.as_mut() else {
        return Ok(None);
    };
    let at = staged.at.at;
    if book.at != at {
        return Err(invalid(
            612,
            "harvest_resources.boundary",
            "resource usage does not describe the current opening",
        ));
    }
    meter.step_solver_iters((requests.len() + logs.len()) as u64)?;
    let opening_book = book.digest;
    let mut proofs = Vec::new();
    let mut charges = Vec::new();
    let mut totals: BTreeMap<Digest32, WideFrac> = BTreeMap::new();
    let mut participants: BTreeMap<Digest32, Vec<usize>> = BTreeMap::new();
    let mut checks: Vec<[Option<CheckVerdict>; 7]> =
        logs.iter().map(|_| std::array::from_fn(|_| None)).collect();
    let mut proof_bytes = 0usize;
    let mut charge_bytes = 0usize;
    let mut missing = false;
    for request in requests {
        meter.checkpoint()?;
        let Some(harvest) = &request.harvest else {
            continue;
        };
        let stand = &request.list.stand;
        meter.step_solver_iters(logs.len() as u64)?;
        let action = logs.iter().position(|log| matches!(&log.proposed.action,
            TierAction::Stand { stand: name, action: crate::wire::Action::Thin { .. } | crate::wire::Action::FinalHarvest { .. } } if name == stand))
            .ok_or_else(|| invalid(612, "harvest_resources.action", "decoded harvest lacks its unique proposed action"))?;
        let rows = staged
            .slab
            .stand(&request.list)
            .ok_or_else(|| {
                invalid(
                    612,
                    "harvest_resources.stand",
                    "physical harvest names a foreign stand",
                )
            })?
            .record_ids()
            .len();
        meter.step_solver_iters(rows as u64)?;
        let prepared = prepare_harvest(&staged.slab, harvest.clone()).map_err(|_| {
            invalid(
                606,
                "harvest_resources.harvest",
                "physical harvest preparation refused",
            )
        })?;
        let area = book.stand_acres(stand).expect("frozen complete roster");
        let proof = prepared
            .exact_use(
                area,
                &book.frozen.quantities,
                meter.remaining().solver_iters.min(DEFAULT_WORK_LIMIT),
            )
            .map_err(|error| {
                invalid(
                    error.code().0,
                    "harvest_resources.quantity",
                    "physical harvest could not be quantified exactly",
                )
            })?;
        meter.step_solver_iters(proof.work_used())?;
        proof_bytes = proof_bytes.saturating_add(proof.p8_bytes().len());
        if proof_bytes > MAX_HARVEST_RESOURCE_BYTES {
            return Err(invalid(
                624,
                "harvest_resources.proofs",
                "complete harvest-use proofs exceed the byte ceiling",
            ));
        }
        if !proof.represented_stems().is_zero() {
            let membership = &book.frozen.memberships[stand];
            meter.step_solver_iters(membership.len() as u64)?;
            for index in membership {
                meter.checkpoint()?;
                let resource = &book.frozen.spec.resources[*index];
                let check_index = resource_index(resource.kind);
                meter.step_solver_iters(resource.windows.len() as u64)?;
                let Some(window) = resource
                    .windows
                    .iter()
                    .find(|window| window.window.contains(at))
                else {
                    checks[action][check_index] = Some(CheckVerdict::Indeterminate);
                    missing = true;
                    continue;
                };
                if checks[action][check_index].is_none() {
                    checks[action][check_index] = Some(CheckVerdict::Pass);
                }
                let amount = match resource.metric {
                    HarvestMetric::RepresentedStems => proof.represented_stems(),
                    HarvestMetric::TreatedStandArea => proof.treated_stand_acres(),
                };
                let previous = totals.get(&window.id).unwrap_or(&book.used[&window.id]);
                let mut exact =
                    ExactBudget::new(meter.remaining().solver_iters.min(DEFAULT_WORK_LIMIT))?;
                let total = previous.add(amount, &mut exact)?;
                meter.step_solver_iters(exact.used())?;
                totals.insert(window.id, total);
                participants.entry(window.id).or_default().push(action);
                if charges.len() >= MAX_HARVEST_RESOURCE_MEMBERSHIPS {
                    return Err(invalid(
                        624,
                        "harvest_resources.charges",
                        "complete harvest batch exceeds the resource-membership ceiling",
                    ));
                }
                let charge_bound = 1024
                    + 6 * stand.as_str().len()
                    + 16 * (amount.numerator().limb_count() + amount.denominator().limb_count());
                charge_bytes = charge_bytes.saturating_add(charge_bound);
                if proof_bytes
                    .saturating_add(charge_bytes)
                    .saturating_add(1024)
                    > MAX_HARVEST_RESOURCE_BYTES
                {
                    return Err(invalid(
                        624,
                        "harvest_resources.charges",
                        "complete resource charges exceed the canonical byte ceiling",
                    ));
                }
                meter.step_solver_iters(charge_bound as u64)?;
                charges.push(HarvestResourceCharge {
                    resource: resource.id,
                    window: window.id,
                    stand: stand.clone(),
                    tier: logs[action].proposed.tier,
                    ordinal: logs[action].proposed.ordinal,
                    metric: resource.metric,
                    amount: amount.clone(),
                    harvest_use: proof.digest(),
                });
            }
        }
        proofs.push(proof);
    }
    let mut exceeded = false;
    for resource in &book.frozen.spec.resources {
        for window in &resource.windows {
            meter.step_solver_iters(1)?;
            let Some(total) = totals.get(&window.id) else {
                continue;
            };
            let mut exact =
                ExactBudget::new(meter.remaining().solver_iters.min(DEFAULT_WORK_LIMIT))?;
            let over = total
                .cmp(&WideFrac::from_ratio(window.limit), &mut exact)?
                .is_gt();
            meter.step_solver_iters(exact.used())?;
            if over {
                exceeded = true;
                for index in &participants[&window.id] {
                    checks[*index][resource_index(resource.kind)] = Some(CheckVerdict::Fail);
                }
            }
        }
    }
    for (log, required) in logs.iter_mut().zip(checks) {
        let required = std::array::from_fn(|index| {
            required[index].map(|verdict| ActionCheck {
                kind: CHECK_ORDER[index],
                verdict,
                source: book.binding(),
                available_at: at,
                valid_until: Some(closing.at),
            })
        });
        requirements::merge_checks(&mut log.checks, &required);
        if log.checks.iter().any(|check| {
            matches!(check.kind, CheckKind::Capacity | CheckKind::Aac)
                && check.verdict == CheckVerdict::Fail
        }) {
            log.refusal = Some(RefusalCode(606));
        } else if log.checks.iter().any(|check| {
            matches!(check.kind, CheckKind::Capacity | CheckKind::Aac)
                && check.verdict == CheckVerdict::Indeterminate
        }) {
            log.refusal = Some(RefusalCode(607));
        }
    }
    if missing {
        return Err(invalid(
            607,
            "harvest_resources.window",
            "a nonzero harvest lacks a current window for every applicable physical resource",
        ));
    }
    if exceeded {
        return Err(invalid(
            606,
            "harvest_resources.limit",
            "the complete physical harvest batch exceeds its available resource allowance",
        ));
    }
    book.used.extend(totals);
    book.at = closing.at;
    proofs.sort_by(|a, b| a.context().list.cmp(&b.context().list));
    charges.sort_by(|a, b| {
        (a.resource, a.window, &a.stand, a.tier, a.ordinal)
            .cmp(&(b.resource, b.window, &b.stand, b.tier, b.ordinal))
    });
    meter.step_solver_iters(book.retained_work())?;
    let state_bytes = book.state_byte_bound();
    if state_bytes > MAX_HARVEST_RESOURCE_BYTES {
        return Err(invalid(
            624,
            "harvest_resources.state",
            "retained resource usage exceeds its canonical byte ceiling",
        ));
    }
    meter.step_solver_iters(state_bytes as u64)?;
    book.digest = record::state(book)?;
    let mut receipt = HarvestResourceReceipt {
        opening_book,
        closing_book: book.digest,
        at,
        through: closing.at,
        proofs,
        charges,
        bytes: Vec::new(),
        digest: Digest32::default(),
    };
    // An explicit bound is checked before decoding nested proof bytes.
    let result_bound = proof_bytes
        .saturating_add(charge_bytes)
        .saturating_add(1024);
    if result_bound > MAX_HARVEST_RESOURCE_BYTES {
        return Err(invalid(
            624,
            "harvest_resources.receipt",
            "resource receipt exceeds its bounded canonical workspace",
        ));
    }
    meter.step_solver_iters(result_bound as u64)?;
    receipt.bytes = record::receipt(&receipt)?;
    receipt.digest = Digest32::derive("FMT-GYMTRACE-1", &receipt.bytes);
    meter.checkpoint()?;
    Ok(Some(receipt))
}

/// Check that the real atomic cycle committed exactly the previews charged by
/// this book. This never regenerates quantities from rounded summaries.
pub(super) fn confirm(
    receipt: Option<&HarvestResourceReceipt>,
    cycle: &CycleBatchReport,
    meter: &mut WorkMeter<'_>,
) -> Result<(), HarvestResourceError> {
    let Some(receipt) = receipt else {
        return Ok(());
    };
    meter.step_solver_iters((receipt.proofs.len() + cycle.stands().len()) as u64)?;
    let actual: Vec<_> = cycle
        .stands()
        .iter()
        .filter_map(|stand| stand.harvest())
        .collect();
    if actual.len() != receipt.proofs.len() {
        return Err(invalid(
            612,
            "harvest_resources.commit",
            "committed harvest roster differs from resource previews",
        ));
    }
    for (proof, actual) in receipt.proofs.iter().zip(actual) {
        meter.checkpoint()?;
        let actual = actual.report();
        if proof.context() != &actual.context
            || proof.source() != actual.source
            || proof.opening() != actual.opening
            || proof.closing() != actual.closing
        {
            return Err(invalid(
                612,
                "harvest_resources.commit",
                "a committed cut changed after exact resource admission",
            ));
        }
    }
    Ok(())
}
