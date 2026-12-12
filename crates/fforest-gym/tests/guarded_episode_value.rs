#[path = "../examples/episode_cash/fixture.rs"]
mod fixture;
#[path = "../examples/episode_cash/guarded.rs"]
mod guarded_fixture;

use fforest_core::money::wide::DEFAULT_WORK_LIMIT;
use fforest_gym::{
    env::requirements::{RequirementReason, RequirementStatus},
    score::{episode::OperatingCashRequest, terminal::evaluate_episode_value},
};
use fixture::{at, control};
use guarded_fixture::GuardedRun;

#[test]
fn compliant_hold_joins_the_same_history_and_keeps_the_known_money_answer() {
    let run = GuardedRun::new(false, false, 366);
    let frozen = run.frozen(true);
    let before = run.environment.checkpoint().unwrap().digest();
    run.with_request(|request, history| {
        let report = run.evaluate(&control(), request, history, &frozen).unwrap();
        assert!(report.requirements().is_compliant());
        let total = report.compliant_total().unwrap().enclosure();
        assert_eq!(
            (total.lower.mantissa, total.upper.mantissa),
            (189_200, 189_200)
        );
        assert_eq!(
            report.requirements().trace_root(),
            report.value().operating().trace_root()
        );
        assert_eq!(
            report.requirements().history(),
            request
                .steps
                .iter()
                .map(|step| step.digest())
                .collect::<Vec<_>>()
        );
        assert_eq!(report.remaining_budget(), report.value().remaining_budget());
    });
    assert_eq!(run.environment.checkpoint().unwrap().digest(), before);
}

#[test]
fn a_priced_future_duty_keeps_the_compliance_qualified_total_absent() {
    let run = GuardedRun::new(true, false, 2000);
    let frozen = run.frozen(true);
    run.with_request(|request, history| {
        let report = run.evaluate(&control(), request, history, &frozen).unwrap();
        assert!(report.value().total().is_some());
        assert_eq!(report.value().known_liability_pv().upper.mantissa, 200_000);
        assert!(report.value().obligations().iter().any(|d| d.outstanding));
        assert!(!report.requirements().is_compliant());
        assert!(report.requirements().findings().iter().any(|f| matches!(
            f.status,
            RequirementStatus::Indeterminate {
                reason: RequirementReason::OutstandingPlanting { .. }
            }
        )));
        assert!(report.compliant_total().is_none());
    });
}

#[test]
fn actual_timely_planting_allows_the_compliance_qualified_total() {
    let run = GuardedRun::new(true, true, 366);
    let frozen = run.frozen(true);
    run.with_request(|request, history| {
        let report = run.evaluate(&control(), request, history, &frozen).unwrap();
        assert!(report.requirements().is_compliant());
        assert!(report.value().obligations().iter().all(|d| !d.outstanding));
        assert_eq!(report.value().known_liability_pv().upper.mantissa, 0);
        assert!(report.compliant_total().is_some());
    });
}

#[test]
fn missing_reordered_or_mixed_guarded_history_refuses() {
    let run = GuardedRun::new(false, false, 366);
    let other = GuardedRun::new(true, true, 366);
    let frozen = run.frozen(true);
    run.with_request(|request, history| {
        for altered in [
            vec![],
            vec![history[1], history[0]],
            vec![history[0], &other.steps[1]],
        ] {
            assert_eq!(
                run.evaluate(&control(), request, &altered, &frozen)
                    .unwrap_err()
                    .code()
                    .0,
                612
            );
        }
    });
}

#[test]
fn raw_or_reordered_cash_receipts_cannot_borrow_a_valid_guarded_audit() {
    let run = GuardedRun::new(true, true, 366);
    let frozen = run.frozen(true);
    let raw: Vec<_> = run.cash.steps.iter().collect();
    run.with_request(|request, history| {
        let reversed: Vec<_> = request.steps.iter().rev().copied().collect();
        for steps in [&raw, &reversed] {
            let altered = OperatingCashRequest {
                steps,
                ..request.clone()
            };
            assert_eq!(
                run.evaluate(&control(), &altered, history, &frozen)
                    .unwrap_err()
                    .code()
                    .0,
                612
            );
        }
    });
}

#[test]
fn compliance_does_not_turn_missing_continuation_evidence_into_a_total() {
    let run = GuardedRun::new(false, false, 366);
    let frozen = run.frozen(false);
    run.with_request(|request, history| {
        let report = run.evaluate(&control(), request, history, &frozen).unwrap();
        assert!(report.requirements().is_compliant());
        assert!(report.value().total().is_none());
        assert!(report.compliant_total().is_none());
    });
}

#[test]
fn retrospective_reporting_keeps_the_actual_handoff_and_rejects_future_state() {
    let run = GuardedRun::new(false, false, 366);
    let frozen = run.frozen(true);
    run.with_request(|request, history| {
        let mut ctl = control();
        ctl.now = at(2032);
        let later = OperatingCashRequest {
            report_at: ctl.now,
            ..request.clone()
        };
        let report = run.evaluate(&ctl, &later, history, &frozen).unwrap();
        assert_eq!(report.requirements().at().at, at(2031));
        assert_eq!(report.value().operating().terminal_inventory().at, at(2031));
        assert_eq!(
            report.compliant_total().unwrap().enclosure().lower.mantissa,
            189_200
        );
        ctl.now = at(2030);
        assert_eq!(
            run.evaluate(&ctl, request, history, &frozen)
                .unwrap_err()
                .code()
                .0,
            108
        );
    });
}

#[test]
fn audit_join_and_money_consume_one_shared_logical_budget() {
    let run = GuardedRun::new(false, false, 366);
    let frozen = run.frozen(true);
    run.with_request(|request, history| {
        let ctl = control();
        let direct = evaluate_episode_value(
            &ctl,
            request,
            &frozen,
            &run.cash.market.bases,
            &run.cash.market.currencies,
            &run.cash.market.units,
            DEFAULT_WORK_LIMIT,
        )
        .unwrap();
        let combined = run.evaluate(&ctl, request, history, &frozen).unwrap();
        assert!(combined.remaining_budget().solver_iters < direct.remaining_budget().solver_iters);
        let mut limited = ctl;
        limited.budget.solver_iters =
            ctl.budget.solver_iters - direct.remaining_budget().solver_iters;
        let error = run
            .evaluate(&limited, request, history, &frozen)
            .unwrap_err();
        assert!([242, 624].contains(&error.code().0), "{error}");
    });
}
