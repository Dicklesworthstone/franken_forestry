//! Atomic annual stand cycles over supplied model terms (partial BD-155/181).
//!
//! All boundary cuts are staged first. Every member callback then sees the same
//! post-cut world, before any stand grows. Retained trees advance one declared
//! growth year; supplied age-one establishment enters only at the closing
//! boundary. A complete second-buffer result and its logical clocks publish
//! together, after the final cancellation poll.
//!
//! Callbacks must be pure: the transaction covers the supplied slab and clock,
//! not side effects in caller code. Inputs do not establish biological calibration,
//! treatment legality, area, timber volume, product conservation or ledger authority.

use crate::harvest::{
    CommittedHarvest, HarvestError, HarvestRequest, prepare_harvest,
};
use crate::projection::{BoundFiveYearTerms, ProjectionError, StandAdvance, StepContext};
use crate::projection_batch::PROJECTION_DETERMINISM;
use crate::regen::{PlantingError, PlantingReport, PlantingRequest, SurvivalTable, prepare_planting};
use crate::state::{SlabError, TreeListKey, WorldTreeSlab};
use fforest_core::canonical::{self, Canonical, Value};
use fforest_core::ids::{Digest32, StandId, WorldKind};
use fforest_core::kernelctl::{DeterminismClass, KernelCtl, KernelStop, WorkBudget};
use fforest_core::lift::hash::ContentHash;
use fforest_core::time::{CivilDate, ForestTime, GrowthCalendar};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct GrowthBoundary {
    pub at: ForestTime,
    pub on: CivilDate,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DatedStepContext {
    pub context: StepContext,
    pub on: CivilDate,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CycleClockError {
    RosterMismatch,
    InvalidContext,
    InvalidCivilBoundary(TreeListKey),
    MixedWorldOrLandbase,
    Encoding,
}

/// Complete per-list logical boundaries, bound to the full packed slab digest.
/// A no-change biological step still changes this clock and cannot be replayed
/// at its old opening. Existing low-level mutation APIs do not update the clock:
/// after any outside mutation a cycle refuses StateChanged.
///
/// new is also the explicit import/resynchronization boundary. Its caller must
/// establish the actual dates and history of every list; rebuilding a clock is
/// not evidence that earlier treatments were authorized or the supplied history certified.
#[derive(Clone, Debug)]
pub struct CycleClock {
    slab: ContentHash,
    entries: Vec<DatedStepContext>,
    digest: Digest32,
}
impl CycleClock {
    pub fn new(
        slab: &WorldTreeSlab,
        mut entries: Vec<DatedStepContext>,
    ) -> Result<Self, CycleClockError> {
        entries.sort_unstable_by(|a, b| a.context.list.cmp(&b.context.list));
        if entries.iter().map(|e| &e.context.list).ne(slab.keys().iter()) {
            return Err(CycleClockError::RosterMismatch);
        }
        for entry in &entries {
            validate_context(&entry.context)?;
            if entry.on != entry.context.calendar.year_boundary().in_year(entry.on.year()) {
                return Err(CycleClockError::InvalidCivilBoundary(entry.context.list.clone()));
            }
        }
        if let Some(first) = entries.first()
            && entries.iter().any(|entry| {
                entry.context.world != first.context.world
                    || entry.context.landbase != first.context.landbase
            })
        {
            return Err(CycleClockError::MixedWorldOrLandbase);
        }
        let slab_digest = slab.digest();
        let digest = clock_digest(slab_digest, &entries)?;
        Ok(Self { slab: slab_digest, entries, digest })
    }
    pub fn entries(&self) -> &[DatedStepContext] { &self.entries }
    pub fn boundary(&self, list: &TreeListKey) -> Option<&DatedStepContext> {
        self.entries.binary_search_by(|e| e.context.list.cmp(list)).ok().map(|i| &self.entries[i])
    }
    pub fn slab_digest(&self) -> ContentHash { self.slab }
    pub fn digest(&self) -> Digest32 { self.digest }
}
fn validate_context(context: &StepContext) -> Result<(), CycleClockError> {
    WorldKind::from_value(&context.world.to_value()).map_err(|_| CycleClockError::InvalidContext)?;
    GrowthCalendar::from_value(&context.calendar.to_value()).map_err(|_| CycleClockError::InvalidContext)?;
    StandId::new(context.list.stand.as_str()).map_err(|_| CycleClockError::InvalidContext)?;
    Ok(())
}
fn context_value(entry: &DatedStepContext) -> Value {
    Value::object([
        ("world", entry.context.world.to_value()),
        ("landbase", entry.context.landbase.to_value()),
        ("calendar", entry.context.calendar.to_value()),
        ("from", entry.context.from.to_value()),
        ("on", entry.on.to_value()),
        ("realization", entry.context.list.realization.to_value()),
        ("particle", entry.context.list.particle.to_value()),
        ("stand", entry.context.list.stand.to_value()),
    ])
}
fn clock_digest(slab: ContentHash, entries: &[DatedStepContext]) -> Result<Digest32, CycleClockError> {
    let value = Value::object([
        ("version", 1_u32.to_value()),
        ("slab", Digest32(slab.0).to_value()),
        ("boundaries", Value::Array(entries.iter().map(context_value).collect())),
    ]);
    let bytes = canonical::encode(&value).map_err(|_| CycleClockError::Encoding)?;
    Ok(Digest32::derive("FFOREST-GROWTH-CYCLE-CLOCK-1", &bytes))
}

/// The intervention is at this cycle's opening; age-one survivors and geometry
/// are inserted at its closing. This does not model time-zero seedling geometry.
pub struct Establishment<'a> {
    pub request: PlantingRequest,
    pub survival: &'a SurvivalTable,
}

pub struct AnnualCycleRequest<'a> {
    pub list: TreeListKey,
    pub closing: GrowthBoundary,
    pub harvest: Option<HarvestRequest>,
    pub establishment: Option<Establishment<'a>>,
}

/// Bounds all world copies/rebuilds before allocating the staged world.
/// Actual high-water memory includes the original plus staging/rebuild buffers;
/// these record/list limits are not a wall-clock or byte-exact memory guarantee.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CycleLimits {
    pub max_world_lists: usize,
    pub max_world_records: usize,
    pub max_requested_stands: usize,
    pub max_new_cohorts: usize,
}
impl Default for CycleLimits {
    fn default() -> Self {
        Self {
            max_world_lists: 65_536,
            max_world_records: 1_000_000,
            max_requested_stands: 65_536,
            max_new_cohorts: 100_000,
        }
    }
}

#[derive(Debug)]
pub enum CycleError<E> {
    Clock(CycleClockError),
    StateChanged,
    DuplicateStand(TreeListKey),
    UnknownStand(TreeListKey),
    LogicalTime { list: TreeListKey, expected: ForestTime, found: ForestTime },
    InvalidClosingBoundary(TreeListKey),
    HarvestContext(TreeListKey),
    EstablishmentContext(TreeListKey),
    ResourceLimit { resource: &'static str, requested: usize, limit: usize },
    UnsupportedDeterminism { required: DeterminismClass, available: DeterminismClass },
    Harvest { list: TreeListKey, error: HarvestError },
    Evaluation { list: TreeListKey, error: E },
    Projection { list: TreeListKey, error: ProjectionError },
    Planting { list: TreeListKey, error: PlantingError },
    StagedClosingMismatch(TreeListKey),
    Storage(SlabError),
    Stopped(KernelStop),
}
impl<E> From<KernelStop> for CycleError<E> {
    fn from(value: KernelStop) -> Self { Self::Stopped(value) }
}

/// All fields remain read-only after whole-batch publication. In particular the
/// committed harvest can be merchandised through buck_committed_harvest without
/// cutting the closing stand a second time.
#[derive(Debug)]
pub struct StandCycleReport {
    opening: DatedStepContext,
    closing: DatedStepContext,
    harvest: Option<CommittedHarvest>,
    growth: StandAdvance,
    establishment: Option<PlantingReport>,
}
impl StandCycleReport {
    pub fn opening(&self) -> &DatedStepContext { &self.opening }
    pub fn closing(&self) -> &DatedStepContext { &self.closing }
    pub fn harvest(&self) -> Option<&CommittedHarvest> { self.harvest.as_ref() }
    pub fn growth(&self) -> &StandAdvance { &self.growth }
    pub fn establishment(&self) -> Option<&PlantingReport> { self.establishment.as_ref() }
}
#[derive(Debug)]
pub struct CycleBatchReport {
    stands: Vec<StandCycleReport>,
    opening_slab: ContentHash,
    closing_slab: ContentHash,
    opening_clock: Digest32,
    closing_clock: Digest32,
    determinism: DeterminismClass,
    charged_stand_years: u64,
    remaining_budget: WorkBudget,
}
impl CycleBatchReport {
    pub fn stands(&self) -> &[StandCycleReport] { &self.stands }
    pub fn opening_slab(&self) -> ContentHash { self.opening_slab }
    pub fn closing_slab(&self) -> ContentHash { self.closing_slab }
    pub fn opening_clock(&self) -> Digest32 { self.opening_clock }
    pub fn closing_clock(&self) -> Digest32 { self.closing_clock }
    pub fn determinism(&self) -> DeterminismClass { self.determinism }
    pub fn charged_stand_years(&self) -> u64 { self.charged_stand_years }
    pub fn remaining_budget(&self) -> &WorkBudget { &self.remaining_budget }
}
struct WorkingStand {
    opening: DatedStepContext,
    closing: DatedStepContext,
    harvest: Option<CommittedHarvest>,
    growth: Option<StandAdvance>,
    establishment: Option<PlantingReport>,
}

fn limit<E>(resource: &'static str, requested: usize, bound: usize) -> Result<(), CycleError<E>> {
    if requested > bound {
        Err(CycleError::ResourceLimit { resource, requested, limit: bound })
    } else {
        Ok(())
    }
}

/// Execute one annual interval for every requested list, atomically.
///
/// Requests may be a subset of the world; unrequested records and clocks remain
/// unchanged. All requested openings equal ctl.now. Calendar dates must be
/// consecutive growth-year boundaries, while the caller owns the site's
/// civil-date-to-instant mapping (no 365-day or implicit UTC conversion).
///
/// The callback supplies freshly bound model terms, once per requested list in
/// canonical order, against the same post-harvest slab. It must not perform I/O
/// or side effects: errors/cancellation roll back only slab and CycleClock.
/// Fresh terms are required at every new year, including after establishment.
///
/// One shared KernelCtl meter charges one stand-year per requested list before
/// any biological work. Cancellation polls admission, each phase operation and
/// final publication. The actual projection determinism is PerIsa; stronger
/// requests refuse. Supplied terms select the member, so ctl.seed is unused.
///
/// This physical integration does not manufacture a product StepWitness or
/// inventory booking from basal area; taper/product and exact quantity admission
/// remain separate. No physical change is a calibrated or authorized treatment.
pub fn advance_cycle_batch<E, F>(
    ctl: &KernelCtl<'_>,
    slab: &mut WorldTreeSlab,
    clock: &mut CycleClock,
    mut requests: Vec<AnnualCycleRequest<'_>>,
    limits: CycleLimits,
    mut evaluate: F,
) -> Result<CycleBatchReport, CycleError<E>>
where
    F: FnMut(&WorldTreeSlab, &StepContext) -> Result<BoundFiveYearTerms, E>,
{
    if !PROJECTION_DETERMINISM.satisfies(ctl.determinism) {
        return Err(CycleError::UnsupportedDeterminism {
            required: ctl.determinism,
            available: PROJECTION_DETERMINISM,
        });
    }
    let mut meter = ctl.meter();
    meter.checkpoint()?;
    limit("world lists", slab.keys().len(), limits.max_world_lists)?;
    limit("requested stands", requests.len(), limits.max_requested_stands)?;
    let mut opening_count = 0_usize;
    for key in slab.keys() {
        opening_count = opening_count
            .checked_add(slab.stand(key).expect("listed stand").record_ids().len())
            .ok_or(CycleError::ResourceLimit {
                resource: "world records", requested: usize::MAX, limit: limits.max_world_records,
            })?;
    }
    limit("world records", opening_count, limits.max_world_records)?;
    let opening_slab = slab.digest();
    if opening_slab != clock.slab {
        return Err(CycleError::StateChanged);
    }
    requests.sort_unstable_by(|a, b| a.list.cmp(&b.list));
    for pair in requests.windows(2) {
        if pair[0].list == pair[1].list {
            return Err(CycleError::DuplicateStand(pair[0].list.clone()));
        }
    }
    let mut working = Vec::with_capacity(requests.len());
    let mut new_count = 0_usize;
    for request in &requests {
        let opening = clock.boundary(&request.list)
            .ok_or_else(|| CycleError::UnknownStand(request.list.clone()))?;
        if opening.context.from != ctl.now {
            return Err(CycleError::LogicalTime {
                list: request.list.clone(), expected: ctl.now, found: opening.context.from,
            });
        }
        if request.closing.at <= opening.context.from
            || opening.on.year().checked_add(1) != Some(request.closing.on.year())
            || request.closing.on != opening.context.calendar.year_boundary().in_year(request.closing.on.year())
        {
            return Err(CycleError::InvalidClosingBoundary(request.list.clone()));
        }
        let mut closing = opening.clone();
        closing.context.from = request.closing.at;
        closing.on = request.closing.on;
        if request.harvest.as_ref().is_some_and(|h| h.context != opening.context) {
            return Err(CycleError::HarvestContext(request.list.clone()));
        }
        if let Some(establishment) = &request.establishment {
            let p = &establishment.request;
            if p.context != closing.context
                || p.planted_at != opening.context.from
                || p.planted_on != opening.on
                || p.established_on != closing.on
            {
                return Err(CycleError::EstablishmentContext(request.list.clone()));
            }
            new_count = new_count.checked_add(p.spec.entries.len()).ok_or(CycleError::ResourceLimit {
                resource: "new cohorts", requested: usize::MAX, limit: limits.max_new_cohorts,
            })?;
        }
        working.push(WorkingStand {
            opening: opening.clone(),
            closing,
            harvest: None,
            growth: None,
            establishment: None,
        });
    }
    limit("new cohorts", new_count, limits.max_new_cohorts)?;
    let closing_count = opening_count.checked_add(new_count).ok_or(CycleError::ResourceLimit {
        resource: "closing world records", requested: usize::MAX, limit: limits.max_world_records,
    })?;
    limit("closing world records", closing_count, limits.max_world_records)?;
    // One nonrenewing logical allowance for the complete transaction.
    for _ in &requests { meter.step_stand_years(1)?; }
    meter.checkpoint()?;

    // Second world buffer. All mutations below are isolated until final swap.
    let lists = slab.keys().iter().map(|key| {
        (key.clone(), slab.stand(key).expect("listed stand").records().collect())
    }).collect();
    let mut staged = WorldTreeSlab::new(lists).map_err(CycleError::Storage)?;

    for (request, state) in requests.iter().zip(&mut working) {
        meter.checkpoint()?;
        if let Some(harvest) = &request.harvest {
            state.harvest = Some(
                prepare_harvest(&staged, harvest.clone())
                    .and_then(|prepared| prepared.commit_receipt(&mut staged, &state.opening.context))
                    .map_err(|error| CycleError::Harvest { list: request.list.clone(), error })?
            );
        }
    }
    // No growth mutation occurs until every callback has seen this same slab.
    let mut terms = Vec::with_capacity(requests.len());
    for (request, state) in requests.iter().zip(&working) {
        meter.checkpoint()?;
        terms.push(evaluate(&staged, &state.opening.context)
            .map_err(|error| CycleError::Evaluation { list: request.list.clone(), error })?);
        meter.checkpoint()?;
    }
    for ((request, state), terms) in requests.iter().zip(&mut working).zip(&terms) {
        meter.checkpoint()?;
        state.growth = Some(terms.advance(&mut staged, &state.opening.context, 1, state.closing.context.from)
            .map_err(|error| CycleError::Projection { list: request.list.clone(), error })?);
    }

    // Prepare all establishments on the complete retained-tree closing state,
    // then merge all cohorts in a single world rebuild.
    let mut additions = Vec::new();
    for (request, state) in requests.iter().zip(&mut working) {
        meter.checkpoint()?;
        if let Some(establishment) = &request.establishment {
            let prepared = prepare_planting(&staged, establishment.request.clone(), establishment.survival)
                .map_err(|error| CycleError::Planting { list: request.list.clone(), error })?;
            let (report, records) = prepared.into_batch_parts(&staged, &state.closing.context, new_count)
                .map_err(|error| CycleError::Planting { list: request.list.clone(), error })?;
            additions.push((request.list.clone(), records));
            state.establishment = Some(report);
        }
    }
    meter.checkpoint()?;
    staged.add_records(additions).map_err(CycleError::Storage)?;
    for state in &working {
        if let Some(establishment) = &state.establishment
            && staged
                .stand(&state.closing.context.list)
                .expect("unchanged roster")
                .record_digest()
                != establishment.closing
        {
            return Err(CycleError::StagedClosingMismatch(
                state.closing.context.list.clone(),
            ));
        }
    }

    let closing_slab = staged.digest();
    let opening_clock = clock.digest;
    let mut next_clock = clock.clone();
    next_clock.slab = closing_slab;
    for state in &working {
        let index = next_clock.entries.binary_search_by(|e| e.context.list.cmp(&state.closing.context.list))
            .expect("clock roster checked");
        next_clock.entries[index] = state.closing.clone();
    }
    next_clock.digest = clock_digest(closing_slab, &next_clock.entries).map_err(CycleError::Clock)?;
    let remaining_budget = meter.remaining();
    let report = CycleBatchReport {
        stands: working.into_iter().map(|s| StandCycleReport {
            opening: s.opening,
            closing: s.closing,
            harvest: s.harvest,
            growth: s.growth.expect("every requested stand advanced"),
            establishment: s.establishment,
        }).collect(),
        opening_slab,
        closing_slab,
        opening_clock,
        closing_clock: next_clock.digest,
        determinism: PROJECTION_DETERMINISM,
        charged_stand_years: ctl.budget.stand_years - remaining_budget.stand_years,
        remaining_budget,
    };
    meter.checkpoint()?;
    // No fallible operation follows the first publication.
    *slab = staged;
    *clock = next_clock;
    Ok(report)
}
