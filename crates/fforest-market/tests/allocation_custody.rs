#[allow(dead_code)]
#[path = "../examples/allocation_probe.rs"]
mod fixture;

use fforest_core::{
    canonical,
    ids::{
        ClassCommitment, Digest32, FamilyDigest, HostId, TruthCommitment, UnitId, WorldId,
        WorldKind,
    },
    money::wide::{DEFAULT_WORK_LIMIT, WideFrac, WideInt, WorkBudget},
    time::ForestTime,
    units::{EvidenceClass, MeasUnit, MeasuredQty, RuleEditionId, UnitRegistry},
};
use fforest_market::woodflow::*;
use fixture::{Scenario, midnight, source};

fn world(n: u8) -> WorldKind {
    WorldKind::Sim {
        world: WorldId(Digest32([n; 32])),
        truth: TruthCommitment::new(
            FamilyDigest(Digest32([201; 32])),
            Digest32([202; 32]),
            vec![],
            HostId::new("allocation-custody-fixture").unwrap(),
        )
        .unwrap(),
    }
}

fn world_with_class_id(id: String) -> WorldKind {
    WorldKind::Sim {
        world: WorldId(Digest32([1; 32])),
        truth: TruthCommitment::new(
            FamilyDigest(Digest32([201; 32])),
            Digest32([202; 32]),
            vec![ClassCommitment::new(id, Digest32([203; 32]))],
            HostId::new("allocation-custody-fixture").unwrap(),
        )
        .unwrap(),
    }
}

fn fraction(n: i128, d: i128) -> WideFrac {
    WideFrac::new(
        WideInt::from_i128(n),
        WideInt::from_i128(d),
        &mut WorkBudget::default(),
    )
    .unwrap()
}

fn bridge(
    s: &Scenario,
    report: &AllocationReport,
    world: WorldKind,
    registry: &UnitRegistry,
    work: u64,
) -> Result<AllocationCustodyReport, HaulError> {
    let routes: Vec<_> = s
        .pairs
        .iter()
        .map(|(economics, assessment)| AllocationRoute {
            economics,
            assessment,
        })
        .collect();
    build_allocation_custody(
        report,
        &AllocationRequest {
            scope: &s.scope,
            stocks: &s.stocks,
            outlets: &s.outlets,
            routes: &routes,
        },
        world,
        AllocationCohortPolicy::OldestCutFirst,
        registry,
        work,
    )
}

fn build(s: &Scenario) -> AllocationCustodyReport {
    bridge(
        s,
        &s.allocate().unwrap(),
        world(1),
        &s.registry,
        DEFAULT_WORK_LIMIT,
    )
    .unwrap()
}

fn cut_on(s: &Scenario, unit: u32, value: i128, at: ForestTime) -> AllocationStock {
    let mut stock = s.cut(unit, value);
    if let AllocationStock::RealizedCut {
        cut_at,
        available_at,
        ..
    } = &mut stock
    {
        *cut_at = at;
        *available_at = at;
    }
    stock
}

fn only_a(s: &mut Scenario, capacity: i128) {
    s.outlets = vec![s.outlet("A", capacity)];
    s.pairs = vec![s.pair(1, s.input("A", 1300, 1))];
}

#[test]
fn allocation_assignments_and_stranded_stock_all_remain_at_the_landing() {
    let mut s = Scenario::new();
    s.stocks.push(AllocationStock::DeferredStanding {
        unit: UnitId(2),
        available_at: midnight(5, 31),
        quantity: s.quantity(700),
        evidence: source("standing-is-not-cut"),
    });
    let allocation = s.allocate().unwrap();
    let before = allocation.p8_bytes().unwrap();
    let result = bridge(&s, &allocation, world(1), &s.registry, DEFAULT_WORK_LIMIT).unwrap();
    assert_eq!(allocation.p8_bytes().unwrap(), before);
    assert_eq!(result.allocation(), allocation.digest().unwrap());
    assert_eq!(
        result.transition().opening_quantity().fraction(),
        &WideFrac::integer(1000)
    );
    assert_eq!(
        result.transition().closing_quantity().fraction(),
        &WideFrac::integer(1000)
    );
    assert!(result.transition().delivered().fraction().is_zero());
    assert!(result.transition().disposed().fraction().is_zero());
    assert!(result.state().exits().is_empty());
    let mut assigned = WideFrac::integer(0);
    let mut stranded = WideFrac::integer(0);
    for row in result.lots() {
        let lot = result.state().lot(row.lot).unwrap();
        assert_eq!(lot.location().node.as_str(), "landing");
        assert_eq!(lot.location().stage, CustodyStage::Landing);
        assert_eq!(lot.cohorts()[0].cut_at(), midnight(5, 31));
        assert_eq!(lot.quantity(), &row.quantity);
        let total = match &row.purpose {
            AllocationLotPurpose::Assigned { .. } => &mut assigned,
            AllocationLotPurpose::Stranded { .. } => &mut stranded,
        };
        *total = total
            .add(row.quantity.fraction(), &mut WorkBudget::default())
            .unwrap();
    }
    assert_eq!(assigned, WideFrac::integer(600));
    assert_eq!(stranded, WideFrac::integer(400));
}

#[test]
fn oldest_cut_policy_selects_the_actual_source_cohort_without_resetting_clocks() {
    let mut s = Scenario::new();
    only_a(&mut s, 100);
    s.stocks = vec![
        cut_on(&s, 1, 100, midnight(5, 21)),
        cut_on(&s, 1, 100, midnight(5, 1)),
    ];
    let result = build(&s);
    assert_eq!(result.policy(), AllocationCohortPolicy::OldestCutFirst);
    for row in result.lots() {
        let expected = match row.purpose {
            AllocationLotPurpose::Assigned { .. } => midnight(5, 1),
            AllocationLotPurpose::Stranded { .. } => midnight(5, 21),
        };
        let lot = result.state().lot(row.lot).unwrap();
        assert_eq!(lot.quantity().fraction(), &WideFrac::integer(100));
        assert_eq!(lot.cohorts().len(), 1);
        assert_eq!(lot.cohorts()[0].cut_at(), expected);
        assert_eq!(lot.cohorts()[0].created_at(), expected);
        assert_eq!(lot.cohorts()[0].available_at(), expected);
    }
    assert!(
        std::str::from_utf8(result.p8_bytes())
            .unwrap()
            .contains("oldest-cut-first")
    );
}

#[test]
fn merged_stranded_lot_retains_each_units_cut_age_and_independent_value_outcome() {
    let mut s = Scenario::new();
    s.stocks = vec![
        cut_on(&s, 1, 100, midnight(5, 1)),
        cut_on(&s, 2, 100, midnight(5, 21)),
    ];
    s.pairs.clear();
    let result = build(&s);
    assert_eq!(result.lots().len(), 1);
    let lot = result.state().lot(result.lots()[0].lot).unwrap();
    assert_eq!(lot.cohorts().len(), 2);
    let edition = RuleEditionId("allocation-custody-salvage-v1".into());
    let salvage = Digest32([99; 32]);
    let rules = supplied_southern_pine_salvage_rules(
        edition.clone(),
        s.scope.product,
        CustodyStage::Landing,
        s.scope.per.clone(),
        Some(salvage),
        source("explicit-scenario-rules").source,
        &s.registry,
    )
    .unwrap();
    let projected = project_degradation_utc(
        lot,
        &rules,
        &edition,
        midnight(6, 11),
        &s.registry,
        DEFAULT_WORK_LIMIT,
    )
    .unwrap();
    assert_eq!(projected.quantity().fraction(), &WideFrac::integer(200));
    for cohort in projected.cohorts() {
        assert_eq!(cohort.quantity().fraction(), &WideFrac::integer(100));
        if cohort.cut_at() == midnight(5, 1) {
            assert_eq!(
                cohort.valuation(),
                &DegradeValuation::Reprice { product: salvage }
            );
        } else {
            assert_eq!(cohort.cut_at(), midnight(5, 21));
            assert_eq!(
                cohort.valuation(),
                &DegradeValuation::OriginalProduct {
                    factor: fraction(179, 200)
                }
            );
        }
    }
    let expired = project_degradation_utc(
        lot,
        &rules,
        &edition,
        midnight(9, 1),
        &s.registry,
        DEFAULT_WORK_LIMIT,
    )
    .unwrap();
    assert!(
        expired
            .cohorts()
            .iter()
            .all(|row| row.valuation() == &DegradeValuation::Expired)
    );
    assert_eq!(lot.quantity().fraction(), &WideFrac::integer(200));
    assert!(result.state().exits().is_empty());
}

#[test]
fn repeated_source_rows_count_separately_and_input_permutations_preserve_identity() {
    let mut s = Scenario::new();
    only_a(&mut s, 150);
    let same = s.cut(1, 100);
    s.stocks = vec![same.clone(), same, cut_on(&s, 1, 100, midnight(5, 20))];
    let a = build(&s);
    assert_eq!(a.opening_state().active_lots().len(), 3);
    assert_eq!(
        a.transition().closing_quantity().fraction(),
        &WideFrac::integer(300)
    );
    s.stocks.reverse();
    let b = build(&s);
    assert_eq!(a.digest(), b.digest());
    assert_eq!(a.p8_bytes(), b.p8_bytes());
}

#[test]
fn fractional_fills_conserve_exact_source_quantity_without_rounding() {
    let mut s = Scenario::new();
    only_a(&mut s, 1);
    let q = s.fraction(fraction(3, 2));
    let AllocationStock::RealizedCut { quantity, .. } = &mut s.stocks[0] else {
        unreachable!()
    };
    *quantity = q;
    let result = build(&s);
    assert_eq!(
        result.transition().closing_quantity().fraction(),
        &fraction(3, 2)
    );
    for row in result.lots() {
        let expected = match row.purpose {
            AllocationLotPurpose::Assigned { .. } => WideFrac::integer(1),
            AllocationLotPurpose::Stranded { .. } => fraction(1, 2),
        };
        assert_eq!(row.quantity.fraction(), &expected);
    }
}

#[test]
fn allocation_assumptions_survive_unsplit_assigned_and_stranded_lots() {
    for capacity in [0, 1000] {
        let mut s = Scenario::new();
        only_a(&mut s, capacity);
        let AllocationStock::RealizedCut { evidence, .. } = &mut s.stocks[0] else {
            unreachable!()
        };
        evidence.class = EvidenceClass::Measured;
        let result = build(&s);
        assert_eq!(result.lots().len(), 1);
        assert!(result.state().history().is_empty());
        let lot = result.state().lot(result.lots()[0].lot).unwrap();
        assert_eq!(lot.evidence(), &EvidenceClass::Assumed);
        assert_eq!(lot.cohorts()[0].source().class, EvidenceClass::Measured);
        assert_eq!(lot.state_valid_from(), s.scope.as_of);
        assert_eq!(result.state().evidence(), &EvidenceClass::Assumed);
    }
}

#[test]
fn numerically_equal_binary64_replacements_cannot_bypass_admission() {
    for field in ["deferred", "zero-cut", "headroom"] {
        let mut s = Scenario::new();
        if field == "deferred" {
            s.stocks.push(AllocationStock::DeferredStanding {
                unit: UnitId(2),
                available_at: midnight(5, 31),
                quantity: s.quantity(100),
                evidence: source("deferred"),
            });
        } else if field == "zero-cut" {
            s.stocks.push(s.cut(2, 0));
        }
        let report = s.allocate().unwrap();
        let value = match field {
            "deferred" => 100.0,
            "zero-cut" => 0.0,
            _ => 600.0,
        };
        let raw = MeasuredQty::from_f64(
            value,
            MeasUnit(3),
            s.mass.clone(),
            &s.registry,
            &mut WorkBudget::default(),
        )
        .unwrap();
        if field == "headroom" {
            s.outlets[0].quantity = raw;
        } else {
            match s.stocks.last_mut().unwrap() {
                AllocationStock::RealizedCut { quantity, .. }
                | AllocationStock::DeferredStanding { quantity, .. } => *quantity = raw,
            }
        }
        assert_eq!(
            bridge(&s, &report, world(1), &s.registry, DEFAULT_WORK_LIMIT)
                .unwrap_err()
                .code()
                .0,
            121,
            "{field}"
        );
    }
}

#[test]
fn mismatched_stock_is_refused_without_mutating_the_allocation() {
    let mut s = Scenario::new();
    let report = s.allocate().unwrap();
    let before = report.p8_bytes().unwrap();
    s.stocks.push(s.cut(1, 1));
    assert_eq!(
        bridge(&s, &report, world(1), &s.registry, DEFAULT_WORK_LIMIT)
            .unwrap_err()
            .code()
            .0,
        218
    );
    assert_eq!(report.p8_bytes().unwrap(), before);
}

#[test]
fn full_world_identity_changes_custody_and_source_identities() {
    let s = Scenario::new();
    let report = s.allocate().unwrap();
    let a = bridge(&s, &report, world(1), &s.registry, DEFAULT_WORK_LIMIT).unwrap();
    let b = bridge(&s, &report, world(2), &s.registry, DEFAULT_WORK_LIMIT).unwrap();
    assert_ne!(a.digest(), b.digest());
    assert!(
        a.opening_state()
            .active_lots()
            .keys()
            .all(|id| !b.opening_state().active_lots().contains_key(id))
    );
    assert_eq!(
        a.transition().closing_quantity(),
        b.transition().closing_quantity()
    );
}

#[test]
fn deferred_only_and_empty_scenarios_create_no_cut_lots() {
    for deferred in [false, true] {
        let mut s = Scenario::new();
        s.stocks.clear();
        s.pairs.clear();
        if deferred {
            s.stocks.push(AllocationStock::DeferredStanding {
                unit: UnitId(1),
                available_at: midnight(5, 31),
                quantity: s.quantity(1000),
                evidence: source("standing"),
            });
        }
        let result = build(&s);
        assert!(result.lots().is_empty());
        assert!(result.state().active_lots().is_empty());
        assert!(result.transition().closing_quantity().fraction().is_zero());
    }
}

#[test]
fn zero_work_returns_no_partial_custody_state() {
    let s = Scenario::new();
    let report = s.allocate().unwrap();
    let before = report.p8_bytes().unwrap();
    assert_eq!(
        bridge(&s, &report, world(1), &s.registry, 0)
            .unwrap_err()
            .code()
            .0,
        242
    );
    assert_eq!(report.p8_bytes().unwrap(), before);
}

#[test]
fn repeated_world_identity_is_bounded_before_source_lots_are_cloned() {
    let mut s = Scenario::new();
    s.pairs.clear();
    s.stocks = vec![s.cut(1, 1); 128];
    let report = s.allocate().unwrap();
    let before = report.p8_bytes().unwrap();
    let control = bridge(&s, &report, world(1), &s.registry, DEFAULT_WORK_LIMIT).unwrap();
    assert_eq!(
        control.transition().closing_quantity().fraction(),
        &WideFrac::integer(128)
    );
    // Only 128 KiB of caller-owned identity; expanding it over this otherwise
    // small stock roster would exceed the opening custody record's bound.
    let world = world_with_class_id("w".repeat(128 * 1024));
    let error = bridge(&s, &report, world, &s.registry, DEFAULT_WORK_LIMIT).unwrap_err();
    assert_eq!(error.code().0, 242);
    assert!(error.detail.contains("repeated world identity"));
    assert_eq!(report.p8_bytes().unwrap(), before);
}

#[test]
fn world_copy_budget_uses_encoded_bytes_including_control_escapes() {
    let mut s = Scenario::new();
    s.pairs.clear();
    s.stocks = vec![s.cut(1, 1); 16];
    let report = s.allocate().unwrap();
    let world = world_with_class_id("\0".repeat(64 * 1024));
    let encoded = canonical::to_bytes(&world).unwrap();
    assert!(encoded.len() > 6 * 64 * 1024);
    // Raw string bytes fit the conservative copy budget; their exact P-8
    // encodings do not. The bridge must refuse before constructing the trace.
    let error = bridge(&s, &report, world, &s.registry, DEFAULT_WORK_LIMIT).unwrap_err();
    assert_eq!(error.code().0, 242);
    assert!(error.detail.contains("repeated world identity"));
}

#[test]
fn oversized_world_field_is_refused_before_canonical_materialization() {
    let s = Scenario::new();
    let report = s.allocate().unwrap();
    // Six-byte P-8 control escapes would exceed 16 MiB. The borrowed-field
    // preflight catches this before to_value/from_value duplicate the string.
    let world = world_with_class_id("\0".repeat(MAX_CUSTODY_RECORD_BYTES / 6 + 1));
    let error = bridge(&s, &report, world, &s.registry, DEFAULT_WORK_LIMIT).unwrap_err();
    assert_eq!(error.code().0, 242);
    assert!(error.detail.contains("world description"));
}
