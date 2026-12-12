#[path = "fixtures/advance_episode.rs"]
mod advance_fixture;
#[path = "fixtures/continued_episode.rs"]
mod continued_fixture;
#[path = "../examples/episode_cash/fixture.rs"]
mod fixture;
#[path = "../examples/episode_cash/guarded.rs"]
mod guarded_fixture;
#[path = "fixtures/inventory_episode.rs"]
mod inventory_fixture;

use advance_fixture::{AdvanceOptions, AdvanceRun, occurrence, proof};
use continued_fixture::{report_ctl, total};
use fforest_core::{ids::NodeRef, money::wide::DEFAULT_WORK_LIMIT};
use fforest_gym::score::{episode::*, terminal::*};
use fforest_market::{contracts::*, value::dcf::CashTag, woodflow::*};
use fixture::at;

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
fn an_advance_only_source_finances_real_tail_harvest_and_planting_before_delivery() {
    let run = AdvanceRun::new(AdvanceOptions::default());
    assert!(run.run.base.custody.origin_lots().is_empty());
    assert!(run.run.base.cash[0].invoices().is_empty());
    assert!(run.run.base.invoicing[0].generated_events().is_empty());
    assert!(run.run.base.invoicing[0].links().is_empty());
    assert_eq!(run.run.base.cash[0].receipts().len(), 1);
    assert_eq!(
        run.run.base.cash[0].receipts()[0].kind(),
        CashReceiptKind::Advance
    );
    assert_eq!(
        run.run
            .source
            .commerce()
            .unwrap()
            .specification()
            .opening_cash
            .mantissa,
        0
    );
    assert_eq!(
        run.run.source.commerce().unwrap().balance().mantissa,
        930_000
    );
    assert_eq!(run.run.tail.commerce().unwrap().balance().mantissa, 160_000);
    let actual = run.run.tail_steps[1].step().commerce().unwrap();
    assert_eq!(actual.charges().len(), 2);
    assert_eq!(
        actual
            .charges()
            .iter()
            .map(|cost| cost.amount.mantissa)
            .sum::<i128>(),
        700_000
    );
    assert!(
        run.run
            .tail_steps
            .iter()
            .all(|step| step.step().commerce().unwrap().credits().is_empty())
    );
    assert_eq!(
        run.run.tail.commerce().unwrap().credited_receipts().count(),
        1
    );
    assert_eq!(run.harvests.len(), 1);
    assert_eq!(run.ingresses[0].state().at(), at(2032));
    assert!(
        run.cash
            .invoices()
            .iter()
            .all(|invoice| invoice.issued_at() == at(2033))
    );
    assert_eq!(run.cash.totals().advances_applied.mantissa, 1_000_000);
    assert_eq!(run.cash.totals().unapplied_advance.mantissa, 0);

    let value = run.evaluate(true).unwrap();
    let original = value.source().terminal_inventory();
    assert_eq!(original.unapplied_advances.len(), 1);
    assert_eq!(original.unapplied_advances[0].unapplied.mantissa, 1_000_000);
    assert!(original.receivables.is_empty());
    assert!(original.unsold_wood.is_empty());
    assert!(original.uninvoiced_deliveries.is_empty());
    let ending = value.tail().operating().terminal_inventory();
    assert!(ending.unapplied_advances.is_empty());
    assert!(ending.unsold_wood.is_empty());
    assert!(ending.uninvoiced_deliveries.is_empty());
    assert!(ending.receivables.is_empty());
    let gross = run.cash.totals().invoiced_gross.mantissa;
    assert_eq!(received(value.source()), 1_000_000);
    assert_eq!(received(value.tail().operating()), gross - 1_000_000);
    assert_eq!(run.cash.totals().actual_cash.mantissa, gross);
    assert_eq!(value.cash_pv().lower.mantissa, gross - 840_000);
    assert_eq!(total(&value), (gross - 340_000, gross - 340_000));
    assert!(value.compliant_total().is_some());
    assert!(
        value
            .source()
            .cash()
            .lines()
            .iter()
            .filter(|line| matches!(line.tag, CashTag::Realized { .. }))
            .all(|line| line.cash.settlement_at == at(2029))
    );
    assert!(
        value
            .tail()
            .operating()
            .cash()
            .lines()
            .iter()
            .filter(|line| matches!(line.tag, CashTag::Realized { .. }))
            .all(|line| line.cash.settlement_at == at(2033))
    );
    // Applying credit creates no receipt, and clears only the supplied advance
    // obligation. Source cash keeps its original actual settlement date.
    assert_eq!(
        run.cash
            .receipts()
            .iter()
            .filter(|receipt| receipt.kind() == CashReceiptKind::Advance)
            .count(),
        1
    );
    assert!(
        !String::from_utf8_lossy(value.tail().operating().p8_bytes())
            .contains("unapplied_advances")
    );
    assert!(String::from_utf8_lossy(value.source().p8_bytes()).contains("unapplied_advances"));
}

#[test]
fn partial_or_unapplied_customer_credit_stays_visible_and_withholds_complete_value() {
    for applied in [0, 400_000] {
        let run = AdvanceRun::new(AdvanceOptions {
            apply: Some(applied),
            ..AdvanceOptions::default()
        });
        let value = run.evaluate(true).unwrap();
        let residual = 1_000_000 - applied;
        assert_eq!(run.cash.totals().advances_applied.mantissa, applied);
        assert_eq!(run.cash.totals().unapplied_advance.mantissa, residual);
        let obligations = &value
            .tail()
            .operating()
            .terminal_inventory()
            .unapplied_advances;
        assert_eq!(obligations.len(), 1);
        assert_eq!(obligations[0].contract, run.terms.contract);
        assert_eq!(obligations[0].unapplied.mantissa, residual);
        assert!(
            value.tail().incomplete().iter().any(|reason| matches!(
                reason,
                IncompleteValue::UnappliedAdvances { contracts: 1 }
            ))
        );
        assert!(value.total().is_none());
        assert!(value.compliant_total().is_none());
        let gross = run.cash.totals().invoiced_gross.mantissa;
        assert_eq!(
            received(value.source()) + received(value.tail().operating()),
            gross + residual
        );
        assert_eq!(value.cash_pv().lower.mantissa, gross + residual - 840_000);
        assert_eq!(run.run.tail.commerce().unwrap().balance().mantissa, 160_000);
        assert!(
            String::from_utf8_lossy(value.tail().operating().p8_bytes())
                .contains("unapplied_advances")
        );
        assert!(
            String::from_utf8_lossy(value.tail().p8_bytes()).contains("UnvaluedAdvanceObligations")
        );
    }
}

#[test]
fn a_new_tail_advance_funds_operations_after_inherited_cash_is_exhausted() {
    let run = AdvanceRun::new(AdvanceOptions {
        source_advance: 105_000,
        tail_advance: 735_000,
        apply: None,
    });
    assert_eq!(
        run.run.source.commerce().unwrap().balance().mantissa,
        35_000
    );
    let first = run.run.tail_steps[0].step().commerce().unwrap();
    assert_eq!(first.closing_balance().mantissa, 0);
    assert!(first.credits().is_empty());
    let financed = run.run.tail_steps[1].step().commerce().unwrap();
    assert_eq!(financed.opening_balance().mantissa, 0);
    assert_eq!(financed.credits().len(), 1);
    assert_eq!(
        financed.credits()[0].receipt.kind(),
        CashReceiptKind::Advance
    );
    assert_eq!(
        financed.credits()[0].receipt.cash().amount.mantissa,
        735_000
    );
    assert_eq!(financed.closing_balance().mantissa, 0);
    assert_eq!(
        run.run.tail.commerce().unwrap().credited_receipts().count(),
        2
    );
    let value = run.evaluate(true).unwrap();
    assert!(value.compliant_total().is_some());
    let gross = run.cash.totals().invoiced_gross.mantissa;
    assert_eq!(received(value.source()), 105_000);
    assert_eq!(received(value.tail().operating()), gross - 105_000);
    let realized: Vec<_> = value
        .tail()
        .operating()
        .cash()
        .lines()
        .iter()
        .filter(|line| matches!(line.tag, CashTag::Realized { .. }))
        .collect();
    assert_eq!(
        realized
            .iter()
            .filter(|line| line.cash.settlement_at == at(2032))
            .map(|line| line.cash.amount.mantissa)
            .sum::<i128>(),
        735_000
    );
    assert_eq!(value.cash_pv().lower.mantissa, gross - 840_000);
}

#[test]
fn an_inherited_advance_contract_cannot_disappear_even_without_source_wood_or_invoices() {
    let run = AdvanceRun::new(AdvanceOptions::default());
    assert!(run.run.base.cash[0].invoices().is_empty());
    assert!(run.run.base.custody.origin_lots().is_empty());
    run.with_requests(|source, tail| {
        let missing = OperatingCashRequest {
            contracts: &[],
            ..tail.clone()
        };
        assert_eq!(
            run.run
                .evaluate_requests(
                    &report_ctl(2033),
                    source,
                    &missing,
                    &run.run.frozen(0, true),
                    false
                )
                .unwrap_err()
                .code()
                .0,
            218
        );
    });
}

#[test]
fn changing_the_original_advance_receipt_is_not_a_valid_tail_extension() {
    let mut run = AdvanceRun::new(AdvanceOptions::default());
    let mut changed = run.final_events.clone();
    let ContractAction::Advance { cash } = &mut changed[0].action else {
        panic!("original advance")
    };
    cash.mantissa += 1;
    run.cash = run.replay(&changed);
    assert_eq!(run.evaluate(false).unwrap_err().code().0, 214);
}

#[test]
fn newly_claimed_advances_at_or_before_h_cannot_backfill_source_cash() {
    for when in [at(2030), at(2031)] {
        let mut run = AdvanceRun::new(AdvanceOptions::default());
        let mut events = run.final_events.clone();
        events.insert(
            1,
            ContractEvent {
                id: occurrence("backfilled-event", 0),
                source_id: occurrence("backfilled-cash", 0),
                at: when,
                available_at: when,
                evidence: proof(),
                action: ContractAction::Advance {
                    cash: run.run.base.market.money(1),
                },
            },
        );
        run.cash = run.replay(&events);
        // The report is internally conserved and retains the entire source
        // prefix, but cannot rewrite the already-closed source cash horizon.
        run.cash
            .check_replay_extension(&run.run.base.cash[0])
            .unwrap();
        assert_eq!(run.evaluate(false).unwrap_err().code().0, 108);
    }
}

#[test]
fn invoice_offsets_cannot_apply_more_credit_than_was_actually_received() {
    let run = AdvanceRun::new(AdvanceOptions::default());
    let mut instructions = run.instructions.clone();
    for instruction in &mut instructions {
        instruction.advance_offset = run.run.base.market.money(0);
    }
    let available = run.options.source_advance + run.options.tail_advance;
    let invoice = run
        .cash
        .invoices()
        .iter()
        .find(|invoice| invoice.invoice() == instructions[0].invoice)
        .unwrap();
    assert!(invoice.gross().mantissa > available);
    instructions[0].advance_offset = run.run.base.market.money(available + 1);
    let error = invoice_deliveries(
        &DeliveryInvoicingRequest {
            custody: &run.run.tail_custody,
            terms: &run.terms,
            outlet: &NodeRef::new("mill").unwrap(),
            outlet_evidence: &proof(),
            prior_events: &run.before_delivery_events,
            invoices: &instructions,
            through: at(2033),
            as_of: at(2033),
        },
        &run.context(),
        DEFAULT_WORK_LIMIT,
    )
    .unwrap_err();
    assert_eq!(error.code().0, 110);
    assert!(
        error
            .detail
            .contains("offset exceeds available advance credit")
    );
}

#[test]
fn duplicate_advance_occurrences_cannot_expand_customer_credit() {
    let run = AdvanceRun::new(AdvanceOptions::default());
    let mut events = run.source_events.clone();
    let mut duplicated = events[0].clone();
    duplicated.id = occurrence("repeated-source", 0);
    events.push(duplicated);
    let error = replay_contract_cash(
        &CashReplayRequest {
            terms: &run.terms,
            events: &events,
            through: at(2031),
            as_of: at(2031),
        },
        &run.context(),
        DEFAULT_WORK_LIMIT,
    )
    .unwrap_err();
    assert_eq!(error.code().0, 218);
}
