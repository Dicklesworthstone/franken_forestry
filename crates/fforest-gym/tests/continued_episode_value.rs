#[path = "fixtures/continued_episode.rs"]
mod continued_fixture;
#[path = "../examples/episode_cash/fixture.rs"]
mod fixture;
#[path = "../examples/episode_cash/guarded.rs"]
mod guarded_fixture;

use continued_fixture::{ContinuedRun, Options, report_ctl, total};
use fforest_core::{
    kernelctl::{CancelProbe, KernelCtl},
    money::{
        DatedCash,
        discount::discount,
        wide::{DEFAULT_WORK_LIMIT, WorkBudget},
    },
    units::Ratio,
};
use fforest_gym::{
    env::PlantByStatus,
    score::{discounted_enclosure, episode::*, terminal::*},
};
use fixture::{at, id};
use std::cell::Cell;

#[test]
fn actual_tail_reaches_supported_state_without_using_an_unsupported_handoff_mark() {
    let run = ContinuedRun::new(Options::default());
    let frozen = run.frozen(33, true);
    run.with_requests(|source, _| {
        let at_h = evaluate_episode_value(
            &report_ctl(2031),
            source,
            &frozen,
            &run.base.market.bases,
            &run.base.market.currencies,
            &run.base.market.units,
            DEFAULT_WORK_LIMIT,
        )
        .unwrap();
        assert!(at_h.total().is_none());
        assert!(
            at_h.incomplete()
                .iter()
                .any(|reason| matches!(reason, IncompleteValue::Continuation { .. }))
        );
    });
    let value = run.evaluate(&frozen, true).unwrap();
    assert_eq!(run.source.boundary().at, at(2031));
    assert_eq!(run.tail.boundary().at, at(2033));
    assert_eq!(run.source.stands()[0].rotation_age_y, 32);
    assert_eq!(run.tail.stands()[0].rotation_age_y, 34);
    assert_eq!(total(&value), (360_000, 360_000));
    assert!(value.compliant_total().is_some());
    assert_eq!(
        value.source().terminal_inventory().forest.0,
        run.source.slab().digest().0
    );
}

#[test]
fn inherited_tail_cannot_be_scored_as_an_unjoined_fresh_episode() {
    let run = ContinuedRun::new(Options::default());
    let frozen = run.frozen(0, true);
    run.with_requests(|_, tail| {
        let error = evaluate_operating_cash(
            &report_ctl(2033),
            tail,
            &run.base.market.bases,
            &run.base.market.currencies,
            &run.base.market.units,
            DEFAULT_WORK_LIMIT,
        )
        .unwrap_err();
        assert_eq!(error.code().0, 612);
        let error = evaluate_episode_value(
            &report_ctl(2033),
            tail,
            &frozen,
            &run.base.market.bases,
            &run.base.market.currencies,
            &run.base.market.units,
            DEFAULT_WORK_LIMIT,
        )
        .unwrap_err();
        assert_eq!(error.code().0, 612);
        let mut changed_endpoint = tail.endpoint.clone();
        changed_endpoint.rate.valuation_at = at(2031);
        let rebased = OperatingCashRequest {
            endpoint: &changed_endpoint,
            ..tail.clone()
        };
        assert_eq!(
            evaluate_operating_cash(
                &report_ctl(2033),
                &rebased,
                &run.base.market.bases,
                &run.base.market.currencies,
                &run.base.market.units,
                DEFAULT_WORK_LIMIT
            )
            .unwrap_err()
            .code()
            .0,
            612
        );
    });
}

#[test]
fn original_dates_and_rate_are_used_before_one_final_outward_rounding() {
    let run = ContinuedRun::new(Options {
        rate: Ratio::new(1, 20).unwrap(),
        ..Options::default()
    });
    let frozen = run.frozen(0, true);
    let report = run.evaluate(&frozen, false).unwrap();
    assert_eq!(report.coordinate().valuation_at, at(2029));
    let cash: Vec<_> = [
        (2030, -35_000),
        (2031, -35_000),
        (2032, -35_000),
        (2033, 465_000),
    ]
    .into_iter()
    .map(|(year, amount)| DatedCash {
        amount: run.base.market.money(amount),
        settlement_at: at(year),
    })
    .collect();
    let expected = discount(
        &cash,
        &run.base.endpoint.rate,
        &run.base.market.bases,
        &run.base.market.currencies,
        Some(&run.base.endpoint.rounding),
        DEFAULT_WORK_LIMIT,
    )
    .unwrap();
    let mut work = WorkBudget::new(DEFAULT_WORK_LIMIT).unwrap();
    let expected = discounted_enclosure(
        &expected,
        &run.base.market.bases,
        &run.base.market.currencies,
        &mut work,
    )
    .unwrap();
    assert_eq!(report.total().unwrap().enclosure(), &expected);
    assert!(report.compliant_total().is_none());
}

#[test]
fn actual_tail_planting_replaces_the_source_provision_once_and_resolves_the_same_duty() {
    let run = ContinuedRun::new(Options {
        cut: true,
        tail_plant: true,
        ..Options::default()
    });
    let frozen = run.frozen(0, true);
    run.with_requests(|source, _| {
        let initial = evaluate_episode_value(
            &report_ctl(2031),
            source,
            &frozen,
            &run.base.market.bases,
            &run.base.market.currencies,
            &run.base.market.units,
            DEFAULT_WORK_LIMIT,
        )
        .unwrap();
        assert_eq!(initial.provisions().len(), 1);
        assert_eq!(initial.provisions()[0].amount.mantissa, 200_000);
    });
    let report = run.evaluate(&frozen, true).unwrap();
    let source_cash = report.source().operating_enclosure().lower.mantissa;
    assert_eq!(
        report
            .tail()
            .operating()
            .operating_enclosure()
            .lower
            .mantissa,
        -370_000
    );
    assert!(report.tail().provisions().is_empty());
    assert_eq!(
        total(&report),
        (source_cash + 130_000, source_cash + 130_000)
    );
    let requirements = report.requirements().unwrap();
    assert!(!requirements.source().is_compliant());
    assert!(requirements.tail().is_compliant());
    assert_eq!(
        requirements.resolved_source_obligations(),
        &[run.source.obligations()[0].id]
    );
    assert!(requirements.unresolved_source_findings().is_empty());
    assert!(report.compliant_total().is_some());
    assert!(
        matches!(run.tail.obligations()[0].status, PlantByStatus::Satisfied { at: planted, .. } if planted == at(2031))
    );
}

#[test]
fn an_unfulfilled_inherited_duty_still_blocks_qualification_after_a_priced_tail() {
    let run = ContinuedRun::new(Options {
        cut: true,
        end_year: 2032,
        ..Options::default()
    });
    let report = run.evaluate(&run.frozen(0, true), true).unwrap();
    assert!(report.total().is_some());
    assert_eq!(report.tail().provisions().len(), 1);
    assert_eq!(
        report.tail().provisions()[0].obligations,
        vec![run.source.obligations()[0].id]
    );
    assert_eq!(report.tail().provisions()[0].amount.mantissa, 200_000);
    assert!(
        report
            .requirements()
            .unwrap()
            .resolved_source_obligations()
            .is_empty()
    );
    assert_eq!(
        report
            .requirements()
            .unwrap()
            .unresolved_source_findings()
            .len(),
        1
    );
    assert!(report.compliant_total().is_none());
}

#[test]
fn planting_paid_in_the_source_is_not_recharged_by_the_tail() {
    let run = ContinuedRun::new(Options {
        cut: true,
        source_plant: true,
        ..Options::default()
    });
    let report = run.evaluate(&run.frozen(0, true), true).unwrap();
    assert!(report.tail().provisions().is_empty());
    assert!(report.tail().obligations().iter().all(|d| !d.outstanding));
    assert_eq!(
        report
            .tail()
            .operating()
            .operating_enclosure()
            .lower
            .mantissa,
        -70_000
    );
    let source_cash = report.source().operating_enclosure().lower.mantissa;
    assert_eq!(
        total(&report),
        (source_cash + 430_000, source_cash + 430_000)
    );
    assert!(report.compliant_total().is_some());
}

#[test]
fn real_payments_at_h_fund_h_dated_planting_without_becoming_revenue_twice() {
    let run = ContinuedRun::new(Options {
        cut: true,
        tail_plant: true,
        commerce: true,
        payment_at_handoff: true,
        opening_cash: 570_000,
        plant_by_days: 730,
        ..Options::default()
    });
    assert_eq!(run.source.commerce().unwrap().balance().mantissa, 0);
    assert!(
        run.source
            .commerce()
            .unwrap()
            .credited_receipts()
            .next()
            .is_none()
    );
    let first = run.tail_steps[0].step().commerce().unwrap();
    assert!(!first.credits().is_empty());
    assert!(
        first
            .credits()
            .iter()
            .all(|credit| credit.receipt.cash().settlement_at == at(2031))
    );
    assert_eq!(run.source.obligations()[0].due_at, at(2031));
    let report = run.evaluate(&run.frozen(0, true), true).unwrap();
    assert!(
        report
            .tail()
            .operating()
            .cash()
            .lines()
            .iter()
            .all(|line| line.cash.amount.mantissa <= 0)
    );
    let net = run.tail.commerce().unwrap().balance().mantissa - run.options.opening_cash;
    assert_eq!(report.cash_pv().lower.mantissa, net);
    assert_eq!(report.cash_pv().upper.mantissa, net);
    assert_eq!(total(&report), (net + 500_000, net + 500_000));
    assert!(report.tail().provisions().is_empty());
    assert!(report.compliant_total().is_some());
}

#[test]
fn earlier_credited_payments_remain_once_only_across_the_fork() {
    let run = ContinuedRun::new(Options {
        cut: true,
        tail_plant: true,
        commerce: true,
        credit_before_handoff: true,
        opening_cash: 570_000,
        ..Options::default()
    });
    let inherited = run.source.commerce().unwrap().credited_receipts().count();
    assert!(inherited > 0);
    assert_eq!(
        run.tail.continuation().unwrap().inherited_credits().len(),
        inherited
    );
    assert!(
        run.tail_steps[0]
            .step()
            .commerce()
            .unwrap()
            .credits()
            .is_empty()
    );
    assert_eq!(
        run.tail.commerce().unwrap().credited_receipts().count(),
        inherited
    );
    let report = run.evaluate(&run.frozen(0, true), true).unwrap();
    assert_eq!(
        report.cash_pv().lower.mantissa,
        run.tail.commerce().unwrap().balance().mantissa - run.options.opening_cash
    );
    assert!(report.compliant_total().is_some());
}

#[test]
fn inherited_funding_cannot_be_detached_from_the_checked_source_payments() {
    let run = ContinuedRun::new(Options {
        cut: true,
        tail_plant: true,
        commerce: true,
        credit_before_handoff: true,
        ..Options::default()
    });
    let frozen = run.frozen(0, true);
    run.with_requests(|source, tail| {
        let missing = OperatingCashRequest {
            contracts: &[],
            ..source.clone()
        };
        assert_eq!(
            run.evaluate_requests(&report_ctl(2033), &missing, tail, &frozen, false)
                .unwrap_err()
                .code()
                .0,
            218
        );
    });
}

#[test]
fn inherited_reservations_clear_only_when_actual_tail_time_expires_them() {
    let run = ContinuedRun::new(Options {
        commerce: true,
        reservation_end: Some(2032),
        ..Options::default()
    });
    let frozen = run.frozen(0, true);
    assert_eq!(
        run.source.commerce().unwrap().pending_reservations().len(),
        1
    );
    assert!(
        run.tail
            .commerce()
            .unwrap()
            .pending_reservations()
            .is_empty()
    );
    run.with_requests(|source, _| {
        let initial = evaluate_episode_value(
            &report_ctl(2031),
            source,
            &frozen,
            &run.base.market.bases,
            &run.base.market.currencies,
            &run.base.market.units,
            DEFAULT_WORK_LIMIT,
        )
        .unwrap();
        assert!(initial.total().is_none());
        assert!(initial.incomplete().iter().any(|reason| matches!(
            reason,
            IncompleteValue::PendingReservations { reservations: 1 }
        )));
    });
    let report = run.evaluate(&frozen, true).unwrap();
    assert_eq!(total(&report), (360_000, 360_000));
    assert!(report.compliant_total().is_some());
}

#[test]
fn unexpired_final_reservations_keep_the_continued_value_incomplete() {
    let run = ContinuedRun::new(Options {
        commerce: true,
        reservation_end: Some(2034),
        ..Options::default()
    });
    let report = run.evaluate(&run.frozen(0, true), true).unwrap();
    assert_eq!(run.tail.commerce().unwrap().pending_reservations().len(), 1);
    assert!(report.total().is_none());
    assert!(report.compliant_total().is_none());
    assert!(report.tail().incomplete().iter().any(|reason| matches!(
        reason,
        IncompleteValue::PendingReservations { reservations: 1 }
    )));
    assert_eq!(report.cash_pv().lower.mantissa, -140_000);
}

#[test]
fn finite_execution_without_final_continuation_proof_never_becomes_a_total() {
    let run = ContinuedRun::new(Options::default());
    let report = run.evaluate(&run.frozen(0, false), true).unwrap();
    assert!(report.requirements().unwrap().is_compliant());
    assert!(report.total().is_none());
    assert!(report.compliant_total().is_none());
    assert_eq!(report.cash_pv().lower.mantissa, -140_000);
    assert_eq!(report.cash_pv().upper.mantissa, -140_000);
}

#[test]
fn inherited_working_assets_cannot_be_dropped_into_an_empty_tail() {
    let run = ContinuedRun::new(Options {
        cut: true,
        tail_plant: true,
        settled: false,
        ..Options::default()
    });
    assert!(!run.base.custody.active_lots().is_empty());
    assert_eq!(
        run.evaluate(&run.frozen(0, true), false)
            .unwrap_err()
            .code()
            .0,
        218
    );
}

#[test]
fn a_tail_from_a_different_source_cannot_supply_the_handoff() {
    let run = ContinuedRun::new(Options::default());
    let foreign = ContinuedRun::new(Options {
        source_id: 190,
        ..Options::default()
    });
    assert_eq!(run.source.slab().digest(), foreign.source.slab().digest());
    assert_ne!(run.source.binding(), foreign.source.binding());
    let frozen = run.frozen(0, true);
    run.with_requests(|source, _| {
        foreign.with_requests(|_, tail| {
            assert_eq!(
                run.evaluate_requests(&report_ctl(2033), source, tail, &frozen, false)
                    .unwrap_err()
                    .code()
                    .0,
                218
            );
        })
    });
}

#[test]
fn horizon_model_or_random_stream_substitution_refuses_even_if_the_forest_matches() {
    for options in [
        Options {
            tail_seed: 43,
            ..Options::default()
        },
        Options {
            tail_growth: id(190),
            ..Options::default()
        },
    ] {
        let run = ContinuedRun::new(options);
        assert_eq!(
            run.evaluate(&run.frozen(0, true), false)
                .unwrap_err()
                .code()
                .0,
            218
        );
    }
}

#[test]
fn cash_histories_must_cover_both_complete_physical_segments() {
    let run = ContinuedRun::new(Options::default());
    let frozen = run.frozen(0, true);
    run.with_requests(|source, tail| {
        let reversed: Vec<_> = source.steps.iter().copied().rev().collect();
        let changed = OperatingCashRequest {
            steps: &reversed,
            ..source.clone()
        };
        assert!(matches!(
            run.evaluate_requests(&report_ctl(2033), &changed, tail, &frozen, false)
                .unwrap_err()
                .code()
                .0,
            108 | 612
        ));
        let changed = OperatingCashRequest {
            steps: &tail.steps[..1],
            ..tail.clone()
        };
        assert_eq!(
            run.evaluate_requests(&report_ctl(2033), source, &changed, &frozen, false)
                .unwrap_err()
                .code()
                .0,
            612
        );
    });
}

#[test]
fn guarded_qualification_cannot_borrow_omitted_or_foreign_history() {
    let run = ContinuedRun::new(Options::default());
    let foreign = ContinuedRun::new(Options {
        source_id: 190,
        ..Options::default()
    });
    let frozen = run.frozen(0, true);
    let source_history: Vec<_> = run.source_steps.iter().collect();
    let tail_history: Vec<_> = run.tail_steps.iter().collect();
    run.with_requests(|source, tail| {
        for (continuation, source_history, expected) in [
            (&run.requirements, &[][..], 612),
            (&foreign.requirements, source_history.as_slice(), 218),
        ] {
            let error = evaluate_guarded_continued_episode_value(
                &report_ctl(2033),
                source,
                tail,
                &frozen,
                ContinuedRequirementHistory {
                    continuation,
                    source: source_history,
                    tail: &tail_history,
                },
                &run.base.market.bases,
                &run.base.market.currencies,
                &run.base.market.units,
                DEFAULT_WORK_LIMIT,
            )
            .unwrap_err();
            assert_eq!(error.code().0, expected);
        }
    });
}

#[test]
fn cumulative_source_contracts_cannot_be_counted_again_in_the_tail() {
    let run = ContinuedRun::new(Options {
        cut: true,
        tail_plant: true,
        ..Options::default()
    });
    let frozen = run.frozen(0, true);
    run.with_requests(|source, tail| {
        assert!(!source.contracts.is_empty());
        let changed = OperatingCashRequest {
            contracts: source.contracts,
            ..tail.clone()
        };
        assert_eq!(
            run.evaluate_requests(&report_ctl(2033), source, &changed, &frozen, false)
                .unwrap_err()
                .code()
                .0,
            218
        );
    });
}

#[test]
fn canonical_replay_binds_raw_and_guarded_continued_results() {
    let run = ContinuedRun::new(Options {
        cut: true,
        tail_plant: true,
        ..Options::default()
    });
    let frozen = run.frozen(0, true);
    let plain = run.evaluate(&frozen, false).unwrap();
    let guarded = run.evaluate(&frozen, true).unwrap();
    assert_ne!(plain.digest(), guarded.digest());
    let source_history: Vec<_> = run.source_steps.iter().collect();
    let tail_history: Vec<_> = run.tail_steps.iter().collect();
    run.with_requests(|source, tail| {
        let replay = replay_continued_episode_value(
            &report_ctl(2033),
            plain.p8_bytes(),
            source,
            tail,
            &frozen,
            &run.base.market.bases,
            &run.base.market.currencies,
            &run.base.market.units,
            DEFAULT_WORK_LIMIT,
        )
        .unwrap();
        assert_eq!(replay.digest(), plain.digest());
        let replay = replay_guarded_continued_episode_value(
            &report_ctl(2033),
            guarded.p8_bytes(),
            source,
            tail,
            &frozen,
            ContinuedRequirementHistory {
                continuation: &run.requirements,
                source: &source_history,
                tail: &tail_history,
            },
            &run.base.market.bases,
            &run.base.market.currencies,
            &run.base.market.units,
            DEFAULT_WORK_LIMIT,
        )
        .unwrap();
        assert_eq!(replay.digest(), guarded.digest());
        assert!(replay.compliant_total().is_some());
        let mut changed = plain.p8_bytes().to_vec();
        changed.push(b' ');
        assert_eq!(
            replay_continued_episode_value(
                &report_ctl(2033),
                &changed,
                source,
                tail,
                &frozen,
                &run.base.market.bases,
                &run.base.market.currencies,
                &run.base.market.units,
                DEFAULT_WORK_LIMIT
            )
            .unwrap_err()
            .code()
            .0,
            218
        );
    });
}

#[test]
fn source_tail_audits_and_final_join_consume_one_remaining_budget() {
    let run = ContinuedRun::new(Options::default());
    let frozen = run.frozen(0, true);
    for guarded in [false, true] {
        let full = run.evaluate(&frozen, guarded).unwrap();
        let mut limited = report_ctl(2033);
        let used = limited.budget.solver_iters - full.remaining_budget().solver_iters;
        assert!(used > 0);
        limited.budget.solver_iters = used - 1;
        run.with_requests(|source, tail| {
            assert_eq!(
                run.evaluate_requests(&limited, source, tail, &frozen, guarded)
                    .unwrap_err()
                    .code()
                    .0,
                624
            );
        });
    }
}

struct StopAt {
    calls: Cell<usize>,
    at: usize,
}
impl CancelProbe for StopAt {
    fn requested(&self) -> bool {
        let next = self.calls.get() + 1;
        self.calls.set(next);
        next >= self.at
    }
}

#[test]
fn final_publication_cancellation_returns_no_value_and_mutates_neither_episode() {
    let run = ContinuedRun::new(Options {
        commerce: true,
        ..Options::default()
    });
    let frozen = run.frozen(0, true);
    let source_before = (
        run.source.trace_root(),
        run.source.commerce().unwrap().digest(),
    );
    let tail_before = (run.tail.trace_root(), run.tail.commerce().unwrap().digest());
    let counter = StopAt {
        calls: Cell::new(0),
        at: usize::MAX,
    };
    let measuring = KernelCtl {
        cancel: &counter,
        ..report_ctl(2033)
    };
    run.with_requests(|source, tail| {
        run.evaluate_requests(&measuring, source, tail, &frozen, true)
            .unwrap();
    });
    let cancel = StopAt {
        calls: Cell::new(0),
        at: counter.calls.get(),
    };
    let stopped = KernelCtl {
        cancel: &cancel,
        ..report_ctl(2033)
    };
    run.with_requests(|source, tail| {
        assert_eq!(
            run.evaluate_requests(&stopped, source, tail, &frozen, true)
                .unwrap_err()
                .code()
                .0,
            624
        );
    });
    assert_eq!(
        (
            run.source.trace_root(),
            run.source.commerce().unwrap().digest()
        ),
        source_before
    );
    assert_eq!(
        (run.tail.trace_root(), run.tail.commerce().unwrap().digest()),
        tail_before
    );
}
