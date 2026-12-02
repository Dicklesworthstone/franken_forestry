#[allow(dead_code)]
#[path = "../examples/physical_cash_probe.rs"]
mod fixture;

use fforest_core::{
    canonical,
    ids::{ScenarioDrawId, WorldId, WorldKind},
    money::{
        FaUnitScales,
        wide::{DEFAULT_WORK_LIMIT, WideFrac},
    },
    units::{EvidenceClass, ExactQty, MeasUnit, MeasuredQty, Ratio},
};
use fforest_market::value::{
    CashDenominator,
    dcf::{CashPurpose, CashTag, ValueCoverage},
    physical_cash::*,
};
use fixture::{Fixture, at, id, merchandise, rounding};

fn project(
    f: &Fixture,
    request: &PhysicalCashRequest<'_>,
) -> Result<PhysicalCashProjection, fforest_market::value::ValuationError> {
    project_regime_cash(
        request,
        &f.market.products,
        &f.context(),
        &rounding(),
        DEFAULT_WORK_LIMIT,
    )
}
fn fails(result: Result<PhysicalCashProjection, fforest_market::value::ValuationError>, code: u16) {
    assert_eq!(result.unwrap_err().code().0, code);
}

#[test]
fn a_debited_rotation_reaches_explicit_owner_cash_and_complete_dated_value() {
    let f = Fixture::new();
    let terminal = f.physical.terminal_slab().unwrap().digest();
    let physical_receipt = f.physical.p8_bytes().to_vec();
    let projected = f.project().unwrap();
    assert_eq!(projected.cuts().len(), 2);
    // Two selected logs for each of 400 removed trees. The quantities already
    // contain expansion, so a second multiplication would fabricate wood.
    assert_eq!(
        projected.cuts()[0].products()[0].quantity().fraction(),
        &WideFrac::integer(800)
    );
    assert_eq!(projected.cuts()[0].gross().mantissa, 800_000);
    assert_eq!(projected.cuts()[1].gross().mantissa, 2_592_000);
    assert_eq!(
        f.sales[0].harvest.bucking().by_draw()[0].optimal.fraction(),
        &WideFrac::integer(11_600)
    );
    assert_eq!(
        projected
            .cash()
            .lines()
            .iter()
            .map(|l| l.cash.amount.mantissa)
            .sum::<i128>(),
        3_052_000
    );
    assert_eq!(projected.cash().replay(), None);
    assert_eq!(
        projected.cash().scenario_projection(),
        Some(projected.inputs())
    );
    for line in projected.cash().lines() {
        assert_eq!(
            line.tag,
            CashTag::Scenario {
                draw: ScenarioDrawId(id(86))
            }
        );
        assert!(matches!(
            line.purpose,
            CashPurpose::Operating | CashPurpose::Carry
        ));
        assert_eq!(line.source.reference.digest, projected.inputs());
    }
    let value = f
        .value(&projected, &f.market.currencies, Ratio::ZERO)
        .unwrap();
    assert_eq!(value.coverage(), &ValueCoverage::DeclaredRightsCovered);
    assert_eq!(value.total().amount.mantissa, 3_552_000);
    assert_eq!(value.evidence(), &EvidenceClass::Assumed);
    assert_eq!(f.physical.terminal_slab().unwrap().digest(), terminal);
    assert_eq!(f.physical.p8_bytes(), physical_receipt);
}

#[test]
fn tiny_split_payments_conserve_three_cents_without_negative_residuals() {
    let mut f = Fixture::new();
    f.sales[0].prices[0].amount = f.market.money(3);
    f.sales[0].prices[0].per = f.market.quantity(800);
    f.sales[1].prices[0].amount = f.market.money(0);
    f.sales[0].payments = (0..5)
        .map(|day| PaymentShare {
            at: at(2029).checked_add_days(day).unwrap(),
            share: Ratio::new(1, 5).unwrap(),
        })
        .collect();
    let projected = f.project().unwrap();
    let payments: Vec<_> = projected.cuts()[0]
        .payments()
        .iter()
        .map(|p| p.amount().mantissa)
        .collect();
    assert_eq!(payments, [1, 0, 1, 0, 1]);
    assert_eq!(
        payments.iter().sum::<i128>(),
        projected.cuts()[0].gross().mantissa
    );
    f.sales[0].payments.reverse();
    assert_eq!(projected.p8_bytes(), f.project().unwrap().p8_bytes());
}

#[test]
fn owner_revenue_is_aggregated_before_currency_rounding() {
    let mut f = Fixture::new();
    f.sales[0].prices[0].amount = f.market.money(1);
    f.sales[0].prices[0].per = f.market.quantity(1_000);
    let projected = f.project().unwrap();
    // Each selected weighted arc yields 0.4 cents. Rounding arcs separately
    // loses both; pricing their combined 800 tonnes correctly yields 1 cent.
    assert_eq!(
        projected.cuts()[0].products()[0].exact_proceeds(),
        &WideFrac::from_ratio(Ratio::new(1, 125).unwrap())
    );
    assert_eq!(projected.cuts()[0].gross().mantissa, 1);
    assert_eq!(
        projected.cuts()[0]
            .payments()
            .iter()
            .map(|p| p.amount().mantissa)
            .sum::<i128>(),
        1
    );
}

#[test]
fn all_waste_is_still_a_matched_physical_cut_with_explicit_zero_cash() {
    let mut f = Fixture::new();
    f.sales[0].harvest = merchandise(&f.physical, &f.market, id(10), 20, true);
    f.sales[0].prices.clear();
    let projected = f.project().unwrap();
    assert_eq!(projected.cuts().len(), 2);
    assert!(projected.cuts()[0].products().is_empty());
    assert_eq!(projected.cuts()[0].gross().mantissa, 0);
    assert_eq!(projected.cuts()[0].payments().len(), 2);
    assert!(
        projected
            .cash()
            .lines()
            .iter()
            .any(|l| l.cash.settlement_at == at(2029)
                && l.cash.amount.mantissa == 0
                && l.purpose == CashPurpose::Operating)
    );
    f.sales.remove(0);
    fails(f.project(), 218);
}

#[test]
fn every_cut_is_matched_once_and_full_context_is_bound() {
    let f = Fixture::new();
    let mut cuts = f.cuts();
    let mut request = f.request(&cuts);
    request.cuts = &cuts[..1];
    fails(project(&f, &request), 218);
    cuts[1].event = cuts[0].event;
    fails(project(&f, &f.request(&cuts)), 218);

    let mut other = fixture::physical_fixture::Fixture::new();
    other.spec.actions[0].source.reference = id(99);
    let changed_source = other.compile().unwrap();
    let cuts = f.cuts();
    let mut request = f.request(&cuts);
    request.regime = &changed_source;
    fails(project(&f, &request), 214);
    if let WorldKind::Sim { world, .. } = &mut other.spec.context.world {
        *world = WorldId(id(98));
    }
    let changed_world = other.compile().unwrap();
    request.regime = &changed_world;
    fails(project(&f, &request), 214);
}

#[test]
fn every_cut_uses_one_positive_immutable_acre_coordinate() {
    let mut f = Fixture::new();
    f.sales[1].harvest = merchandise(&f.physical, &f.market, id(11), 40, false);
    fails(f.project(), 102);
    f.sales[1].harvest = merchandise(&f.physical, &f.market, id(11), 20, false);
    // The same raw number in hectares cannot be relabelled as acres.
    f.area = MeasuredQty::from_fraction(
        WideFrac::integer(20),
        MeasUnit(10),
        f.area.measurand().clone(),
        &f.market.units,
    )
    .unwrap();
    fails(f.project(), 109);
    f.area = f.market.area(0);
    fails(f.project(), 109);
    f.area = f.market.area(-20);
    fails(f.project(), 218);
}

#[test]
fn totals_cannot_be_relabelled_per_acre() {
    let mut f = Fixture::new();
    let admitted = f
        .market
        .units
        .bind_exact(ExactQty::new(1, 0, MeasUnit(9)), Default::default())
        .unwrap();
    f.basis.per = Some(CashDenominator::new(f.area.measurand().clone(), admitted).unwrap());
    fails(f.project(), 102);
}

#[test]
fn owner_price_coverage_sign_and_denominators_are_checked() {
    let mut f = Fixture::new();
    let original = f.sales[0].prices[0].clone();
    f.sales[0].prices.clear();
    fails(f.project(), 218);
    f.sales[0].prices = vec![original.clone(), original.clone()];
    fails(f.project(), 218);
    f.sales[0].prices = vec![original.clone()];
    f.sales[0].prices[0].amount = f.market.money(-1);
    fails(f.project(), 110);
    f.sales[0].prices[0] = original;
    f.sales[0].prices[0].per = f.market.quantity(0);
    fails(f.project(), 110);
    f.sales[0].prices[0].per = f.market.quantity(-1);
    fails(f.project(), 218);
}

#[test]
fn schedules_require_unique_admissible_dates_and_exact_positive_shares() {
    let mut f = Fixture::new();
    let original = f.sales[0].payments.clone();
    f.sales[0].payments[0].share = Ratio::new(1, 3).unwrap();
    fails(f.project(), 110);
    f.sales[0].payments = original.clone();
    f.sales[0].payments[1].share = Ratio::ONE;
    fails(f.project(), 110);
    f.sales[0].payments = original.clone();
    f.sales[0].payments[0].share = Ratio::ZERO;
    fails(f.project(), 110);
    f.sales[0].payments = original.clone();
    f.sales[0].payments[1].at = f.sales[0].payments[0].at;
    fails(f.project(), 218);
    f.sales[0].payments = original.clone();
    f.sales[0].payments[0].at = at(2028);
    fails(f.project(), 110);
    f.sales[0].payments = original;
    f.sales[0].payments[1].at = at(2034);
    fails(f.project(), 110);
}

#[test]
fn costs_and_every_carry_interval_require_explicit_coverage() {
    let mut f = Fixture::new();
    let cost = f.costs.pop().unwrap();
    fails(f.project(), 218);
    f.costs.push(cost);
    let interval = f.carry.pop().unwrap();
    fails(f.project(), 218);
    f.carry.push(interval);
    let cuts = f.cuts();
    let mut request = f.request(&cuts);
    request.horizon_end = at(2034);
    fails(project(&f, &request), 218);
    request.carry = PhysicalCarry::Excluded { source: &f.source };
    assert!(project(&f, &request).is_ok());
}

#[test]
fn explicit_action_prepayment_is_dated_when_paid_and_changes_value() {
    let mut f = Fixture::new();
    let ordinary = f.project().unwrap();
    let rate = Ratio::new(1, 20).unwrap();
    let ordinary_value = f.value(&ordinary, &f.market.currencies, rate).unwrap();
    // Seedlings/contractor cost for the 2031 establishment explicitly paid
    // at regime opening. No early execution of the physical action is inferred.
    f.costs.iter_mut().find(|c| c.event == id(12)).unwrap().at = at(2029);
    let prepaid = f.project().unwrap();
    assert_ne!(prepaid.inputs(), ordinary.inputs());
    assert_eq!(
        prepaid
            .cash()
            .lines()
            .iter()
            .map(|l| l.cash.amount.mantissa)
            .sum::<i128>(),
        ordinary
            .cash()
            .lines()
            .iter()
            .map(|l| l.cash.amount.mantissa)
            .sum::<i128>()
    );
    let prepaid_value = f.value(&prepaid, &f.market.currencies, rate).unwrap();
    assert!(prepaid_value.total().amount.mantissa < ordinary_value.total().amount.mantissa);
    f.costs[0].at = at(2028);
    fails(f.project(), 108);
    f.costs[0].at = at(2034);
    fails(f.project(), 108);
}

#[test]
fn physical_and_economic_sources_cannot_be_backdated() {
    let mut f = Fixture::new();
    let cuts = f.cuts();
    let mut request = f.request(&cuts);
    request.as_known_at = at(2028);
    fails(project(&f, &request), 108);
    f.sales[0].prices[0].source.available_at = at(2030);
    fails(f.project(), 108);
    f.sales[0].prices[0].source.available_at = at(2029);
    f.carry[0].source.available_at = at(2030);
    fails(f.project(), 108);
}

#[test]
fn canonical_result_ignores_roster_order_but_binds_sources_dates_and_draw() {
    let mut f = Fixture::new();
    let original = f.project().unwrap();
    assert_eq!(
        canonical::encode(&canonical::decode(original.p8_bytes()).unwrap()).unwrap(),
        original.p8_bytes()
    );
    f.sales.reverse();
    f.costs.reverse();
    f.carry.reverse();
    for sale in &mut f.sales {
        sale.payments.reverse();
    }
    assert_eq!(f.project().unwrap().p8_bytes(), original.p8_bytes());
    f.source.reference.digest = id(97);
    let changed = f.project().unwrap();
    assert_ne!(changed.inputs(), original.inputs());
    assert_eq!(changed.cuts()[0].gross(), original.cuts()[0].gross());
    let cuts = f.cuts();
    let mut request = f.request(&cuts);
    request.draw = ScenarioDrawId(id(96));
    assert_ne!(project(&f, &request).unwrap().inputs(), changed.inputs());
    request.condition.0 = id(95);
    fails(project(&f, &request), 218);
}

#[test]
fn downstream_dcf_cannot_reinterpret_the_projection_currency_scale() {
    let f = Fixture::new();
    let projected = f.project().unwrap();
    let changed = FaUnitScales::from_rows([(f.market.usd.clone(), 3)]).unwrap();
    assert_eq!(
        f.value(&projected, &changed, Ratio::ZERO)
            .unwrap_err()
            .code()
            .0,
        115
    );
}

#[test]
fn explicit_zero_activity_preserves_provenance_and_still_checks_area() {
    let mut physical = fixture::physical_fixture::Fixture::new();
    physical.spec.actions.clear();
    physical.spec.boundaries.truncate(1);
    let mut f = Fixture::from_physical(physical.compile().unwrap());
    let cuts = f.cuts();
    let mut request = f.request(&cuts);
    request.horizon_end = at(2029);
    request.carry = PhysicalCarry::Excluded { source: &f.source };
    let result = project(&f, &request).unwrap();
    assert_eq!(result.cash().lines().len(), 1);
    assert_eq!(result.cash().lines()[0].cash.amount.mantissa, 0);
    assert_eq!(result.cash().scenario_projection(), Some(result.inputs()));
    f.area = f.market.area(-1);
    let cuts = f.cuts();
    let mut request = f.request(&cuts);
    request.horizon_end = at(2029);
    request.carry = PhysicalCarry::Excluded { source: &f.source };
    fails(project(&f, &request), 218);
}

#[test]
fn work_limit_returns_no_partial_cash_projection() {
    let f = Fixture::new();
    let cuts = f.cuts();
    fails(
        project_regime_cash(
            &f.request(&cuts),
            &f.market.products,
            &f.context(),
            &rounding(),
            1,
        ),
        242,
    );
}
