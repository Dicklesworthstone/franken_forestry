use fforest_core::{
    canonical,
    ids::{Digest32, EvidenceRef, MethodEditionId},
    money::wide::{DEFAULT_WORK_LIMIT, WideFrac, WorkBudget},
    time::SeasonMask,
    units::{
        Basis, EvidenceClass, ExactQty, MassGreen, MassOvenDry, MeasUnit, MeasurandId,
        QuantityKind, Ratio, UnitRegistry,
    },
};
use fforest_market::woodflow::{
    HaulCycleMinutes, HaulDenominator, HaulEvidence, PayloadRule, TruckSchedule, truck_capacity,
};

fn ratio(n: i64) -> Ratio {
    Ratio::new(n, 1).unwrap()
}

fn rule_with(registry: &UnitRegistry, season: SeasonMask, evidence: EvidenceClass) -> PayloadRule {
    let bases = MassGreen::tags();
    PayloadRule::new(
        "fixture-jurisdiction".into(),
        season,
        registry
            .bind_exact(ExactQty::new(25, 0, MeasUnit(4)), bases.clone())
            .unwrap(),
        MeasurandId::new(
            QuantityKind::Mass,
            MethodEditionId::new("fixture-scale-v1").unwrap(),
            bases,
        )
        .unwrap(),
        HaulEvidence {
            source: EvidenceRef {
                digest: Digest32::derive("truck-test", b"supplied-payload-rule"),
            },
            class: evidence,
        },
    )
    .unwrap()
}

fn schedule() -> TruckSchedule {
    TruckSchedule {
        trucks: 5,
        working_hours_per_day: ratio(9),
        trafficable_days: 40,
        season: SeasonMask::ALL_YEAR,
        cycle: HaulCycleMinutes {
            drive: ratio(100),
            mill_queue: ratio(20),
            woods_load: ratio(30),
        },
        evidence: HaulEvidence {
            source: EvidenceRef {
                digest: Digest32::derive("truck-test", b"supplied-operating-schedule"),
            },
            class: EvidenceClass::Assumed,
        },
    }
}

#[test]
fn plan_truck_fermi_preserves_whole_trips_and_payload_basis() {
    let registry = UnitRegistry::embedded().unwrap();
    let rule = rule_with(&registry, SeasonMask::ALL_YEAR, EvidenceClass::Assumed);
    let result = truck_capacity(&rule, &schedule(), &registry, DEFAULT_WORK_LIMIT).unwrap();
    assert_eq!(result.trips_per_truck_day().to_i128().unwrap(), 3);
    assert_eq!(result.fleet_trips_per_day().to_i128().unwrap(), 15);
    assert_eq!(result.total_trips().to_i128().unwrap(), 600);
    assert_eq!(result.daily_capacity().fraction(), &WideFrac::integer(375));
    assert_eq!(
        result.total_capacity().fraction(),
        &WideFrac::integer(15_000)
    );
    assert_eq!(
        result.unused_minutes_per_truck_day(),
        &WideFrac::integer(90)
    );
    assert_eq!(result.total_capacity().measurand(), rule.measurand());
    assert_eq!(
        result.total_capacity().unit_definition(),
        rule.payload().unit_definition()
    );
    assert_eq!(result.evidence(), &EvidenceClass::Assumed);
    let bytes = result.p8_bytes().unwrap();
    assert_eq!(
        canonical::encode(&canonical::decode(&bytes).unwrap()).unwrap(),
        bytes
    );
    assert_eq!(
        truck_capacity(&rule, &schedule(), &registry, DEFAULT_WORK_LIMIT)
            .unwrap()
            .digest()
            .unwrap(),
        result.digest().unwrap()
    );
}

#[test]
fn queue_shock_reduces_capacity_without_changing_driving_or_loading() {
    let registry = UnitRegistry::embedded().unwrap();
    let rule = rule_with(&registry, SeasonMask::ALL_YEAR, EvidenceClass::Assumed);
    let baseline = schedule();
    let mut shocked = baseline.clone();
    shocked.cycle.mill_queue = ratio(60);
    let result = truck_capacity(&rule, &shocked, &registry, DEFAULT_WORK_LIMIT).unwrap();
    assert_eq!(result.schedule().cycle.drive, baseline.cycle.drive);
    assert_eq!(
        result.schedule().cycle.woods_load,
        baseline.cycle.woods_load
    );
    assert_eq!(result.cycle_minutes(), &WideFrac::integer(190));
    assert_eq!(result.trips_per_truck_day().to_i128().unwrap(), 2);
    assert_eq!(result.daily_capacity().fraction(), &WideFrac::integer(250));
    assert_eq!(
        result.total_capacity().fraction(),
        &WideFrac::integer(10_000)
    );
}

#[test]
fn incomplete_trips_cannot_pool_across_days_or_trucks() {
    let registry = UnitRegistry::embedded().unwrap();
    let rule = rule_with(&registry, SeasonMask::ALL_YEAR, EvidenceClass::Derived);
    let mut shifts = schedule();
    shifts.working_hours_per_day = Ratio::new(5, 4).unwrap();
    let result = truck_capacity(&rule, &shifts, &registry, DEFAULT_WORK_LIMIT).unwrap();
    assert!(result.total_trips().is_zero());
    assert!(result.total_capacity().fraction().is_zero());
    assert_eq!(
        result.unused_minutes_per_truck_day(),
        &WideFrac::integer(75)
    );
}

#[test]
fn exact_fractional_cycle_boundary_takes_complete_last_trip() {
    let registry = UnitRegistry::embedded().unwrap();
    let rule = rule_with(&registry, SeasonMask::ALL_YEAR, EvidenceClass::Derived);
    let mut shifts = schedule();
    shifts.working_hours_per_day = ratio(1);
    shifts.cycle = HaulCycleMinutes {
        drive: Ratio::new(1, 3).unwrap(),
        mill_queue: ratio(0),
        woods_load: Ratio::new(1, 6).unwrap(),
    };
    let result = truck_capacity(&rule, &shifts, &registry, DEFAULT_WORK_LIMIT).unwrap();
    assert_eq!(result.trips_per_truck_day().to_i128().unwrap(), 120);
    assert!(result.unused_minutes_per_truck_day().is_zero());
}

#[test]
fn requested_season_must_be_fully_covered_by_explicit_rule() {
    let registry = UnitRegistry::embedded().unwrap();
    let rule = rule_with(&registry, SeasonMask(0b111), EvidenceClass::Assumed);
    let mut shifts = schedule();
    assert_eq!(
        truck_capacity(&rule, &shifts, &registry, DEFAULT_WORK_LIMIT)
            .unwrap_err()
            .code()
            .0,
        210
    );
    shifts.season = SeasonMask(0b11);
    assert!(truck_capacity(&rule, &shifts, &registry, DEFAULT_WORK_LIMIT).is_ok());
    shifts.season = SeasonMask(0);
    assert_eq!(
        truck_capacity(&rule, &shifts, &registry, DEFAULT_WORK_LIMIT)
            .unwrap_err()
            .code()
            .0,
        110
    );
}

#[test]
fn payload_basis_and_immutable_definition_cannot_change() {
    let registry = UnitRegistry::embedded().unwrap();
    let green = registry
        .bind_exact(ExactQty::new(25, 0, MeasUnit(4)), MassGreen::tags())
        .unwrap();
    let dry_method = MeasurandId::new(
        QuantityKind::Mass,
        MethodEditionId::new("fixture-scale-v1").unwrap(),
        MassOvenDry::tags(),
    )
    .unwrap();
    let evidence = HaulEvidence {
        source: EvidenceRef {
            digest: Digest32([0; 32]),
        },
        class: EvidenceClass::Assumed,
    };
    assert!(
        PayloadRule::new(
            "fixture-jurisdiction".into(),
            SeasonMask::ALL_YEAR,
            green,
            dry_method,
            evidence
        )
        .is_err()
    );
    let rule = rule_with(&registry, SeasonMask::ALL_YEAR, EvidenceClass::Assumed);
    let changed =
        include_str!("../../../registries/units.toml").replace("si = \"1000/1\"", "si = \"999/1\"");
    let changed = UnitRegistry::parse(changed.as_bytes()).unwrap();
    assert_eq!(
        truck_capacity(&rule, &schedule(), &changed, DEFAULT_WORK_LIMIT)
            .unwrap_err()
            .code()
            .0,
        109
    );
}

#[test]
fn zero_capacity_still_validates_all_inputs_and_work_limits_refuse() {
    let registry = UnitRegistry::embedded().unwrap();
    let rule = rule_with(&registry, SeasonMask::ALL_YEAR, EvidenceClass::Assumed);
    let mut shifts = schedule();
    shifts.trucks = 0;
    assert!(
        truck_capacity(&rule, &shifts, &registry, DEFAULT_WORK_LIMIT)
            .unwrap()
            .total_capacity()
            .fraction()
            .is_zero()
    );
    shifts.cycle.drive = ratio(-1);
    assert_eq!(
        truck_capacity(&rule, &shifts, &registry, DEFAULT_WORK_LIMIT)
            .unwrap_err()
            .code()
            .0,
        110
    );
    shifts = schedule();
    shifts.trafficable_days = 0;
    assert!(
        truck_capacity(&rule, &shifts, &registry, DEFAULT_WORK_LIMIT)
            .unwrap()
            .total_capacity()
            .fraction()
            .is_zero()
    );
    assert_eq!(
        truck_capacity(&rule, &schedule(), &registry, 0)
            .unwrap_err()
            .code()
            .0,
        242
    );
    shifts.working_hours_per_day = ratio(25);
    assert_eq!(
        truck_capacity(&rule, &shifts, &registry, DEFAULT_WORK_LIMIT)
            .unwrap_err()
            .code()
            .0,
        110
    );
}

#[test]
fn more_queue_time_never_increases_throughput() {
    let registry = UnitRegistry::embedded().unwrap();
    let rule = rule_with(&registry, SeasonMask::ALL_YEAR, EvidenceClass::Assumed);
    let mut previous = None;
    for queue in 0..=180 {
        let mut shifts = schedule();
        shifts.cycle.mill_queue = ratio(queue);
        let result = truck_capacity(&rule, &shifts, &registry, DEFAULT_WORK_LIMIT).unwrap();
        if let Some(previous) = previous {
            assert!(
                result
                    .total_capacity()
                    .fraction()
                    .cmp(&previous, &mut WorkBudget::default())
                    .unwrap()
                    .is_le()
            );
        }
        previous = Some(result.total_capacity().fraction().clone());
    }
}

#[test]
fn capacity_retains_the_weaker_operating_assumptions_and_their_identity() {
    let registry = UnitRegistry::embedded().unwrap();
    let rule = rule_with(&registry, SeasonMask::ALL_YEAR, EvidenceClass::Derived);
    let mut shifts = schedule();
    shifts.evidence.class = EvidenceClass::ModelledUncalibrated;
    let first = truck_capacity(&rule, &shifts, &registry, DEFAULT_WORK_LIMIT).unwrap();
    assert_eq!(first.evidence(), &EvidenceClass::ModelledUncalibrated);
    shifts.evidence.source.digest = Digest32::derive("truck-test", b"different-operating-source");
    let second = truck_capacity(&rule, &shifts, &registry, DEFAULT_WORK_LIMIT).unwrap();
    assert_eq!(first.total_capacity(), second.total_capacity());
    assert_ne!(first.digest().unwrap(), second.digest().unwrap());
}

#[test]
fn physical_payload_and_price_denominators_require_positive_unit_definitions() {
    for factor in ["", "si = \"0/1\"", "si = \"-1/1\""] {
        let source = format!(
            "{}\n[[unit]]\nid = 100\ndimension = \"Mass\"\n{factor}\nbases = []\n",
            include_str!("../../../registries/units.toml"),
        );
        let admitted = UnitRegistry::parse(source.as_bytes());
        if !factor.is_empty() {
            // Nonpositive definitions are already refused at registry admission.
            assert!(admitted.is_err());
            continue;
        }
        let registry = admitted.unwrap();
        let amount = registry
            .bind_exact(ExactQty::new(25, 0, MeasUnit(100)), MassGreen::tags())
            .unwrap();
        let measurand = MeasurandId::new(
            QuantityKind::Mass,
            MethodEditionId::new("fixture-scale-v1").unwrap(),
            MassGreen::tags(),
        )
        .unwrap();
        assert_eq!(
            HaulDenominator::new(measurand.clone(), amount.clone())
                .unwrap_err()
                .code()
                .0,
            107
        );
        let evidence = HaulEvidence {
            source: EvidenceRef {
                digest: Digest32([0; 32]),
            },
            class: EvidenceClass::Assumed,
        };
        assert_eq!(
            PayloadRule::new(
                "fixture-jurisdiction".into(),
                SeasonMask::ALL_YEAR,
                amount,
                measurand,
                evidence
            )
            .unwrap_err()
            .code()
            .0,
            107
        );
    }
}
