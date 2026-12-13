#[allow(dead_code)]
#[path = "../examples/contract_cash_probe.rs"]
mod fixture;

use fforest_core::{
    canonical,
    ids::{LotId, MethodEditionId, RoundingSiteId},
    money::{
        Compounding, DayCount, FaUnitRef, FaUnitScales, Money, RateClaim, RateSource, Rounding,
        RoundingRule,
        discount::discount,
        wide::{DEFAULT_WORK_LIMIT, WideFrac, WideInt, WorkBudget},
    },
    time::ForestTime,
    units::{EvidenceClass, MeasUnit, MeasuredQty, Ratio},
};
use fforest_market::contracts::*;
use fixture::{Fixture, at, id, proof};

fn fraction(n: i128, d: i128) -> WideFrac {
    WideFrac::new(
        WideInt::from_i128(n),
        WideInt::from_i128(d),
        &mut WorkBudget::default(),
    )
    .unwrap()
}
fn assert_balances(report: &CashReport) {
    let t = report.totals();
    assert_eq!(
        t.invoiced_gross.mantissa + t.unapplied_advance.mantissa,
        t.actual_cash.mantissa + t.open_principal.mantissa + t.held.mantissa
    );
    assert_eq!(
        t.advances_received.mantissa,
        t.advances_applied.mantissa + t.unapplied_advance.mantissa
    );
    for i in report.invoices() {
        assert_eq!(
            i.gross().mantissa,
            i.advance_offset().mantissa
                + i.principal_paid().mantissa
                + i.holdback_released().mantissa
                + i.open_principal().mantissa
                + i.held().mantissa
        );
    }
}
fn paid_sale(f: &Fixture, net_days: u16, paid_day: i64) -> CashReport {
    let mut terms = f.terms();
    terms.payment.net_days = net_days;
    f.replay(
        &terms,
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
                paid_day,
                ContractAction::Payment {
                    invoice: id(101),
                    principal: f.money(100_000),
                    holdback_release: f.money(0),
                },
            ),
        ],
    )
    .unwrap()
}

#[test]
fn accepted_and_invoiced_quantity_does_not_invent_recognition_or_cash() {
    let f = Fixture::new();
    let report = f
        .replay(&f.terms(), &[f.invoice(1, 0, 101, 1000, 0)])
        .unwrap();
    assert_eq!(report.invoices()[0].gross().mantissa, 10_000_000);
    assert_eq!(report.invoices()[0].due_at(), at(60));
    assert_eq!(report.totals().open_principal.mantissa, 10_000_000);
    assert_eq!(report.totals().recognized.mantissa, 0);
    assert_eq!(report.totals().actual_cash.mantissa, 0);
    assert!(report.cashflows().is_empty());
    assert!(report.receipts().is_empty());
    assert!(report.recognitions().is_empty());
    assert_balances(&report);
}

#[test]
fn supplied_recognition_is_source_joined_and_still_not_cash() {
    let f = Fixture::new();
    let invoice = f.invoice(1, 0, 101, 1000, 0);
    let recognition = f.event(
        2,
        1,
        ContractAction::Recognize {
            invoice: id(101),
            amount: f.money(100_000),
        },
    );
    let report = f
        .replay(&f.terms(), &[invoice.clone(), recognition.clone()])
        .unwrap();
    assert_eq!(report.totals().recognized.mantissa, 10_000_000);
    assert!(report.cashflows().is_empty());
    assert_eq!(report.recognitions()[0].source_id(), recognition.source_id);
    assert_eq!(
        report.recognitions()[0].operational_source(),
        invoice.source_id
    );
    assert_eq!(report.recognitions()[0].at(), at(1));
    assert_balances(&report);
}

#[test]
fn plan_net_zero_and_net_sixty_have_equal_accrual_but_actual_date_cash_pv_differs() {
    let f = Fixture::new();
    let now = paid_sale(&f, 0, 0);
    let later = paid_sale(&f, 60, 60);
    let rate = RateClaim {
        value: Ratio::new(5, 100).unwrap(),
        basis: f.basis,
        valuation_at: at(0),
        compounding: Compounding::Annual,
        day_count: DayCount::Act365Fixed,
        source: RateSource::Assumed,
    };
    let rounding = Rounding {
        rule: RoundingRule::HalfEven,
        scale: 2,
        site: RoundingSiteId::new("contract-test.actual-cash-pv").unwrap(),
    };
    let pv = |report: &CashReport| {
        report.check_money_context(&f.bases, &f.currencies).unwrap();
        discount(
            report.cashflows(),
            &rate,
            &f.bases,
            &f.currencies,
            Some(&rounding),
            DEFAULT_WORK_LIMIT,
        )
        .unwrap()
    };
    assert_eq!(now.totals().recognized.mantissa, 10_000_000);
    assert_eq!(later.totals().recognized, now.totals().recognized);
    assert_eq!(pv(&now).amount.mantissa, 10_000_000);
    assert_eq!(pv(&later).amount.mantissa, 9_920_118);
    assert_eq!(later.cashflows()[0].settlement_at, at(60));
    let late_on_net_zero = paid_sale(&f, 0, 60);
    assert_eq!(late_on_net_zero.invoices()[0].due_at(), at(0));
    assert_eq!(pv(&late_on_net_zero).amount, pv(&later).amount);
}

#[test]
fn one_shared_advance_is_applied_once_across_invoices_with_partial_cash_and_holdback() {
    let f = Fixture::new();
    let mut terms = f.terms();
    terms.payment.holdback = Ratio::new(1, 10).unwrap();
    let mut events = vec![
        f.event(
            1,
            0,
            ContractAction::Advance {
                cash: f.money(30_000),
            },
        ),
        f.invoice(2, 1, 101, 1000, 20_000),
        f.event(
            3,
            1,
            ContractAction::Recognize {
                invoice: id(101),
                amount: f.money(100_000),
            },
        ),
        f.invoice(4, 2, 102, 500, 10_000),
        f.event(
            5,
            2,
            ContractAction::Recognize {
                invoice: id(102),
                amount: f.money(50_000),
            },
        ),
    ];
    let before = f.replay(&terms, &events).unwrap();
    assert_eq!(before.totals().actual_cash.mantissa, 3_000_000);
    assert_eq!(before.totals().open_principal.mantissa, 10_500_000);
    assert_eq!(before.totals().held.mantissa, 1_500_000);
    assert_eq!(before.totals().advances_applied.mantissa, 3_000_000);
    assert_eq!(before.totals().unapplied_advance.mantissa, 0);
    assert_balances(&before);
    events.push(f.event(
        6,
        30,
        ContractAction::Payment {
            invoice: id(101),
            principal: f.money(20_000),
            holdback_release: f.money(5_000),
        },
    ));
    let report = f.replay(&terms, &events).unwrap();
    assert_eq!(report.totals().invoiced_gross.mantissa, 15_000_000);
    assert_eq!(report.totals().recognized.mantissa, 15_000_000);
    assert_eq!(report.totals().actual_cash.mantissa, 5_500_000);
    assert_eq!(report.totals().open_principal.mantissa, 8_500_000);
    assert_eq!(report.totals().held.mantissa, 1_000_000);
    assert_eq!(report.cashflows().len(), 2);
    assert_eq!(report.cashflows()[1].amount.mantissa, 2_500_000);
    assert_eq!(report.receipts()[1].holdback_release().mantissa, 500_000);
    assert_eq!(
        report.receipts()[1].operational_source(),
        Some(events[1].source_id)
    );
    assert_balances(&report);
}

#[test]
fn unapplied_advance_is_cash_and_credit_not_extra_invoiced_revenue() {
    let f = Fixture::new();
    let report = f
        .replay(
            &f.terms(),
            &[
                f.event(
                    1,
                    0,
                    ContractAction::Advance {
                        cash: f.money(50_000),
                    },
                ),
                f.invoice(2, 1, 101, 1000, 30_000),
            ],
        )
        .unwrap();
    assert_eq!(report.totals().actual_cash.mantissa, 5_000_000);
    assert_eq!(report.totals().unapplied_advance.mantissa, 2_000_000);
    assert_eq!(report.totals().open_principal.mantissa, 7_000_000);
    assert_eq!(report.totals().recognized.mantissa, 0);
    assert_balances(&report);
}

#[test]
fn advance_credit_cannot_be_reused_or_applied_to_a_holdback() {
    let f = Fixture::new();
    let terms = f.terms();
    let mut events = vec![
        f.event(
            1,
            0,
            ContractAction::Advance {
                cash: f.money(30_000),
            },
        ),
        f.invoice(2, 1, 101, 1000, 30_000),
    ];
    let before = f.replay(&terms, &events).unwrap();
    events.push(f.invoice(3, 2, 102, 500, 1));
    assert_eq!(f.replay(&terms, &events).unwrap_err().code().0, 110);
    assert_eq!(
        f.replay(&terms, &events[..2]).unwrap().digest(),
        before.digest()
    );
    let mut held = f.terms();
    held.payment.holdback = Ratio::new(1, 10).unwrap();
    assert_eq!(
        f.replay(
            &held,
            &[
                f.event(
                    1,
                    0,
                    ContractAction::Advance {
                        cash: f.money(100_000)
                    }
                ),
                f.invoice(2, 1, 101, 1000, 90_001),
            ]
        )
        .unwrap_err()
        .code()
        .0,
        110
    );
}

#[test]
fn gross_is_rounded_once_and_holdback_uses_the_invoiced_gross() {
    let f = Fixture::new();
    let mut terms = f.terms();
    terms.price = ContractPrice::Measured {
        product: f.product,
        amount: f.minor(3),
        per: f.quantity(2),
    };
    terms.payment.holdback = Ratio::new(3, 10).unwrap();
    let report = f.replay(&terms, &[f.invoice(1, 0, 101, 1, 0)]).unwrap();
    let invoice = &report.invoices()[0];
    assert_eq!(invoice.exact_gross(), &fraction(3, 200));
    assert_eq!(invoice.gross().mantissa, 2); // 1.5 cents rounds HalfEven to 2.
    assert_eq!(invoice.holdback().mantissa, 1); // 30% of 2 cents, not of 1.5 cents.
    assert_eq!(invoice.open_principal().mantissa, 1);
    assert_eq!(
        invoice.gross_rounding().rounding.rule,
        RoundingRule::HalfEven
    );
    assert_eq!(
        invoice.holdback_rounding().rounding.rule,
        RoundingRule::HalfEven
    );
    assert_balances(&report);
}

#[test]
fn price_denominator_is_an_exact_quantity_not_an_assumed_single_unit() {
    let f = Fixture::new();
    let mut terms = f.terms();
    terms.price = ContractPrice::Measured {
        product: f.product,
        amount: f.money(500),
        per: f.quantity(5),
    };
    let report = f.replay(&terms, &[f.invoice(1, 0, 101, 1000, 0)]).unwrap();
    assert_eq!(report.invoices()[0].gross().mantissa, 10_000_000);
}

#[test]
fn overpayment_excess_holdback_and_negative_cash_are_refused() {
    let f = Fixture::new();
    let mut terms = f.terms();
    terms.payment.holdback = Ratio::new(1, 10).unwrap();
    for (principal, release) in [(90_001, 0), (0, 10_001), (-1, 0), (0, -1)] {
        let events = [
            f.invoice(1, 0, 101, 1000, 0),
            f.event(
                2,
                1,
                ContractAction::Payment {
                    invoice: id(101),
                    principal: f.money(principal),
                    holdback_release: f.money(release),
                },
            ),
        ];
        assert_eq!(f.replay(&terms, &events).unwrap_err().code().0, 110);
    }
}

#[test]
fn recognition_is_bounded_and_requires_an_existing_invoice() {
    let f = Fixture::new();
    let recognition = f.event(
        2,
        0,
        ContractAction::Recognize {
            invoice: id(101),
            amount: f.money(100_001),
        },
    );
    assert_eq!(
        f.replay(&f.terms(), std::slice::from_ref(&recognition))
            .unwrap_err()
            .code()
            .0,
        218
    );
    assert_eq!(
        f.replay(&f.terms(), &[f.invoice(1, 0, 101, 1000, 0), recognition])
            .unwrap_err()
            .code()
            .0,
        110
    );
}

#[test]
fn event_source_and_invoice_ids_each_block_duplicate_application() {
    let f = Fixture::new();
    let first = f.invoice(1, 0, 101, 1000, 0);
    for mode in 0..3 {
        let mut second = f.invoice(2, 0, 102, 500, 0);
        match mode {
            0 => second.id = first.id,
            1 => second.source_id = first.source_id,
            _ => {
                if let ContractAction::IssueInvoice { invoice, .. } = &mut second.action {
                    *invoice = id(101);
                }
            }
        }
        assert_eq!(
            f.replay(&f.terms(), &[first.clone(), second])
                .unwrap_err()
                .code()
                .0,
            218
        );
    }
    let paid = f.event(
        2,
        1,
        ContractAction::Payment {
            invoice: id(101),
            principal: f.money(10),
            holdback_release: f.money(0),
        },
    );
    let mut duplicate_receipt = paid.clone();
    duplicate_receipt.id = id(99);
    assert_eq!(
        f.replay(&f.terms(), &[first, paid, duplicate_receipt])
            .unwrap_err()
            .code()
            .0,
        218
    );
}

#[test]
fn equal_time_events_follow_supplied_order_without_digest_sorting() {
    let f = Fixture::new();
    let advance = f.event(
        2,
        0,
        ContractAction::Advance {
            cash: f.money(30_000),
        },
    );
    let invoice = f.invoice(1, 0, 101, 1000, 30_000);
    let report = f
        .replay(&f.terms(), &[advance.clone(), invoice.clone()])
        .unwrap();
    assert_eq!(report.totals().open_principal.mantissa, 7_000_000);
    assert_eq!(
        f.replay(&f.terms(), &[invoice, advance])
            .unwrap_err()
            .code()
            .0,
        110
    );
}

#[test]
fn future_evidence_late_events_and_backwards_time_fail_atomically() {
    let f = Fixture::new();
    let terms = f.terms();
    let mut event = f.invoice(1, 1, 101, 1000, 0);
    event.available_at = at(3);
    assert_eq!(
        replay_contract_cash(
            &CashReplayRequest {
                terms: &terms,
                events: &[event],
                through: at(2),
                as_of: at(2)
            },
            &f.context(),
            DEFAULT_WORK_LIMIT
        )
        .unwrap_err()
        .code()
        .0,
        108
    );
    let event = f.invoice(1, 2, 101, 1000, 0);
    assert_eq!(
        replay_contract_cash(
            &CashReplayRequest {
                terms: &terms,
                events: &[event],
                through: at(1),
                as_of: at(3)
            },
            &f.context(),
            DEFAULT_WORK_LIMIT
        )
        .unwrap_err()
        .code()
        .0,
        108
    );
    let mut early_known = f.invoice(1, 2, 101, 1000, 0);
    early_known.available_at = at(1);
    assert_eq!(f.replay(&terms, &[early_known]).unwrap_err().code().0, 108);
    assert_eq!(
        f.replay(
            &terms,
            &[f.invoice(1, 2, 101, 1000, 0), f.invoice(2, 1, 102, 500, 0)]
        )
        .unwrap_err()
        .code()
        .0,
        110
    );
}

#[test]
fn zero_and_unapplied_money_still_require_full_economic_context() {
    let f = Fixture::new();
    for (unit, code) in [
        (
            FaUnitRef {
                code: "CAD".into(),
                version: 0,
            },
            116,
        ),
        (
            FaUnitRef {
                code: "USD".into(),
                version: 1,
            },
            115,
        ),
    ] {
        let money = Money::from_minor_units(0, unit, f.basis, &f.bases, &f.currencies).unwrap();
        let event = f.event(1, 0, ContractAction::Advance { cash: money });
        assert_eq!(f.replay(&f.terms(), &[event]).unwrap_err().code().0, code);
    }
    let paid = paid_sale(&f, 0, 0);
    let changed = FaUnitScales::from_rows([(f.usd.clone(), 3)]).unwrap();
    assert_eq!(
        paid.check_money_context(&f.bases, &changed)
            .unwrap_err()
            .code()
            .0,
        115
    );
}

#[test]
fn zero_quantity_cannot_bypass_unit_method_or_product_matching() {
    let f = Fixture::new();
    let mut wrong_method = f.measure.clone();
    wrong_method.method = MethodEditionId::new("other-contract-scale").unwrap();
    for (quantity, code) in [
        (
            MeasuredQty::from_fraction(
                WideFrac::integer(0),
                MeasUnit(4),
                wrong_method,
                &f.quantities,
            )
            .unwrap(),
            113,
        ),
        (
            MeasuredQty::from_fraction(
                WideFrac::integer(0),
                MeasUnit(3),
                f.measure.clone(),
                &f.quantities,
            )
            .unwrap(),
            109,
        ),
    ] {
        let mut event = f.invoice(1, 0, 101, 0, 0);
        if let ContractAction::IssueInvoice {
            basis: InvoiceBasis::Measured {
                quantity: target, ..
            },
            ..
        } = &mut event.action
        {
            *target = quantity;
        }
        assert_eq!(f.replay(&f.terms(), &[event]).unwrap_err().code().0, code);
    }
    let mut event = f.invoice(1, 0, 101, 0, 0);
    if let ContractAction::IssueInvoice {
        basis: InvoiceBasis::Measured { product, .. },
        ..
    } = &mut event.action
    {
        *product = id(999);
    }
    assert_eq!(f.replay(&f.terms(), &[event]).unwrap_err().code().0, 210);
}

#[test]
fn sale_forms_require_their_actual_supplied_billing_basis() {
    let f = Fixture::new();
    let mut pac = f.terms();
    pac.form = SaleForm::PayAsCut;
    let mut scale = f.invoice(1, 0, 101, 1000, 0);
    assert_eq!(
        f.replay(&pac, std::slice::from_ref(&scale))
            .unwrap_err()
            .code()
            .0,
        160
    );
    if let ContractAction::IssueInvoice {
        basis: InvoiceBasis::Measured { kind, .. },
        ..
    } = &mut scale.action
    {
        *kind = MeasurementSource::Scale;
    }
    assert_eq!(
        f.replay(&pac, std::slice::from_ref(&scale))
            .unwrap()
            .totals()
            .invoiced_gross
            .mantissa,
        10_000_000
    );
    assert_eq!(f.replay(&f.terms(), &[scale]).unwrap_err().code().0, 160);
}

#[test]
fn lump_sum_needs_no_fabricated_product_and_cannot_be_invoiced_per_load_or_twice() {
    let f = Fixture::new();
    let mut terms = f.terms();
    terms.form = SaleForm::LumpSumStanding;
    terms.price = ContractPrice::LumpSum {
        amount: f.money(100_000),
    };
    let mut context = f.context();
    context.products = None;
    let first = f.event(
        1,
        0,
        ContractAction::IssueInvoice {
            invoice: id(101),
            basis: InvoiceBasis::Closing { at: at(0) },
            advance_offset: f.money(0),
        },
    );
    let report = replay_contract_cash(
        &CashReplayRequest {
            terms: &terms,
            events: std::slice::from_ref(&first),
            through: at(1),
            as_of: at(1),
        },
        &context,
        DEFAULT_WORK_LIMIT,
    )
    .unwrap();
    assert_eq!(report.totals().invoiced_gross.mantissa, 10_000_000);
    assert!(report.cashflows().is_empty());
    assert_eq!(
        f.replay(&terms, &[f.invoice(1, 0, 101, 1000, 0)])
            .unwrap_err()
            .code()
            .0,
        160
    );
    let second = f.event(
        2,
        1,
        ContractAction::IssueInvoice {
            invoice: id(102),
            basis: InvoiceBasis::Closing { at: at(1) },
            advance_offset: f.money(0),
        },
    );
    assert_eq!(
        f.replay(&terms, &[first, second]).unwrap_err().code().0,
        218
    );
}

#[test]
fn a_valid_source_can_be_billed_later_but_source_dates_cannot_escape_the_contract() {
    let f = Fixture::new();
    let mut terms = f.terms();
    terms.valid_until = at(10);
    let mut late_invoice = f.invoice(1, 15, 101, 1000, 0);
    if let ContractAction::IssueInvoice {
        basis: InvoiceBasis::Measured { at: source_at, .. },
        ..
    } = &mut late_invoice.action
    {
        *source_at = at(9);
    }
    assert_eq!(
        f.replay(&terms, &[late_invoice]).unwrap().invoices()[0].due_at(),
        at(75)
    );
    assert_eq!(
        f.replay(&terms, &[f.invoice(1, 10, 101, 1000, 0)])
            .unwrap_err()
            .code()
            .0,
        210
    );
}

#[test]
fn net_day_overflow_is_refused_instead_of_inventing_a_due_date() {
    let f = Fixture::new();
    let mut terms = f.terms();
    terms.valid_until = ForestTime::MAX;
    let mut event = f.invoice(1, 0, 101, 1000, 0);
    event.at = ForestTime::MAX;
    event.available_at = ForestTime::MAX;
    assert_eq!(
        replay_contract_cash(
            &CashReplayRequest {
                terms: &terms,
                events: &[event],
                through: ForestTime::MAX,
                as_of: ForestTime::MAX
            },
            &f.context(),
            DEFAULT_WORK_LIMIT
        )
        .unwrap_err()
        .code()
        .0,
        110
    );
}

#[test]
fn resource_limits_and_late_overflow_produce_no_partial_cash_report() {
    let f = Fixture::new();
    let terms = f.terms();
    let event = f.invoice(1, 0, 101, 1000, 0);
    assert_eq!(
        replay_contract_cash(
            &CashReplayRequest {
                terms: &terms,
                events: std::slice::from_ref(&event),
                through: at(365),
                as_of: at(365)
            },
            &f.context(),
            0
        )
        .unwrap_err()
        .code()
        .0,
        242
    );
    assert_eq!(
        f.replay(&terms, &vec![event.clone(); MAX_CONTRACT_EVENTS + 1])
            .unwrap_err()
            .code()
            .0,
        242
    );
    let mut too_many_lots = event;
    if let ContractAction::IssueInvoice {
        basis: InvoiceBasis::Measured { lots, .. },
        ..
    } = &mut too_many_lots.action
    {
        *lots = (0..=MAX_INVOICE_LOTS)
            .map(|n| LotId(id(n as u32)))
            .collect();
    }
    assert_eq!(
        f.replay(&terms, &[too_many_lots]).unwrap_err().code().0,
        242
    );
    let events = [
        f.event(
            1,
            0,
            ContractAction::Advance {
                cash: f.minor(i128::MAX),
            },
        ),
        f.event(2, 0, ContractAction::Advance { cash: f.minor(1) }),
    ];
    assert_eq!(f.replay(&terms, &events).unwrap_err().code().0, 111);
}

#[test]
fn complete_input_evidence_and_event_order_are_bound_into_reproducible_receipts() {
    let f = Fixture::new();
    let terms = f.terms();
    let mut events = vec![
        f.invoice(1, 0, 101, 1000, 0),
        f.event(
            2,
            0,
            ContractAction::Recognize {
                invoice: id(101),
                amount: f.money(10),
            },
        ),
        f.event(
            3,
            0,
            ContractAction::Recognize {
                invoice: id(101),
                amount: f.money(20),
            },
        ),
    ];
    let first = f.replay(&terms, &events).unwrap();
    assert_eq!(f.replay(&terms, &events).unwrap().digest(), first.digest());
    assert_eq!(
        canonical::encode(&canonical::decode(first.p8_bytes()).unwrap()).unwrap(),
        first.p8_bytes()
    );
    events.swap(1, 2);
    let reordered = f.replay(&terms, &events).unwrap();
    assert_eq!(reordered.totals(), first.totals());
    assert_ne!(reordered.inputs(), first.inputs());
    events[1].evidence = proof(999);
    events[1].evidence.class = EvidenceClass::Assertion;
    let changed = f.replay(&terms, &events).unwrap();
    assert_ne!(changed.digest(), reordered.digest());
    assert_eq!(changed.evidence(), &EvidenceClass::Assertion);
    assert!(
        changed
            .invoices()
            .iter()
            .all(|i| i.evidence() == &EvidenceClass::Assertion)
    );
}
