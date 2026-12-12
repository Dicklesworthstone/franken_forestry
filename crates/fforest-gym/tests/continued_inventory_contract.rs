#[path = "fixtures/continued_episode.rs"]
mod continued_fixture;
#[path = "../examples/episode_cash/fixture.rs"]
mod fixture;
#[path = "../examples/episode_cash/guarded.rs"]
mod guarded_fixture;
#[path = "fixtures/inventory_episode.rs"]
mod inventory_fixture;
#[path = "fixtures/recurring_inventory.rs"]
mod recurring_fixture;

use continued_fixture::total;
use fforest_core::{
    money::{
        DatedCash,
        discount::discount,
        wide::{DEFAULT_WORK_LIMIT, WorkBudget},
    },
    units::Ratio,
};
use fforest_gym::score::{discounted_enclosure, episode::OperatingCashReport, terminal::*};
use fforest_market::{
    contracts::{ContractAction, ContractEvent},
    value::dcf::CashTag,
};
use fixture::{at, day, id};
use recurring_fixture::{RecurringOptions, RecurringRun, occurrence, proof};

fn received(report: &OperatingCashReport) -> i128 {
    report
        .cash()
        .lines()
        .iter()
        .filter(|line| matches!(line.tag, CashTag::Realized { .. }))
        .map(|line| line.cash.amount.mantissa)
        .sum()
}
fn gross(run: &RecurringRun) -> i128 {
    run.cash
        .invoices()
        .iter()
        .map(|invoice| invoice.gross().mantissa)
        .sum()
}
fn new_gross(run: &RecurringRun) -> i128 {
    run.cash
        .invoices()
        .iter()
        .find(|invoice| invoice.invoice() == occurrence("new-invoice"))
        .unwrap()
        .gross()
        .mantissa
}

#[test]
fn an_existing_contract_bills_later_inherited_stock_and_counts_each_payment_once() {
    let run = RecurringRun::new(RecurringOptions::default());
    let source_before = run.run.base.cash[0].digest();
    let value = run.evaluate(true).unwrap();
    assert_eq!(run.run.base.cash[0].invoices().len(), 1);
    assert_eq!(run.cash.invoices().len(), 2);
    assert_eq!(run.cash.receipts().len(), 2);
    assert_eq!(run.invoicing.cash_report().receipts().len(), 1);
    assert_eq!(run.cash.contract(), run.run.base.cash[0].contract());
    assert_eq!(value.source().terminal_inventory().unsold_wood.len(), 1);
    assert_eq!(received(value.source()), gross(&run) - new_gross(&run));
    assert_eq!(received(value.tail().operating()), new_gross(&run));
    assert_eq!(
        received(value.source()) + received(value.tail().operating()),
        gross(&run)
    );
    let realized: Vec<_> = value
        .tail()
        .operating()
        .cash()
        .lines()
        .iter()
        .filter(|line| matches!(line.tag, CashTag::Realized { .. }))
        .collect();
    assert_eq!(realized.len(), 1);
    assert_eq!(realized[0].cash.settlement_at, at(2033));
    assert_eq!(
        realized[0].tag,
        CashTag::Realized {
            occurrence: occurrence("new-payment-occurrence"),
        }
    );
    let inventory = value.tail().operating().terminal_inventory();
    assert!(inventory.unsold_wood.is_empty());
    assert!(inventory.uninvoiced_deliveries.is_empty());
    assert!(inventory.receivables.is_empty());
    assert_eq!(value.cash_pv().lower.mantissa, gross(&run) - 840_000);
    assert_eq!(
        total(&value),
        (gross(&run) - 340_000, gross(&run) - 340_000)
    );
    assert!(value.compliant_total().is_some());
    assert_eq!(run.run.base.cash[0].digest(), source_before);
}

#[test]
fn outstanding_old_and_new_invoices_settle_together_under_the_same_contract() {
    let run = RecurringRun::new(RecurringOptions {
        source_paid: false,
        ..RecurringOptions::default()
    });
    let value = run.evaluate(true).unwrap();
    assert_eq!(value.source().terminal_inventory().receivables.len(), 1);
    assert_eq!(value.source().terminal_inventory().unsold_wood.len(), 1);
    assert_eq!(received(value.source()), 0);
    assert_eq!(received(value.tail().operating()), gross(&run));
    assert_eq!(run.cash.receipts().len(), 2);
    assert!(
        run.cash
            .receipts()
            .iter()
            .all(|receipt| receipt.cash().settlement_at == at(2033))
    );
    assert!(
        value
            .tail()
            .operating()
            .terminal_inventory()
            .receivables
            .is_empty()
    );
    assert_eq!(
        total(&value),
        (gross(&run) - 340_000, gross(&run) - 340_000)
    );
    assert!(value.compliant_total().is_some());
}

#[test]
fn a_second_pre_h_delivery_can_be_billed_later_after_the_same_contract_expires() {
    let run = RecurringRun::new(RecurringOptions {
        delivered_before_handoff: true,
        ..RecurringOptions::default()
    });
    let value = run.evaluate(true).unwrap();
    assert!(value.source().terminal_inventory().unsold_wood.is_empty());
    assert_eq!(
        value
            .source()
            .terminal_inventory()
            .uninvoiced_deliveries
            .len(),
        1
    );
    assert!(run.terms.valid_until < at(2032));
    assert!(run.invoicing.links()[0].accepted_at() < run.terms.valid_until);
    assert_eq!(run.invoicing.generated_events()[0].at, at(2032));
    assert_eq!(received(value.tail().operating()), new_gross(&run));
    assert!(
        value
            .tail()
            .operating()
            .terminal_inventory()
            .uninvoiced_deliveries
            .is_empty()
    );
    assert!(value.compliant_total().is_some());
}

#[test]
fn a_new_unpaid_invoice_stays_a_receivable_and_withholds_the_total() {
    let run = RecurringRun::new(RecurringOptions {
        pay_new: false,
        ..RecurringOptions::default()
    });
    let value = run.evaluate(true).unwrap();
    assert!(value.requirements().unwrap().is_compliant());
    assert_eq!(received(value.tail().operating()), 0);
    let unpaid = &value.tail().operating().terminal_inventory().receivables;
    assert_eq!(unpaid.len(), 1);
    assert_eq!(unpaid[0].invoice, occurrence("new-invoice"));
    assert_eq!(unpaid[0].open_principal.mantissa, new_gross(&run));
    assert!(value.total().is_none());
    assert!(value.compliant_total().is_none());
    assert!(
        value
            .tail()
            .incomplete()
            .iter()
            .any(|reason| matches!(reason, IncompleteValue::Receivables { invoices: 1 }))
    );
}

#[test]
fn refreshed_invoicing_cannot_drop_or_rewrite_an_original_payment() {
    for rewrite in [false, true] {
        let mut run = RecurringRun::new(RecurringOptions::default());
        let mut prior = run.source_events.clone();
        assert!(matches!(prior[1].action, ContractAction::Payment { .. }));
        if rewrite {
            prior[1].evidence.source.digest = id(247);
        } else {
            prior.remove(1);
        }
        let payments = run.later_events[run.source_events.len() + 1..].to_vec();
        run.invoicing = run.reinvoice(&run.terms, &prior, at(2032));
        let mut later = prior;
        later.extend_from_slice(run.invoicing.generated_events());
        later.extend(payments);
        run.cash = run.replay(&run.terms, &later);
        assert_eq!(run.evaluate(false).unwrap_err().code().0, 214);
    }
}

#[test]
fn refreshed_invoicing_cannot_reprice_or_change_the_original_contract_terms() {
    let mut run = RecurringRun::new(RecurringOptions::default());
    let mut terms = run.terms.clone();
    terms.payment.net_days += 1;
    run.invoicing = run.reinvoice(&terms, &run.source_events, at(2032));
    run.cash = run.replay(&terms, &run.later_events);
    assert_eq!(run.evaluate(false).unwrap_err().code().0, 214);
}

#[test]
fn additional_invoices_need_the_refreshed_custody_bound_adapter() {
    let mut run = RecurringRun::new(RecurringOptions::default());
    run.invoicing = run.run.base.invoicing[0].clone();
    assert_eq!(run.invoicing.cash_report().invoices().len(), 1);
    assert_eq!(run.cash.invoices().len(), 2);
    assert_eq!(run.evaluate(false).unwrap_err().code().0, 214);
}

#[test]
fn newly_billing_an_old_delivery_at_or_before_h_cannot_backfill_financial_history() {
    for issued_at in [at(2030), at(2031)] {
        let run = RecurringRun::new(RecurringOptions {
            delivered_before_handoff: true,
            issued_at,
            ..RecurringOptions::default()
        });
        assert_eq!(run.evaluate(false).unwrap_err().code().0, 108);
    }
}

#[test]
fn refreshed_prior_history_cannot_backfill_recognition_or_payment_at_or_before_h() {
    for payment in [false, true] {
        for when in [at(2030), at(2031)] {
            let mut run = RecurringRun::new(RecurringOptions {
                source_paid: false,
                ..RecurringOptions::default()
            });
            let old_invoice = occurrence("source-invoice");
            let amount = run.run.base.cash[0].invoices()[0].gross().clone();
            let mut prior = run.source_events.clone();
            prior.push(ContractEvent {
                id: occurrence("backfilled-event"),
                source_id: occurrence("backfilled-occurrence"),
                at: when,
                available_at: when,
                evidence: proof(),
                action: if payment {
                    ContractAction::Payment {
                        invoice: old_invoice,
                        principal: amount,
                        holdback_release: run.run.base.market.money(0),
                    }
                } else {
                    ContractAction::Recognize {
                        invoice: old_invoice,
                        amount,
                    }
                },
            });
            let mut payments = run.later_events[run.source_events.len() + 1..].to_vec();
            if payment {
                // Keep this alternative replay valid: its old invoice was
                // already paid by the inserted event, so it cannot be paid twice.
                payments.retain(|event| {
                    !matches!(
                        &event.action,
                        ContractAction::Payment { invoice, .. } if *invoice == old_invoice
                    )
                });
            }
            run.invoicing = run.reinvoice(&run.terms, &prior, at(2032));
            let mut later = prior;
            later.extend_from_slice(run.invoicing.generated_events());
            later.extend(payments);
            run.cash = run.replay(&run.terms, &later);
            assert_eq!(run.evaluate(false).unwrap_err().code().0, 108);
        }
    }
}

#[test]
fn recurring_contract_cash_uses_actual_payment_dates_and_the_original_discount_date() {
    let run = RecurringRun::new(RecurringOptions {
        rate: Ratio::new(1, 20).unwrap(),
        ..RecurringOptions::default()
    });
    let value = run.evaluate(false).unwrap();
    let mut flows: Vec<DatedCash> = run.cash.cashflows().to_vec();
    assert_eq!(flows.len(), 2);
    assert_eq!(flows[0].settlement_at, day(61));
    assert_eq!(flows[1].settlement_at, at(2033));
    flows.extend(
        [
            (2029, -700_000),
            (2030, -35_000),
            (2031, -35_000),
            (2032, -35_000),
            (2033, 465_000),
        ]
        .into_iter()
        .map(|(year, amount)| DatedCash {
            amount: run.run.base.market.money(amount),
            settlement_at: at(year),
        }),
    );
    let expected = discount(
        &flows,
        &run.run.base.endpoint.rate,
        &run.run.base.market.bases,
        &run.run.base.market.currencies,
        Some(&run.run.base.endpoint.rounding),
        DEFAULT_WORK_LIMIT,
    )
    .unwrap();
    let mut work = WorkBudget::new(DEFAULT_WORK_LIMIT).unwrap();
    let expected = discounted_enclosure(
        &expected,
        &run.run.base.market.bases,
        &run.run.base.market.currencies,
        &mut work,
    )
    .unwrap();
    assert_eq!(value.coordinate().valuation_at, at(2029));
    assert_eq!(value.total().unwrap().enclosure(), &expected);
}
