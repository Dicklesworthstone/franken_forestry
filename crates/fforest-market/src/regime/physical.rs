//! Compile supplied dated interventions into one continuous physical trajectory.
//!
//! Growth terms are requested afresh from the actual residual stand each year.
//! Plant actions enter the intervention history immediately; age-one survivors
//! enter the slab at the next supplied site boundary, after the existing stand
//! has grown. Thus establishment survival is never applied twice. Final cuts
//! consume the records remaining after earlier cuts and mortality.
//!
//! This is a physical slice of BD-181, not an admitted `RegimeColumn` or a
//! legality receipt. Dates, sources, response terms and planting requirements
//! are caller declarations. No legal rule, observation operator, release effect,
//! calibrated growth, product yield, timber price or monetary value is inferred.

mod audit;
mod site_growth;
pub use site_growth::{SiteGrowthDraw, compile_site_regime};

use fforest_claim::claim::evidence;
use fforest_core::{
    canonical::{self, Canonical},
    ids::{Digest32, MemberId, WorldKind},
    kernelctl::{DeterminismClass, KernelCtl, KernelStop},
    lift::hash::ContentHash,
    rand::PhiloxKey,
    refusal::RefusalCode,
    time::{CivilDate, ForestTime, GrowthCalendar},
    units::EvidenceClass,
};
use fforest_growth::{
    harvest::{
        CommittedHarvest, HarvestError, HarvestLimits, HarvestPrescription, HarvestRequest,
        WasteDisposition, prepare_harvest,
    },
    projection::{
        BoundFiveYearTerms, FiveYearTerms, PartialCycleLaw, ProjectionError, StandAdvance,
        StepContext,
    },
    regen::{
        PlantingEntry, PlantingError, PlantingEvidence, PlantingLimits, PlantingReport,
        PlantingRequest, PlantingSpec, StockClass, SurvivalTable, prepare_planting,
    },
    state::{SlabError, StandView, TreeRecord, WorldTreeSlab},
};
use std::{collections::BTreeSet, fmt};

pub const MAX_BOUNDARIES: usize = 4_096;
pub const MAX_ACTIONS: usize = 65_536;
pub const MAX_RECORD_WORK: u64 = 1_000_000;
pub const MAX_RECEIPT_BYTES: usize = 32 * 1024 * 1024;

/// The caller resolves the site civil date to this instant. The compiler checks
/// annual civil boundaries and increasing instants, without guessing a zone.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SiteBoundary {
    pub at: ForestTime,
    pub on: CivilDate,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PhysicalSource {
    pub reference: Digest32,
    pub class: EvidenceClass,
    pub available_at: ForestTime,
}

#[derive(Clone, Debug, PartialEq)]
pub enum PhysicalAction {
    Harvest {
        prescription: HarvestPrescription,
        waste: WasteDisposition,
    },
    /// One action names one species and stock. All Plant actions at a boundary
    /// form one establishment batch; different stocks retain separate cohorts.
    Plant {
        species: u16,
        trees_per_acre: f64,
        stock: StockClass,
        site_prep: String,
    },
}

#[derive(Clone, Debug, PartialEq)]
pub struct ScheduledAction {
    pub event: Digest32,
    pub step_idx: u32,
    pub at: ForestTime,
    pub source: PhysicalSource,
    pub action: PhysicalAction,
}

/// A supplied requirement to plant after a nonzero final cut. This is not a
/// legal interpretation or a stocking/free-growing success requirement.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PlantByRequirement {
    pub source: PhysicalSource,
    pub within_days: u32,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PhysicalLimits {
    pub max_records: usize,
    /// Sum of records visited across growth, harvest and establishment steps.
    pub max_record_work: u64,
}
impl Default for PhysicalLimits {
    fn default() -> Self {
        Self {
            max_records: 100_000,
            max_record_work: MAX_RECORD_WORK,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct PhysicalRegimeSpec {
    pub context: StepContext,
    /// Opening, every subsequent growth-year boundary, and terminal boundary.
    pub boundaries: Vec<SiteBoundary>,
    /// Increasing (at, step_idx), with globally unique steps and event IDs.
    /// At one boundary harvests precede planting; no action is silently moved.
    pub actions: Vec<ScheduledAction>,
    pub plant_by: Option<PlantByRequirement>,
    pub limits: PhysicalLimits,
}

#[derive(Clone, Copy)]
pub struct SuppliedSurvival<'a> {
    pub table: &'a SurvivalTable,
    pub available_at: ForestTime,
}

/// The provider sees the actual post-treatment opening and all interventions
/// performed so far. It must explicitly supply any endogenous or card response;
/// the compiler never adds a second thinning-release multiplier.
pub struct GrowthQuery<'a> {
    pub context: &'a StepContext,
    pub from: SiteBoundary,
    pub to: SiteBoundary,
    pub interventions: &'a [ScheduledAction],
    pub seed: PhiloxKey,
    pub as_known_at: ForestTime,
}

#[derive(Clone, Debug)]
pub struct SuppliedGrowthTerms {
    pub member: MemberId,
    pub partial_cycle: Option<PartialCycleLaw>,
    pub source: PhysicalSource,
    pub rows: Vec<FiveYearTerms>,
}

#[derive(Debug)]
pub struct GrowthReceipt {
    pub from: SiteBoundary,
    pub to: SiteBoundary,
    pub supplied: SuppliedGrowthTerms,
    pub advance: StandAdvance,
}

/// Completion events are chronological. Establishment is dated at age one;
/// `PlantingReport.request.planted_at` retains the earlier intervention date.
#[derive(Debug)]
pub enum PhysicalEvent {
    Growth(GrowthReceipt),
    SiteGrowth {
        from: SiteBoundary,
        to: SiteBoundary,
        source: PhysicalSource,
        advance: StandAdvance,
    },
    Harvest {
        action: ScheduledAction,
        /// Retains the constructor-private proof that this removal committed
        /// to the staged trajectory. It can be merchandised after later growth
        /// and replanting without cutting the source or terminal stand again.
        report: CommittedHarvest,
    },
    Establishment {
        actions: Vec<ScheduledAction>,
        report: PlantingReport,
    },
}
impl PhysicalEvent {
    pub fn at(&self) -> ForestTime {
        match self {
            Self::Growth(r) => r.to.at,
            Self::SiteGrowth { to, .. } => to.at,
            Self::Harvest { report, .. } => report.report().context.from,
            Self::Establishment { report, .. } => report.request.context.from,
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PlantByStatus {
    Satisfied {
        at: ForestTime,
        steps: Vec<u32>,
    },
    /// The due date is beyond the compiled horizon; this is still a constraint.
    PendingAtHorizon,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PlantByObligation {
    pub harvest: Digest32,
    pub created_at: ForestTime,
    pub due_at: ForestTime,
    pub requirement: PhysicalSource,
    pub status: PlantByStatus,
}

/// Immutable compiled evidence. An input slab is never mutated, on success or
/// failure. Terminal records retain zero-density identities and planted stock.
#[derive(Debug)]
pub struct CompiledPhysicalRegime {
    spec: PhysicalRegimeSpec,
    as_known_at: ForestTime,
    opening: ContentHash,
    terminal: ContentHash,
    terminal_context: StepContext,
    terminal_records: Vec<TreeRecord>,
    events: Vec<PhysicalEvent>,
    obligations: Vec<PlantByObligation>,
    evidence: EvidenceClass,
    record_work: u64,
    bytes: Vec<u8>,
    digest: Digest32,
}
impl CompiledPhysicalRegime {
    pub fn spec(&self) -> &PhysicalRegimeSpec {
        &self.spec
    }
    /// Knowledge cutoff already bound into the immutable compilation receipt.
    /// Downstream projections must not present this trajectory as known earlier.
    pub fn as_known_at(&self) -> ForestTime {
        self.as_known_at
    }
    pub fn opening(&self) -> ContentHash {
        self.opening
    }
    pub fn terminal(&self) -> ContentHash {
        self.terminal
    }
    pub fn terminal_context(&self) -> &StepContext {
        &self.terminal_context
    }
    pub fn terminal_records(&self) -> &[TreeRecord] {
        &self.terminal_records
    }
    pub fn events(&self) -> &[PhysicalEvent] {
        &self.events
    }
    pub fn obligations(&self) -> &[PlantByObligation] {
        &self.obligations
    }
    pub fn evidence(&self) -> &EvidenceClass {
        &self.evidence
    }
    pub fn record_work(&self) -> u64 {
        self.record_work
    }
    pub fn p8_bytes(&self) -> &[u8] {
        &self.bytes
    }
    pub fn digest(&self) -> Digest32 {
        self.digest
    }
    /// Materialize the terminal stand for another physical compilation. This
    /// creates a new one-list slab, without changing the source world.
    pub fn terminal_slab(&self) -> Result<WorldTreeSlab, SlabError> {
        WorldTreeSlab::new(vec![(
            self.terminal_context.list.clone(),
            self.terminal_records.clone(),
        )])
    }
}

#[derive(Debug)]
pub enum PhysicalCompileError {
    InvalidContext,
    InvalidBoundary(usize),
    ActionOrder(usize),
    DuplicateStep(u32),
    DuplicateEvent(Digest32),
    ActionNotOnBoundary(u32),
    HarvestBeforeEstablishment(u32),
    HarvestAfterPlanting(u32),
    PlantAtHorizon(u32),
    MixedSitePrep,
    EmptyPlantingDose,
    MissingSurvivalTable,
    MissingGrowthTerms,
    SourceUnavailable(Digest32),
    InvalidPlantByWindow,
    RegenerationOverdue {
        harvest: Digest32,
        due_at: ForestTime,
    },
    ResourceLimit(&'static str),
    UnsupportedDeterminism,
    Growth(ProjectionError),
    SiteGrowth(fforest_growth::families::ModelError),
    Harvest(HarvestError),
    Planting(PlantingError),
    Storage(SlabError),
    Control(KernelStop),
    Audit(canonical::Error),
}
impl PhysicalCompileError {
    /// Catalogue identity only; this partial slice does not forge a completed
    /// rule-edition or response-card refusal DTO.
    pub fn code(&self) -> Option<RefusalCode> {
        Some(RefusalCode(match self {
            Self::SourceUnavailable(_) => 108,
            Self::ActionOrder(_)
            | Self::ActionNotOnBoundary(_)
            | Self::HarvestBeforeEstablishment(_)
            | Self::HarvestAfterPlanting(_)
            | Self::PlantAtHorizon(_) => 140,
            Self::RegenerationOverdue { .. } => 141,
            Self::MissingSurvivalTable => 143,
            Self::ResourceLimit(_) => 242,
            Self::Growth(ProjectionError::PartialCycleUndeclared) => 702,
            Self::Planting(PlantingError::NoResponseCard { .. }) => 143,
            Self::Control(_) => return None,
            _ => 218,
        }))
    }
}
impl fmt::Display for PhysicalCompileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "physical regime compilation: {self:?}")
    }
}
impl std::error::Error for PhysicalCompileError {}

struct PendingPlanting {
    planted: SiteBoundary,
    actions: Vec<ScheduledAction>,
    event: Digest32,
    evidence: PlantingEvidence,
    spec: PlantingSpec,
}

/// Compile a complete stand trajectory, requesting one-year terms at each
/// actual opening. The callback cannot mutate the staged or original slab.
/// One KernelCtl meter covers the run; each interval costs one stand-year.
/// The current numerical growth kernel supports DeterministicPerIsa, not a
/// portable/exact floating-point guarantee. Receipt bytes bind the terms used.
pub fn compile_physical_regime<F>(
    slab: &WorldTreeSlab,
    spec: &PhysicalRegimeSpec,
    survival: Option<SuppliedSurvival<'_>>,
    ctl: &KernelCtl<'_>,
    mut growth: F,
) -> Result<CompiledPhysicalRegime, PhysicalCompileError>
where
    F: FnMut(&GrowthQuery<'_>, StandView<'_>) -> Result<SuppliedGrowthTerms, PhysicalCompileError>,
{
    compile_with_growth(slab, spec, survival, ctl, None, |query, staged| {
        let stand = staged.stand(&query.context.list).expect("staged stand");
        let mut supplied = growth(query, stand)?;
        available(&supplied.source, query.as_known_at)?;
        if supplied.rows.len() != stand.record_ids().len() {
            return Err(PhysicalCompileError::Growth(
                ProjectionError::RecordRosterMismatch,
            ));
        }
        supplied.rows.sort_unstable_by_key(|row| row.rec_id);
        let bound = BoundFiveYearTerms::bind(
            staged,
            query.context.clone(),
            supplied.member.clone(),
            supplied.partial_cycle,
            supplied.rows.clone(),
        )
        .map_err(PhysicalCompileError::Growth)?;
        Ok((bound, GrowthInput::Terms(supplied)))
    })
}

enum GrowthInput {
    Terms(SuppliedGrowthTerms),
    Site(PhysicalSource),
}

fn compile_with_growth<F>(
    slab: &WorldTreeSlab,
    spec: &PhysicalRegimeSpec,
    survival: Option<SuppliedSurvival<'_>>,
    ctl: &KernelCtl<'_>,
    draw: Option<canonical::Value>,
    mut growth: F,
) -> Result<CompiledPhysicalRegime, PhysicalCompileError>
where
    F: FnMut(
        &GrowthQuery<'_>,
        &WorldTreeSlab,
    ) -> Result<(BoundFiveYearTerms, GrowthInput), PhysicalCompileError>,
{
    validate(spec, ctl)?;
    let mut meter = ctl.meter();
    meter.checkpoint().map_err(PhysicalCompileError::Control)?;
    let original = slab
        .stand(&spec.context.list)
        .ok_or(PhysicalCompileError::InvalidContext)?;
    if original.record_ids().len() > spec.limits.max_records {
        return Err(PhysicalCompileError::ResourceLimit("opening records"));
    }
    let mut staged = WorldTreeSlab::new(vec![(
        spec.context.list.clone(),
        original.records().collect(),
    )])
    .map_err(PhysicalCompileError::Storage)?;
    let opening = staged.digest();
    let mut context = spec.context.clone();
    let mut events = Vec::new();
    let mut interventions = Vec::new();
    let mut pending: Option<PendingPlanting> = None;
    let mut obligations = Vec::new();
    let mut class = EvidenceClass::Derived;
    let mut record_work = 0;
    let mut next_action = 0;

    for (index, &boundary) in spec.boundaries.iter().enumerate() {
        meter.checkpoint().map_err(PhysicalCompileError::Control)?;
        if index > 0 {
            meter
                .step_stand_years(1)
                .map_err(PhysicalCompileError::Control)?;
            let stand = staged.stand(&context.list).expect("staged stand");
            charge(&mut record_work, stand.record_ids().len(), spec.limits)?;
            let from = spec.boundaries[index - 1];
            let (bound, input) = growth(
                &GrowthQuery {
                    context: &context,
                    from,
                    to: boundary,
                    interventions: &interventions,
                    seed: ctl.seed,
                    as_known_at: ctl.now,
                },
                &staged,
            )?;
            let advance = bound
                .advance(&mut staged, &context, 1, boundary.at)
                .map_err(PhysicalCompileError::Growth)?;
            context = advance.closing_context.clone();
            let source = match &input {
                GrowthInput::Terms(supplied) => &supplied.source,
                GrowthInput::Site(source) => source,
            };
            class = evidence::meet(&class, &source.class);
            events.push(match input {
                GrowthInput::Terms(supplied) => PhysicalEvent::Growth(GrowthReceipt {
                    from,
                    to: boundary,
                    supplied,
                    advance,
                }),
                GrowthInput::Site(source) => PhysicalEvent::SiteGrowth {
                    from,
                    to: boundary,
                    source,
                    advance,
                },
            });
        }

        if let Some(planting) = pending.take() {
            let survival = survival.ok_or(PhysicalCompileError::MissingSurvivalTable)?;
            if survival.available_at > ctl.now {
                return Err(PhysicalCompileError::SourceUnavailable(
                    survival.table.evidence().source,
                ));
            }
            let count = staged
                .stand(&context.list)
                .expect("staged stand")
                .record_ids()
                .len()
                .checked_add(planting.spec.entries.len())
                .ok_or(PhysicalCompileError::ResourceLimit("planting records"))?;
            charge(&mut record_work, count, spec.limits)?;
            let prepared = prepare_planting(
                &staged,
                PlantingRequest {
                    context: context.clone(),
                    event: planting.event,
                    evidence: planting.evidence,
                    planted_at: planting.planted.at,
                    planted_on: planting.planted.on,
                    established_on: boundary.on,
                    spec: planting.spec,
                    limits: PlantingLimits {
                        max_cohorts: spec.limits.max_records,
                        max_stand_records: spec.limits.max_records,
                        max_world_records: spec.limits.max_records,
                    },
                },
                survival.table,
            )
            .map_err(PhysicalCompileError::Planting)?;
            let report = prepared
                .commit(&mut staged, &context)
                .map_err(PhysicalCompileError::Planting)?;
            class = evidence::meet(&class, &report.survival_evidence.class);
            events.push(PhysicalEvent::Establishment {
                actions: planting.actions,
                report,
            });
        }

        let begin = next_action;
        while next_action < spec.actions.len() && spec.actions[next_action].at == boundary.at {
            next_action += 1;
        }
        let mut plants = Vec::new();
        for action in &spec.actions[begin..next_action] {
            meter.checkpoint().map_err(PhysicalCompileError::Control)?;
            class = evidence::meet(&class, &action.source.class);
            match action.action {
                PhysicalAction::Harvest {
                    prescription,
                    waste,
                } => {
                    let stand = staged.stand(&context.list).expect("staged stand");
                    if !stand.trees_per_acre().iter().any(|tpa| *tpa > 0.0) {
                        return Err(PhysicalCompileError::HarvestBeforeEstablishment(
                            action.step_idx,
                        ));
                    }
                    charge(&mut record_work, stand.record_ids().len(), spec.limits)?;
                    let prepared = prepare_harvest(
                        &staged,
                        HarvestRequest {
                            context: context.clone(),
                            prescription,
                            waste,
                            source: action.source.reference,
                            limits: HarvestLimits {
                                max_records: spec.limits.max_records,
                            },
                        },
                    )
                    .map_err(PhysicalCompileError::Harvest)?;
                    let report = prepared
                        .commit_receipt(&mut staged, &context)
                        .map_err(PhysicalCompileError::Harvest)?;
                    if matches!(prescription, HarvestPrescription::FinalHarvest { .. })
                        && report.report().summary.removed_tpa > 0.0
                        && let Some(rule) = &spec.plant_by
                    {
                        class = evidence::meet(&class, &rule.source.class);
                        let due_at = boundary
                            .at
                            .checked_add_days(i64::from(rule.within_days))
                            .ok_or(PhysicalCompileError::InvalidPlantByWindow)?;
                        obligations.push(PlantByObligation {
                            harvest: action.event,
                            created_at: boundary.at,
                            due_at,
                            requirement: rule.source.clone(),
                            status: PlantByStatus::PendingAtHorizon,
                        });
                    }
                    events.push(PhysicalEvent::Harvest {
                        action: action.clone(),
                        report,
                    });
                }
                PhysicalAction::Plant { .. } => plants.push(action.clone()),
            }
            interventions.push(action.clone());
        }
        if !plants.is_empty() {
            let staged_planting = planting_batch(boundary, plants)?;
            if survival.is_none() {
                return Err(PhysicalCompileError::MissingSurvivalTable);
            }
            let steps: Vec<_> = staged_planting.actions.iter().map(|a| a.step_idx).collect();
            for obligation in &mut obligations {
                if matches!(obligation.status, PlantByStatus::PendingAtHorizon)
                    && boundary.at >= obligation.created_at
                    && boundary.at <= obligation.due_at
                {
                    obligation.status = PlantByStatus::Satisfied {
                        at: boundary.at,
                        steps: steps.clone(),
                    };
                }
            }
            pending = Some(staged_planting);
        }
        overdue(&obligations, boundary.at)?;
    }
    meter.checkpoint().map_err(PhysicalCompileError::Control)?;
    let terminal = staged.digest();
    let terminal_records = staged
        .stand(&context.list)
        .expect("staged stand")
        .records()
        .collect();
    let mut result = CompiledPhysicalRegime {
        spec: spec.clone(),
        as_known_at: ctl.now,
        opening,
        terminal,
        terminal_context: context,
        terminal_records,
        events,
        obligations,
        evidence: class,
        record_work,
        bytes: Vec::new(),
        digest: Digest32([0; 32]),
    };
    result.bytes = audit::encode(&result, survival, ctl, draw)?;
    result.digest = Digest32::derive("FFOREST-PHYSICAL-REGIME-1", &result.bytes);
    meter.checkpoint().map_err(PhysicalCompileError::Control)?;
    Ok(result)
}

fn validate(spec: &PhysicalRegimeSpec, ctl: &KernelCtl<'_>) -> Result<(), PhysicalCompileError> {
    if !DeterminismClass::DeterministicPerIsa.satisfies(ctl.determinism) {
        return Err(PhysicalCompileError::UnsupportedDeterminism);
    }
    if spec.boundaries.len() > MAX_BOUNDARIES
        || spec.actions.len() > MAX_ACTIONS
        || spec.limits.max_record_work > MAX_RECORD_WORK
    {
        return Err(PhysicalCompileError::ResourceLimit("request size"));
    }
    WorldKind::from_value(&spec.context.world.to_value())
        .map_err(|_| PhysicalCompileError::InvalidContext)?;
    GrowthCalendar::from_value(&spec.context.calendar.to_value())
        .map_err(|_| PhysicalCompileError::InvalidContext)?;
    let Some(first) = spec.boundaries.first() else {
        return Err(PhysicalCompileError::InvalidBoundary(0));
    };
    if first.at != spec.context.from {
        return Err(PhysicalCompileError::InvalidBoundary(0));
    }
    let mut instants = BTreeSet::new();
    for (i, boundary) in spec.boundaries.iter().enumerate() {
        if boundary.on
            != spec
                .context
                .calendar
                .year_boundary()
                .in_year(boundary.on.year())
            || i > 0
                && (spec.boundaries[i - 1].at >= boundary.at
                    || spec.boundaries[i - 1].on.year().checked_add(1) != Some(boundary.on.year()))
        {
            return Err(PhysicalCompileError::InvalidBoundary(i));
        }
        instants.insert(boundary.at);
    }
    let mut steps = BTreeSet::new();
    let mut events = BTreeSet::new();
    let mut plant_at = None;
    for (i, action) in spec.actions.iter().enumerate() {
        if i > 0
            && (spec.actions[i - 1].at, spec.actions[i - 1].step_idx)
                >= (action.at, action.step_idx)
        {
            return Err(PhysicalCompileError::ActionOrder(i));
        }
        if !steps.insert(action.step_idx) {
            return Err(PhysicalCompileError::DuplicateStep(action.step_idx));
        }
        if !events.insert(action.event) {
            return Err(PhysicalCompileError::DuplicateEvent(action.event));
        }
        if !instants.contains(&action.at) {
            return Err(PhysicalCompileError::ActionNotOnBoundary(action.step_idx));
        }
        available(&action.source, ctl.now)?;
        match &action.action {
            PhysicalAction::Plant { site_prep, .. } => {
                if site_prep.len() > 1024 {
                    return Err(PhysicalCompileError::ResourceLimit("site-prep label"));
                }
                if action.at == spec.boundaries.last().expect("nonempty boundaries").at {
                    return Err(PhysicalCompileError::PlantAtHorizon(action.step_idx));
                }
                plant_at = Some(action.at);
            }
            PhysicalAction::Harvest { .. } if plant_at == Some(action.at) => {
                return Err(PhysicalCompileError::HarvestAfterPlanting(action.step_idx));
            }
            _ => (),
        }
    }
    if let Some(rule) = &spec.plant_by {
        available(&rule.source, ctl.now)?;
    }
    Ok(())
}

fn available(source: &PhysicalSource, now: ForestTime) -> Result<(), PhysicalCompileError> {
    if source.available_at > now {
        Err(PhysicalCompileError::SourceUnavailable(source.reference))
    } else {
        Ok(())
    }
}

fn charge(
    work: &mut u64,
    records: usize,
    limits: PhysicalLimits,
) -> Result<(), PhysicalCompileError> {
    if records > limits.max_records {
        return Err(PhysicalCompileError::ResourceLimit("stand records"));
    }
    let next = work
        .checked_add(records as u64)
        .ok_or(PhysicalCompileError::ResourceLimit("record work"))?;
    if next > limits.max_record_work {
        return Err(PhysicalCompileError::ResourceLimit("record work"));
    }
    *work = next;
    Ok(())
}

fn overdue(obligations: &[PlantByObligation], at: ForestTime) -> Result<(), PhysicalCompileError> {
    for obligation in obligations {
        if obligation.due_at <= at && matches!(obligation.status, PlantByStatus::PendingAtHorizon) {
            return Err(PhysicalCompileError::RegenerationOverdue {
                harvest: obligation.harvest,
                due_at: obligation.due_at,
            });
        }
    }
    Ok(())
}

fn planting_batch(
    planted: SiteBoundary,
    actions: Vec<ScheduledAction>,
) -> Result<PendingPlanting, PhysicalCompileError> {
    let mut site_prep = None;
    let mut entries = Vec::with_capacity(actions.len());
    let mut class = EvidenceClass::Derived;
    let mut positive = false;
    for action in &actions {
        let PhysicalAction::Plant {
            species,
            trees_per_acre,
            stock,
            site_prep: prep,
        } = &action.action
        else {
            unreachable!()
        };
        if site_prep.as_ref().is_some_and(|value| value != prep) {
            return Err(PhysicalCompileError::MixedSitePrep);
        }
        site_prep = Some(prep.clone());
        if !trees_per_acre.is_finite()
            || *trees_per_acre < 0.0
            || *trees_per_acre > f64::from(f32::MAX)
        {
            return Err(PhysicalCompileError::Planting(PlantingError::InvalidDose(
                action.step_idx,
            )));
        }
        positive |= *trees_per_acre > 0.0;
        entries.push(PlantingEntry {
            step_idx: action.step_idx,
            species: *species,
            trees_per_acre: *trees_per_acre,
            stock: *stock,
        });
        class = evidence::meet(&class, &action.source.class);
    }
    if !positive {
        return Err(PhysicalCompileError::EmptyPlantingDose);
    }
    let bytes =
        canonical::encode(&audit::actions_value(&actions)).map_err(PhysicalCompileError::Audit)?;
    let event = Digest32::derive("FFOREST-PHYSICAL-PLANTING-BATCH-1", &bytes);
    Ok(PendingPlanting {
        planted,
        actions,
        event,
        evidence: PlantingEvidence {
            source: event,
            class,
        },
        spec: PlantingSpec {
            entries,
            site_prep: site_prep.expect("nonempty plant batch"),
        },
    })
}
