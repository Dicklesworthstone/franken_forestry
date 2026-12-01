#[allow(dead_code)]
#[path = "../examples/allocation_probe.rs"]
mod fixture;

use fforest_core::{
    canonical,
    ids::{Digest32, MethodEditionId, NodeRef, UnitId},
    money::{
        FaUnitRef, Money, RoundingInput,
        wide::{WideFrac, WideInt, WorkBudget},
    },
    time::SeasonMask,
    units::{BasisSet, EvidenceClass, ExactQty, MeasUnit, MeasurandId, MeasuredQty},
};
use fforest_market::woodflow::*;
use fixture::{Scenario, date, midnight, source};

fn frac(n: i128, d: i128) -> WideFrac {
    WideFrac::new(
        WideInt::from_i128(n),
        WideInt::from_i128(d),
        &mut WorkBudget::default(),
    )
    .unwrap()
}
fn filled(report: &AllocationReport, node: &str) -> i128 {
    report
        .allocated()
        .iter()
        .filter(|row| row.outlet.as_str() == node)
        .map(|row| row.quantity.value().mantissa)
        .sum()
}
fn only_a(s: &mut Scenario, cut: i128, capacity: i128, price: i128) {
    s.stocks = vec![s.cut(1, cut)];
    s.outlets = vec![s.outlet("A", capacity)];
    s.pairs = vec![s.pair(1, s.input("A", price, 1))];
}
fn currency(s: &Scenario, mut input: NetbackInputs, code: &str) -> NetbackInputs {
    let unit = FaUnitRef {
        code: code.into(),
        version: 0,
    };
    for rate in [
        &mut input.mill,
        &mut input.stumpage,
        &mut input.logging,
        &mut input.handling,
        &mut input.margin,
    ] {
        rate.amount = Money::from_minor_units(
            rate.amount.mantissa,
            unit.clone(),
            s.basis,
            &s.bases,
            &s.currencies,
        )
        .unwrap();
    }
    for leg in &mut input.legs {
        leg.rate.amount = Money::from_minor_units(
            leg.rate.amount.mantissa,
            unit.clone(),
            s.basis,
            &s.bases,
            &s.currencies,
        )
        .unwrap();
    }
    input
}

#[test]
fn plan_thousand_equals_five_hundred_plus_one_hundred_plus_four_hundred_stranded() {
    let s = Scenario::new();
    let report = s.allocate().unwrap();
    assert_eq!(
        (
            filled(&report, "A"),
            filled(&report, "B"),
            filled(&report, "C")
        ),
        (50_000, 10_000, 0)
    );
    assert_eq!(report.total_cut().value().mantissa, 100_000);
    assert_eq!(report.total_allocated().value().mantissa, 60_000);
    assert_eq!(report.total_stranded().value().mantissa, 40_000);
    assert_eq!(report.stranded().len(), 1);
    assert_eq!(report.stranded()[0].quantity.value().mantissa, 40_000);
    assert_eq!(
        report.balances()[0].allocated.value().mantissa
            + report.balances()[0].stranded.value().mantissa,
        report.balances()[0].cut.value().mantissa
    );
    assert_eq!(
        report.headrooms()[0].raw_headroom.fraction(),
        &WideFrac::integer(500)
    );
    assert_eq!(
        report.headrooms()[1].raw_headroom.fraction(),
        &WideFrac::integer(100)
    );
    assert_eq!(
        report.certification(),
        AllocationCertification::NotCertified
    );
    assert_eq!(report.evidence(), &EvidenceClass::Assumed);
    canonical::decode(&report.p8_bytes().unwrap()).unwrap();
}

#[test]
fn two_eighty_cuts_share_one_hundred_globally_in_unit_order() {
    let mut s = Scenario::new();
    s.stocks = vec![s.cut(2, 80), s.cut(1, 80)];
    s.outlets = vec![s.outlet("A", 100)];
    s.pairs = vec![
        s.pair(2, s.input("A", 1300, 1)),
        s.pair(1, s.input("A", 1300, 1)),
    ];
    let r = s.allocate().unwrap();
    assert_eq!(
        r.allocated()
            .iter()
            .map(|row| (row.unit.0, row.quantity.value().mantissa))
            .collect::<Vec<_>>(),
        vec![(1, 8000), (2, 2000)]
    );
    assert_eq!(r.balances()[1].stranded.value().mantissa, 6000);
    assert_eq!(r.headrooms()[0].remaining.value().mantissa, 0);
    assert_eq!(r.total_stranded().value().mantissa, 6000);
}

#[test]
fn unit_order_precedes_global_profit_optimization() {
    let mut s = Scenario::new();
    s.stocks = vec![s.cut(2, 1), s.cut(1, 1)];
    s.outlets = vec![s.outlet("A", 1), s.outlet("B", 1)];
    s.pairs = vec![
        s.pair(2, s.input("A", 10100, 1)),
        s.pair(1, s.input("B", 1000, 1)),
        s.pair(1, s.input("A", 1100, 1)),
    ];
    let r = s.allocate().unwrap();
    assert_eq!(r.allocated().len(), 1);
    assert_eq!(r.allocated()[0].unit, UnitId(1));
    assert_eq!(r.allocated()[0].outlet.as_str(), "A");
    assert_eq!(r.total_stranded().value().mantissa, 100);
    assert_eq!(r.headrooms()[1].remaining.value().mantissa, 100);
}

#[test]
fn exact_normalized_netback_breaks_cent_ties_and_equal_values_use_node_order() {
    let mut s = Scenario::new();
    s.stocks = vec![s.cut(1, 1)];
    s.outlets = vec![s.outlet("A", 1), s.outlet("B", 1)];
    s.pairs = vec![
        s.pair(1, s.input("B", 10000, 10)),
        s.pair(1, s.input("A", 1000, 1)),
    ];
    assert_eq!(s.allocate().unwrap().allocated()[0].outlet.as_str(), "A");
    // B yields 9.001 per ton, A 9.000; both display as 9.00 at cent scale.
    s.pairs[0] = s.pair(1, s.input("B", 10001, 10));
    let r = s.allocate().unwrap();
    assert_eq!(r.allocated()[0].outlet.as_str(), "B");
    assert_eq!(r.allocated()[0].netback.fraction(), &frac(9001, 1000));
    assert_eq!(r.allocated()[0].netback.per(), &s.scope.per);
}

#[test]
fn exactly_zero_netback_fills_but_rounded_radius_tiny_negative_never_fills() {
    let mut zero = Scenario::new();
    only_a(&mut zero, 1, 1, 100);
    let r = zero.allocate().unwrap();
    assert_eq!(r.total_allocated().value().mantissa, 100);
    assert!(r.allocated()[0].netback.fraction().is_zero());

    let mut tiny = Scenario::with_road(2, SeasonMask(0x0fff));
    only_a(&mut tiny, 1, 1, 3);
    let mut input = tiny.input("A", 3, 1);
    input.legs[0].rate.amount = Money::from_minor_units(
        2000,
        tiny.usd.clone(),
        tiny.basis,
        &tiny.bases,
        &tiny.currencies,
    )
    .unwrap();
    input.legs[0].distance = Some(
        HaulDenominator::new(
            tiny.length.clone(),
            tiny.registry
                .bind_exact(ExactQty::new(1, 0, MeasUnit(5)), BasisSet::new())
                .unwrap(),
        )
        .unwrap(),
    );
    tiny.pairs = vec![tiny.pair(1, input)];
    let MonthlyHaul::Priced { cost, .. } = &tiny.pairs[0].1.months()[5] else {
        panic!("June route")
    };
    assert_eq!(cost.reach(), EconomicReach::WithinRadius);
    assert!(cost.remaining_margin().fraction().is_negative());
    let r = tiny.allocate().unwrap();
    assert!(r.allocated().is_empty());
    assert_eq!(r.total_stranded().value().mantissa, 100);
}

#[test]
fn closure_availability_precedes_effective_day_filtering() {
    let mut s = Scenario::new();
    s.outlets[1].adjustments[0].available_at = midnight(6, 20);
    let early = s.allocate().unwrap();
    assert_eq!(filled(&early, "B"), 30_000);
    assert!(early.headrooms()[1].applied.is_empty());
    s.scope.as_of = midnight(6, 20);
    let late = s.allocate().unwrap();
    assert_eq!(filled(&late, "B"), 10_000);
    assert_eq!(late.headrooms()[1].applied.len(), 1);
    s.outlets[1].adjustments[0].effect = OutletEffect::Closure { from: date(7, 1) };
    assert_eq!(filled(&s.allocate().unwrap(), "B"), 30_000);
}

#[test]
fn road_closure_and_current_month_are_respected() {
    let mut s = Scenario::with_road(1_609_344, SeasonMask(1 << 5));
    assert_eq!(
        s.allocate().unwrap().total_allocated().value().mantissa,
        60_000
    );
    s.scope.period = AllocationPeriod::new(date(7, 1), date(8, 1)).unwrap();
    for outlet in &mut s.outlets {
        outlet.period = s.scope.period;
        outlet.adjustments.clear();
    }
    let r = s.allocate().unwrap();
    assert!(r.allocated().is_empty());
    assert_eq!(r.total_stranded().value().mantissa, 100_000);
}

#[test]
fn closed_outlet_preserves_cut_and_refuses_double_capacity_buckets() {
    let mut s = Scenario::new();
    only_a(&mut s, 10, 20, 1300);
    s.outlets[0].adjustments.push(OutletAdjustment {
        available_at: midnight(5, 30),
        effect: OutletEffect::Closure { from: date(5, 31) },
        evidence: source("already-closed"),
    });
    assert_eq!(
        s.allocate().unwrap().total_stranded().value().mantissa,
        1000
    );
    s.outlets.push(s.outlets[0].clone());
    assert_eq!(s.allocate().unwrap_err().code().0, 218);
}

#[test]
fn headroom_rounds_once_and_keeps_exact_raw_value_and_record() {
    let mut s = Scenario::new();
    only_a(&mut s, 1, 1, 1300);
    s.scope.period = AllocationPeriod::new(date(6, 1), date(6, 4)).unwrap();
    s.outlets[0].period = s.scope.period;
    s.outlets[0].adjustments = vec![OutletAdjustment {
        available_at: midnight(5, 30),
        effect: OutletEffect::Closure { from: date(6, 2) },
        evidence: source("one-of-three-days"),
    }];
    let r = s.allocate().unwrap();
    let h = &r.headrooms()[0];
    assert_eq!(h.raw_headroom.fraction(), &frac(1, 3));
    assert_eq!(h.rounded_headroom.value().mantissa, 33);
    assert!(matches!(
        h.rounding.as_ref().unwrap().input,
        RoundingInput::Fraction(_)
    ));
    assert_eq!(
        (
            r.total_allocated().value().mantissa,
            r.total_stranded().value().mantissa
        ),
        (33, 67)
    );
}

#[test]
fn coarse_cut_input_keeps_fractional_fill_and_stranded_exact() {
    let mut s = Scenario::new();
    only_a(&mut s, 1, 1, 1300);
    s.outlets[0].quantity = s.fraction(frac(1, 4));
    let r = s.allocate().unwrap();
    assert_eq!(
        (
            r.total_cut().value().mantissa,
            r.total_allocated().value().mantissa,
            r.total_stranded().value().mantissa
        ),
        (100, 25, 75)
    );
}

#[test]
fn deferred_standing_never_becomes_stranded_and_repeated_cut_rows_count_once_each() {
    let mut s = Scenario::new();
    only_a(&mut s, 10, 15, 1300);
    s.stocks.push(s.cut(1, 10));
    s.stocks.push(AllocationStock::DeferredStanding {
        unit: UnitId(1),
        available_at: midnight(5, 31),
        quantity: s.quantity(1000),
        evidence: source("uncut-deferred"),
    });
    let r = s.allocate().unwrap();
    assert_eq!(
        (
            r.total_cut().value().mantissa,
            r.total_allocated().value().mantissa,
            r.total_stranded().value().mantissa
        ),
        (2000, 1500, 500)
    );
    assert_eq!(r.deferred()[0].quantity.value().mantissa, 100_000);
    assert_eq!(r.balances().len(), 1);
}

#[test]
fn absent_routes_leave_cut_stranded_without_fabricated_distance() {
    let mut s = Scenario::new();
    s.pairs.clear();
    let r = s.allocate().unwrap();
    assert!(r.allocated().is_empty());
    assert_eq!(
        r.total_stranded().value().mantissa,
        r.total_cut().value().mantissa
    );
}

#[test]
fn distinct_realized_landings_cannot_reuse_one_unit_route_origin() {
    let mut s = Scenario::new();
    only_a(&mut s, 10, 15, 1300);
    let mut second = s.cut(1, 10);
    let AllocationStock::RealizedCut { landing, .. } = &mut second else {
        unreachable!()
    };
    *landing = NodeRef::new("physically-distinct-landing").unwrap();
    s.stocks.push(second);
    let error = s.allocate().unwrap_err();
    assert_eq!(error.code().0, 218);
    assert!(error.detail.contains("multiple realized-cut landings"));

    // Repeated evidence rows at the same landing still contribute real stock.
    s.stocks[1] = s.cut(1, 10);
    let report = s.allocate().unwrap();
    assert_eq!(report.total_cut().value().mantissa, 2000);
    assert_eq!(report.total_allocated().value().mantissa, 1500);
    assert_eq!(report.total_stranded().value().mantissa, 500);
}

#[test]
fn input_permutations_preserve_record_identity_and_duplicate_routes_refuse() {
    let mut s = Scenario::new();
    s.stocks.push(s.cut(2, 30));
    s.pairs.push(s.pair(2, s.input("A", 1300, 1)));
    let before = s.allocate().unwrap().p8_bytes().unwrap();
    s.stocks.reverse();
    s.outlets.reverse();
    s.pairs.reverse();
    assert_eq!(s.allocate().unwrap().p8_bytes().unwrap(), before);
    s.pairs.push(s.pairs[0].clone());
    assert_eq!(s.allocate().unwrap_err().code().0, 218);
}

#[test]
fn negative_zero_capacity_and_all_gap_routes_still_validate_money_context() {
    for all_gap in [false, true] {
        let mut s = Scenario::with_road(1_609_344, SeasonMask(if all_gap { 1 } else { 0x0fff }));
        s.outlets[2].quantity = s.quantity(0);
        s.pairs[2] = s.pair(1, currency(&s, s.input("C", 0, 1), "CAD"));
        assert_eq!(s.allocate().unwrap_err().code().0, 116);
    }
}

#[test]
fn skipped_routes_still_validate_physical_method() {
    let mut s = Scenario::new();
    s.outlets[2].quantity = s.quantity(0);
    let mut input = s.input("C", 0, 1);
    let method = MeasurandId::new(
        s.mass.kind,
        MethodEditionId::new("different-mass-method").unwrap(),
        s.mass.bases.clone(),
    )
    .unwrap();
    let per = HaulDenominator::new(method, s.scope.per.quantity().clone()).unwrap();
    input.scope.per = per.clone();
    for rate in [
        &mut input.mill,
        &mut input.stumpage,
        &mut input.logging,
        &mut input.handling,
        &mut input.margin,
    ] {
        rate.per = per.clone();
    }
    for leg in &mut input.legs {
        leg.rate.per = per.clone();
    }
    s.pairs[2] = s.pair(1, input);
    assert_eq!(s.allocate().unwrap_err().code().0, 107);
}

#[test]
fn raw_binary64_cut_and_headroom_require_explicit_prior_quantization() {
    let mut s = Scenario::new();
    let raw = MeasuredQty::from_f64(
        1.0,
        MeasUnit(3),
        s.mass.clone(),
        &s.registry,
        &mut WorkBudget::default(),
    )
    .unwrap();
    s.outlets[0].quantity = raw.clone();
    assert_eq!(s.allocate().unwrap_err().code().0, 121);
    s.outlets[0].quantity = s.quantity(600);
    let AllocationStock::RealizedCut { quantity, .. } = &mut s.stocks[0] else {
        unreachable!()
    };
    *quantity = raw;
    assert_eq!(s.allocate().unwrap_err().code().0, 121);
}

#[test]
fn scope_dates_product_pairing_and_temporal_stock_inconsistency_refuse() {
    assert!(AllocationPeriod::new(date(6, 30), date(7, 2)).is_err());
    let mut s = Scenario::new();
    s.outlets[0].product = Digest32::derive("allocation-test", b"other-product");
    assert_eq!(s.allocate().unwrap_err().code().0, 210);
    s.outlets[0].product = s.scope.product;
    s.outlets[0].period = AllocationPeriod::new(date(6, 1), date(6, 30)).unwrap();
    assert_eq!(s.allocate().unwrap_err().code().0, 210);
    s.outlets[0].period = s.scope.period;
    let second = s.pairs[1].1.clone();
    s.pairs[0].1 = second;
    assert_eq!(s.allocate().unwrap_err().code().0, 210);
    s.pairs[0] = s.pair(1, s.input("A", 1300, 1));
    let AllocationStock::RealizedCut { cut_at, .. } = &mut s.stocks[0] else {
        unreachable!()
    };
    *cut_at = midnight(6, 2);
    assert_eq!(s.allocate().unwrap_err().code().0, 210);
}

#[test]
fn overlapping_known_curtailments_and_input_or_work_exhaustion_fail_without_result() {
    let mut s = Scenario::new();
    let overlap = s.outlets[0].adjustments[0].clone();
    s.outlets[0].adjustments.push(overlap);
    assert_eq!(s.allocate().unwrap_err().code().0, 218);
    s.outlets[0].adjustments.pop();
    assert!(s.allocate_with_budget(0).is_err());
    s.stocks = vec![s.cut(1, 1); MAX_ALLOCATION_STOCKS + 1];
    assert_eq!(s.allocate().unwrap_err().code().0, 242);
}

#[test]
fn known_assumptions_taint_each_fill_not_only_the_report() {
    let mut s = Scenario::new();
    for stock in &mut s.stocks {
        if let AllocationStock::RealizedCut { evidence, .. } = stock {
            evidence.class = EvidenceClass::Derived;
        }
    }
    for outlet in &mut s.outlets {
        outlet.evidence.class = EvidenceClass::Derived;
    }
    // Assumed alternative closure/ranking still influences which rows fill.
    let r = s.allocate().unwrap();
    assert!(
        r.allocated()
            .iter()
            .all(|row| row.evidence == EvidenceClass::Assumed)
    );
    let mut changed = s.outlets[1].adjustments[0].clone();
    changed.evidence.source.digest = Digest32::derive("allocation-test", b"different-source");
    s.outlets[1].adjustments[0] = changed;
    assert_ne!(s.allocate().unwrap().inputs(), r.inputs());
}
