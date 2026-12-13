#[path = "fixtures/continued_episode.rs"]
mod continued_fixture;
#[path = "../examples/episode_cash/fixture.rs"]
mod fixture;
#[path = "fixtures/guarded_episode.rs"]
mod guarded_fixture;
#[path = "fixtures/paired_continued.rs"]
mod paired_fixture;

use continued_fixture::{ContinuedRun, Options, report_ctl};
use fforest_core::{
    canonical,
    kernelctl::{CancelProbe, KernelCtl},
    money::{
        DatedCash,
        discount::discount,
        wide::{DEFAULT_WORK_LIMIT, WorkBudget},
    },
    units::Ratio,
};
use fforest_gym::score::{discounted_enclosure, episode::*, terminal::*};
use fixture::{at, id};
use paired_fixture::{RetainedRun, frozen};
use std::cell::Cell;

fn pair(
    a: &ContinuedRun,
    b: &ContinuedRun,
    frozen: &FrozenEpisodeValuation,
    ctl: &KernelCtl<'_>,
    guarded: bool,
) -> Result<PairedContinuedEpisodeValue, TerminalError> {
    let a_source: Vec<_> = a.source_steps.iter().collect();
    let a_tail: Vec<_> = a.tail_steps.iter().collect();
    let b_source: Vec<_> = b.source_steps.iter().collect();
    let b_tail: Vec<_> = b.tail_steps.iter().collect();
    a.with_requests(|source_a, tail_a| {
        b.with_requests(|source_b, tail_b| {
            if guarded {
                evaluate_guarded_paired_continued_episode_value(
                    ctl,
                    source_a,
                    tail_a,
                    source_b,
                    tail_b,
                    frozen,
                    ContinuedRequirementHistory {
                        continuation: &a.requirements,
                        source: &a_source,
                        tail: &a_tail,
                    },
                    ContinuedRequirementHistory {
                        continuation: &b.requirements,
                        source: &b_source,
                        tail: &b_tail,
                    },
                    &a.base.market.bases,
                    &a.base.market.currencies,
                    &a.base.market.units,
                    DEFAULT_WORK_LIMIT,
                )
            } else {
                evaluate_paired_continued_episode_value(
                    ctl,
                    source_a,
                    tail_a,
                    source_b,
                    tail_b,
                    frozen,
                    &a.base.market.bases,
                    &a.base.market.currencies,
                    &a.base.market.units,
                    DEFAULT_WORK_LIMIT,
                )
            }
        })
    })
}

fn bounds(report: &PairedContinuedEpisodeValue) -> (i128, i128) {
    let interval = report.contrast().unwrap().enclosure();
    (interval.lower.mantissa, interval.upper.mantissa)
}

#[test]
fn actual_reference_tail_can_reach_supported_bounds_from_an_unsupported_handoff() {
    let run = ContinuedRun::new(Options::default());
    let frozen = run.frozen(33, true);
    let value = pair(&run, &run, &frozen, &report_ctl(2033), true).unwrap();
    assert_eq!(run.source.stands()[0].rotation_age_y, 32);
    assert_eq!(run.tail.stands()[0].rotation_age_y, 34);
    assert_eq!(bounds(&value), (0, 0));
    assert!(value.compliant_contrast().is_some());
    assert_eq!(value.candidate().source().terminal_inventory().at, at(2031));
    assert_eq!(
        value.candidate().tail().operating().terminal_inventory().at,
        at(2033)
    );
}

#[test]
fn self_comparison_cancels_common_final_error_and_fractional_discount_before_rounding() {
    let run = ContinuedRun::new(Options {
        rate: Ratio::new(1, 20).unwrap(),
        ..Options::default()
    });
    let frozen = frozen(&run.base, 0, 400, true);
    let value = pair(&run, &run, &frozen, &report_ctl(2033), false).unwrap();
    assert_eq!(bounds(&value), (0, 0));
    assert_eq!(value.coordinate().valuation_at, at(2029));
    assert!(value.compliant_contrast().is_none());
    assert_eq!(
        value.stand_comparisons()[0].method,
        PairedStandMethod::CancelledIdenticalHandoff
    );
    assert_eq!(
        value.stand_comparisons()[0]
            .comparator_deduction_minor
            .as_ref()
            .unwrap()
            .to_i128()
            .unwrap(),
        0
    );
}

#[test]
fn different_original_policies_share_a_reference_without_resetting_their_forests() {
    let cut = ContinuedRun::new(Options {
        cut: true,
        source_plant: true,
        ..Options::default()
    });
    let hold = ContinuedRun::new(Options::default());
    let frozen = cut.frozen(0, true);
    let report = pair(&cut, &hold, &frozen, &report_ctl(2033), true).unwrap();
    let a = cut.tail.continuation().unwrap();
    let b = hold.tail.continuation().unwrap();
    assert_ne!(a.plan(), b.plan());
    assert_eq!(a.recipe(), b.recipe());
    assert_eq!(a.reference_policy(), b.reference_policy());
    assert_ne!(cut.tail.slab().digest(), hold.tail.slab().digest());
    assert_ne!(
        cut.requirements.rules().rules().opening_history,
        hold.requirements.rules().rules().opening_history
    );
    assert!(report.compliant_contrast().is_some());
    assert_eq!(
        report.stand_comparisons()[0].method,
        PairedStandMethod::BoundedDifferentHandoff
    );
    let expected =
        report.candidate().cash_pv().lower.mantissa - report.comparator().cash_pv().lower.mantissa;
    assert_eq!(bounds(&report), (expected, expected));
}

#[test]
fn five_dollar_cash_advantage_with_four_dollars_error_per_final_state_is_not_positive() {
    let mut cut = ContinuedRun::new(Options {
        cut: true,
        source_plant: true,
        ..Options::default()
    });
    let hold = ContinuedRun::new(Options::default());
    let frozen = frozen(&cut.base, 0, 400, true);
    // The real cut, payment and planting histories are unchanged. A disclosed
    // noncommercial action-cost input isolates a five-dollar cash advantage.
    let original = cut
        .evaluate(&frozen, false)
        .unwrap()
        .cash_pv()
        .lower
        .mantissa
        - hold
            .evaluate(&frozen, false)
            .unwrap()
            .cash_pv()
            .lower
            .mantissa;
    cut.source_expenses[0].amount.mantissa += original - 500;
    assert!(cut.source_expenses[0].amount.mantissa >= 0);
    let report = pair(&cut, &hold, &frozen, &report_ctl(2033), false).unwrap();
    assert_eq!(bounds(&report), (-300, 1300));
    assert_eq!(
        report.stand_comparisons()[0].method,
        PairedStandMethod::BoundedDifferentHandoff
    );
    assert_eq!(
        report.stand_comparisons()[0]
            .comparator_deduction_minor
            .as_ref()
            .unwrap()
            .to_i128()
            .unwrap(),
        800
    );
    // Equal table bounds alone do not erase different actual final forests.
    assert_eq!(
        report.candidate().tail().stands()[0]
            .query
            .as_ref()
            .unwrap()
            .bounds(),
        report.comparator().tail().stands()[0]
            .query
            .as_ref()
            .unwrap()
            .bounds()
    );
}

#[test]
fn reversing_actual_continuations_reverses_the_entire_conservative_interval() {
    let a = ContinuedRun::new(Options {
        cut: true,
        source_plant: true,
        ..Options::default()
    });
    let b = ContinuedRun::new(Options::default());
    let frozen = frozen(&a.base, 0, 400, true);
    let forward = pair(&a, &b, &frozen, &report_ctl(2033), false).unwrap();
    let reverse = pair(&b, &a, &frozen, &report_ctl(2033), false).unwrap();
    let (lower, upper) = bounds(&forward);
    assert_eq!(bounds(&reverse), (-upper, -lower));
}

#[test]
fn all_source_and_tail_cash_is_grouped_at_original_dates_before_one_rounding() {
    let cut = ContinuedRun::new(Options {
        cut: true,
        source_plant: true,
        rate: Ratio::new(1, 20).unwrap(),
        ..Options::default()
    });
    let hold = ContinuedRun::new(Options {
        rate: Ratio::new(1, 20).unwrap(),
        ..Options::default()
    });
    let frozen = cut.frozen(0, true);
    let report = pair(&cut, &hold, &frozen, &report_ctl(2033), false).unwrap();
    let mut cash = Vec::new();
    for (arm, sign) in [(report.candidate(), 1), (report.comparator(), -1)] {
        for line in arm
            .source()
            .cash()
            .lines()
            .iter()
            .chain(arm.tail().operating().cash().lines())
        {
            cash.push(DatedCash {
                amount: cut.base.market.money(line.cash.amount.mantissa * sign),
                settlement_at: line.cash.settlement_at,
            });
        }
    }
    let expected = discount(
        &cash,
        &cut.base.endpoint.rate,
        &cut.base.market.bases,
        &cut.base.market.currencies,
        Some(&cut.base.endpoint.rounding),
        DEFAULT_WORK_LIMIT,
    )
    .unwrap();
    let mut work = WorkBudget::new(DEFAULT_WORK_LIMIT).unwrap();
    let expected = discounted_enclosure(
        &expected,
        &cut.base.market.bases,
        &cut.base.market.currencies,
        &mut work,
    )
    .unwrap();
    assert_eq!(report.contrast().unwrap().enclosure(), &expected);
}

#[test]
fn a_pending_source_duty_resolved_by_real_tail_planting_can_qualify_both_arms() {
    let run = ContinuedRun::new(Options {
        cut: true,
        tail_plant: true,
        ..Options::default()
    });
    let report = pair(&run, &run, &run.frozen(0, true), &report_ctl(2033), true).unwrap();
    for arm in [report.candidate(), report.comparator()] {
        let requirements = arm.requirements().unwrap();
        assert!(!requirements.source().is_compliant());
        assert!(requirements.is_compliant());
        assert_eq!(
            requirements.resolved_source_obligations(),
            &[run.source.obligations()[0].id]
        );
        assert!(arm.tail().provisions().is_empty());
    }
    assert_eq!(bounds(&report), (0, 0));
    assert!(report.compliant_contrast().is_some());
}

#[test]
fn one_priced_but_unfulfilled_duty_blocks_both_orders_of_guarded_comparison() {
    let cut = ContinuedRun::new(Options {
        cut: true,
        end_year: 2032,
        ..Options::default()
    });
    let hold = ContinuedRun::new(Options {
        end_year: 2032,
        ..Options::default()
    });
    let frozen = cut.frozen(0, true);
    for (a, b) in [(&cut, &hold), (&hold, &cut)] {
        let report = pair(a, b, &frozen, &report_ctl(2032), true).unwrap();
        assert!(report.contrast().is_some());
        assert!(report.compliant_contrast().is_none());
        let a_value = report.candidate();
        let b_value = report.comparator();
        let expected = a_value.cash_pv().lower.mantissa
            - b_value.cash_pv().lower.mantissa
            - a_value
                .tail()
                .provisions()
                .iter()
                .map(|p| p.amount.mantissa)
                .sum::<i128>()
            + b_value
                .tail()
                .provisions()
                .iter()
                .map(|p| p.amount.mantissa)
                .sum::<i128>();
        assert_eq!(bounds(&report), (expected, expected));
    }
}

#[test]
fn even_identical_final_states_cannot_cancel_missing_continuation_coverage() {
    let run = ContinuedRun::new(Options::default());
    for frozen in [run.frozen(0, false), run.frozen(35, true)] {
        let report = pair(&run, &run, &frozen, &report_ctl(2033), true).unwrap();
        assert!(report.candidate().requirements().unwrap().is_compliant());
        assert!(report.contrast().is_none());
        assert!(report.compliant_contrast().is_none());
        assert_eq!(
            report.stand_comparisons()[0].method,
            PairedStandMethod::MissingBounds
        );
    }
}

#[test]
fn missing_final_support_on_either_arm_withholds_the_whole_comparison() {
    let hold = ContinuedRun::new(Options::default());
    let cut = ContinuedRun::new(Options {
        cut: true,
        source_plant: true,
        ..Options::default()
    });
    let frozen = hold.frozen(33, true);
    for (a, b) in [(&cut, &hold), (&hold, &cut)] {
        let report = pair(a, b, &frozen, &report_ctl(2033), true).unwrap();
        assert!(report.candidate().total().is_some() || report.comparator().total().is_some());
        assert!(report.contrast().is_none());
        assert!(report.compliant_contrast().is_none());
    }
}

#[test]
fn inherited_capacity_commitments_remain_incomplete_after_a_common_reference_tail() {
    let run = ContinuedRun::new(Options {
        commerce: true,
        reservation_end: Some(2034),
        ..Options::default()
    });
    let report = pair(&run, &run, &run.frozen(0, true), &report_ctl(2033), true).unwrap();
    assert_eq!(run.tail.commerce().unwrap().pending_reservations().len(), 1);
    assert!(report.contrast().is_none());
    assert!(report.compliant_contrast().is_none());
    assert_eq!(
        report.stand_comparisons()[0].method,
        PairedStandMethod::CancelledIdenticalHandoff
    );
}

#[test]
fn real_handoff_payments_are_counted_once_while_both_tails_use_inherited_funding() {
    let run = ContinuedRun::new(Options {
        cut: true,
        tail_plant: true,
        commerce: true,
        payment_at_handoff: true,
        opening_cash: 570_000,
        plant_by_days: 730,
        ..Options::default()
    });
    let report = pair(&run, &run, &run.frozen(0, true), &report_ctl(2033), true).unwrap();
    assert_eq!(bounds(&report), (0, 0));
    let net = run.tail.commerce().unwrap().balance().mantissa - run.options.opening_cash;
    for arm in [report.candidate(), report.comparator()] {
        assert_eq!(arm.cash_pv().lower.mantissa, net);
        assert!(
            arm.tail()
                .operating()
                .cash()
                .lines()
                .iter()
                .all(|line| line.cash.amount.mantissa <= 0)
        );
    }
    assert!(report.compliant_contrast().is_some());
}

#[test]
fn inherited_working_assets_in_either_source_require_matching_tail_custody() {
    let cut = ContinuedRun::new(Options {
        cut: true,
        source_plant: true,
        settled: false,
        ..Options::default()
    });
    let hold = ContinuedRun::new(Options::default());
    let frozen = hold.frozen(0, true);
    for (a, b) in [(&cut, &hold), (&hold, &cut)] {
        assert_eq!(
            pair(a, b, &frozen, &report_ctl(2033), false)
                .unwrap_err()
                .code()
                .0,
            218
        );
    }
}

#[test]
fn different_reference_policy_or_final_horizon_cannot_be_paired() {
    let a = ContinuedRun::new(Options::default());
    let frozen = a.frozen(0, true);
    for b in [
        ContinuedRun::new(Options {
            cut: true,
            tail_plant: true,
            ..Options::default()
        }),
        ContinuedRun::new(Options {
            end_year: 2034,
            ..Options::default()
        }),
    ] {
        assert_eq!(
            pair(&a, &b, &frozen, &report_ctl(2034), false)
                .unwrap_err()
                .code()
                .0,
            218
        );
    }
}

#[test]
fn different_original_specification_or_tail_dynamics_refuse() {
    let a = ContinuedRun::new(Options::default());
    let frozen = a.frozen(0, true);
    for b in [
        ContinuedRun::new(Options {
            source_id: 190,
            ..Options::default()
        }),
        ContinuedRun::new(Options {
            tail_seed: 43,
            ..Options::default()
        }),
        ContinuedRun::new(Options {
            tail_growth: id(191),
            ..Options::default()
        }),
    ] {
        assert_eq!(
            pair(&a, &b, &frozen, &report_ctl(2033), false)
                .unwrap_err()
                .code()
                .0,
            218
        );
    }
}

#[test]
fn a_foreign_tail_cannot_be_spliced_onto_a_matching_source_policy() {
    let a = ContinuedRun::new(Options::default());
    let b = ContinuedRun::new(Options {
        cut: true,
        source_plant: true,
        ..Options::default()
    });
    let frozen = a.frozen(0, true);
    a.with_requests(|source, tail| {
        b.with_requests(|_, foreign_tail| {
            let error = evaluate_paired_continued_episode_value(
                &report_ctl(2033),
                source,
                foreign_tail,
                source,
                tail,
                &frozen,
                &a.base.market.bases,
                &a.base.market.currencies,
                &a.base.market.units,
                DEFAULT_WORK_LIMIT,
            )
            .unwrap_err();
            assert_eq!(error.code().0, 218);
        })
    });
}

#[test]
fn raw_and_guarded_replay_bind_arm_order_and_complete_canonical_records() {
    let a = ContinuedRun::new(Options {
        cut: true,
        source_plant: true,
        ..Options::default()
    });
    let b = ContinuedRun::new(Options::default());
    let frozen = frozen(&a.base, 0, 400, true);
    let raw = pair(&a, &b, &frozen, &report_ctl(2033), false).unwrap();
    let guarded = pair(&a, &b, &frozen, &report_ctl(2033), true).unwrap();
    assert_ne!(raw.digest(), guarded.digest());
    let decoded = canonical::decode(raw.p8_bytes()).unwrap();
    assert_eq!(
        decoded.get("kind").unwrap().as_str(),
        Some("SuppliedPairedContinuedEpisodeValue")
    );
    let a_source: Vec<_> = a.source_steps.iter().collect();
    let a_tail: Vec<_> = a.tail_steps.iter().collect();
    let b_source: Vec<_> = b.source_steps.iter().collect();
    let b_tail: Vec<_> = b.tail_steps.iter().collect();
    a.with_requests(|source_a, tail_a| {
        b.with_requests(|source_b, tail_b| {
            let replay = |bytes: &[u8]| {
                replay_paired_continued_episode_value(
                    &report_ctl(2033),
                    bytes,
                    source_a,
                    tail_a,
                    source_b,
                    tail_b,
                    &frozen,
                    &a.base.market.bases,
                    &a.base.market.currencies,
                    &a.base.market.units,
                    DEFAULT_WORK_LIMIT,
                )
            };
            let repeated = replay(raw.p8_bytes()).unwrap();
            assert_eq!(repeated.p8_bytes(), raw.p8_bytes());
            let mut changed = raw.p8_bytes().to_vec();
            changed.push(b' ');
            assert_eq!(replay(&changed).unwrap_err().code().0, 218);
            assert_eq!(replay(guarded.p8_bytes()).unwrap_err().code().0, 218);
            let reversed = replay_paired_continued_episode_value(
                &report_ctl(2033),
                raw.p8_bytes(),
                source_b,
                tail_b,
                source_a,
                tail_a,
                &frozen,
                &a.base.market.bases,
                &a.base.market.currencies,
                &a.base.market.units,
                DEFAULT_WORK_LIMIT,
            )
            .unwrap_err();
            assert_eq!(reversed.code().0, 218);
            let repeated = replay_guarded_paired_continued_episode_value(
                &report_ctl(2033),
                guarded.p8_bytes(),
                source_a,
                tail_a,
                source_b,
                tail_b,
                &frozen,
                ContinuedRequirementHistory {
                    continuation: &a.requirements,
                    source: &a_source,
                    tail: &a_tail,
                },
                ContinuedRequirementHistory {
                    continuation: &b.requirements,
                    source: &b_source,
                    tail: &b_tail,
                },
                &a.base.market.bases,
                &a.base.market.currencies,
                &a.base.market.units,
                DEFAULT_WORK_LIMIT,
            )
            .unwrap();
            assert_eq!(repeated.p8_bytes(), guarded.p8_bytes());
            assert!(repeated.compliant_contrast().is_some());
        })
    });
}

#[test]
fn four_cash_evaluations_all_audits_and_the_final_pair_share_one_budget() {
    let run = ContinuedRun::new(Options::default());
    let frozen = run.frozen(0, true);
    for guarded in [false, true] {
        let ctl = report_ctl(2033);
        let report = pair(&run, &run, &frozen, &ctl, guarded).unwrap();
        assert!(
            report.remaining_budget().solver_iters
                < report.comparator().remaining_budget().solver_iters
        );
        assert!(
            report.comparator().remaining_budget().solver_iters
                < report.candidate().remaining_budget().solver_iters
        );
        let used = ctl.budget.solver_iters - report.remaining_budget().solver_iters;
        let mut limited = ctl;
        limited.budget.solver_iters = used - 1;
        assert_eq!(
            pair(&run, &run, &frozen, &limited, guarded)
                .unwrap_err()
                .code()
                .0,
            624
        );
        limited.budget.solver_iters = used;
        assert_eq!(
            bounds(&pair(&run, &run, &frozen, &limited, guarded).unwrap()),
            (0, 0)
        );
    }
}

struct AtPoll {
    seen: Cell<usize>,
    stop: usize,
}
impl CancelProbe for AtPoll {
    fn requested(&self) -> bool {
        let seen = self.seen.get() + 1;
        self.seen.set(seen);
        seen >= self.stop
    }
}

#[test]
fn final_publication_cancellation_returns_no_report_and_mutates_neither_episode() {
    let a = ContinuedRun::new(Options {
        cut: true,
        source_plant: true,
        ..Options::default()
    });
    let b = ContinuedRun::new(Options::default());
    let frozen = a.frozen(0, true);
    let snapshot = || {
        (
            a.source.checkpoint().unwrap().digest(),
            a.tail.checkpoint().unwrap().digest(),
            b.source.checkpoint().unwrap().digest(),
            b.tail.checkpoint().unwrap().digest(),
        )
    };
    let before = snapshot();
    let count = AtPoll {
        seen: Cell::new(0),
        stop: usize::MAX,
    };
    let mut ctl = report_ctl(2033);
    ctl.cancel = &count;
    assert!(pair(&a, &b, &frozen, &ctl, true).is_ok());
    let stop = AtPoll {
        seen: Cell::new(0),
        stop: count.seen.get(),
    };
    ctl.cancel = &stop;
    assert_eq!(pair(&a, &b, &frozen, &ctl, true).unwrap_err().code().0, 624);
    assert_eq!(snapshot(), before);
}

#[test]
fn actual_identical_final_state_cancels_across_different_policy_traces() {
    let hold = RetainedRun::new(None, 30, 1);
    let retained = RetainedRun::new(Some(0), 30, 1);
    assert_ne!(hold.source.trace_root(), retained.source.trace_root());
    assert_ne!(hold.tail.trace_root(), retained.tail.trace_root());
    assert_eq!(hold.tail.slab().digest(), retained.tail.slab().digest());
    let report = hold.pair(&retained, false).unwrap();
    assert_eq!(bounds(&report), (500, 500));
    assert_eq!(
        report.stand_comparisons()[0].method,
        PairedStandMethod::CancelledIdenticalHandoff
    );
}

#[test]
fn equal_final_trees_with_different_inherited_management_do_not_cancel() {
    let hold = RetainedRun::new(None, 30, 1);
    let retained = RetainedRun::new(Some(250), 30, 1);
    assert_eq!(hold.tail.slab().digest(), retained.tail.slab().digest());
    let report = hold.pair(&retained, false).unwrap();
    assert_eq!(bounds(&report), (-300, 1300));
    assert_eq!(
        report.stand_comparisons()[0].method,
        PairedStandMethod::BoundedDifferentHandoff
    );
}

#[test]
fn different_original_observation_cannot_be_hidden_by_identical_final_state() {
    let a = RetainedRun::new(None, 30, 1);
    let b = RetainedRun::new(None, 31, 1);
    assert_eq!(a.source.specification(), b.source.specification());
    assert_eq!(a.tail.slab().digest(), b.tail.slab().digest());
    assert_eq!(a.tail.observation(), b.tail.observation());
    assert_ne!(
        a.source.opening_observation(),
        b.source.opening_observation()
    );
    assert_eq!(a.pair(&b, false).unwrap_err().code().0, 218);
}

#[test]
fn individually_compliant_tails_under_different_original_rules_cannot_qualify_a_pair() {
    let a = RetainedRun::new(None, 30, 1);
    let b = RetainedRun::new(None, 30, 2);
    assert!(a.evaluate().unwrap().compliant_total().is_some());
    assert!(b.evaluate().unwrap().compliant_total().is_some());
    assert!(a.pair(&b, false).unwrap().contrast().is_some());
    assert_eq!(a.pair(&b, true).unwrap_err().code().0, 218);
}

#[test]
fn different_frozen_execution_recipes_refuse_even_with_the_same_reference_and_final_state() {
    let a = RetainedRun::new(None, 30, 1);
    let b = RetainedRun::with_inputs(None, 30, 1, 214);
    let left = a.tail.continuation().unwrap();
    let right = b.tail.continuation().unwrap();
    assert_eq!(left.reference_policy(), right.reference_policy());
    assert_eq!(left.horizon(), right.horizon());
    assert_eq!(a.tail.slab().digest(), b.tail.slab().digest());
    assert_ne!(left.recipe(), right.recipe());
    assert_eq!(a.pair(&b, false).unwrap_err().code().0, 218);
}

#[test]
fn neither_arm_can_borrow_a_guarded_report_while_omitting_its_actual_source_history() {
    let run = ContinuedRun::new(Options::default());
    let frozen = run.frozen(0, true);
    let source_history: Vec<_> = run.source_steps.iter().collect();
    let tail_history: Vec<_> = run.tail_steps.iter().collect();
    let complete = ContinuedRequirementHistory {
        continuation: &run.requirements,
        source: &source_history,
        tail: &tail_history,
    };
    let omitted = ContinuedRequirementHistory {
        source: &[],
        ..complete
    };
    run.with_requests(|source, tail| {
        for (candidate, comparator) in [(complete, omitted), (omitted, complete)] {
            let error = evaluate_guarded_paired_continued_episode_value(
                &report_ctl(2033),
                source,
                tail,
                source,
                tail,
                &frozen,
                candidate,
                comparator,
                &run.base.market.bases,
                &run.base.market.currencies,
                &run.base.market.units,
                DEFAULT_WORK_LIMIT,
            )
            .unwrap_err();
            assert_eq!(error.code().0, 612);
        }
    });
}

fn continued_design(run: &ContinuedRun, value: &PairedContinuedEpisodeValue) -> (fforest_gym::score::BoundedMean, fforest_gym::score::EpisodeRoster) {
    use fforest_gym::score::*;
    let draw = EpisodePair::Continued(value).draw().unwrap();
    let roster = EpisodeRoster::new(&report_ctl(2029), value.coordinate(), &[draw]).unwrap();
    let market = &run.base.market;
    let spec = BoundedMeanSpec {
        task: id(220), candidate: value.candidate().source().policy(),
        comparator: value.comparator().source().policy(), condition: id(221),
        scorer: roster.digest(), generator: id(222), pre_admission_history: id(223),
        frozen_at: at(2029), coordinate: value.coordinate().clone(),
        support: ScoreEnclosure { lower: market.money(-50_000_000), upper: market.money(50_000_000) },
        threshold: market.money(0), clusters: 1,
    };
    let review = ReviewedSupport { statement: spec.statement_digest().unwrap(), artifact: id(224) };
    let design = check_bounded_mean(&spec, &AlphaSpending { ledger: id(225), total: Ratio::new(1, 20).unwrap(), index: 1 }, Some(&review), &market.bases, &market.currencies, 96, DEFAULT_WORK_LIMIT).unwrap();
    (design, roster)
}

#[test]
fn continued_roster_uses_the_original_policies_and_final_handoff_bounds() {
    use fforest_core::money::wide::WideFrac;
    use fforest_gym::score::EpisodePair;
    let cut = ContinuedRun::new(Options { cut: true, source_plant: true, ..Options::default() });
    let hold = ContinuedRun::new(Options::default());
    let valuation = frozen(&cut.base, 0, 400, true);
    let value = pair(&cut, &hold, &valuation, &report_ctl(2033), true).unwrap();
    let (design, roster) = continued_design(&cut, &value);
    let observations = [EpisodePair::Continued(&value)];
    let comparison = design.evaluate_episodes(&report_ctl(2033), &roster, &observations, DEFAULT_WORK_LIMIT).unwrap();
    assert!(comparison.gaps().is_empty());
    let report = comparison.qualified().unwrap();
    assert_eq!(report.drawn_clusters(), 1);
    let (lower, upper) = bounds(&value);
    assert_eq!(upper - lower, 1_600);
    let means = report.numerical().unwrap().bounds().unwrap();
    assert_eq!(means.mean_lower, WideFrac::integer(lower));
    assert_eq!(means.mean_upper, WideFrac::integer(upper));
    let reversed = pair(&hold, &cut, &valuation, &report_ctl(2033), true).unwrap();
    assert!(design.evaluate_episodes(&report_ctl(2033), &roster, &[EpisodePair::Continued(&reversed)], DEFAULT_WORK_LIMIT).is_err());
    assert!(design.evaluate_episodes(&report_ctl(2032), &roster, &observations, DEFAULT_WORK_LIMIT).is_err());
}

#[test]
fn continued_roster_withholds_the_mean_for_a_priced_unfulfilled_duty() {
    use fforest_gym::score::EpisodePair;
    let cut = ContinuedRun::new(Options { cut: true, end_year: 2032, ..Options::default() });
    let hold = ContinuedRun::new(Options { end_year: 2032, ..Options::default() });
    let value = pair(&cut, &hold, &cut.frozen(0, true), &report_ctl(2032), true).unwrap();
    assert!(value.contrast().is_some());
    assert!(value.compliant_contrast().is_none());
    let (design, roster) = continued_design(&cut, &value);
    let comparison = design.evaluate_episodes(&report_ctl(2032), &roster, &[EpisodePair::Continued(&value)], DEFAULT_WORK_LIMIT).unwrap();
    assert!(comparison.qualified().is_none());
    assert_eq!(comparison.gaps().len(), 1);
}
