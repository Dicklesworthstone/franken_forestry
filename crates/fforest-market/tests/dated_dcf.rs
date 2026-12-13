#[allow(dead_code)]
#[path = "../examples/contract_cash_probe.rs"]
mod fixture;

use fforest_core::{
    canonical::{self, Canonical},
    ids::{
        ContinuationDigest, EvidenceRef, RightsBundleRef, RoundingSiteId, ScenarioDrawId,
        SupportRef,
    },
    money::{
        Compounding, DatedCash, DayCount, DiscountBounds, FaUnitScales, RateClaim, RateSource,
        Rounding, RoundingRule,
        wide::{DEFAULT_WORK_LIMIT, WideFrac},
    },
    units::{EvidenceClass, Ratio},
};
use fforest_market::{
    contracts::ContractAction,
    value::{CashBasis, dcf::*},
};
use fixture::{Fixture, at, id};

struct Case {
    f: Fixture,
    rights: Vec<RightsBundleRef>,
    rate: RateClaim,
    source: ValueSource,
    rounding: Rounding,
}
impl Case {
    fn new() -> Self {
        let f = Fixture::new();
        let rate = RateClaim {
            value: Ratio::new(1, 20).unwrap(),
            basis: f.basis,
            valuation_at: at(0),
            compounding: Compounding::Annual,
            day_count: DayCount::Act365Fixed,
            source: RateSource::OwnerHurdle,
        };
        Self {
            f,
            rights: vec![RightsBundleRef(id(700))],
            rate,
            source: ValueSource {
                reference: EvidenceRef { digest: id(701) },
                class: EvidenceClass::Derived,
            },
            rounding: Rounding {
                rule: RoundingRule::HalfEven,
                scale: 2,
                site: RoundingSiteId::new("dated-dcf-test").unwrap(),
            },
        }
    }
    fn basis(&self) -> DcfBasis {
        DcfBasis {
            world: self.f.terms().world,
            cash: CashBasis {
                support: SupportRef(id(702)),
                per: None,
            },
            unit: self.f.usd.clone(),
            money: self.f.basis,
        }
    }
    fn line(&self, cents: i128, day: i64) -> CashLine {
        CashLine {
            cash: DatedCash {
                amount: self.f.minor(cents),
                settlement_at: at(day),
            },
            available_at: at(0),
            source: self.source.clone(),
            tag: CashTag::Scenario {
                draw: ScenarioDrawId(id(703)),
            },
            purpose: CashPurpose::Operating,
        }
    }
    fn set(&self, lines: Vec<CashLine>) -> CashSet {
        CashSet::supplied(self.basis(), lines)
    }
    fn mark(&self, cents: i128) -> TerminalMark {
        TerminalMark {
            rights: self.rights.clone(),
            at: at(365),
            amount: self.f.minor(cents),
            continuation: ContinuationDigest(id(704)),
            draw: None,
            carry: CarryTreatment::Excluded,
            available_at: at(0),
            source: self.source.clone(),
        }
    }
    fn request<'a>(
        &'a self,
        cash: &'a CashSet,
        terminal: &'a [TerminalMark],
        full: bool,
    ) -> DcfRequest<'a> {
        DcfRequest {
            cash,
            rights: &self.rights,
            terminal,
            carry: CarryTreatment::Excluded,
            rate: &self.rate,
            rate_source: &self.source,
            rate_available_at: at(0),
            horizon_end: at(365),
            as_known_at: at(365),
            require_complete: full,
        }
    }
    fn value(
        &self,
        cash: &CashSet,
        marks: &[TerminalMark],
        full: bool,
    ) -> Result<DcfValuation, DcfError> {
        discounted_cash_flow(
            &self.request(cash, marks, full),
            &self.f.bases,
            &self.f.currencies,
            &self.rounding,
            DEFAULT_WORK_LIMIT,
        )
    }
}

#[test]
fn integer_year_known_answer_with_separate_terminal_and_exact_proof() {
    let c = Case::new();
    let cash = c.set(vec![c.line(-10_000, 0), c.line(105_000, 365)]);
    let result = c.value(&cash, &[c.mark(105_000)], true).unwrap();
    assert_eq!(result.operating().amount.mantissa, 90_000);
    assert_eq!(result.continuation().amount.mantissa, 100_000);
    assert_eq!(result.total().amount.mantissa, 190_000);
    assert_eq!(result.coverage(), &ValueCoverage::DeclaredRightsCovered);
    let DiscountBounds::Exact(bytes) = &result.total().record.bounds else {
        panic!("integer horizon must be exact")
    };
    assert_eq!(
        WideFrac::from_bytes(bytes, &mut fforest_core::money::wide::WorkBudget::default()).unwrap(),
        WideFrac::integer(1900)
    );
    assert_eq!(
        canonical::encode(&canonical::decode(result.p8_bytes()).unwrap()).unwrap(),
        result.p8_bytes()
    );
}

#[test]
fn total_rounds_original_cash_once_instead_of_summing_rounded_components() {
    let mut c = Case::new();
    c.rate.value = Ratio::new(1, 1).unwrap();
    let result = c
        .value(&c.set(vec![c.line(1, 365)]), &[c.mark(1)], true)
        .unwrap();
    assert_eq!(result.operating().amount.mantissa, 0);
    assert_eq!(result.continuation().amount.mantissa, 0);
    assert_eq!(result.total().amount.mantissa, 1);
}

#[test]
fn absent_continuation_is_partial_and_cannot_be_requested_as_total() {
    let c = Case::new();
    let cash = c.set(vec![c.line(105_000, 365)]);
    let partial = c.value(&cash, &[], false).unwrap();
    assert_eq!(
        partial.coverage(),
        &ValueCoverage::PartialValue {
            unvalued_rights: c.rights.clone()
        }
    );
    let error = c.value(&cash, &[], true).unwrap_err();
    assert_eq!(error.code().0, 190);
    assert_eq!(error.exit_code(), 3);
}

#[test]
fn sale_extinguishes_scope_and_overlapping_terminal_value_is_refused() {
    let c = Case::new();
    let mut sale = c.line(105_000, 365);
    sale.purpose = CashPurpose::Disposal {
        rights: c.rights.clone(),
    };
    let cash = c.set(vec![sale]);
    assert_eq!(
        c.value(&cash, &[], true).unwrap().total().amount.mantissa,
        100_000
    );
    assert_eq!(
        c.value(&cash, &[c.mark(0)], true).unwrap_err().code().0,
        185
    );
    assert_eq!(
        c.value(&c.set(vec![]), &[c.mark(1), c.mark(2)], true)
            .unwrap_err()
            .code()
            .0,
        185
    );
}

#[test]
fn disjoint_terminal_scopes_cover_only_the_declared_roster() {
    let mut c = Case::new();
    c.rights.push(RightsBundleRef(id(705)));
    let mut first = c.mark(105_000);
    first.rights.truncate(1);
    let mut second = first.clone();
    second.rights = vec![c.rights[1]];
    let cash = c.set(vec![]);
    assert_eq!(
        c.value(&cash, &[first.clone(), second.clone()], true)
            .unwrap()
            .total()
            .amount
            .mantissa,
        200_000
    );
    assert_eq!(
        c.value(&cash, std::slice::from_ref(&first), true)
            .unwrap_err()
            .code()
            .0,
        190
    );
    second.rights = vec![RightsBundleRef(id(999))];
    assert_eq!(
        c.value(&cash, &[first, second], true).unwrap_err().code().0,
        218
    );
}

#[test]
fn canonical_order_preserves_scenario_duplicates_and_large_signed_cancellation() {
    let c = Case::new();
    let lines = vec![
        c.line(i128::MAX, 0),
        c.line(-i128::MAX, 0),
        c.line(105, 365),
        c.line(105, 365),
    ];
    let result = c.value(&c.set(lines.clone()), &[], false).unwrap();
    let mut reverse = lines;
    reverse.reverse();
    let reordered = c.value(&c.set(reverse), &[], false).unwrap();
    assert_eq!(result.p8_bytes(), reordered.p8_bytes());
    assert_eq!(result.total().amount.mantissa, 200);
}

#[test]
fn a_realized_occurrence_cannot_be_duplicated_or_known_before_settlement() {
    let c = Case::new();
    let mut line = c.line(100, 60);
    line.tag = CashTag::Realized {
        occurrence: id(710),
    };
    assert_eq!(
        c.value(&c.set(vec![line.clone()]), &[], false)
            .unwrap_err()
            .code()
            .0,
        108
    );
    line.available_at = at(60);
    assert_eq!(
        c.value(&c.set(vec![line.clone(), line.clone()]), &[], false)
            .unwrap_err()
            .code()
            .0,
        218
    );
    let mut other = line.clone();
    other.tag = CashTag::Realized {
        occurrence: id(711),
    };
    assert!(c.value(&c.set(vec![line, other]), &[], false).is_ok());
}

#[test]
fn dates_availability_and_terminal_carry_are_enforced_before_discounting() {
    let c = Case::new();
    for day in [-1, 366] {
        assert_eq!(
            c.value(&c.set(vec![c.line(1, day)]), &[], false)
                .unwrap_err()
                .code()
                .0,
            110
        );
    }
    let mut line = c.line(1, 0);
    line.available_at = at(366);
    assert_eq!(
        c.value(&c.set(vec![line]), &[], false)
            .unwrap_err()
            .code()
            .0,
        108
    );
    let mut mark = c.mark(1);
    mark.at = at(364);
    assert_eq!(
        c.value(&c.set(vec![]), &[mark], true).unwrap_err().code().0,
        110
    );
    let mut mark = c.mark(1);
    mark.carry = CarryTreatment::Included;
    assert_eq!(
        c.value(&c.set(vec![]), &[mark], true).unwrap_err().code().0,
        110
    );
}

#[test]
fn included_carry_is_explicit_dated_cash_and_never_added_automatically() {
    let c = Case::new();
    let mut carry = c.line(-3500, 365);
    carry.purpose = CashPurpose::Carry;
    let cash = c.set(vec![c.line(105_000, 365), carry]);
    assert_eq!(c.value(&cash, &[], false).unwrap_err().code().0, 110);
    let mut req = c.request(&cash, &[], false);
    req.carry = CarryTreatment::Included;
    let result = discounted_cash_flow(
        &req,
        &c.f.bases,
        &c.f.currencies,
        &c.rounding,
        DEFAULT_WORK_LIMIT,
    )
    .unwrap();
    assert_eq!(result.total().amount.mantissa, 96_667);
    let empty = c.set(vec![]);
    req.cash = &empty;
    assert_eq!(
        discounted_cash_flow(
            &req,
            &c.f.bases,
            &c.f.currencies,
            &c.rounding,
            DEFAULT_WORK_LIMIT
        )
        .unwrap_err()
        .code()
        .0,
        110
    );
}

#[test]
fn evidence_cannot_improve_and_changed_source_changes_identity() {
    let mut c = Case::new();
    let mut line = c.line(100, 0);
    line.source.class = EvidenceClass::Assertion;
    let first = c.value(&c.set(vec![line.clone()]), &[], false).unwrap();
    assert_eq!(first.evidence(), &EvidenceClass::Assertion);
    line.source.reference.digest = id(712);
    assert_ne!(
        first.inputs(),
        c.value(&c.set(vec![line]), &[], false).unwrap().inputs()
    );
    c.rate.source = RateSource::Assumed;
    assert_eq!(
        c.value(&c.set(vec![c.line(100, 0)]), &[], false)
            .unwrap()
            .evidence(),
        &EvidenceClass::Assumed
    );
}

#[test]
fn request_money_context_and_work_budget_cannot_be_bypassed() {
    let c = Case::new();
    let mut line = c.line(1, 0);
    line.cash.amount.unit.code = "CAD".into();
    assert_eq!(
        c.value(&c.set(vec![line]), &[], false)
            .unwrap_err()
            .code()
            .0,
        116
    );
    let cash = c.set(vec![c.line(100_000, 60)]);
    let err = discounted_cash_flow(
        &c.request(&cash, &[], false),
        &c.f.bases,
        &c.f.currencies,
        &c.rounding,
        4,
    )
    .unwrap_err();
    assert_eq!(err.code().0, 242);
    let value = c.value(&cash, &[], false).unwrap();
    assert!(value.work_used() <= DEFAULT_WORK_LIMIT);
    assert!(matches!(
        value.total().record.bounds,
        DiscountBounds::Outward { .. }
    ));
}

#[test]
fn contract_replay_values_settlement_dates_not_invoices_recognition_or_due_dates() {
    let c = Case::new();
    let f = &c.f;
    let paid = |day| {
        f.replay(
            &f.terms(),
            &[
                f.invoice(1, 0, 101, 1000, 0),
                f.event(
                    2,
                    0,
                    ContractAction::Recognize {
                        invoice: id(101),
                        amount: f.money(100_000),
                    },
                ),
                f.event(
                    3,
                    day,
                    ContractAction::Payment {
                        invoice: id(101),
                        principal: f.money(100_000),
                        holdback_release: f.money(0),
                    },
                ),
            ],
        )
        .unwrap()
    };
    let now = paid(0);
    let later = paid(60);
    let inputs =
        |report| CashSet::from_contract(report, c.basis().cash, &f.bases, &f.currencies).unwrap();
    let now_inputs = inputs(&now);
    let later_inputs = inputs(&later);
    let p0 = c.value(&now_inputs, &[], false).unwrap();
    let p60 = c.value(&later_inputs, &[], false).unwrap();
    assert_eq!(p0.total().amount.mantissa, 10_000_000);
    assert_eq!(p60.total().amount.mantissa, 9_920_118);
    assert_eq!(later_inputs.replay(), Some(later.digest()));
    assert_eq!(later_inputs.basis().world, *later.world());
    let invoice_only = f
        .replay(&f.terms(), &[f.invoice(1, 0, 101, 1000, 0)])
        .unwrap();
    let unpaid = inputs(&invoice_only);
    assert!(unpaid.lines().is_empty());
    assert_eq!(
        c.value(&unpaid, &[], false)
            .unwrap()
            .total()
            .amount
            .mantissa,
        0
    );
    let mut early = c.request(&later_inputs, &[], false);
    early.as_known_at = at(60);
    assert_eq!(
        discounted_cash_flow(
            &early,
            &f.bases,
            &f.currencies,
            &c.rounding,
            DEFAULT_WORK_LIMIT
        )
        .unwrap_err()
        .code()
        .0,
        108
    );
    let changed = FaUnitScales::from_rows([(f.usd.clone(), 3)]).unwrap();
    assert_eq!(
        discounted_cash_flow(
            &c.request(&later_inputs, &[], false),
            &f.bases,
            &changed,
            &c.rounding,
            DEFAULT_WORK_LIMIT
        )
        .unwrap_err()
        .code()
        .0,
        115
    );
}

#[test]
fn contract_reports_without_receipts_still_require_replay_availability() {
    let c = Case::new();
    let f = &c.f;
    let reports = [
        f.replay(&f.terms(), &[]).unwrap(),
        f.replay(&f.terms(), &[f.invoice(1, 0, 101, 1000, 0)])
            .unwrap(),
    ];
    for report in reports {
        let cash =
            CashSet::from_contract(&report, c.basis().cash, &f.bases, &f.currencies).unwrap();
        assert!(cash.lines().is_empty());
        let mut request = c.request(&cash, &[], false);
        request.as_known_at = at(364);
        assert_eq!(
            discounted_cash_flow(
                &request,
                &f.bases,
                &f.currencies,
                &c.rounding,
                DEFAULT_WORK_LIMIT,
            )
            .unwrap_err()
            .code()
            .0,
            108
        );

        request.as_known_at = report.as_of();
        let result = discounted_cash_flow(
            &request,
            &f.bases,
            &f.currencies,
            &c.rounding,
            DEFAULT_WORK_LIMIT,
        )
        .unwrap();
        assert_eq!(result.total().amount.mantissa, 0);
        let inputs = canonical::decode(result.inputs_p8()).unwrap();
        assert_eq!(
            inputs.get("contract_replay_available_at"),
            Some(&report.as_of().to_value())
        );
    }
}

#[test]
fn receiptless_contract_evidence_cannot_be_upgraded_by_zero_cash_or_a_terminal_mark() {
    let c = Case::new();
    for class in [EvidenceClass::Assumed, EvidenceClass::Assertion] {
        let mut terms = c.f.terms();
        terms.evidence.class = class.clone();
        let reports = [
            c.f.replay(&terms, &[]).unwrap(),
            c.f.replay(&terms, &[c.f.invoice(1, 0, 101, 1000, 0)])
                .unwrap(),
        ];
        for report in reports {
            assert_eq!(report.evidence(), &class);
            let cash = CashSet::from_contract(&report, c.basis().cash, &c.f.bases, &c.f.currencies)
                .unwrap();
            assert!(cash.lines().is_empty());
            for marks in [vec![], vec![c.mark(105)]] {
                let result = c.value(&cash, &marks, !marks.is_empty()).unwrap();
                assert_eq!(result.evidence(), &class);
                assert_eq!(result.operating().amount.mantissa, 0);
                assert_eq!(
                    result.total().amount.mantissa,
                    if marks.is_empty() { 0 } else { 100 }
                );
                let inputs = canonical::decode(result.inputs_p8()).unwrap();
                assert_eq!(
                    inputs.get("contract_replay_evidence"),
                    Some(&class.to_value())
                );
            }
        }
    }
}

#[test]
fn recorded_discount_input_and_proof_are_reproducible() {
    let c = Case::new();
    let cash = c.set(vec![c.line(105, 365)]);
    let result = c.value(&cash, &[], false).unwrap();
    assert_eq!(result.total().record.compounding, c.rate.compounding);
    assert_eq!(result.total().record.rounding, c.rounding);
    assert_eq!(result.basis(), cash.basis());
    assert_eq!(result.currency_scale(), 2);
    assert_eq!(
        canonical::to_bytes(&result.total().record).unwrap(),
        canonical::encode(&result.total().record.to_value()).unwrap()
    );
}

#[test]
fn alternative_scenario_cash_is_not_additive_but_repeated_rows_on_one_draw_are() {
    let c = Case::new();
    let first = c.line(105, 365);
    let same_draw = c.set(vec![first.clone(), first.clone()]);
    assert_eq!(
        c.value(&same_draw, &[], false)
            .unwrap()
            .total()
            .amount
            .mantissa,
        200
    );

    let mut alternative = first.clone();
    alternative.tag = CashTag::Scenario {
        draw: ScenarioDrawId(id(900)),
    };
    let mixed = c.set(vec![first, alternative]);
    assert_eq!(c.value(&mixed, &[], false).unwrap_err().code().0, 123);
}

#[test]
fn terminal_scenarios_join_the_cash_draw_and_deterministic_marks_remain_explicit() {
    let c = Case::new();
    let cash = c.set(vec![c.line(105, 365)]);
    let mut mark = c.mark(105);
    mark.draw = None;
    let deterministic = c.value(&cash, std::slice::from_ref(&mark), true).unwrap();
    assert_eq!(deterministic.total().amount.mantissa, 200);

    mark.draw = Some(ScenarioDrawId(id(703)));
    let matched = c.value(&cash, std::slice::from_ref(&mark), true).unwrap();
    assert_eq!(matched.total().amount.mantissa, 200);
    assert_ne!(matched.inputs(), deterministic.inputs());

    mark.draw = Some(ScenarioDrawId(id(901)));
    assert_eq!(c.value(&cash, &[mark], true).unwrap_err().code().0, 123);
}

#[test]
fn terminal_only_portfolios_cannot_combine_alternative_scenarios() {
    let mut c = Case::new();
    c.rights.push(RightsBundleRef(id(902)));
    let cash = c.set(vec![]);
    let mut a = c.mark(105);
    a.rights = vec![c.rights[0]];
    a.draw = Some(ScenarioDrawId(id(903)));
    let mut b = a.clone();
    b.rights = vec![c.rights[1]];
    b.draw = Some(ScenarioDrawId(id(904)));
    assert_eq!(
        c.value(&cash, &[a.clone(), b.clone()], true)
            .unwrap_err()
            .code()
            .0,
        123
    );
    b.draw = a.draw;
    assert_eq!(
        c.value(&cash, &[a, b], true)
            .unwrap()
            .total()
            .amount
            .mantissa,
        200
    );
}

#[test]
fn realized_cash_can_be_combined_with_one_explicit_future_scenario() {
    let c = Case::new();
    let mut actual = c.line(105, 0);
    actual.tag = CashTag::Realized {
        occurrence: id(905),
    };
    let cash = c.set(vec![actual]);
    let mut mark = c.mark(105);
    mark.draw = Some(ScenarioDrawId(id(906)));
    assert_eq!(
        c.value(&cash, &[mark], true)
            .unwrap()
            .total()
            .amount
            .mantissa,
        205
    );
}

#[test]
fn rate_availability_is_checked_at_the_boundary_and_retained_in_identity() {
    let c = Case::new();
    let cash = c.set(vec![c.line(100, 0)]);
    let mut request = c.request(&cash, &[], false);
    request.rate_available_at = at(365);
    let boundary = discounted_cash_flow(
        &request,
        &c.f.bases,
        &c.f.currencies,
        &c.rounding,
        DEFAULT_WORK_LIMIT,
    )
    .unwrap();
    assert_eq!(boundary.total().amount.mantissa, 100);

    request.rate_available_at = at(366);
    assert_eq!(
        discounted_cash_flow(
            &request,
            &c.f.bases,
            &c.f.currencies,
            &c.rounding,
            DEFAULT_WORK_LIMIT,
        )
        .unwrap_err()
        .code()
        .0,
        108
    );

    request.rate_available_at = at(0);
    let earlier = discounted_cash_flow(
        &request,
        &c.f.bases,
        &c.f.currencies,
        &c.rounding,
        DEFAULT_WORK_LIMIT,
    )
    .unwrap();
    assert_eq!(earlier.total().amount, boundary.total().amount);
    assert_ne!(earlier.inputs(), boundary.inputs());
}

#[test]
fn imported_contract_totals_cannot_be_relabelled_as_cash_per_acre() {
    use fforest_core::ids::MethodEditionId;
    use fforest_core::units::{
        BasisSet, ExactQty, MeasUnit, MeasurandId, QuantityKind, UnitRegistry,
    };
    use fforest_market::value::CashDenominator;

    let c = Case::new();
    let report =
        c.f.replay(
            &c.f.terms(),
            &[c.f.event(
                1,
                0,
                ContractAction::Advance {
                    cash: c.f.money(100),
                },
            )],
        )
        .unwrap();
    let mut cash_basis = c.basis().cash;
    let admitted =
        CashSet::from_contract(&report, cash_basis.clone(), &c.f.bases, &c.f.currencies).unwrap();
    assert_eq!(admitted.lines().len(), 1);
    assert_eq!(admitted.lines()[0].cash.amount.mantissa, 10_000);

    let bases = BasisSet::new();
    let measurand = MeasurandId::new(
        QuantityKind::Area,
        MethodEditionId::new("dcf-test-area-v1").unwrap(),
        bases.clone(),
    )
    .unwrap();
    let quantity = UnitRegistry::embedded()
        .unwrap()
        .bind_exact(ExactQty::new(1, 0, MeasUnit(9)), bases)
        .unwrap();
    cash_basis.per = Some(CashDenominator::new(measurand, quantity).unwrap());
    assert_eq!(
        CashSet::from_contract(&report, cash_basis, &c.f.bases, &c.f.currencies)
            .unwrap_err()
            .code()
            .0,
        102
    );
}
