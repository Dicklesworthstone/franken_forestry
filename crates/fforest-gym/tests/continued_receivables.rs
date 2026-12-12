#[path = "fixtures/continued_episode.rs"]
mod continued_fixture;
#[path = "../examples/episode_cash/fixture.rs"]
mod fixture;
#[path = "../examples/episode_cash/guarded.rs"]
mod guarded_fixture;
#[path = "fixtures/receivable_episode.rs"]
mod receivable_fixture;

use continued_fixture::{report_ctl, total};
use fforest_core::{
    money::{
        DatedCash,
        discount::discount,
        wide::{DEFAULT_WORK_LIMIT, WorkBudget},
    },
    units::Ratio,
};
use fforest_gym::score::{discounted_enclosure, episode::*, terminal::*};
use fforest_market::{
    contracts::{ContractAction, ContractEvent, ContractEvidence},
    value::dcf::CashTag,
};
use fixture::{at, id};
use receivable_fixture::{ReceivableOptions, ReceivableRun, occurrence};

fn received(report: &OperatingCashReport) -> i128 {
    report
        .cash()
        .lines()
        .iter()
        .filter(|line| matches!(line.tag, CashTag::Realized { .. }))
        .map(|line| line.cash.amount.mantissa)
        .sum()
}
fn gross(run: &ReceivableRun) -> i128 {
    run.later
        .iter()
        .flat_map(|cash| cash.invoices())
        .map(|invoice| invoice.gross().mantissa)
        .sum()
}

#[test]
fn actual_late_payment_closes_inherited_receivables_and_produces_a_complete_total() {
    let run = ReceivableRun::new(ReceivableOptions::default());
    let value = run.evaluate(true).unwrap();
    assert_eq!(
        value.source().terminal_inventory().receivables.len(),
        run.terms.len()
    );
    assert_eq!(received(value.source()), 0);
    assert_eq!(received(value.tail().operating()), gross(&run));
    assert!(
        value
            .tail()
            .operating()
            .terminal_inventory()
            .receivables
            .is_empty()
    );
    assert_eq!(value.cash_pv().lower.mantissa, gross(&run) - 840_000);
    assert_eq!(
        total(&value),
        (gross(&run) - 340_000, gross(&run) - 340_000)
    );
    assert!(value.compliant_total().is_some());
    assert!(run.terms.iter().all(|terms| terms.valid_until < at(2032)));
}

#[test]
fn installments_with_shared_documentary_evidence_are_distinct_once_only_occurrences() {
    let run = ReceivableRun::new(ReceivableOptions {
        source_half: true,
        ..ReceivableOptions::default()
    });
    let value = run.evaluate(true).unwrap();
    let paid_before: i128 = run
        .run
        .base
        .cash
        .iter()
        .flat_map(|cash| cash.receipts())
        .map(|receipt| receipt.cash().amount.mantissa)
        .sum();
    assert!(paid_before > 0);
    assert_eq!(received(value.source()), paid_before);
    assert_eq!(
        received(value.tail().operating()),
        gross(&run) - paid_before
    );
    assert_eq!(
        value
            .tail()
            .operating()
            .cash()
            .lines()
            .iter()
            .filter(|line| matches!(line.tag, CashTag::Realized { .. }))
            .count(),
        run.terms.len()
    );
    assert!(
        run.later
            .iter()
            .flat_map(|cash| cash.receipts())
            .all(|receipt| receipt.evidence().source.digest == id(250))
    );
    assert_eq!(value.cash_pv().lower.mantissa, gross(&run) - 840_000);
    assert!(value.compliant_total().is_some());
}

#[test]
fn later_receipts_fund_actual_tail_carry_after_opening_cash_is_exhausted() {
    let run = ReceivableRun::new(ReceivableOptions {
        commerce: true,
        ..ReceivableOptions::default()
    });
    assert_eq!(
        run.run.source.commerce().unwrap().balance().mantissa,
        35_000
    );
    assert!(
        run.run.tail_steps[0]
            .step()
            .commerce()
            .unwrap()
            .credits()
            .is_empty()
    );
    assert_eq!(
        run.run.tail_steps[1]
            .step()
            .commerce()
            .unwrap()
            .credits()
            .len(),
        run.terms.len()
    );
    let value = run.evaluate(true).unwrap();
    let balance = run.run.tail.commerce().unwrap().balance().mantissa;
    assert_eq!(balance, gross(&run) - 35_000);
    assert_eq!(value.cash_pv().lower.mantissa, balance - 805_000);
    assert_eq!(received(value.tail().operating()), gross(&run));
    assert!(value.compliant_total().is_some());
}

#[test]
fn at_h_prefix_payments_can_fund_the_tail_without_reappearing_in_delta_cash() {
    let run = ReceivableRun::new(ReceivableOptions {
        source_half: true,
        source_at_h: true,
        commerce: true,
        ..ReceivableOptions::default()
    });
    assert_eq!(
        run.run.tail_steps[0]
            .step()
            .commerce()
            .unwrap()
            .credits()
            .len(),
        run.terms.len()
    );
    assert!(
        run.run.tail_steps[0]
            .step()
            .commerce()
            .unwrap()
            .credits()
            .iter()
            .all(|credit| credit.receipt.cash().settlement_at == at(2031))
    );
    assert_eq!(
        run.run.tail_steps[1]
            .step()
            .commerce()
            .unwrap()
            .credits()
            .len(),
        run.terms.len()
    );
    let value = run.evaluate(true).unwrap();
    assert_eq!(
        received(value.source()) + received(value.tail().operating()),
        gross(&run)
    );
    assert_eq!(
        value.cash_pv().lower.mantissa,
        run.run.tail.commerce().unwrap().balance().mantissa - 805_000
    );
    assert!(
        value
            .tail()
            .operating()
            .cash()
            .lines()
            .iter()
            .filter(|line| matches!(line.tag, CashTag::Realized { .. }))
            .all(|line| line.cash.settlement_at > at(2031))
    );
}

#[test]
fn final_unpaid_principal_and_holdback_stay_visible_and_withhold_total() {
    let run = ReceivableRun::new(ReceivableOptions {
        final_half: true,
        holdback: Ratio::new(1, 5).unwrap(),
        pay_holdback: false,
        ..ReceivableOptions::default()
    });
    let value = run.evaluate(true).unwrap();
    assert!(value.requirements().unwrap().is_compliant());
    assert!(value.total().is_none());
    assert!(value.compliant_total().is_none());
    let receivables = &value.tail().operating().terminal_inventory().receivables;
    assert_eq!(receivables.len(), run.terms.len());
    assert!(
        receivables
            .iter()
            .all(|balance| balance.open_principal.mantissa > 0 && balance.held.mantissa > 0)
    );
    assert!(
        value
            .tail()
            .incomplete()
            .iter()
            .any(|reason| matches!(reason, IncompleteValue::Receivables { .. }))
    );
    assert!(received(value.tail().operating()) > 0);
}

#[test]
fn unchanged_unpaid_replays_at_final_time_preserve_assets_without_inventing_cash() {
    let run = ReceivableRun::new(ReceivableOptions {
        no_future_payment: true,
        ..ReceivableOptions::default()
    });
    let value = run.evaluate(false).unwrap();
    assert_eq!(received(value.source()), 0);
    assert_eq!(received(value.tail().operating()), 0);
    assert_eq!(
        value
            .tail()
            .operating()
            .terminal_inventory()
            .receivables
            .len(),
        run.terms.len()
    );
    assert_eq!(value.cash_pv().lower.mantissa, -840_000);
    assert!(value.total().is_none());
}

#[test]
fn omitting_an_outstanding_source_contract_cannot_erase_its_receivable() {
    let run = ReceivableRun::new(ReceivableOptions::default());
    let frozen = run.run.frozen(0, true);
    assert!(run.terms.len() >= 2);
    run.with_requests(|source, tail| {
        let missing = OperatingCashRequest {
            contracts: &tail.contracts[1..],
            ..tail.clone()
        };
        assert_eq!(
            run.run
                .evaluate_requests(&report_ctl(2033), source, &missing, &frozen, false)
                .unwrap_err()
                .code()
                .0,
            218
        );
    });
}

#[test]
fn changed_contract_terms_or_missing_original_payment_prefix_are_refused() {
    for change_terms in [false, true] {
        let mut run = ReceivableRun::new(ReceivableOptions {
            source_half: true,
            ..ReceivableOptions::default()
        });
        let mut terms = run.terms[0].clone();
        let mut events = run.later_events[0].clone();
        if change_terms {
            terms.payment.net_days += 1;
        } else {
            events.remove(run.source_events[0].len() - 1);
        }
        run.later[0] = run.replay(&terms, &events, at(2033));
        assert_eq!(run.evaluate(false).unwrap_err().code().0, 214);
    }
}

#[test]
fn inherited_contracts_require_linked_invoices_and_retain_new_advance_obligations() {
    for advance in [false, true] {
        let mut run = ReceivableRun::new(ReceivableOptions::default());
        let mut events = run.later_events[0].clone();
        let action = if advance {
            ContractAction::Advance {
                cash: run.run.base.market.money(1),
            }
        } else {
            let mut action = run.source_events[0][0].action.clone();
            let ContractAction::IssueInvoice { invoice, .. } = &mut action else {
                panic!("actual generated invoice")
            };
            *invoice = occurrence(0, "unlinked-invoice");
            action
        };
        events.push(ContractEvent {
            id: occurrence(0, "unlinked-event"),
            source_id: occurrence(0, "unlinked-source"),
            at: at(2032),
            available_at: at(2032),
            evidence: ContractEvidence {
                source: fforest_core::ids::EvidenceRef { digest: id(249) },
                class: fforest_core::units::EvidenceClass::Assumed,
            },
            action,
        });
        run.later[0] = run.replay(&run.terms[0], &events, at(2033));
        if advance {
            let value = run.evaluate(false).unwrap();
            assert!(value.total().is_none());
            let obligations = &value
                .tail()
                .operating()
                .terminal_inventory()
                .unapplied_advances;
            assert_eq!(obligations.len(), 1);
            assert_eq!(obligations[0].unapplied.mantissa, 1);
            assert_eq!(received(value.tail().operating()), gross(&run) + 1);
            assert!(value.tail().incomplete().iter().any(|reason| matches!(
                reason,
                IncompleteValue::UnappliedAdvances { contracts: 1 }
            )));
        } else {
            assert_eq!(run.evaluate(false).unwrap_err().code().0, 214);
        }
    }
}

#[test]
fn newly_added_h_or_earlier_payments_cannot_be_backfilled_as_tail_revenue() {
    for when in [at(2030), at(2031)] {
        let run = ReceivableRun::new(ReceivableOptions {
            future_at: when,
            ..ReceivableOptions::default()
        });
        assert_eq!(run.evaluate(false).unwrap_err().code().0, 108);
    }
}

#[test]
fn inherited_invoice_custody_admission_cannot_be_replaced_by_a_similar_report() {
    let run = ReceivableRun::new(ReceivableOptions::default());
    let foreign = ReceivableRun::new(ReceivableOptions {
        holdback: Ratio::new(1, 5).unwrap(),
        ..ReceivableOptions::default()
    });
    let frozen = run.run.frozen(0, true);
    assert_ne!(
        run.run.base.invoicing[0].digest(),
        foreign.run.base.invoicing[0].digest()
    );
    run.with_requests(|source, tail| {
        let changed: Vec<_> = tail
            .contracts
            .iter()
            .enumerate()
            .map(|(index, contract)| EpisodeContract {
                invoicing: if index == 0 {
                    &foreign.run.base.invoicing[0]
                } else {
                    contract.invoicing
                },
                cash: contract.cash,
            })
            .collect();
        let tail = OperatingCashRequest {
            contracts: &changed,
            ..tail.clone()
        };
        assert_eq!(
            run.run
                .evaluate_requests(&report_ctl(2033), source, &tail, &frozen, false)
                .unwrap_err()
                .code()
                .0,
            218
        );
    });
}

#[test]
fn a_realized_payment_occurrence_cannot_be_reused_across_source_and_tail_contracts() {
    let mut run = ReceivableRun::new(ReceivableOptions::default());
    assert!(run.terms.len() >= 2);
    let mut prefix = run.source_events[0].clone();
    let mut paid = run.later_events[0].last().unwrap().clone();
    paid.at = at(2031);
    paid.available_at = at(2031);
    let reused = paid.source_id;
    prefix.push(paid);
    run.run.base.cash[0] = run.replay(&run.terms[0], &prefix, at(2031));
    assert!(
        run.run.base.cash[0]
            .invoices()
            .iter()
            .all(|invoice| invoice.open_principal().mantissa == 0)
    );
    let mut events = run.later_events[1].clone();
    events.last_mut().unwrap().source_id = reused;
    run.later[1] = run.replay(&run.terms[1], &events, at(2033));
    let frozen = run.run.frozen(0, true);
    run.with_requests(|source, tail| {
        // The now-closed first source contract needs no final extension.
        let tail = OperatingCashRequest {
            contracts: &tail.contracts[1..],
            ..tail.clone()
        };
        assert_eq!(
            run.run
                .evaluate_requests(&report_ctl(2033), source, &tail, &frozen, false)
                .unwrap_err()
                .code()
                .0,
            218
        );
    });
}

#[test]
fn inherited_settlement_is_discounted_at_its_actual_date_from_the_original_opening() {
    let run = ReceivableRun::new(ReceivableOptions {
        source_half: true,
        source_at_h: true,
        rate: Ratio::new(1, 20).unwrap(),
        ..ReceivableOptions::default()
    });
    let value = run.evaluate(false).unwrap();
    let mut flows: Vec<DatedCash> = run
        .later
        .iter()
        .flat_map(|cash| cash.cashflows())
        .cloned()
        .collect();
    flows.extend(
        [
            // The supplied source policy cuts and plants in its first
            // decision; both expenses are paid in 2029, before closing carry.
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

#[test]
fn paired_actual_continuations_use_receivable_deltas_and_withhold_unpaid_contrasts() {
    let run = ReceivableRun::new(ReceivableOptions {
        source_half: true,
        ..ReceivableOptions::default()
    });
    let unpaid = ReceivableRun::new(ReceivableOptions {
        source_half: true,
        final_half: true,
        ..ReceivableOptions::default()
    });
    let frozen = run.run.frozen(0, true);
    let source_history: Vec<_> = run.run.source_steps.iter().collect();
    let tail_history: Vec<_> = run.run.tail_steps.iter().collect();
    let history = ContinuedRequirementHistory {
        continuation: &run.run.requirements,
        source: &source_history,
        tail: &tail_history,
    };
    run.with_requests(|source, tail| {
        let same = evaluate_guarded_paired_continued_episode_value(
            &report_ctl(2033),
            source,
            tail,
            source,
            tail,
            &frozen,
            history,
            history,
            &run.run.base.market.bases,
            &run.run.base.market.currencies,
            &run.run.base.market.units,
            DEFAULT_WORK_LIMIT,
        )
        .unwrap();
        assert_eq!(same.contrast().unwrap().enclosure().lower.mantissa, 0);
        assert_eq!(same.contrast().unwrap().enclosure().upper.mantissa, 0);
        assert!(same.compliant_contrast().is_some());
        unpaid.with_requests(|other_source, other_tail| {
            let value = evaluate_paired_continued_episode_value(
                &report_ctl(2033),
                source,
                tail,
                other_source,
                other_tail,
                &frozen,
                &run.run.base.market.bases,
                &run.run.base.market.currencies,
                &run.run.base.market.units,
                DEFAULT_WORK_LIMIT,
            )
            .unwrap();
            assert!(value.candidate().total().is_some());
            assert!(value.comparator().total().is_none());
            assert!(value.contrast().is_none());
        });
    });
}

#[test]
fn extension_provenance_replays_canonically_and_shares_the_whole_join_budget() {
    let run = ReceivableRun::new(ReceivableOptions {
        source_half: true,
        ..ReceivableOptions::default()
    });
    let frozen = run.run.frozen(0, true);
    let expected = run.evaluate(false).unwrap();
    run.with_requests(|source, tail| {
        let replayed = replay_continued_episode_value(
            &report_ctl(2033),
            expected.p8_bytes(),
            source,
            tail,
            &frozen,
            &run.run.base.market.bases,
            &run.run.base.market.currencies,
            &run.run.base.market.units,
            DEFAULT_WORK_LIMIT,
        )
        .unwrap();
        assert_eq!(replayed.digest(), expected.digest());
        let mut limited = report_ctl(2033);
        limited.budget.solver_iters -= expected.remaining_budget().solver_iters + 1;
        assert_eq!(
            run.run
                .evaluate_requests(&limited, source, tail, &frozen, false)
                .unwrap_err()
                .code()
                .0,
            624
        );
    });
}
