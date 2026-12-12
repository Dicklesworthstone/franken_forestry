#[path = "fixtures/continued_episode.rs"]
mod continued_fixture;
#[path = "../examples/episode_cash/fixture.rs"]
mod fixture;
#[path = "../examples/episode_cash/guarded.rs"]
mod guarded_fixture;
#[path = "fixtures/inventory_episode.rs"]
mod inventory_fixture;

use continued_fixture::{ContinuedRun, Options, report_ctl, total};
use fforest_core::{
    ids::NodeRef,
    money::{
        DatedCash,
        discount::discount,
        wide::{DEFAULT_WORK_LIMIT, WorkBudget},
    },
    units::Ratio,
};
use fforest_gym::score::{discounted_enclosure, episode::*, terminal::*};
use fforest_market::{value::dcf::CashTag, woodflow::*};
use fixture::{at, day};
use inventory_fixture::{InventoryRun, advance, haul_proof, occurrence};

fn received(report: &OperatingCashReport) -> i128 {
    report
        .cash()
        .lines()
        .iter()
        .filter(|line| matches!(line.tag, CashTag::Realized { .. }))
        .map(|line| line.cash.amount.mantissa)
        .sum()
}

#[test]
fn source_unsold_stock_is_delivered_billed_and_paid_in_the_actual_tail() {
    let run = InventoryRun::new(false, Ratio::ZERO);
    let source_digest = run.run.base.custody.digest().unwrap();
    let value = run.evaluate(true).unwrap();
    assert_eq!(value.source().terminal_inventory().unsold_wood.len(), 1);
    let ending = value.tail().operating().terminal_inventory();
    assert!(ending.unsold_wood.is_empty());
    assert!(ending.uninvoiced_deliveries.is_empty());
    assert!(ending.receivables.is_empty());
    let combined = received(value.source()) + received(value.tail().operating());
    assert!(received(value.source()) > 0 && received(value.tail().operating()) > 0);
    assert_eq!(value.cash_pv().lower.mantissa, combined - 840_000);
    assert_eq!(total(&value), (combined - 340_000, combined - 340_000));
    assert!(value.compliant_total().is_some());
    assert_eq!(run.run.base.custody.digest().unwrap(), source_digest);
    // The original fully paid contract is intentionally omitted from the tail.
    run.with_requests(|source, tail| {
        assert!(source.contracts.iter().all(|old| {
            tail.contracts
                .iter()
                .all(|new| old.cash.contract() != new.cash.contract())
        }));
    });
}

#[test]
fn original_uninvoiced_deliveries_can_be_invoiced_and_settled_after_h() {
    let run = InventoryRun::new(true, Ratio::ZERO);
    let value = run.evaluate(true).unwrap();
    assert!(value.source().terminal_inventory().unsold_wood.is_empty());
    assert_eq!(
        value
            .source()
            .terminal_inventory()
            .uninvoiced_deliveries
            .len(),
        2
    );
    assert_eq!(received(value.source()), 0);
    assert!(received(value.tail().operating()) > 0);
    assert!(
        value
            .tail()
            .operating()
            .terminal_inventory()
            .uninvoiced_deliveries
            .is_empty()
    );
    assert!(value.compliant_total().is_some());
    assert!(
        run.invoicing
            .iter()
            .flat_map(|report| report.links())
            .all(|link| link.accepted_at() < at(2031))
    );
}

#[test]
fn inherited_working_assets_stay_visible_until_delivery_invoice_and_payment_each_occur() {
    let mut run = ContinuedRun::new(Options {
        cut: true,
        source_plant: true,
        settled: false,
        ..Options::default()
    });
    run.tail_custody = advance(&run, &run.base.custody, vec![]);
    let held = run.evaluate(&run.frozen(0, true), true).unwrap();
    assert!(held.total().is_none());
    assert_eq!(
        held.tail()
            .operating()
            .terminal_inventory()
            .unsold_wood
            .len(),
        1
    );
    assert!(
        held.tail()
            .incomplete()
            .iter()
            .any(|reason| matches!(reason, IncompleteValue::UnsoldWood { lots: 1 }))
    );
    for (id, original) in run.base.custody.active_lots() {
        assert_eq!(
            run.tail_custody.lot(*id).unwrap().cohorts(),
            original.cohorts()
        );
    }

    let mut delivered = InventoryRun::new(false, Ratio::ZERO);
    delivered.invoicing.clear();
    delivered.cash.clear();
    let unpaid = delivered.evaluate(true).unwrap();
    assert!(unpaid.total().is_none());
    assert!(unpaid.tail().incomplete().iter().any(|reason| matches!(
        reason,
        IncompleteValue::UninvoicedDeliveries { deliveries: 1 }
    )));
    assert_eq!(received(unpaid.tail().operating()), 0);

    let mut invoiced = InventoryRun::new(true, Ratio::ZERO);
    invoiced.cash = invoiced
        .invoicing
        .iter()
        .map(|report| report.cash_report().clone())
        .collect();
    let receivable = invoiced.evaluate(true).unwrap();
    assert!(receivable.total().is_none());
    assert!(
        receivable
            .tail()
            .incomplete()
            .iter()
            .any(|reason| matches!(reason, IncompleteValue::Receivables { invoices: 2 }))
    );
    assert_eq!(received(receivable.tail().operating()), 0);
}

#[test]
fn explicit_inherited_disposal_clears_stock_without_inventing_sale_cash() {
    let mut run = ContinuedRun::new(Options {
        cut: true,
        source_plant: true,
        settled: false,
        ..Options::default()
    });
    let events = run
        .base
        .custody
        .active_lots()
        .values()
        .enumerate()
        .map(|(index, lot)| CustodyEvent {
            id: occurrence(index, "disposal"),
            world: run.base.endpoint.basis.world.clone(),
            at: at(2032),
            available_at: at(2032),
            evidence: haul_proof(),
            action: CustodyAction::Dispose {
                lot: lot.id(),
                kind: CustodyDisposalKind::Casualty,
                route: CustodyRoute {
                    digest: occurrence(index, "disposal-route"),
                    from: lot.location().node.clone(),
                    to: NodeRef::new("declared-disposal").unwrap(),
                    evidence: haul_proof(),
                },
            },
        })
        .collect();
    run.tail_custody = advance(&run, &run.base.custody, events);
    let value = run.evaluate(&run.frozen(0, true), true).unwrap();
    assert!(
        value
            .tail()
            .operating()
            .terminal_inventory()
            .unsold_wood
            .is_empty()
    );
    assert_eq!(received(value.tail().operating()), 0);
    assert!(value.compliant_total().is_some());
    assert_eq!(
        total(&value),
        (
            received(value.source()) - 340_000,
            received(value.source()) - 340_000
        )
    );
}

#[test]
fn cumulative_custody_cannot_drop_source_history_or_append_delivery_at_h() {
    let mut run = InventoryRun::new(false, Ratio::ZERO);
    run.run.tail_custody = advance(&run.run, run.run.base.ingresses[0].state(), vec![]);
    assert_eq!(run.evaluate(false).unwrap_err().code().0, 218);

    let mut run = InventoryRun::new(false, Ratio::ZERO);
    run.run.tail_custody = advance(
        &run.run,
        &run.run.base.custody,
        InventoryRun::deliveries(&run.run, at(2031)),
    );
    assert!(run.evaluate(false).is_err());
}

#[test]
fn carrying_old_cuts_does_not_allow_them_to_be_declared_as_new_tail_harvests() {
    let run = InventoryRun::new(false, Ratio::ZERO);
    run.with_requests(|source, tail| {
        let duplicate = OperatingCashRequest {
            harvests: source.harvests,
            ..tail.clone()
        };
        assert_eq!(
            run.run
                .evaluate_requests(
                    &report_ctl(2033),
                    source,
                    &duplicate,
                    &run.run.frozen(0, true),
                    false
                )
                .unwrap_err()
                .code()
                .0,
            214
        );
    });
}

#[test]
fn new_financial_occurrences_at_h_cannot_be_relabelled_as_tail_settlement() {
    let run = InventoryRun::with_dates(true, Ratio::ZERO, at(2031), at(2033));
    assert_eq!(run.evaluate(false).unwrap_err().code().0, 108);
}

#[test]
fn original_and_tail_inventory_settlement_keep_their_actual_discount_dates() {
    let run = InventoryRun::new(false, Ratio::new(1, 20).unwrap());
    let value = run.evaluate(false).unwrap();
    let money = |mantissa| run.run.base.market.money(mantissa);
    let mut cash = vec![
        DatedCash {
            amount: money(received(value.source())),
            settlement_at: day(61),
        },
        DatedCash {
            amount: money(received(value.tail().operating())),
            settlement_at: at(2033),
        },
        DatedCash {
            amount: money(-500_000),
            settlement_at: at(2029),
        },
        DatedCash {
            amount: money(-200_000),
            settlement_at: at(2029),
        },
    ];
    cash.extend((2030..=2033).map(|year| DatedCash {
        amount: money(-35_000),
        settlement_at: at(year),
    }));
    let proof = discount(
        &cash,
        &run.run.base.endpoint.rate,
        &run.run.base.market.bases,
        &run.run.base.market.currencies,
        Some(&run.run.base.endpoint.rounding),
        DEFAULT_WORK_LIMIT,
    )
    .unwrap();
    let expected = discounted_enclosure(
        &proof,
        &run.run.base.market.bases,
        &run.run.base.market.currencies,
        &mut WorkBudget::new(DEFAULT_WORK_LIMIT).unwrap(),
    )
    .unwrap();
    assert_eq!(value.cash_pv(), &expected);
    assert_eq!(value.coordinate().valuation_at, at(2029));
}
