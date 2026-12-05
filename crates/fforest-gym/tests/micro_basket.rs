#[path = "../examples/annual_policy/fixture.rs"]
mod annual;
#[path = "../examples/micro_basket/fixture.rs"]
mod fixture;
use annual::{at, control, frame, id};
use fforest_core::kernelctl::{CancelProbe, KernelCtl, KernelStop};
use fforest_gym::{
    baselines::*,
    env::{CheckKind, CheckVerdict, Controller, EnvMode, Transition},
    wire::{DecisionTier, TierAction},
};
use std::cell::Cell;

fn solver() -> KernelCtl<'static> {
    let mut ctl = control(2029, 0);
    ctl.budget.solver_iters = 1000;
    ctl
}

#[test]
fn optimum_and_infeasibility_match_two_stand_hand_calculation() {
    let mut p = fixture::problem();
    let solved = solve_micro_basket(&solver(), &p).unwrap();
    // Two one-cut-per-year assignments among 3² rosters:
    // N0/S1 = 100,000 + 70,000; S0/N1 = 85,000 + 115,000 cents.
    assert_eq!((solved.examined(), solved.feasible()), (9, 2));
    assert_eq!(solved.choices(), &[Some(1), Some(0)]);
    assert_eq!(solved.period_totals_m3(), &[90, 90]);
    assert_eq!(solved.incremental_pv_cents(), 200_000);
    p.neighbors[0].minimum_periods = 2;
    assert!(matches!(
        solve_micro_basket(&solver(), &p),
        Err(ScheduleError::Infeasible { examined: 9, .. })
    ));
}

#[test]
fn green_up_flow_change_and_negative_feasible_optima_bind_the_plan() {
    let mut p = fixture::problem();
    for f in &mut p.periods {
        f.minimum_m3 = 0;
        f.maximum_m3 = 250;
    }
    p.max_flow_change_m3 = None;
    p.stands[0].cuts[0].incremental_pv_cents = 200_000;
    // Both would prefer year 0; adjacency alone prevents it.
    assert_eq!(
        solve_micro_basket(&solver(), &p).unwrap().choices(),
        &[Some(0), Some(1)]
    );
    p.neighbors.clear();
    assert_eq!(
        solve_micro_basket(&solver(), &p).unwrap().choices(),
        &[Some(0), Some(0)]
    );
    p.max_flow_change_m3 = Some(0);
    assert_eq!(
        solve_micro_basket(&solver(), &p).unwrap().choices(),
        &[Some(0), Some(1)]
    );
    // Minimum cut forbids hold even when all contributions are losses.
    for stand in &mut p.stands {
        for alternative in &mut stand.cuts {
            alternative.incremental_pv_cents = -1;
        }
    }
    p.periods[0].minimum_m3 = 1;
    let one = solve_micro_basket(&solver(), &p).unwrap();
    assert_eq!(
        (one.incremental_pv_cents(), one.choices()),
        (-2, [Some(0), Some(1)].as_slice())
    );
}

#[test]
fn identity_and_ties_are_permutation_invariant_and_include_unselected_rows() {
    let mut p = fixture::problem();
    for stand in &mut p.stands {
        for c in &mut stand.cuts {
            c.incremental_pv_cents = 8;
        }
    }
    let expected = solve_micro_basket(&solver(), &p).unwrap();
    assert_eq!(expected.choices(), &[Some(0), Some(1)]);
    p.stands.reverse();
    p.stands[1].cuts.reverse();
    let pair = &mut p.neighbors[0];
    std::mem::swap(&mut pair.left, &mut pair.right);
    let reordered = solve_micro_basket(&solver(), &p).unwrap();
    assert_eq!(expected.identity(), reordered.identity());
    // The now-first stand is south; its year-0 alternative lost the tie.
    p.stands[0].cuts[0].incremental_pv_cents -= 1;
    let edited = solve_micro_basket(&solver(), &p).unwrap();
    assert_eq!(expected.choices(), edited.choices());
    assert_ne!(expected.identity(), edited.identity());
    assert_ne!(expected.problem_digest(), edited.problem_digest());
}

#[test]
fn malformed_or_late_rows_and_insufficient_solver_work_refuse() {
    let p = fixture::problem();
    let mut changed = p.clone();
    changed.neighbors[0].right = annual::key("missing").stand;
    assert!(matches!(
        solve_micro_basket(&solver(), &changed),
        Err(ScheduleError::Invalid(_))
    ));
    changed = p.clone();
    changed.stands[0].cuts[1].period = 0;
    assert!(matches!(
        solve_micro_basket(&solver(), &changed),
        Err(ScheduleError::Invalid(_))
    ));
    changed = p.clone();
    changed.periods[1].opening = at(2031);
    assert!(matches!(
        solve_micro_basket(&solver(), &changed),
        Err(ScheduleError::Invalid(_))
    ));
    changed = p.clone();
    changed.available_at = at(2030);
    assert!(matches!(
        solve_micro_basket(&solver(), &changed),
        Err(ScheduleError::Unavailable)
    ));
    let mut ctl = solver();
    ctl.budget.solver_iters = 8;
    assert!(matches!(
        solve_micro_basket(&ctl, &p),
        Err(ScheduleError::Stopped(KernelStop::BudgetExhausted { .. }))
    ));
    changed = p.clone();
    for n in 0..12 {
        let mut s = p.stands[0].clone();
        s.stand = annual::key(&format!("stand-{n}")).stand;
        changed.stands.push(s);
    }
    assert!(matches!(
        solve_micro_basket(&solver(), &changed),
        Err(ScheduleError::Limit)
    ));
}

#[test]
fn final_poll_cancellation_yields_no_schedule() {
    struct CancelOnFourth(Cell<u32>);
    impl CancelProbe for CancelOnFourth {
        fn requested(&self) -> bool {
            self.0.set(self.0.get() + 1);
            self.0.get() == 4
        }
    }
    let signal = CancelOnFourth(Cell::new(0));
    let mut ctl = solver();
    ctl.cancel = &signal;
    assert!(matches!(
        solve_micro_basket(&ctl, &fixture::problem()),
        Err(ScheduleError::Stopped(KernelStop::Cancelled { .. }))
    ));
}

#[test]
fn native_baseline_executes_through_annual_guards_and_replays_the_forest() {
    let schedule = solve_micro_basket(&solver(), &fixture::problem()).unwrap();
    let mut env = annual::environment(&schedule, EnvMode::Discovery, 2031, false);
    let survival = annual::survival();
    let starting = env.checkpoint().unwrap();
    let mut req = annual::request(2029, &survival);
    req.due = &[DecisionTier::Ownership];
    env.step(
        &control(2029, 2),
        &schedule,
        req,
        |frame, a| {
            let mut guards = annual::allow(frame, a);
            guards
                .iter_mut()
                .find(|r| r.kind == CheckKind::Authority)
                .unwrap()
                .verdict = CheckVerdict::Fail;
            guards
        },
        annual::terms,
        annual::observe,
    )
    .unwrap_err();
    assert_eq!(env.checkpoint().unwrap().digest(), starting.digest());
    let run = |env: &mut fforest_gym::env::AnnualEnvironment<ScheduleState>| {
        for (year, stand) in [(2029, "south"), (2030, "north")] {
            let mut req = annual::request(year, &survival);
            req.due = &[DecisionTier::Ownership];
            let Transition::Advanced(receipt) = env
                .step(
                    &control(year, 2),
                    &schedule,
                    req,
                    annual::allow,
                    annual::terms,
                    annual::observe,
                )
                .unwrap()
            else {
                panic!("early end")
            };
            assert_eq!(receipt.actions().len(), 2);
            assert!(receipt.actions().iter().all(|a| a.applied
                && matches!(&a.proposed.action,
                TierAction::Stand { stand: id, .. } if id.as_str() == stand)));
            assert_eq!(
                receipt
                    .growth()
                    .stands()
                    .iter()
                    .filter(|s| s.harvest().is_some())
                    .count(),
                1
            );
            assert_eq!(
                receipt
                    .growth()
                    .stands()
                    .iter()
                    .filter(|s| s.establishment().is_some())
                    .count(),
                1
            );
        }
        env.trace_root()
    };
    let first = run(&mut env);
    env.restore(&schedule, &starting).unwrap();
    assert_eq!(run(&mut env), first);
    let mut state = schedule.bind();
    let initial = schedule.state_digest(&state).unwrap();
    assert!(
        schedule
            .decide(&mut state, &frame(2030, 30), &[DecisionTier::Ownership])
            .is_err()
    );
    assert!(
        schedule
            .decide(&mut state, &frame(2029, 30), &[DecisionTier::Stand])
            .is_err()
    );
    assert_eq!(schedule.state_digest(&state).unwrap(), initial);
    let mut foreign = fixture::problem();
    foreign.source = id(79);
    let other = solve_micro_basket(&solver(), &foreign).unwrap();
    assert!(other.state_digest(&state).is_err());
}

#[test]
fn problem_solution_and_state_are_typed_cas_records() {
    use fforest_core::canonical::{Canonical, Value, encode, obj};
    let mut problem = fixture::problem();
    problem.periods.truncate(1);
    problem.periods[0].minimum_m3 = 0;
    problem.stands.truncate(1);
    problem.stands[0].cuts.clear();
    problem.stands[0].replant = None;
    problem.neighbors.clear();
    let schedule = solve_micro_basket(&solver(), &problem).unwrap();
    let root = |kind, body| {
        let payload = obj([
            ("kind", Value::str(kind)),
            ("version", Value::Int(1)),
            ("body", body),
        ]);
        fforest_core::cas::root(&encode(&payload).unwrap()).unwrap()
    };
    let empty = Value::Array(vec![]);
    let problem_root = root(
        "MicroBasketProblem",
        obj([
            ("source", id(77).to_value()),
            ("available_at", at(2029).to_value()),
            ("usd_basis", problem.usd_basis.to_value()),
            (
                "periods",
                Value::Array(vec![obj([
                    ("opening", at(2029).to_value()),
                    ("minimum_m3", Value::Int(0)),
                    ("maximum_m3", Value::Int(100)),
                ])]),
            ),
            ("max_flow_change_m3", Value::Int(10)),
            (
                "stands",
                Value::Array(vec![obj([
                    ("stand", Value::str("north")),
                    ("age_min", Value::Int(25)),
                    ("age_max", Value::Int(40)),
                    ("replant", Value::Null),
                    ("cuts", empty.clone()),
                ])]),
            ),
            ("neighbors", empty),
        ]),
    );
    assert_eq!(schedule.problem_digest(), problem_root);
    let solution = root(
        "MicroBasketSolution",
        obj([
            ("problem", problem_root.to_value()),
            ("choices", Value::Array(vec![Value::Null])),
            ("period_totals_m3", Value::Array(vec![Value::Int(0)])),
            ("incremental_pv_cents", 0i128.to_value()),
            ("examined", Value::Int(1)),
            ("feasible", Value::Int(1)),
        ]),
    );
    assert_eq!(schedule.identity(), solution);
    assert_eq!(
        schedule.state_digest(&schedule.bind()).unwrap(),
        root(
            "MicroBasketControllerState",
            obj([
                ("schedule", solution.to_value()),
                ("next_period", Value::Int(0))
            ])
        )
    );
}
