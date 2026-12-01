#[allow(dead_code)]
#[path = "../examples/allocation_probe.rs"]
mod fixture;

use fforest_core::{
    canonical,
    ids::{Digest32, FamilyDigest, HostId, MethodEditionId, TruthCommitment, WorldId, WorldKind},
    money::{
        RoundingRule,
        wide::{DEFAULT_WORK_LIMIT, WideFrac, WideInt, WorkBudget},
    },
    time::{CivilDate, SeasonMask},
    units::{EvidenceClass, ExactQty, MeasUnit, MeasurandId, Ratio},
};
use fforest_market::woodflow::*;
use fixture::{Scenario, date, midnight, source};

fn schedule(trucks: u32, days: u32) -> TruckSchedule {
    TruckSchedule {
        trucks,
        working_hours_per_day: Ratio::new(9, 1).unwrap(),
        trafficable_days: days,
        season: SeasonMask(1 << 5),
        cycle: HaulCycleMinutes {
            drive: Ratio::new(100, 1).unwrap(),
            mill_queue: Ratio::new(20, 1).unwrap(),
            woods_load: Ratio::new(30, 1).unwrap(),
        },
        evidence: source("supplied-fleet-hours-and-cycle"),
    }
}

fn custom_capacity(
    s: &Scenario,
    schedule: &TruckSchedule,
    payload: ExactQty,
    measurand: MeasurandId,
) -> TruckCapacity {
    let payload = PayloadRule::new(
        "supplied-fixture-jurisdiction".into(),
        SeasonMask::ALL_YEAR,
        s.registry
            .bind_exact(payload, measurand.bases.clone())
            .unwrap(),
        measurand,
        source("supplied-fixture-payload"),
    )
    .unwrap();
    truck_capacity(&payload, schedule, &s.registry, DEFAULT_WORK_LIMIT).unwrap()
}

fn capacity(s: &Scenario, trucks: u32, days: u32) -> TruckCapacity {
    custom_capacity(
        s,
        &schedule(trucks, days),
        ExactQty::new(25, 0, MeasUnit(3)),
        s.mass.clone(),
    )
}

fn dated<'a>(capacity: &'a TruckCapacity, days: &'a [CivilDate], fleet: u8) -> DatedFleetInput<'a> {
    DatedFleetInput {
        fleet: Digest32([fleet; 32]),
        capacity,
        operating_days: days,
        available_at: midnight(5, 31),
        evidence: source("explicit-fleet-date-mapping"),
    }
}

fn run_with_budget(
    s: &Scenario,
    fleet: &[DatedFleetInput<'_>],
    work_limit: u64,
) -> Result<AllocationReport, HaulError> {
    let routes: Vec<_> = s
        .pairs
        .iter()
        .map(|(economics, assessment)| AllocationRoute {
            economics,
            assessment,
        })
        .collect();
    allocate_fixed_with_fleet(
        &AllocationRequest {
            scope: &s.scope,
            stocks: &s.stocks,
            outlets: &s.outlets,
            routes: &routes,
        },
        fleet,
        &s.registry,
        &s.bases,
        &s.currencies,
        work_limit,
    )
}

fn run(s: &Scenario, fleet: &[DatedFleetInput<'_>]) -> Result<AllocationReport, HaulError> {
    run_with_budget(s, fleet, DEFAULT_WORK_LIMIT)
}

fn fraction(n: i128, d: i128) -> WideFrac {
    WideFrac::new(
        WideInt::from_i128(n),
        WideInt::from_i128(d),
        &mut WorkBudget::default(),
    )
    .unwrap()
}

#[test]
fn one_fleet_bucket_is_shared_across_all_outlets() {
    let s = Scenario::new();
    let capacity = capacity(&s, 7, 1); // 7 trucks × 3 complete trips × 25 = 525.
    let days = [date(6, 1)];
    let report = run(&s, &[dated(&capacity, &days, 1)]).unwrap();
    assert_eq!(
        s.allocate().unwrap().total_allocated().value().mantissa,
        60_000
    );
    assert_eq!(report.total_cut().value().mantissa, 100_000);
    assert_eq!(report.total_allocated().value().mantissa, 52_500);
    assert_eq!(report.total_stranded().value().mantissa, 47_500);
    let fills: Vec<_> = report
        .allocated()
        .iter()
        .map(|row| (row.outlet.as_str(), row.quantity.value().mantissa))
        .collect();
    assert_eq!(fills, [("A", 50_000), ("B", 2_500)]);
    let fleet = report.fleet().unwrap();
    assert_eq!(fleet.raw_capacity().fraction(), &WideFrac::integer(525));
    assert_eq!(fleet.allocated().value().mantissa, 52_500);
    assert_eq!(fleet.remaining().value().mantissa, 0);
    assert_eq!(
        fleet.rows()[0].capacity().total_trips().to_i128().unwrap(),
        21
    );
    assert_eq!(
        report.certification(),
        AllocationCertification::NotCertified
    );
}

#[test]
fn shared_fleet_is_not_reset_for_the_next_unit() {
    let mut s = Scenario::new();
    s.stocks = vec![s.cut(2, 600), s.cut(1, 400)];
    s.pairs.extend([
        s.pair(2, s.input("A", 1300, 1)),
        s.pair(2, s.input("B", 1000, 1)),
    ]);
    let capacity = capacity(&s, 7, 1);
    let days = [date(6, 1)];
    let report = run(&s, &[dated(&capacity, &days, 1)]).unwrap();
    let fills: Vec<_> = report
        .allocated()
        .iter()
        .map(|row| {
            (
                row.unit.0,
                row.outlet.as_str(),
                row.quantity.value().mantissa,
            )
        })
        .collect();
    assert_eq!(fills, [(1, "A", 40_000), (2, "A", 10_000), (2, "B", 2_500)]);
    assert_eq!(report.total_allocated().value().mantissa, 52_500);
    assert_eq!(report.balances()[1].stranded.value().mantissa, 47_500);
}

#[test]
fn queue_shock_changes_whole_trip_capacity_and_stranded_stock() {
    let s = Scenario::new();
    let baseline = capacity(&s, 7, 1);
    let mut queue = schedule(7, 1);
    queue.cycle.mill_queue = Ratio::new(60, 1).unwrap();
    let shocked = custom_capacity(
        &s,
        &queue,
        ExactQty::new(25, 0, MeasUnit(3)),
        s.mass.clone(),
    );
    let days = [date(6, 1)];
    let before = run(&s, &[dated(&baseline, &days, 1)]).unwrap();
    let after = run(&s, &[dated(&shocked, &days, 1)]).unwrap();
    assert_eq!(before.total_allocated().value().mantissa, 52_500);
    assert_eq!(after.total_allocated().value().mantissa, 35_000);
    assert_eq!(after.total_stranded().value().mantissa, 65_000);
    assert_eq!(shocked.trips_per_truck_day().to_i128().unwrap(), 2);
}

#[test]
fn empty_fleet_is_zero_but_absent_fleet_preserves_the_original_scenario() {
    let s = Scenario::new();
    let original = s.allocate().unwrap();
    let zero = run(&s, &[]).unwrap();
    assert!(original.fleet().is_none());
    assert_eq!(original.total_allocated().value().mantissa, 60_000);
    assert!(
        canonical::decode(original.inputs_p8())
            .unwrap()
            .get("fleet")
            .is_none()
    );
    assert!(
        canonical::decode(&original.p8_bytes().unwrap())
            .unwrap()
            .get("fleet")
            .is_none()
    );
    assert!(zero.fleet().unwrap().rows().is_empty());
    assert_eq!(zero.total_allocated().value().mantissa, 0);
    assert_eq!(zero.total_stranded().value().mantissa, 100_000);
    assert_ne!(original.inputs(), zero.inputs());
}

#[test]
fn unused_fleet_capacity_remains_after_outlet_buckets_fill() {
    let s = Scenario::new();
    let capacity = capacity(&s, 10, 1); // 750 available; outlet scenario takes 600.
    let days = [date(6, 1)];
    let report = run(&s, &[dated(&capacity, &days, 1)]).unwrap();
    assert_eq!(report.total_allocated().value().mantissa, 60_000);
    assert_eq!(report.fleet().unwrap().remaining().value().mantissa, 15_000);
    assert_eq!(report.total_stranded().value().mantissa, 40_000);
}

#[test]
fn capacity_quantization_floors_once_and_preserves_the_exact_remainder() {
    let s = Scenario::new();
    let mut one_trip = schedule(1, 1);
    one_trip.cycle.drive = Ratio::new(490, 1).unwrap(); // 490 + 20 + 30 = 540.
    let capacity = custom_capacity(
        &s,
        &one_trip,
        ExactQty::new(1009, 3, MeasUnit(3)),
        s.mass.clone(),
    );
    let days = [date(6, 1)];
    let one = run(&s, &[dated(&capacity, &days, 1)]).unwrap();
    let fleet = one.fleet().unwrap();
    assert_eq!(fleet.usable_capacity().value().mantissa, 100);
    assert_eq!(fleet.rounding().unwrap().rule, RoundingRule::Floor);
    assert_eq!(
        fleet.quantization_remainder().fraction(),
        &fraction(9, 1000)
    );
    assert_eq!(one.total_allocated().value().mantissa, 100);

    // Independently identified equipment shares the period bucket. The exact
    // 2.018 total is floored to 2.01 once, rather than rounding each row.
    let two = run(
        &s,
        &[dated(&capacity, &days, 1), dated(&capacity, &days, 2)],
    )
    .unwrap();
    let fleet = two.fleet().unwrap();
    assert_eq!(fleet.raw_capacity().fraction(), &fraction(1009, 500));
    assert_eq!(fleet.usable_capacity().value().mantissa, 201);
    assert_eq!(
        fleet.quantization_remainder().fraction(),
        &fraction(8, 1000)
    );
    assert_eq!(two.total_allocated().value().mantissa, 201);
    assert_eq!(two.total_stranded().value().mantissa, 99_799);
}

#[test]
fn incomplete_trips_never_become_available_capacity() {
    let s = Scenario::new();
    let mut short = schedule(100, 2);
    short.working_hours_per_day = Ratio::new(1, 1).unwrap();
    let capacity = custom_capacity(
        &s,
        &short,
        ExactQty::new(25, 0, MeasUnit(3)),
        s.mass.clone(),
    );
    let days = [date(6, 1), date(6, 2)];
    let report = run(&s, &[dated(&capacity, &days, 1)]).unwrap();
    assert_eq!(report.total_allocated().value().mantissa, 0);
    assert_eq!(report.total_stranded().value().mantissa, 100_000);
}

#[test]
fn duplicate_fleet_day_refuses_within_and_between_rows() {
    let s = Scenario::new();
    let one = capacity(&s, 1, 1);
    let two = capacity(&s, 1, 2);
    let days = [date(6, 1)];
    let duplicate = [date(6, 1), date(6, 1)];
    assert_eq!(
        run(&s, &[dated(&two, &duplicate, 1)]).unwrap_err().code().0,
        218
    );
    assert_eq!(
        run(&s, &[dated(&one, &days, 1), dated(&one, &days, 1)])
            .unwrap_err()
            .code()
            .0,
        218,
    );
}

#[test]
fn the_same_fleet_can_supply_disjoint_explicit_dates() {
    let s = Scenario::new();
    let capacity = capacity(&s, 1, 1);
    let first = [date(6, 1)];
    let next = [date(6, 2)];
    let report = run(
        &s,
        &[dated(&capacity, &first, 1), dated(&capacity, &next, 1)],
    )
    .unwrap();
    assert_eq!(report.total_allocated().value().mantissa, 15_000);
    assert_eq!(report.fleet().unwrap().rows().len(), 2);
}

#[test]
fn every_trafficable_day_must_be_mapped_within_the_exact_period() {
    let s = Scenario::new();
    let one = capacity(&s, 1, 1);
    let two = capacity(&s, 1, 2);
    let days = [date(6, 1)];
    assert_eq!(run(&s, &[dated(&two, &days, 1)]).unwrap_err().code().0, 210);
    for outside in [date(5, 31), date(7, 1)] {
        assert_eq!(
            run(&s, &[dated(&one, &[outside], 1)]).unwrap_err().code().0,
            210
        );
    }
}

#[test]
fn actual_dates_must_belong_to_the_supplied_operating_season() {
    let s = Scenario::new();
    let mut july = schedule(1, 1);
    july.season = SeasonMask(1 << 6);
    let capacity = custom_capacity(&s, &july, ExactQty::new(25, 0, MeasUnit(3)), s.mass.clone());
    let days = [date(6, 1)];
    assert_eq!(
        run(&s, &[dated(&capacity, &days, 1)]).unwrap_err().code().0,
        210
    );
}

#[test]
fn future_fleet_evidence_is_refused_even_when_the_fleet_is_empty() {
    let s = Scenario::new();
    let capacity = capacity(&s, 0, 1);
    let days = [date(6, 1)];
    let mut row = dated(&capacity, &days, 1);
    row.available_at = midnight(6, 2);
    assert_eq!(run(&s, &[row]).unwrap_err().code().0, 108);
}

#[test]
fn complete_method_and_unit_identity_are_checked_even_for_zero_capacity() {
    let s = Scenario::new();
    let mut other_method = s.mass.clone();
    other_method.method = MethodEditionId::new("different-scale-method").unwrap();
    let different_method = custom_capacity(
        &s,
        &schedule(0, 1),
        ExactQty::new(25, 0, MeasUnit(3)),
        other_method,
    );
    let different_unit = custom_capacity(
        &s,
        &schedule(0, 1),
        ExactQty::new(25, 0, MeasUnit(4)),
        s.mass.clone(),
    );
    let days = [date(6, 1)];
    for capacity in [&different_method, &different_unit] {
        assert_eq!(
            run(&s, &[dated(capacity, &days, 1)]).unwrap_err().code().0,
            107
        );
    }
}

#[test]
fn row_order_and_date_order_do_not_change_identity() {
    let s = Scenario::new();
    let capacity = capacity(&s, 1, 2);
    let forward = [date(6, 1), date(6, 2)];
    let reverse = [date(6, 2), date(6, 1)];
    let before = run(
        &s,
        &[dated(&capacity, &forward, 1), dated(&capacity, &reverse, 2)],
    )
    .unwrap();
    let after = run(
        &s,
        &[dated(&capacity, &forward, 2), dated(&capacity, &reverse, 1)],
    )
    .unwrap();
    assert_eq!(before.inputs(), after.inputs());
    assert_eq!(before.p8_bytes().unwrap(), after.p8_bytes().unwrap());
    let bytes = before.p8_bytes().unwrap();
    assert_eq!(
        canonical::encode(&canonical::decode(&bytes).unwrap()).unwrap(),
        bytes
    );
}

#[test]
fn changing_dates_or_mapping_evidence_changes_bound_identity() {
    let s = Scenario::new();
    let capacity = capacity(&s, 1, 1);
    let first = [date(6, 1)];
    let next = [date(6, 2)];
    let before = run(&s, &[dated(&capacity, &first, 1)]).unwrap();
    let after = run(&s, &[dated(&capacity, &next, 1)]).unwrap();
    assert_eq!(before.total_allocated(), after.total_allocated());
    assert_ne!(before.inputs(), after.inputs());
    let mut changed = dated(&capacity, &first, 1);
    changed.evidence = source("different-date-mapping-evidence");
    let changed = run(&s, &[changed]).unwrap();
    assert_ne!(before.inputs(), changed.inputs());
}

#[test]
fn roster_and_arithmetic_limits_refuse_without_a_partial_allocation() {
    let s = Scenario::new();
    let capacity = capacity(&s, 1, 1);
    let days = [date(6, 1)];
    let input = dated(&capacity, &days, 1);
    assert_eq!(
        run(&s, &vec![input.clone(); MAX_FLEET_ROWS + 1])
            .unwrap_err()
            .code()
            .0,
        242
    );
    assert_eq!(run_with_budget(&s, &[input], 0).unwrap_err().code().0, 242);
    let too_many_days = vec![date(6, 1); MAX_FLEET_OPERATING_DAYS + 1];
    assert_eq!(
        run(&s, &[dated(&capacity, &too_many_days, 1)])
            .unwrap_err()
            .code()
            .0,
        242
    );
}

#[test]
fn period_cap_explicitly_omits_daily_outlet_overlap_and_physical_feasibility() {
    let s = Scenario::new();
    let capacity = capacity(&s, 7, 1);
    // B's period capacity remains 100, even though its closure predates this
    // fleet day. This API is a period bound, not a dated dispatch schedule.
    let days = [date(6, 20)];
    let report = run(&s, &[dated(&capacity, &days, 1)]).unwrap();
    assert_eq!(report.total_allocated().value().mantissa, 52_500);
    assert!(
        report
            .fleet()
            .unwrap()
            .omitted_constraints()
            .contains(&"daily outlet and fleet availability overlap")
    );
    assert!(
        report
            .fleet()
            .unwrap()
            .omitted_constraints()
            .contains(&"load scheduling and independent physical replay")
    );
    assert_eq!(
        report.certification(),
        AllocationCertification::NotCertified
    );
}

#[test]
fn constrained_allocation_still_materializes_all_cut_stock_in_custody() {
    let s = Scenario::new();
    let capacity = capacity(&s, 7, 1);
    let days = [date(6, 1)];
    let mut dated_input = dated(&capacity, &days, 1);
    dated_input.evidence.class = EvidenceClass::Assertion;
    let report = run(&s, &[dated_input]).unwrap();
    let routes: Vec<_> = s
        .pairs
        .iter()
        .map(|(economics, assessment)| AllocationRoute {
            economics,
            assessment,
        })
        .collect();
    let world = WorldKind::Sim {
        world: WorldId(Digest32([7; 32])),
        truth: TruthCommitment::new(
            FamilyDigest(Digest32([8; 32])),
            Digest32([9; 32]),
            vec![],
            HostId::new("fleet-allocation-fixture").unwrap(),
        )
        .unwrap(),
    };
    let custody = build_allocation_custody(
        &report,
        &AllocationRequest {
            scope: &s.scope,
            stocks: &s.stocks,
            outlets: &s.outlets,
            routes: &routes,
        },
        world,
        AllocationCohortPolicy::OldestCutFirst,
        &s.registry,
        DEFAULT_WORK_LIMIT,
    )
    .unwrap();
    assert_eq!(custody.allocation(), report.digest().unwrap());
    assert_eq!(
        custody.transition().closing_quantity().fraction(),
        &WideFrac::integer(1000)
    );
    assert!(custody.transition().delivered().fraction().is_zero());
    assert!(custody.transition().disposed().fraction().is_zero());
    assert!(custody.state().exits().is_empty());
    let mut stranded = WideFrac::integer(0);
    for row in custody.lots() {
        let lot = custody.state().lot(row.lot).unwrap();
        assert_eq!(lot.location().node.as_str(), "landing");
        assert_eq!(lot.cohorts()[0].cut_at(), midnight(5, 31));
        assert_eq!(lot.evidence(), &EvidenceClass::Assertion);
        if matches!(row.purpose, AllocationLotPurpose::Stranded { .. }) {
            stranded = stranded
                .add(row.quantity.fraction(), &mut WorkBudget::default())
                .unwrap();
        }
    }
    assert_eq!(stranded, WideFrac::integer(475));
    assert_eq!(report.evidence(), &EvidenceClass::Assertion);
}
