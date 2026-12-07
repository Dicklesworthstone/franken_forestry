#[allow(dead_code)]
#[path = "../examples/contract_cash_probe.rs"]
mod fixture;

use fforest_core::money::wide::DEFAULT_WORK_LIMIT;
use fforest_market::contracts::*;
use fixture::{Fixture, at, id};

fn replay(f: &Fixture, events: &[ContractEvent], through: i64) -> CashReport {
    replay_contract_cash(
        &CashReplayRequest {
            terms: &f.terms(),
            events,
            through: at(through),
            as_of: at(through),
        },
        &f.context(),
        DEFAULT_WORK_LIMIT,
    )
    .unwrap()
}

fn payment(f: &Fixture, event: u32, day: i64, invoice: u32, cents: i128) -> ContractEvent {
    f.event(
        event,
        day,
        ContractAction::Payment {
            invoice: id(invoice),
            principal: f.minor(cents),
            holdback_release: f.minor(0),
        },
    )
}

fn recognition(f: &Fixture, event: u32, day: i64, invoice: u32) -> ContractEvent {
    f.event(
        event,
        day,
        ContractAction::Recognize {
            invoice: id(invoice),
            amount: f.minor(5_000),
        },
    )
}

#[test]
fn post_horizon_invoices_recognition_and_actual_payment_extend_one_contract() {
    let f = Fixture::new();
    let mut events = vec![f.invoice(1, 0, 101, 10, 0), payment(&f, 2, 60, 101, 30_000)];
    let previous = replay(&f, &events, 60);
    events.extend([
        f.invoice(3, 90, 102, 5, 0),
        recognition(&f, 4, 100, 102),
        payment(&f, 5, 120, 101, 70_000),
        payment(&f, 6, 150, 102, 50_000),
    ]);
    let later = replay(&f, &events, 180);
    assert!(
        later
            .check_continuation_extension(&previous, DEFAULT_WORK_LIMIT)
            .unwrap()
            > 0
    );
    assert_eq!(later.invoices().len(), 2);
    assert_eq!(previous.receipts()[0], later.receipts()[0]);
    assert_eq!(later.totals().actual_cash.mantissa, 150_000);
}

#[test]
fn new_invoice_at_or_before_closed_horizon_is_not_a_continuation() {
    let f = Fixture::new();
    let original = f.invoice(1, 0, 101, 10, 0);
    let previous = replay(&f, std::slice::from_ref(&original), 60);
    for day in [30, 60] {
        let later = replay(
            &f,
            &[
                original.clone(),
                f.invoice(2, day, 102, 5, 0),
                payment(&f, 3, 100, 102, 50_000),
            ],
            180,
        );
        // Valid cumulative ancestry alone cannot establish a time partition.
        later.check_replay_extension(&previous).unwrap();
        assert_eq!(
            later
                .check_continuation_extension(&previous, DEFAULT_WORK_LIMIT)
                .unwrap_err()
                .code()
                .0,
            108,
        );
    }
}

#[test]
fn noncash_recognition_cannot_be_backfilled_across_the_closed_horizon() {
    let f = Fixture::new();
    let original = f.invoice(1, 0, 101, 10, 0);
    let previous = replay(&f, std::slice::from_ref(&original), 60);
    for day in [30, 60] {
        let later = replay(&f, &[original.clone(), recognition(&f, 2, day, 101)], 180);
        assert!(later.receipts().is_empty());
        later.check_replay_extension(&previous).unwrap();
        assert_eq!(
            later
                .check_continuation_extension(&previous, DEFAULT_WORK_LIMIT)
                .unwrap_err()
                .code()
                .0,
            108,
        );
    }
}

#[test]
fn original_boundary_events_are_retained_and_later_payment_is_admitted_once() {
    let f = Fixture::new();
    let events = vec![
        f.invoice(1, 60, 101, 10, 0),
        payment(&f, 2, 60, 101, 30_000),
    ];
    let previous = replay(&f, &events, 60);
    let mut extended = events.clone();
    extended.push(payment(&f, 3, 61, 101, 70_000));
    let later = replay(&f, &extended, 180);
    later
        .check_continuation_extension(&previous, DEFAULT_WORK_LIMIT)
        .unwrap();
    assert_eq!(previous.receipts()[0], later.receipts()[0]);
    let mut at_h = events;
    at_h.push(payment(&f, 3, 60, 101, 70_000));
    assert_eq!(
        replay(&f, &at_h, 180)
            .check_continuation_extension(&previous, DEFAULT_WORK_LIMIT)
            .unwrap_err()
            .code()
            .0,
        108,
    );
}

#[test]
fn unchanged_history_may_advance_through_time_without_creating_cash() {
    let f = Fixture::new();
    let events = vec![f.invoice(1, 0, 101, 10, 0)];
    let previous = replay(&f, &events, 60);
    let later = replay(&f, &events, 180);
    later
        .check_continuation_extension(&previous, DEFAULT_WORK_LIMIT)
        .unwrap();
    previous
        .check_continuation_extension(&previous, DEFAULT_WORK_LIMIT)
        .unwrap();
    assert_eq!(later.totals(), previous.totals());
}

#[test]
fn exact_work_budget_is_enforced_before_history_decoding() {
    let f = Fixture::new();
    let events = vec![
        f.invoice(1, 0, 101, 10, 0),
        payment(&f, 2, 90, 101, 100_000),
    ];
    let previous = replay(&f, &events[..1], 60);
    let later = replay(&f, &events, 180);
    let used = later
        .check_continuation_extension(&previous, DEFAULT_WORK_LIMIT)
        .unwrap();
    assert_eq!(
        later.check_continuation_extension(&previous, used).unwrap(),
        used
    );
    for limit in [0, 1, used - 1] {
        assert_eq!(
            later
                .check_continuation_extension(&previous, limit)
                .unwrap_err()
                .code()
                .0,
            242
        );
    }
    assert!(
        later
            .check_continuation_extension(&previous, DEFAULT_WORK_LIMIT + 1)
            .is_err()
    );
}

#[test]
fn changed_old_invoice_and_receipt_history_cannot_be_replaced_by_matching_totals() {
    let f = Fixture::new();
    let original = vec![
        f.invoice(1, 0, 101, 10, 0),
        payment(&f, 2, 30, 101, 100_000),
    ];
    let previous = replay(&f, &original, 60);
    let replaced = vec![
        f.invoice(7, 0, 101, 10, 0),
        payment(&f, 8, 30, 101, 100_000),
    ];
    let later = replay(&f, &replaced, 180);
    assert_eq!(previous.totals(), later.totals());
    assert_eq!(
        later
            .check_continuation_extension(&previous, DEFAULT_WORK_LIMIT)
            .unwrap_err()
            .code()
            .0,
        214,
    );
}

#[test]
fn backward_report_boundaries_still_refuse() {
    let f = Fixture::new();
    let events = vec![f.invoice(1, 0, 101, 10, 0)];
    let previous = replay(&f, &events, 180);
    let earlier = replay(&f, &events, 60);
    assert_eq!(
        earlier
            .check_continuation_extension(&previous, DEFAULT_WORK_LIMIT)
            .unwrap_err()
            .code()
            .0,
        108,
    );
}
