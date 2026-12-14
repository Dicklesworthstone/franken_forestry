#[allow(dead_code)]
#[path = "../examples/contract_cash_probe.rs"]
mod fixture;

use fforest_core::{
    canonical::{self, Value},
    data_contract::{CaptureCosts, CaptureMechanism, CaptureParty as Party, ValueBridge},
    ids::{ClaimId, ClaimRef, EvidenceRef, RoundingSiteId, ScenarioDrawId, SupportRef},
    money::{Money, Rounding, RoundingRule, wide::DEFAULT_WORK_LIMIT},
    units::{EvidenceClass, Ratio},
};
use fforest_market::{
    contracts::ContractAction,
    market::MarketContext,
    value::{CashBasis, capture::*},
};
use fixture::{Fixture, at, id};

fn costs(f: &Fixture, implementation: i128) -> CaptureCosts {
    CaptureCosts {
        implementation: f.money(implementation),
        transaction: f.money(0),
        working_capital: f.money(0),
        financing: f.money(0),
        inventory_exposure: f.money(0),
        counterparty_risk: f.money(0),
    }
}
struct Case {
    f: Fixture,
    basis: CashBasis,
    source: CaptureSource,
    rounding: Rounding,
}
impl Case {
    fn new() -> Self {
        Self {
            f: Fixture::new(),
            basis: CashBasis {
                support: SupportRef(id(800)),
                per: None,
            },
            source: CaptureSource {
                reference: EvidenceRef { digest: id(801) },
                class: EvidenceClass::Assumed,
                available_at: at(0),
            },
            rounding: Rounding {
                rule: RoundingRule::HalfEven,
                scale: 2,
                site: RoundingSiteId::new("capture-test").unwrap(),
            },
        }
    }
    fn context(&self) -> MarketContext<'_> {
        MarketContext {
            quantities: &self.f.quantities,
            money_bases: &self.f.bases,
            currency_units: &self.f.currencies,
        }
    }
    fn cash<'a>(&'a self, amount: &'a Money) -> OwnerCash<'a> {
        OwnerCash::Scenario {
            draw: ScenarioDrawId(id(802)),
            amount,
            source: &self.source,
        }
    }
}

#[test]
fn haul_saving_reaches_owner_only_through_the_declared_contract() {
    let c = Case::new();
    let world = c.f.terms().world;
    let unit_change = c.f.money(3);
    let quantity = c.f.quantity(100_000);
    let per = c.f.quantity(1);
    for (rule, receipt, cost, net) in [
        (
            CaptureRule::FixedStumpage {
                beneficiary: Party::Hauler,
            },
            0,
            0,
            0,
        ),
        (
            CaptureRule::Share {
                owner_share: Ratio::new(1, 2).unwrap(),
                remainder_party: Party::Hauler,
            },
            150_000,
            75_000,
            75_000,
        ),
        (CaptureRule::DeliveredSale, 300_000, 75_000, 225_000),
    ] {
        let receipt = c.f.money(receipt);
        let cost = costs(&c.f, cost);
        let req = CaptureRequest {
            baseline: id(803),
            physical: ClaimRef {
                id: ClaimId(id(804)),
                assessment: None,
            },
            world: &world,
            cash_basis: &c.basis,
            through: at(365),
            as_known_at: at(365),
            surplus: CaptureSurplus::Physical {
                unit_change: &unit_change,
                quantity: &quantity,
                per: &per,
            },
            rule,
            cash: c.cash(&receipt),
            costs: &cost,
            physical_source: &c.source,
            capture_source: &c.source,
            cost_source: &c.source,
        };
        let r = capture_value(&req, &c.context(), &c.rounding, DEFAULT_WORK_LIMIT).unwrap();
        assert_eq!(r.bridge().total_surplus(), &c.f.money(300_000));
        assert_eq!(r.bridge().owner_cash(), &receipt);
        assert_eq!(r.bridge().net_after_costs_and_risk(), &c.f.money(net));
        assert_eq!(r.evidence(), &EvidenceClass::Assumed);
        let bytes = canonical::to_bytes(r.bridge()).unwrap();
        assert_eq!(ValueBridge::from_p8(&bytes).unwrap(), *r.bridge());
    }
}

fn supplied<'a>(
    c: &'a Case,
    world: &'a fforest_core::ids::WorldKind,
    amount: &'a Money,
    cost: &'a CaptureCosts,
) -> CaptureRequest<'a> {
    CaptureRequest {
        baseline: id(803),
        physical: ClaimRef {
            id: ClaimId(id(804)),
            assessment: None,
        },
        world,
        cash_basis: &c.basis,
        through: at(365),
        as_known_at: at(365),
        surplus: CaptureSurplus::Supplied(amount),
        rule: CaptureRule::DeliveredSale,
        cash: c.cash(amount),
        costs: cost,
        physical_source: &c.source,
        capture_source: &c.source,
        cost_source: &c.source,
    }
}

fn delivery(
    c: &Case,
    n: u32,
    tons: i128,
    payment: Option<(u32, i128)>,
) -> fforest_market::contracts::CashReport {
    let mut terms = c.f.terms();
    terms.contract = fforest_core::ids::ContractId::new(format!("sale-{n}")).unwrap();
    let mut events = vec![c.f.invoice(n, 0, 100 + n, tons, 0)];
    if let Some((event, amount)) = payment {
        events.push(c.f.event(
            event,
            60,
            ContractAction::Payment {
                invoice: id(100 + n),
                principal: c.f.money(amount),
                holdback_release: c.f.money(0),
            },
        ));
    }
    c.f.replay(&terms, &events).unwrap()
}

#[test]
fn matched_deliveries_sum_actual_cash_once_and_ignore_roster_order() {
    let c = Case::new();
    let world = c.f.terms().world;
    let amount = c.f.money(240);
    let cost = costs(&c.f, 50);
    let mut before = [delivery(&c, 1, 3, Some((11, 10))), delivery(&c, 2, 4, None)];
    let after = [
        delivery(&c, 2, 4, Some((12, 70))),
        delivery(&c, 1, 3, Some((11, 100))),
    ];
    let value = |baseline: &[_]| {
        let mut req = supplied(&c, &world, &amount, &cost);
        req.cash = OwnerCash::MatchedDeliveries {
            baseline,
            alternative: &after,
        };
        capture_value(&req, &c.context(), &c.rounding, DEFAULT_WORK_LIMIT).unwrap()
    };
    let checked = value(&before);
    assert_eq!(checked.bridge().owner_cash(), &c.f.money(160));
    assert_eq!(checked.bridge().net_after_costs_and_risk(), &c.f.money(110));
    before.reverse();
    assert_eq!(checked, value(&before));
}

#[test]
fn matched_deliveries_require_identical_sources_and_unique_payments() {
    use fforest_market::contracts::CashReport;
    let c = Case::new();
    let world = c.f.terms().world;
    let amount = c.f.money(200);
    let cost = costs(&c.f, 0);
    let before = [delivery(&c, 1, 2, None), delivery(&c, 2, 2, None)];
    let code = |after: &[CashReport]| {
        let mut req = supplied(&c, &world, &amount, &cost);
        req.cash = OwnerCash::MatchedDeliveries {
            baseline: &before,
            alternative: after,
        };
        capture_value(&req, &c.context(), &c.rounding, DEFAULT_WORK_LIMIT)
            .unwrap_err()
            .code()
            .0
    };
    assert_eq!(code(&before[..1]), 218);
    assert_eq!(code(&[before[0].clone(), before[0].clone()]), 101);
    assert_eq!(code(&[before[0].clone(), delivery(&c, 3, 2, None)]), 218);
    assert_eq!(code(&[before[0].clone(), delivery(&c, 2, 3, None)]), 218);
    assert_eq!(
        code(&[
            delivery(&c, 1, 2, Some((9, 10))),
            delivery(&c, 2, 2, Some((9, 10)))
        ]),
        101
    );
    let mut other = c.f.terms();
    other.contract = fforest_core::ids::ContractId::new("sale-2").unwrap();
    let repeat = c.f.replay(&other, &[c.f.invoice(1, 0, 102, 2, 0)]).unwrap();
    assert_eq!(code(&[before[0].clone(), repeat]), 101);
}

#[test]
fn matched_deliveries_validate_history_cutoffs_and_empty_supply() {
    let c = Case::new();
    let world = c.f.terms().world;
    let amount = c.f.money(10);
    let zero = c.f.money(0);
    let cost = costs(&c.f, 5);
    let one = [delivery(&c, 1, 2, None)];
    let mut req = supplied(&c, &world, &amount, &cost);
    req.cash = OwnerCash::MatchedDeliveries {
        baseline: &one,
        alternative: &one,
    };
    let code = |r: &CaptureRequest<'_>| {
        capture_value(r, &c.context(), &c.rounding, DEFAULT_WORK_LIMIT)
            .unwrap_err()
            .code()
            .0
    };
    req.as_known_at = at(364);
    assert_eq!(code(&req), 108);
    req.as_known_at = at(365);
    req.through = at(364);
    assert_eq!(code(&req), 118);
    req.through = at(365);
    req.cash = OwnerCash::MatchedDeliveries {
        baseline: &[],
        alternative: &[],
    };
    assert_eq!(code(&req), 218);
    req.surplus = CaptureSurplus::Supplied(&zero);
    let r = capture_value(&req, &c.context(), &c.rounding, DEFAULT_WORK_LIMIT).unwrap();
    assert_eq!(r.bridge().net_after_costs_and_risk(), &c.f.money(-5));
}

#[test]
fn physical_denominator_and_aggregate_rounding_precede_one_residual_allocation() {
    let c = Case::new();
    let world = c.f.terms().world;
    let unit = c.f.minor(1);
    let q = c.f.quantity(3);
    let per = c.f.quantity(2);
    let cost = costs(&c.f, 0);
    let mut req = supplied(&c, &world, &unit, &cost);
    req.surplus = CaptureSurplus::Physical {
        unit_change: &unit,
        quantity: &q,
        per: &per,
    };
    req.rule = CaptureRule::Share {
        owner_share: Ratio::new(1, 2).unwrap(),
        remainder_party: Party::Hauler,
    };
    let r = capture_value(&req, &c.context(), &c.rounding, DEFAULT_WORK_LIMIT).unwrap();
    assert_eq!(r.bridge().total_surplus().mantissa, 2);
    assert_eq!(r.bridge().owner_allocation().mantissa, 1);
    assert_eq!(r.bridge().party_splits()[1].1.mantissa, 1);
    assert_eq!(r.rounding().len(), 2);
}

#[test]
fn a_pure_transfer_never_becomes_new_surplus() {
    let c = Case::new();
    let world = c.f.terms().world;
    let zero = c.f.money(0);
    let cost = costs(&c.f, 0);
    let parties = vec![
        (Party::Landowner, c.f.money(100)),
        (Party::Buyer, c.f.money(-100)),
    ];
    let mut req = supplied(&c, &world, &zero, &cost);
    req.rule = CaptureRule::Declared {
        mechanism: CaptureMechanism::CompetitiveBid,
        parties: &parties,
    };
    let r = capture_value(&req, &c.context(), &c.rounding, DEFAULT_WORK_LIMIT).unwrap();
    assert_eq!(r.bridge().total_surplus().mantissa, 0);
    assert_eq!(r.bridge().owner_allocation(), &c.f.money(100));
    assert_eq!(r.bridge().owner_cash().mantissa, 0);
    let duplicate = vec![
        (Party::Landowner, c.f.money(100)),
        (Party::Landowner, c.f.money(-100)),
    ];
    req.rule = CaptureRule::Declared {
        mechanism: CaptureMechanism::CompetitiveBid,
        parties: &duplicate,
    };
    assert_eq!(
        capture_value(&req, &c.context(), &c.rounding, DEFAULT_WORK_LIMIT)
            .unwrap_err()
            .code()
            .0,
        101
    );
}

#[test]
fn actual_owner_capture_uses_receipts_not_invoices_and_can_lag_allocation() {
    let c = Case::new();
    let terms = c.f.terms();
    let gross = c.f.money(300_000);
    let cost = costs(&c.f, 75_000);
    let baseline =
        c.f.replay(&terms, &[c.f.invoice(1, 0, 101, 1000, 0)])
            .unwrap();
    let alternative =
        c.f.replay(
            &terms,
            &[
                c.f.invoice(1, 0, 101, 1000, 0),
                c.f.event(
                    2,
                    60,
                    ContractAction::Payment {
                        invoice: id(101),
                        principal: c.f.money(100_000),
                        holdback_release: c.f.money(0),
                    },
                ),
            ],
        )
        .unwrap();
    let mut req = supplied(&c, &terms.world, &gross, &cost);
    req.cash = OwnerCash::ContractDifference {
        baseline: &baseline,
        alternative: &alternative,
    };
    let r = capture_value(&req, &c.context(), &c.rounding, DEFAULT_WORK_LIMIT).unwrap();
    assert_eq!(r.bridge().owner_allocation(), &gross);
    assert_eq!(r.bridge().owner_cash(), &c.f.money(100_000));
    assert_eq!(r.bridge().net_after_costs_and_risk(), &c.f.money(25_000));
    req.cash = OwnerCash::ContractDifference {
        baseline: &baseline,
        alternative: &baseline,
    };
    let unpaid = capture_value(&req, &c.context(), &c.rounding, DEFAULT_WORK_LIMIT).unwrap();
    assert_eq!(unpaid.bridge().owner_cash().mantissa, 0);
    assert_eq!(
        unpaid.bridge().net_after_costs_and_risk(),
        &c.f.money(-75_000)
    );
}

#[test]
fn empty_contract_reports_keep_their_availability_context_and_evidence() {
    let c = Case::new();
    let terms = c.f.terms();
    let gross = c.f.money(300_000);
    let cost = costs(&c.f, 0);
    let empty = c.f.replay(&terms, &[]).unwrap();
    let mut req = supplied(&c, &terms.world, &gross, &cost);
    req.cash = OwnerCash::ContractDifference {
        baseline: &empty,
        alternative: &empty,
    };
    req.as_known_at = at(364);
    assert_eq!(
        capture_value(&req, &c.context(), &c.rounding, DEFAULT_WORK_LIMIT)
            .unwrap_err()
            .code()
            .0,
        108
    );
    req.as_known_at = at(365);
    req.through = at(364);
    assert_eq!(
        capture_value(&req, &c.context(), &c.rounding, DEFAULT_WORK_LIMIT)
            .unwrap_err()
            .code()
            .0,
        118
    );
    req.through = at(365);
    let r = capture_value(&req, &c.context(), &c.rounding, DEFAULT_WORK_LIMIT).unwrap();
    assert_eq!(r.evidence(), &EvidenceClass::Assumed);
}

#[test]
fn physical_and_capture_evidence_stay_separate_and_never_strengthen() {
    let c = Case::new();
    let world = c.f.terms().world;
    let gross = c.f.money(300_000);
    let cost = costs(&c.f, 0);
    let mut physical = c.source.clone();
    physical.class = EvidenceClass::Assertion;
    let mut capture = c.source.clone();
    capture.class = EvidenceClass::Measured;
    let mut req = supplied(&c, &world, &gross, &cost);
    req.physical_source = &physical;
    req.capture_source = &capture;
    req.cost_source = &capture;
    req.cash = OwnerCash::Scenario {
        draw: ScenarioDrawId(id(802)),
        amount: &gross,
        source: &capture,
    };
    let r = capture_value(&req, &c.context(), &c.rounding, DEFAULT_WORK_LIMIT).unwrap();
    assert_eq!(r.bridge().capture_evidence(), &EvidenceClass::Derived);
    assert_eq!(r.evidence(), &EvidenceClass::Assertion);
    let mut future = physical.clone();
    future.available_at = at(366);
    req.physical_source = &future;
    assert_eq!(
        capture_value(&req, &c.context(), &c.rounding, DEFAULT_WORK_LIMIT)
            .unwrap_err()
            .code()
            .0,
        108
    );
}

#[test]
fn zero_cost_basis_rounding_and_budget_are_not_bypassed() {
    let c = Case::new();
    let world = c.f.terms().world;
    let gross = c.f.money(300_000);
    let mut cost = costs(&c.f, 0);
    cost.financing.unit.code = "CAD".into();
    let req = supplied(&c, &world, &gross, &cost);
    assert_eq!(
        capture_value(&req, &c.context(), &c.rounding, DEFAULT_WORK_LIMIT)
            .unwrap_err()
            .code()
            .0,
        116
    );
    let cost = costs(&c.f, 0);
    let req = supplied(&c, &world, &gross, &cost);
    assert_eq!(
        capture_value(&req, &c.context(), &c.rounding, 0)
            .unwrap_err()
            .code()
            .0,
        242
    );
    let mut round = c.rounding.clone();
    round.rule = RoundingRule::HalfUp;
    assert_eq!(
        capture_value(&req, &c.context(), &round, DEFAULT_WORK_LIMIT)
            .unwrap_err()
            .code()
            .0,
        121
    );
}

#[test]
fn allocation_permutations_are_canonical_but_source_changes_are_bound() {
    let c = Case::new();
    let world = c.f.terms().world;
    let gross = c.f.money(300_000);
    let cost = costs(&c.f, 0);
    let a = vec![
        (Party::Landowner, c.f.money(100_000)),
        (Party::Hauler, c.f.money(200_000)),
    ];
    let mut b = a.clone();
    b.reverse();
    let mut req = supplied(&c, &world, &gross, &cost);
    req.rule = CaptureRule::Declared {
        mechanism: CaptureMechanism::Integration,
        parties: &a,
    };
    let first = capture_value(&req, &c.context(), &c.rounding, DEFAULT_WORK_LIMIT).unwrap();
    req.rule = CaptureRule::Declared {
        mechanism: CaptureMechanism::Integration,
        parties: &b,
    };
    let reordered = capture_value(&req, &c.context(), &c.rounding, DEFAULT_WORK_LIMIT).unwrap();
    assert_eq!(first, reordered);
    let mut source = c.source.clone();
    source.reference.digest = id(999);
    req.capture_source = &source;
    let changed = capture_value(&req, &c.context(), &c.rounding, DEFAULT_WORK_LIMIT).unwrap();
    assert_ne!(first.digest(), changed.digest());
    let decoded = canonical::decode(first.p8_bytes()).unwrap();
    assert!(matches!(decoded.get("input_data"), Some(Value::Object(_))));
}

#[test]
fn out_of_range_shares_negative_quantities_and_zero_denominators_refuse() {
    let c = Case::new();
    let world = c.f.terms().world;
    let gross = c.f.money(300_000);
    let cost = costs(&c.f, 0);
    let mut req = supplied(&c, &world, &gross, &cost);
    req.rule = CaptureRule::Share {
        owner_share: Ratio::new(3, 2).unwrap(),
        remainder_party: Party::Hauler,
    };
    assert_eq!(
        capture_value(&req, &c.context(), &c.rounding, DEFAULT_WORK_LIMIT)
            .unwrap_err()
            .code()
            .0,
        110
    );
    req.rule = CaptureRule::FixedStumpage {
        beneficiary: Party::Landowner,
    };
    assert_eq!(
        capture_value(&req, &c.context(), &c.rounding, DEFAULT_WORK_LIMIT)
            .unwrap_err()
            .code()
            .0,
        110
    );
    req.rule = CaptureRule::DeliveredSale;
    let quantity = c.f.quantity(1);
    let zero = c.f.quantity(0);
    req.surplus = CaptureSurplus::Physical {
        unit_change: &gross,
        quantity: &quantity,
        per: &zero,
    };
    assert_eq!(
        capture_value(&req, &c.context(), &c.rounding, DEFAULT_WORK_LIMIT)
            .unwrap_err()
            .code()
            .0,
        210
    );
    let negative = c.f.quantity(-1);
    req.surplus = CaptureSurplus::Physical {
        unit_change: &gross,
        quantity: &negative,
        per: &quantity,
    };
    assert_eq!(
        capture_value(&req, &c.context(), &c.rounding, DEFAULT_WORK_LIMIT)
            .unwrap_err()
            .code()
            .0,
        218
    );
}

#[test]
fn aggregate_physical_and_contract_cash_cannot_acquire_a_per_acre_label() {
    use fforest_core::{
        ids::MethodEditionId,
        units::{ExactQty, MeasUnit, MeasurandId, QuantityKind},
    };
    use fforest_market::value::CashDenominator;
    let c = Case::new();
    let terms = c.f.terms();
    let amount = c.f.money(3);
    let cost = costs(&c.f, 0);
    let area =
        c.f.quantities
            .bind_exact(
                ExactQty {
                    mantissa: 1,
                    scale: 0,
                    unit: MeasUnit(9),
                },
                Default::default(),
            )
            .unwrap();
    let per_acre = CashBasis {
        support: c.basis.support,
        per: Some(
            CashDenominator::new(
                MeasurandId::new(
                    QuantityKind::Area,
                    MethodEditionId::new("capture-acre").unwrap(),
                    Default::default(),
                )
                .unwrap(),
                area,
            )
            .unwrap(),
        ),
    };
    let q = c.f.quantity(100_000);
    let per = c.f.quantity(1);
    let mut req = supplied(&c, &terms.world, &amount, &cost);
    req.cash_basis = &per_acre;
    req.surplus = CaptureSurplus::Physical {
        unit_change: &amount,
        quantity: &q,
        per: &per,
    };
    assert_eq!(
        capture_value(&req, &c.context(), &c.rounding, DEFAULT_WORK_LIMIT)
            .unwrap_err()
            .code()
            .0,
        102
    );
    req.surplus = CaptureSurplus::Supplied(&amount);
    assert!(capture_value(&req, &c.context(), &c.rounding, DEFAULT_WORK_LIMIT).is_ok());
    let empty = c.f.replay(&terms, &[]).unwrap();
    req.cash = OwnerCash::ContractDifference {
        baseline: &empty,
        alternative: &empty,
    };
    assert_eq!(
        capture_value(&req, &c.context(), &c.rounding, DEFAULT_WORK_LIMIT)
            .unwrap_err()
            .code()
            .0,
        102
    );
}
