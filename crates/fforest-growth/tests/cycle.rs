//! Transaction regressions use deliberately synthetic member and survival inputs.
//! They test ordering and rollback, not biological calibration.
use std::cell::Cell;

use fforest_core::ids::{Digest32, LandbaseId, MemberId, RegionId, StandId, TenantId, WorldKind};
use fforest_core::kernelctl::{CancelProbe, DeterminismClass, KernelCtl, WorkBudget};
use fforest_core::rand::PhiloxKey;
use fforest_core::time::{CivilDate, DayOfYear, ForestTime, GrowthCalendar};
use fforest_core::units::EvidenceClass;
use fforest_growth::cycle::*;
use fforest_growth::harvest::{
    HarvestLimits, HarvestPrescription, HarvestRequest, WasteDisposition, prepare_harvest,
};
use fforest_growth::projection::{
    BoundFiveYearTerms, FiveYearTerms, PartialCycleLaw, ProjectionError, StepContext,
};
use fforest_growth::regen::*;
use fforest_growth::state::{PackedOrigin, TreeListKey, TreeOrigin, TreeRecord, WorldTreeSlab};

struct Never;
impl CancelProbe for Never {
    fn requested(&self) -> bool { false }
}
static NEVER: Never = Never;

struct CountCancel {
    calls: Cell<usize>,
    stop_at: Option<usize>,
}
impl CancelProbe for CountCancel {
    fn requested(&self) -> bool {
        let n = self.calls.get() + 1;
        self.calls.set(n);
        self.stop_at == Some(n)
    }
}

fn date(year: i32) -> CivilDate { CivilDate::new(year, 1, 1).unwrap() }
fn at(year: i32) -> ForestTime { ForestTime::from_civil(date(year), 0).unwrap() }
fn context(name: &str, year: i32) -> StepContext {
    StepContext {
        world: WorldKind::Shadow { tenant: TenantId::new("cycle-fixture").unwrap() },
        landbase: LandbaseId(Digest32([4; 32])),
        calendar: GrowthCalendar::new(
            DayOfYear::new(1, 1).unwrap(), RegionId::new("south").unwrap(),
        ).unwrap(),
        from: at(year),
        list: TreeListKey { realization: 3, particle: 1, stand: StandId::new(name).unwrap() },
    }
}
fn ctl(year: i32, budget: u64, cancel: &dyn CancelProbe) -> KernelCtl<'_> {
    KernelCtl {
        seed: PhiloxKey { seed: 7, kernel: 0, tile: 0 },
        now: at(year),
        budget: WorkBudget { stand_years: budget, solver_iters: 77 },
        determinism: DeterminismClass::DeterministicPerIsa,
        cancel,
    }
}
fn tree(id: u32, tpa: f32) -> TreeRecord {
    TreeRecord {
        rec_id: id, species: 131,
        origin: PackedOrigin::new(TreeOrigin::Natural, 90).unwrap(),
        dbh_in: 12., ht_ft: 60., tpa, cr_pct: 50, defect: 7, damage: 9,
    }
}
fn fixture() -> (WorldTreeSlab, CycleClock) {
    let s = WorldTreeSlab::new(vec![
        (context("south", 2029).list, vec![tree(2, 50.)]),
        (context("north", 2029).list, vec![tree(1, 100.)]),
    ]).unwrap();
    let c = CycleClock::new(&s, vec![
        DatedStepContext { context: context("south", 2029), on: date(2029) },
        DatedStepContext { context: context("north", 2029), on: date(2029) },
    ]).unwrap();
    (s, c)
}
fn request<'a>(name: &str, year: i32) -> AnnualCycleRequest<'a> {
    AnnualCycleRequest {
        list: context(name, year).list,
        closing: GrowthBoundary { at: at(year + 1), on: date(year + 1) },
        harvest: None,
        establishment: None,
    }
}
fn cut(name: &str, year: i32, retention_permille: u16) -> HarvestRequest {
    HarvestRequest {
        context: context(name, year),
        prescription: HarvestPrescription::FinalHarvest { retention_permille },
        waste: WasteDisposition::LeaveOnSite,
        source: Digest32([6; 32]),
        limits: HarvestLimits::default(),
    }
}
fn evidence(n: u8) -> PlantingEvidence {
    PlantingEvidence { source: Digest32([n; 32]), class: EvidenceClass::Assumed }
}
fn table() -> SurvivalTable {
    SurvivalTable::new(evidence(8), vec![], vec![
        SurvivalRow {
            group: "131".into(), site_prep: "None".into(), stock: None,
            first_year_survival: 0.8, stock_dbh_in: 0.5, stock_ht_ft: 4., stock_cr_pct: 80,
        },
    ]).unwrap()
}
fn planting(name: &str, year: i32) -> PlantingRequest {
    PlantingRequest {
        context: context(name, year + 1),
        event: Digest32([7; 32]),
        evidence: evidence(9),
        planted_at: at(year),
        planted_on: date(year),
        established_on: date(year + 1),
        spec: PlantingSpec {
            entries: vec![PlantingEntry {
                step_idx: 0, species: 131, trees_per_acre: 500., stock: StockClass::BareRootCmc,
            }],
            site_prep: "None".into(),
        },
        limits: PlantingLimits::default(),
    }
}
fn planted_request<'a>(name: &str, year: i32, survival: &'a SurvivalTable) -> AnnualCycleRequest<'a> {
    let mut r = request(name, year);
    r.establishment = Some(Establishment { request: planting(name, year), survival });
    r
}
fn managed_requests(survival: &SurvivalTable) -> Vec<AnnualCycleRequest<'_>> {
    let mut north = planted_request("north", 2029, survival);
    north.harvest = Some(cut("north", 2029, 200));
    let mut south = planted_request("south", 2029, survival);
    south.harvest = Some(cut("south", 2029, 500));
    vec![south, north]
}
fn terms_with_law(
    slab: &WorldTreeSlab,
    context: &StepContext,
    annual_survival: f64,
    grow: bool,
    law: Option<PartialCycleLaw>,
) -> Result<BoundFiveYearTerms, ProjectionError> {
    let rows = slab.stand(&context.list).ok_or(ProjectionError::UnknownStand)?
        .records().map(|r| FiveYearTerms {
            rec_id: r.rec_id,
            // Supplied five-year gain of one inch and five feet, if enabled.
            dds_in2: if grow { 2. * r.dbh_in + 1. } else { 0. },
            bark_ratio: 1.,
            height_increment_ft: if grow { 5. } else { 0. },
            mortality_probability: 1. - annual_survival.powi(5),
        }).collect();
    BoundFiveYearTerms::bind(
        slab, context.clone(), MemberId::new("synthetic-cycle").unwrap(), law, rows,
    )
}
fn terms(slab: &WorldTreeSlab, context: &StepContext) -> Result<BoundFiveYearTerms, ProjectionError> {
    terms_with_law(slab, context, 0.9, true, Some(PartialCycleLaw::CompoundSurvivalLinearIncrements))
}
fn no_change(slab: &WorldTreeSlab, context: &StepContext) -> Result<BoundFiveYearTerms, ProjectionError> {
    terms_with_law(slab, context, 1., false, Some(PartialCycleLaw::CompoundSurvivalLinearIncrements))
}
fn density(slab: &WorldTreeSlab, name: &str) -> f64 {
    slab.stand(&context(name, 2029).list).unwrap().density().trees_per_acre
}
fn close(a: f64, b: f64) {
    assert!((a - b).abs() <= 1e-5, "{a} != {b}");
}

#[test]
fn cycle_retained_growth_precedes_age_one_establishment_and_next_year_rebinds() {
    let (mut slab, mut clock) = fixture();
    let survival = table();
    let mut north = planted_request("north", 2029, &survival);
    north.harvest = Some(cut("north", 2029, 200));
    let before = slab.digest();
    let old_clock = clock.digest();
    let result = advance_cycle_batch(
        &ctl(2029, 5, &NEVER), &mut slab, &mut clock,
        vec![request("south", 2029), north], CycleLimits::default(), terms,
    ).unwrap();
    assert_eq!(result.opening_slab(), before);
    assert_eq!(result.closing_slab(), slab.digest());
    assert_eq!(result.opening_clock(), old_clock);
    assert_eq!(result.closing_clock(), clock.digest());
    assert_eq!(result.charged_stand_years(), 2);
    assert_eq!(result.remaining_budget(), &WorkBudget { stand_years: 3, solver_iters: 77 });
    assert_eq!(result.stands()[0].opening().context.list.stand.as_str(), "north");
    let north = &result.stands()[0];
    let removed = north.harvest().unwrap().report();
    assert_eq!(removed.summary.removed_tpa, 80.);
    assert_eq!(removed.removals[0].opening, tree(1, 100.));
    assert_eq!(removed.removals[0].residual_tpa, 20.);
    assert_eq!(removed.removals[0].removed_tpa, 80.);
    close(north.growth().projection.summary.opening_tpa, 20.);
    close(north.growth().projection.summary.closing_tpa, 18.);
    let planted = north.establishment().unwrap();
    close(planted.summary.stored_surviving_tpa, 400.);
    close(planted.summary.establishment_loss_tpa, 100.);
    assert_eq!(planted.cohorts[0].record.dbh_in, 0.5);
    assert_eq!(planted.cohorts[0].record.ht_ft, 4.);
    assert_eq!(planted.cohorts[0].record.origin.cohort(), 129);
    let north_rows: Vec<_> = slab.stand(&context("north", 2030).list).unwrap().records().collect();
    close(f64::from(north_rows[0].dbh_in), 12.2);
    assert_eq!(north_rows[1], planted.cohorts[0].record);
    close(density(&slab, "north"), 418.);
    close(density(&slab, "south"), 45.);
    assert_eq!(north.closing().context.from, at(2030));

    let second = advance_cycle_batch(
        &ctl(2030, 2, &NEVER), &mut slab, &mut clock,
        vec![request("south", 2030), request("north", 2030)], CycleLimits::default(), terms,
    ).unwrap();
    assert_eq!(second.stands()[0].growth().projection.trees.len(), 2);
    assert!(second.stands()[0].establishment().is_none());
    close(density(&slab, "north"), 376.2); // 18*.9 + 400*.9, never 400*.8*.9.
    close(density(&slab, "south"), 40.5);
    let rows: Vec<_> = slab.stand(&context("north", 2031).list).unwrap().records().collect();
    close(f64::from(rows[1].tpa), 360.);
    close(f64::from(rows[1].dbh_in), 0.7);
    assert_eq!(rows[1].ht_ft, 5.);
}

#[test]
fn cycle_every_callback_sees_same_complete_post_cut_snapshot_in_canonical_order() {
    let (mut slab, mut clock) = fixture();
    let mut north = request("north", 2029);
    north.harvest = Some(cut("north", 2029, 200));
    let mut south = request("south", 2029);
    south.harvest = Some(cut("south", 2029, 500));
    let mut observed = Vec::new();
    advance_cycle_batch(
        &ctl(2029, 2, &NEVER), &mut slab, &mut clock,
        vec![south, north], CycleLimits::default(),
        |snapshot, ctx| {
            observed.push((
                ctx.list.stand.as_str().to_owned(), snapshot.digest(),
                density(snapshot, "north"), density(snapshot, "south"),
                snapshot.stand(&context("north", 2029).list).unwrap().records().next().unwrap().dbh_in,
            ));
            terms(snapshot, ctx)
        },
    ).unwrap();
    assert_eq!(observed.len(), 2);
    assert_eq!(observed[0].0, "north");
    assert_eq!(observed[1].0, "south");
    assert_eq!(observed[0].1, observed[1].1);
    for row in observed {
        assert_eq!((row.2, row.3, row.4), (20., 25., 12.));
    }
    close(density(&slab, "north"), 18.);
    close(density(&slab, "south"), 22.5);
}

#[test]
fn cycle_request_permutation_preserves_world_clock_and_reports() {
    let survival = table();
    let (mut a, mut ca) = fixture();
    let (mut b, mut cb) = fixture();
    let ra = advance_cycle_batch(
        &ctl(2029, 2, &NEVER), &mut a, &mut ca,
        managed_requests(&survival), CycleLimits::default(), terms,
    ).unwrap();
    let mut reversed = managed_requests(&survival); reversed.reverse();
    let rb = advance_cycle_batch(
        &ctl(2029, 2, &NEVER), &mut b, &mut cb,
        reversed, CycleLimits::default(), terms,
    ).unwrap();
    assert_eq!(a.digest(), b.digest());
    assert_eq!(ca.digest(), cb.digest());
    for (x, y) in ra.stands().iter().zip(rb.stands()) {
        assert_eq!(x.opening(), y.opening());
        assert_eq!(x.closing(), y.closing());
        assert_eq!(x.growth(), y.growth());
        assert_eq!(x.harvest().unwrap().report(), y.harvest().unwrap().report());
        assert_eq!(x.establishment(), y.establishment());
    }
}

#[test]
fn cycle_later_evaluation_failure_rolls_back_all_cuts_and_clocks() {
    let (mut slab, mut clock) = fixture();
    let before = slab.digest(); let clock_before = clock.digest();
    let survival = table();
    let mut visits = Vec::new();
    let result = advance_cycle_batch(
        &ctl(2029, 2, &NEVER), &mut slab, &mut clock,
        managed_requests(&survival), CycleLimits::default(),
        |snapshot, ctx| {
            visits.push(ctx.list.stand.as_str().to_owned());
            if ctx.list.stand.as_str() == "south" { Err(ProjectionError::InvalidContext) }
            else { terms(snapshot, ctx) }
        },
    );
    assert!(matches!(result, Err(CycleError::Evaluation { error: ProjectionError::InvalidContext, .. })));
    assert_eq!(visits, ["north", "south"]);
    assert_eq!(slab.digest(), before); assert_eq!(clock.digest(), clock_before);
}

#[test]
fn cycle_later_projection_failure_rolls_back_earlier_growth() {
    let (mut slab, mut clock) = fixture();
    let before = slab.digest(); let clock_before = clock.digest();
    let survival = table();
    let result = advance_cycle_batch(
        &ctl(2029, 2, &NEVER), &mut slab, &mut clock,
        managed_requests(&survival), CycleLimits::default(),
        |snapshot, ctx| terms_with_law(
            snapshot, ctx, 0.9, true,
            if ctx.list.stand.as_str() == "south" { None }
            else { Some(PartialCycleLaw::CompoundSurvivalLinearIncrements) },
        ),
    );
    assert!(matches!(result, Err(CycleError::Projection {
        error: ProjectionError::PartialCycleUndeclared, ..
    })));
    assert_eq!(slab.digest(), before); assert_eq!(clock.digest(), clock_before);
}

#[test]
fn cycle_terms_bound_before_cut_are_not_reinterpreted_for_residual_trees() {
    let (mut slab, mut clock) = fixture();
    let before = slab.digest(); let clock_before = clock.digest();
    let mut stale = Some(terms(&slab, &context("north", 2029)).unwrap());
    let mut north = request("north", 2029);
    north.harvest = Some(cut("north", 2029, 200));
    let result = advance_cycle_batch(
        &ctl(2029, 1, &NEVER), &mut slab, &mut clock,
        vec![north], CycleLimits::default(),
        |_, _| Ok::<_, ProjectionError>(stale.take().unwrap()),
    );
    assert!(matches!(result, Err(CycleError::Projection { error: ProjectionError::OpeningChanged, .. })));
    assert_eq!(slab.digest(), before); assert_eq!(clock.digest(), clock_before);
}

#[test]
fn cycle_late_missing_survival_row_leaves_no_insertions_and_retry_succeeds() {
    let (mut slab, mut clock) = fixture();
    let before = slab.digest(); let clock_before = clock.digest();
    let survival = table();
    let mut requests = managed_requests(&survival);
    requests[0].establishment.as_mut().unwrap().request.spec.entries[0].species = 111;
    let result = advance_cycle_batch(
        &ctl(2029, 2, &NEVER), &mut slab, &mut clock,
        requests, CycleLimits::default(), terms,
    );
    assert!(matches!(result, Err(CycleError::Planting {
        error: PlantingError::NoResponseCard { species: 111, .. }, ..
    })));
    assert_eq!(slab.digest(), before); assert_eq!(clock.digest(), clock_before);
    advance_cycle_batch(
        &ctl(2029, 2, &NEVER), &mut slab, &mut clock,
        managed_requests(&survival), CycleLimits::default(), terms,
    ).unwrap();
    assert_eq!(slab.stand(&context("north", 2030).list).unwrap().record_ids().len(), 2);
    assert_eq!(slab.stand(&context("south", 2030).list).unwrap().record_ids().len(), 2);
}

#[test]
fn cycle_each_planting_world_cap_applies_to_aggregate_additions() {
    let (mut slab, mut clock) = fixture();
    let before = slab.digest(); let clock_before = clock.digest();
    let survival = table();
    let mut requests = managed_requests(&survival);
    for request in &mut requests {
        request.establishment.as_mut().unwrap().request.limits.max_world_records = 3;
    }
    // Each stand alone fits: two opening records plus one new cohort. Together
    // they require four, so a sequence of independently checked inserts is wrong.
    let result = advance_cycle_batch(
        &ctl(2029, 2, &NEVER), &mut slab, &mut clock,
        requests, CycleLimits::default(), terms,
    );
    assert!(matches!(result, Err(CycleError::Planting {
        error: PlantingError::ResourceLimit { requested: 4, limit: 3, .. }, ..
    })));
    assert_eq!(slab.digest(), before); assert_eq!(clock.digest(), clock_before);
}

#[test]
fn cycle_global_limits_refuse_before_callbacks() {
    let survival = table();
    let bounds = [
        CycleLimits { max_world_lists: 1, ..CycleLimits::default() },
        CycleLimits { max_world_records: 1, ..CycleLimits::default() },
        CycleLimits { max_world_records: 3, ..CycleLimits::default() },
        CycleLimits { max_requested_stands: 1, ..CycleLimits::default() },
        CycleLimits { max_new_cohorts: 1, ..CycleLimits::default() },
    ];
    for limits in bounds {
        let (mut slab, mut clock) = fixture();
        let before = slab.digest(); let clock_before = clock.digest();
        let calls = Cell::new(0);
        let result = advance_cycle_batch(
            &ctl(2029, 2, &NEVER), &mut slab, &mut clock,
            managed_requests(&survival), limits,
            |snapshot, ctx| { calls.set(calls.get() + 1); terms(snapshot, ctx) },
        );
        assert!(matches!(result, Err(CycleError::ResourceLimit { .. })));
        assert_eq!(calls.get(), 0);
        assert_eq!(slab.digest(), before); assert_eq!(clock.digest(), clock_before);
    }
}

#[test]
fn cycle_one_shared_stand_year_budget_covers_whole_batch() {
    let (mut slab, mut clock) = fixture();
    let before = slab.digest(); let clock_before = clock.digest();
    let survival = table();
    let calls = Cell::new(0);
    let result = advance_cycle_batch(
        &ctl(2029, 1, &NEVER), &mut slab, &mut clock,
        managed_requests(&survival), CycleLimits::default(),
        |snapshot, ctx| { calls.set(calls.get() + 1); terms(snapshot, ctx) },
    );
    assert!(matches!(result, Err(CycleError::Stopped(_))));
    assert_eq!(calls.get(), 0);
    assert_eq!(slab.digest(), before); assert_eq!(clock.digest(), clock_before);
}

#[test]
fn cycle_cancellation_at_every_poll_preserves_slab_and_clock() {
    let survival = table();
    let baseline = CountCancel { calls: Cell::new(0), stop_at: None };
    let (mut complete, mut complete_clock) = fixture();
    advance_cycle_batch(
        &ctl(2029, 2, &baseline), &mut complete, &mut complete_clock,
        managed_requests(&survival), CycleLimits::default(), terms,
    ).unwrap();
    let polls = baseline.calls.get();
    assert!(polls >= 10);
    for poll in 1..=polls {
        let cancel = CountCancel { calls: Cell::new(0), stop_at: Some(poll) };
        let (mut slab, mut clock) = fixture();
        let before = slab.digest(); let clock_before = clock.digest();
        let result = advance_cycle_batch(
            &ctl(2029, 2, &cancel), &mut slab, &mut clock,
            managed_requests(&survival), CycleLimits::default(), terms,
        );
        assert!(matches!(result, Err(CycleError::Stopped(_))), "poll {poll}");
        assert_eq!(slab.digest(), before, "poll {poll}");
        assert_eq!(clock.digest(), clock_before, "poll {poll}");
    }
}

#[test]
fn cycle_no_change_and_empty_stands_advance_clock_and_refuse_old_boundary_replay() {
    let mut slab = WorldTreeSlab::new(vec![
        (context("north", 2029).list, vec![tree(1, 0.)]),
        (context("south", 2029).list, vec![]),
    ]).unwrap();
    let mut clock = CycleClock::new(&slab, vec![
        DatedStepContext { context: context("north", 2029), on: date(2029) },
        DatedStepContext { context: context("south", 2029), on: date(2029) },
    ]).unwrap();
    let before = slab.digest(); let clock_before = clock.digest();
    let mut north = request("north", 2029);
    north.harvest = Some(cut("north", 2029, 0));
    advance_cycle_batch(
        &ctl(2029, 2, &NEVER), &mut slab, &mut clock,
        vec![north, request("south", 2029)], CycleLimits::default(), no_change,
    ).unwrap();
    assert_eq!(slab.digest(), before);
    assert_ne!(clock.digest(), clock_before);
    for entry in clock.entries() { assert_eq!(entry.context.from, at(2030)); }
    let clock_after = clock.digest();
    let result = advance_cycle_batch(
        &ctl(2029, 2, &NEVER), &mut slab, &mut clock,
        vec![request("north", 2029), request("south", 2029)], CycleLimits::default(), no_change,
    );
    assert!(matches!(result, Err(CycleError::LogicalTime { .. })));
    assert_eq!(clock.digest(), clock_after);
    advance_cycle_batch(
        &ctl(2030, 2, &NEVER), &mut slab, &mut clock,
        vec![request("north", 2030), request("south", 2030)], CycleLimits::default(), no_change,
    ).unwrap();
    assert_eq!(slab.digest(), before);
    assert_eq!(clock.boundary(&context("north", 2031).list).unwrap().on, date(2031));
}

#[test]
fn cycle_outside_mutation_requires_explicit_clock_resynchronization() {
    let (mut slab, mut clock) = fixture();
    let ctx = context("north", 2029);
    prepare_harvest(&slab, cut("north", 2029, 500)).unwrap().commit(&mut slab, &ctx).unwrap();
    let after_cut = slab.digest(); let stale_clock = clock.digest();
    let result = advance_cycle_batch(
        &ctl(2029, 1, &NEVER), &mut slab, &mut clock,
        vec![request("north", 2029)], CycleLimits::default(), no_change,
    );
    assert!(matches!(result, Err(CycleError::StateChanged)));
    assert_eq!(slab.digest(), after_cut); assert_eq!(clock.digest(), stale_clock);
    // A caller explicitly vouches for the imported boundary; this is not an
    // authority receipt or recovery of omitted event history.
    clock = CycleClock::new(&slab, clock.entries().to_vec()).unwrap();
    advance_cycle_batch(
        &ctl(2029, 1, &NEVER), &mut slab, &mut clock,
        vec![request("north", 2029)], CycleLimits::default(), no_change,
    ).unwrap();
    assert_eq!(slab.digest(), after_cut);
    close(density(&slab, "north"), 50.);
}

#[test]
fn cycle_subset_clocks_allow_unrelated_stands_at_different_boundaries() {
    let (mut slab, mut clock) = fixture();
    let south_before: Vec<_> = slab.stand(&context("south", 2029).list).unwrap().records().collect();
    advance_cycle_batch(
        &ctl(2029, 1, &NEVER), &mut slab, &mut clock,
        vec![request("north", 2029)], CycleLimits::default(), terms,
    ).unwrap();
    assert_eq!(clock.boundary(&context("north", 2029).list).unwrap().on, date(2030));
    assert_eq!(clock.boundary(&context("south", 2029).list).unwrap().on, date(2029));
    assert_eq!(slab.stand(&context("south", 2029).list).unwrap().records().collect::<Vec<_>>(), south_before);
    advance_cycle_batch(
        &ctl(2029, 1, &NEVER), &mut slab, &mut clock,
        vec![request("south", 2029)], CycleLimits::default(), terms,
    ).unwrap();
    close(density(&slab, "north"), 90.);
    close(density(&slab, "south"), 45.);
    for entry in clock.entries() { assert_eq!(entry.on, date(2030)); }
}

#[test]
fn cycle_clock_constructor_requires_complete_consistent_canonical_roster() {
    let (slab, clock) = fixture();
    let entries = clock.entries().to_vec();
    let mut reverse = entries.clone(); reverse.reverse();
    assert_eq!(CycleClock::new(&slab, reverse).unwrap().digest(), clock.digest());
    assert_eq!(CycleClock::new(&slab, entries[..1].to_vec()).unwrap_err(), CycleClockError::RosterMismatch);
    let duplicate = vec![entries[0].clone(), entries[0].clone()];
    assert_eq!(CycleClock::new(&slab, duplicate).unwrap_err(), CycleClockError::RosterMismatch);
    let mut wrong_landbase = entries.clone();
    wrong_landbase[1].context.landbase = LandbaseId(Digest32([99; 32]));
    assert_eq!(CycleClock::new(&slab, wrong_landbase).unwrap_err(), CycleClockError::MixedWorldOrLandbase);
    let mut wrong_world = entries.clone();
    wrong_world[1].context.world = WorldKind::Shadow { tenant: TenantId::new("another-tenant").unwrap() };
    assert_eq!(CycleClock::new(&slab, wrong_world).unwrap_err(), CycleClockError::MixedWorldOrLandbase);
    let mut wrong_date = entries;
    wrong_date[1].on = CivilDate::new(2029, 2, 1).unwrap();
    assert!(matches!(CycleClock::new(&slab, wrong_date), Err(CycleClockError::InvalidCivilBoundary(_))));
}

#[test]
fn cycle_duplicate_unknown_and_mismatched_contexts_are_rejected_atomically() {
    let survival = table();
    for case in 0..7 {
        let (mut slab, mut clock) = fixture();
        let before = slab.digest(); let clock_before = clock.digest();
        let mut r = planted_request("north", 2029, &survival);
        let requests = match case {
            0 => vec![request("north", 2029), request("north", 2029)],
            1 => vec![request("absent", 2029)],
            2 => { r.harvest = Some(cut("north", 2030, 500)); vec![r] }
            3 => { r.establishment.as_mut().unwrap().request.context.from = at(2031); vec![r] }
            4 => { r.establishment.as_mut().unwrap().request.planted_at = at(2028); vec![r] }
            5 => { r.establishment.as_mut().unwrap().request.planted_on = date(2028); vec![r] }
            _ => { r.establishment.as_mut().unwrap().request.established_on = date(2031); vec![r] }
        };
        let result = advance_cycle_batch(
            &ctl(2029, 2, &NEVER), &mut slab, &mut clock,
            requests, CycleLimits::default(), terms,
        );
        match case {
            0 => assert!(matches!(result, Err(CycleError::DuplicateStand(_)))),
            1 => assert!(matches!(result, Err(CycleError::UnknownStand(_)))),
            2 => assert!(matches!(result, Err(CycleError::HarvestContext(_)))),
            _ => assert!(matches!(result, Err(CycleError::EstablishmentContext(_)))),
        }
        assert_eq!(slab.digest(), before); assert_eq!(clock.digest(), clock_before);
    }
}

#[test]
fn cycle_closing_requires_next_civil_year_and_forward_instant() {
    let closings = [
        GrowthBoundary { on: date(2031), at: at(2031) },
        GrowthBoundary { on: CivilDate::new(2030, 2, 1).unwrap(), at: at(2030) },
        GrowthBoundary { on: date(2030), at: at(2029) },
        GrowthBoundary { on: date(2030), at: at(2028) },
    ];
    for closing in closings {
        let (mut slab, mut clock) = fixture();
        let before = slab.digest(); let clock_before = clock.digest();
        let mut r = request("north", 2029); r.closing = closing;
        let result = advance_cycle_batch(
            &ctl(2029, 1, &NEVER), &mut slab, &mut clock,
            vec![r], CycleLimits::default(), no_change,
        );
        assert!(matches!(result, Err(CycleError::InvalidClosingBoundary(_))));
        assert_eq!(slab.digest(), before); assert_eq!(clock.digest(), clock_before);
    }
    // The cycle does not assume 365-day years or January growth boundaries.
    let on = CivilDate::new(2023, 10, 1).unwrap();
    let end = CivilDate::new(2024, 10, 1).unwrap();
    let mut ctx = context("north", 2023);
    ctx.calendar = GrowthCalendar::new(DayOfYear::new(10, 1).unwrap(), RegionId::new("south").unwrap()).unwrap();
    ctx.from = ForestTime::from_civil(on, 0).unwrap();
    let mut slab = WorldTreeSlab::new(vec![(ctx.list.clone(), vec![tree(1, 10.)])]).unwrap();
    let mut clock = CycleClock::new(&slab, vec![DatedStepContext { context: ctx.clone(), on }]).unwrap();
    let mut control = ctl(2023, 1, &NEVER); control.now = ctx.from;
    advance_cycle_batch(
        &control, &mut slab, &mut clock,
        vec![AnnualCycleRequest {
            list: ctx.list.clone(),
            closing: GrowthBoundary { on: end, at: ForestTime::from_civil(end, 0).unwrap() },
            harvest: None, establishment: None,
        }], CycleLimits::default(), no_change,
    ).unwrap();
    assert_eq!(clock.boundary(&ctx.list).unwrap().on, end);
}

#[test]
fn cycle_complete_realization_particle_stand_key_selects_independent_lists() {
    let mut a = context("north", 2029);
    let mut b = a.clone(); b.list.particle = 2;
    let mut c = a.clone(); c.list.realization = 4;
    // Same stand label is legal in separate realization/particle lists.
    let contexts = vec![a.clone(), b.clone(), c.clone()];
    let mut slab = WorldTreeSlab::new(contexts.iter().enumerate().map(|(i, ctx)|
        (ctx.list.clone(), vec![tree(1, 10. * (i as f32 + 1.))])
    ).collect()).unwrap();
    let mut clock = CycleClock::new(&slab, contexts.iter().map(|ctx|
        DatedStepContext { context: ctx.clone(), on: date(2029) }
    ).collect()).unwrap();
    let requests = contexts.iter().rev().map(|ctx| AnnualCycleRequest {
        list: ctx.list.clone(), closing: GrowthBoundary { at: at(2030), on: date(2030) },
        harvest: None, establishment: None,
    }).collect();
    let report = advance_cycle_batch(
        &ctl(2029, 3, &NEVER), &mut slab, &mut clock, requests, CycleLimits::default(), terms,
    ).unwrap();
    assert_eq!(report.stands().len(), 3);
    for (ctx, expected) in contexts.iter().zip([9., 18., 27.]) {
        close(slab.stand(&ctx.list).unwrap().density().trees_per_acre, expected);
    }
    a.from = at(2030); b.from = at(2030); c.from = at(2030);
    assert_eq!(clock.entries().iter().map(|e| e.context.clone()).collect::<Vec<_>>(), vec![a, b, c]);
}

#[test]
fn cycle_late_packing_overflow_does_not_publish_any_stand() {
    let north = context("north", 2029); let south = context("south", 2029);
    let mut high = tree(2, 50.); high.ht_ft = f32::MAX;
    let mut slab = WorldTreeSlab::new(vec![
        (north.list.clone(), vec![tree(1, 100.)]), (south.list.clone(), vec![high]),
    ]).unwrap();
    let mut clock = CycleClock::new(&slab, vec![
        DatedStepContext { context: north, on: date(2029) },
        DatedStepContext { context: south, on: date(2029) },
    ]).unwrap();
    let before = slab.digest(); let clock_before = clock.digest();
    let result = advance_cycle_batch(
        &ctl(2029, 2, &NEVER), &mut slab, &mut clock,
        vec![request("north", 2029), request("south", 2029)], CycleLimits::default(),
        |snapshot, ctx| {
            let rows = snapshot.stand(&ctx.list).unwrap().records().map(|r| FiveYearTerms {
                rec_id: r.rec_id, dds_in2: 0., bark_ratio: 1.,
                height_increment_ft: if ctx.list.stand.as_str() == "south" { f32::MAX } else { 5. },
                mortality_probability: 0.,
            }).collect();
            BoundFiveYearTerms::bind(
                snapshot, ctx.clone(), MemberId::new("synthetic-overflow").unwrap(),
                Some(PartialCycleLaw::CompoundSurvivalLinearIncrements), rows,
            )
        },
    );
    assert!(matches!(result, Err(CycleError::Projection {
        error: ProjectionError::OutsideSlabRange(2, "ht_ft"), ..
    })));
    assert_eq!(slab.digest(), before); assert_eq!(clock.digest(), clock_before);
}

#[test]
fn cycle_determinism_is_truthful_and_empty_batch_remains_cancellable() {
    for requested in [DeterminismClass::Exact, DeterminismClass::BitwisePortable] {
        let (mut slab, mut clock) = fixture();
        let before = slab.digest(); let clock_before = clock.digest();
        let mut control = ctl(2029, 1, &NEVER); control.determinism = requested;
        let result = advance_cycle_batch(
            &control, &mut slab, &mut clock,
            vec![request("north", 2029)], CycleLimits::default(), no_change,
        );
        assert!(matches!(result, Err(CycleError::UnsupportedDeterminism { .. })));
        assert_eq!(slab.digest(), before); assert_eq!(clock.digest(), clock_before);
    }
    let (mut slab, mut clock) = fixture();
    let before = slab.digest(); let clock_before = clock.digest();
    let mut control = ctl(2029, 0, &NEVER); control.determinism = DeterminismClass::ThreadVariant;
    let result = advance_cycle_batch(
        &control, &mut slab, &mut clock,
        vec![], CycleLimits::default(),
        |_, _| -> Result<BoundFiveYearTerms, ProjectionError> { panic!("empty batch has no evaluator calls") },
    ).unwrap();
    assert!(result.stands().is_empty());
    assert_eq!(result.charged_stand_years(), 0);
    assert_eq!(result.determinism(), DeterminismClass::DeterministicPerIsa);
    assert_eq!(slab.digest(), before); assert_eq!(clock.digest(), clock_before);
    let cancelled = CountCancel { calls: Cell::new(0), stop_at: Some(1) };
    let result = advance_cycle_batch(
        &ctl(2029, 0, &cancelled), &mut slab, &mut clock,
        vec![], CycleLimits::default(), no_change,
    );
    assert!(matches!(result, Err(CycleError::Stopped(_))));
}
