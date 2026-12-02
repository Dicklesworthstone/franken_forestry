#[path = "../examples/annual_policy/fixture.rs"]
mod fixture;

use fforest_core::{
    ids::{Digest32, MemberId},
    kernelctl::{CancelProbe, DeterminismClass, KernelStop},
    refusal::RefusalCode,
};
use fforest_growth::projection::{
    BoundFiveYearTerms, FiveYearTerms, PartialCycleLaw, ProjectionError,
};
use fforest_gym::{env::*, wire::*};
use fixture::*;
use std::cell::Cell;

#[derive(Clone)]
struct Script {
    identity: Digest32,
    steps: Vec<Vec<ProposedAction>>,
}
impl Script {
    fn new(steps: Vec<Vec<ProposedAction>>) -> Self {
        Self {
            identity: id(20),
            steps,
        }
    }
}
impl Controller for Script {
    type State = u32;
    fn identity(&self) -> Digest32 {
        self.identity
    }
    fn bind(&self) -> u32 {
        0
    }
    fn state_digest(&self, state: &u32) -> Result<Digest32, ControllerFailure> {
        let mut bytes = self.identity.0.to_vec();
        bytes.extend_from_slice(&state.to_le_bytes());
        Ok(Digest32::derive("annual-env-test-state", &bytes))
    }
    fn validate_frame(&self, _: &ActorFrame) -> Result<(), ControllerFailure> {
        Ok(())
    }
    fn decide(
        &self,
        state: &mut u32,
        _: &ActorFrame,
        _: &[DecisionTier],
    ) -> Result<ControllerDecision, ControllerFailure> {
        let source = Digest32::derive("annual-env-test-decision", &state.to_le_bytes());
        let actions = self.steps.get(*state as usize).cloned().unwrap_or_default();
        *state += 1;
        Ok(ControllerDecision { source, actions })
    }
}
fn proposed(ordinal: u32, action: Action) -> ProposedAction {
    ProposedAction {
        tier: DecisionTier::Stand,
        ordinal,
        action: TierAction::Stand {
            stand: key("north").stand,
            action,
        },
    }
}
fn cut(ordinal: u32) -> ProposedAction {
    proposed(
        ordinal,
        Action::FinalHarvest {
            window: AgeWindow {
                min_y: 25,
                max_y: 50,
            },
            waste: WastePolicy::LeaveOnSite,
        },
    )
}
fn plant(ordinal: u32) -> ProposedAction {
    proposed(
        ordinal,
        Action::Plant {
            species: SpeciesCode(131),
            tpa: 500,
            stock: StockClass::BareRootCmc,
        },
    )
}
fn configured<C: Controller>(controller: &C, spec: EnvironmentSpec) -> AnnualEnvironment<C::State> {
    let (slab, clock) = world(false);
    AnnualEnvironment::new(controller, slab, clock, frame(2029, 30), spec).unwrap()
}
fn take(result: Transition) -> StepReceipt {
    match result {
        Transition::Advanced(receipt) => receipt,
        Transition::Ended(_) => panic!("expected an annual advance"),
    }
}
fn unchanged<S: Clone>(env: &AnnualEnvironment<S>, before: Digest32) {
    assert_eq!(env.checkpoint().unwrap().digest(), before);
}

#[test]
fn checked_policy_drives_one_continuous_cut_plant_and_growth_trajectory() {
    let policy = policy();
    let survival = survival();
    let mut env = environment(&policy, EnvMode::Discovery, 2031, false);
    let first = advance(&mut env, &policy, 2029, &survival);
    assert_eq!(first.actions().len(), 3);
    assert!(
        first
            .actions()
            .iter()
            .all(|a| a.applied && a.checks.len() == 7)
    );
    assert_eq!(env.controller_state().slots(), &[Scalar::Bool(true)]);
    let report = &first.growth().stands()[0];
    let harvest = report.harvest().unwrap();
    assert_eq!(harvest.report().summary.removed_tpa, 80.0);
    assert_eq!(harvest.report().summary.residual_tpa, 20.0);
    assert_eq!(report.growth().storage.closing_tpa, 18.0);
    assert_eq!(
        report.establishment().unwrap().summary.stored_surviving_tpa,
        400.0
    );
    assert_eq!(
        env.slab()
            .stand(&key("north"))
            .unwrap()
            .density()
            .trees_per_acre,
        418.0
    );
    assert_eq!(env.stands()[0].rotation_age_y, 1);
    assert!(
        matches!(env.obligations()[0].status, PlantByStatus::Satisfied { at: when, .. } if when == at(2029))
    );
    let second = advance(&mut env, &policy, 2030, &survival);
    assert!(second.actions().is_empty());
    assert!(
        (env.slab()
            .stand(&key("north"))
            .unwrap()
            .density()
            .trees_per_acre
            - 376.2)
            .abs()
            < 0.0001
    );
    assert_eq!(
        env.slab()
            .stand(&key("south"))
            .unwrap()
            .density()
            .trees_per_acre,
        40.5
    );
    // The first immutable receipt still contains actual original removals.
    assert_eq!(harvest.report().removals[0].opening.tpa, 100.0);
    assert_eq!(harvest.report().removals[0].removed_tpa, 80.0);
    assert_eq!(second.end(), Some(EndKind::ExternalTruncation));
    assert!(second.end().unwrap().keeps_bootstrap());
}

#[test]
fn failed_last_guard_rolls_back_policy_physical_state_clocks_and_obligations() {
    let policy = policy();
    let table = survival();
    let mut env = environment(&policy, EnvMode::Discovery, 2031, false);
    let before = env.checkpoint().unwrap().digest();
    let growth_calls = Cell::new(0);
    let error = env
        .step(
            &control(2029, 2),
            &policy,
            request(2029, &table),
            |frame, action| {
                let mut checks = allow(frame, action);
                if matches!(
                    action.action,
                    TierAction::Stand {
                        action: Action::Plant { .. },
                        ..
                    }
                ) {
                    checks[6].verdict = CheckVerdict::Fail;
                }
                checks
            },
            |slab, ctx, actions| {
                growth_calls.set(growth_calls.get() + 1);
                terms(slab, ctx, actions)
            },
            observe,
        )
        .unwrap_err();
    assert_eq!(error.code(), Some(RefusalCode(305)));
    assert_eq!(growth_calls.get(), 0);
    assert_eq!(error.actions.len(), 3);
    assert!(error.actions.iter().all(|a| !a.applied));
    assert_eq!(error.actions[2].refusal, Some(RefusalCode(305)));
    unchanged(&env, before);
    // The same complete input can succeed after supplying valid guards.
    advance(&mut env, &policy, 2029, &table);
    assert_eq!(env.controller_state().slots(), &[Scalar::Bool(true)]);
}

#[test]
fn every_hard_check_is_explicit_ordered_available_and_tristate() {
    let policy = policy();
    let table = survival();
    for kind in 0..7 {
        for (verdict, code) in [
            (CheckVerdict::Fail, if kind == 6 { 305 } else { 606 }),
            (CheckVerdict::Indeterminate, 607),
        ] {
            let mut env = environment(&policy, EnvMode::Discovery, 2031, false);
            let before = env.checkpoint().unwrap().digest();
            let e = env
                .step(
                    &control(2029, 2),
                    &policy,
                    request(2029, &table),
                    |frame, action| {
                        let mut checks = allow(frame, action);
                        checks[kind].verdict = verdict;
                        checks
                    },
                    terms,
                    observe,
                )
                .unwrap_err();
            assert_eq!(e.code(), Some(RefusalCode(code)));
            unchanged(&env, before);
        }
    }
    for case in 0..3 {
        let mut env = environment(&policy, EnvMode::Discovery, 2031, false);
        let before = env.checkpoint().unwrap().digest();
        let e = env
            .step(
                &control(2029, 2),
                &policy,
                request(2029, &table),
                |frame, action| {
                    let mut checks = allow(frame, action);
                    match case {
                        0 => checks.swap(0, 1),
                        1 => checks[0].available_at = frame.at.checked_add_days(1).unwrap(),
                        _ => checks[0].valid_until = Some(frame.at),
                    }
                    checks
                },
                terms,
                observe,
            )
            .unwrap_err();
        assert_eq!(e.code(), Some(RefusalCode([612, 108, 606][case])));
        unchanged(&env, before);
    }
}

#[test]
fn later_growth_failure_never_publishes_earlier_cut_or_controller_write() {
    let policy = policy();
    let table = survival();
    let mut env = environment(&policy, EnvMode::Discovery, 2031, false);
    let before = env.checkpoint().unwrap().digest();
    let e = env
        .step(
            &control(2029, 2),
            &policy,
            request(2029, &table),
            allow,
            |slab, ctx, actions| {
                assert_eq!(
                    slab.stand(&key("north")).unwrap().density().trees_per_acre,
                    20.0
                );
                if ctx.list == key("south") {
                    return Err(ProjectionError::PartialCycleUndeclared);
                }
                terms(slab, ctx, actions)
            },
            observe,
        )
        .unwrap_err();
    assert!(matches!(e.failure, StepFailure::Growth(_)));
    assert!(e.actions.iter().all(|a| !a.applied));
    unchanged(&env, before);
}

#[test]
fn invalid_closing_observation_rolls_back_the_complete_transition() {
    let policy = policy();
    let table = survival();
    for case in 0..3 {
        let mut env = environment(&policy, EnvMode::Discovery, 2031, false);
        let before = env.checkpoint().unwrap().digest();
        let e = env
            .step(
                &control(2029, 2),
                &policy,
                request(2029, &table),
                allow,
                terms,
                |slab, clock, stands| {
                    let mut observed = observe(slab, clock, stands)?;
                    match case {
                        0 => observed.at = at(2031),
                        1 => observed.observations[0].available_at = at(2031),
                        _ => {
                            observed.observations[0].channel = ChannelId("undisclosed-truth".into())
                        }
                    }
                    Ok(observed)
                },
            )
            .unwrap_err();
        assert_eq!(
            e.code(),
            Some(RefusalCode(if case == 2 { 612 } else { 108 }))
        );
        unchanged(&env, before);
    }
}

#[test]
fn one_shared_budget_is_reserved_before_the_actor_or_growth_runs() {
    let script = Script::new(vec![vec![cut(0), plant(1)]]);
    let table = survival();
    let mut env = environment(&script, EnvMode::Discovery, 2031, false);
    let before = env.checkpoint().unwrap().digest();
    let e = env
        .step(
            &control(2029, 1),
            &script,
            request(2029, &table),
            allow,
            terms,
            observe,
        )
        .unwrap_err();
    assert!(matches!(
        e.failure,
        StepFailure::Stopped(KernelStop::BudgetExhausted { .. })
    ));
    unchanged(&env, before);
    let first = take(
        env.step(
            &control(2029, 5),
            &script,
            request(2029, &table),
            allow,
            terms,
            observe,
        )
        .unwrap(),
    );
    assert_eq!(first.remaining_budget().stand_years, 3);
    assert_eq!(first.growth().charged_stand_years(), 2);
    let mut next = control(2030, 0);
    next.budget = first.remaining_budget();
    let second = take(
        env.step(&next, &script, request(2030, &table), allow, terms, observe)
            .unwrap(),
    );
    assert_eq!(second.remaining_budget().stand_years, 1);
}

struct Trip {
    at: usize,
    polls: Cell<usize>,
}
impl CancelProbe for Trip {
    fn requested(&self) -> bool {
        let next = self.polls.get() + 1;
        self.polls.set(next);
        next >= self.at
    }
}
#[test]
fn cancellation_at_every_poll_including_final_publication_is_atomic() {
    let policy = policy();
    let table = survival();
    let probe = Trip {
        at: usize::MAX,
        polls: Cell::new(0),
    };
    let mut ctl = control(2029, 2);
    ctl.cancel = &probe;
    let mut successful = environment(&policy, EnvMode::Discovery, 2031, false);
    successful
        .step(&ctl, &policy, request(2029, &table), allow, terms, observe)
        .unwrap();
    assert!(probe.polls.get() > 10);
    for poll in 1..=probe.polls.get() {
        let trip = Trip {
            at: poll,
            polls: Cell::new(0),
        };
        let mut ctl = control(2029, 2);
        ctl.cancel = &trip;
        let mut env = environment(&policy, EnvMode::Discovery, 2031, false);
        let before = env.checkpoint().unwrap().digest();
        let e = env
            .step(&ctl, &policy, request(2029, &table), allow, terms, observe)
            .unwrap_err();
        assert!(e.actions.iter().all(|a| !a.applied));
        unchanged(&env, before);
    }
}

#[test]
fn controller_cannot_act_at_the_horizon_and_final_observation_is_stable() {
    let policy = policy();
    let table = survival();
    let mut env = environment(&policy, EnvMode::Discovery, 2030, false);
    let result = advance(&mut env, &policy, 2029, &table);
    let trace = env.trace_root();
    let final_frame = result.observation().clone();
    let state = policy.state_digest(env.controller_state()).unwrap();
    let result = env
        .step(
            &control(2030, 0),
            &policy,
            request(2030, &table),
            |_, _| panic!("ended environment asked for an authority check"),
            |_, _, _| -> Result<BoundFiveYearTerms, ProjectionError> {
                panic!("ended environment grew")
            },
            |_, _, _| panic!("ended environment replaced its final frame"),
        )
        .unwrap();
    let Transition::Ended(final_view) = result else {
        panic!("expected ended result")
    };
    assert_eq!(final_view.end, EndKind::ExternalTruncation);
    assert_eq!(final_view.observation, final_frame);
    assert_eq!(final_view.trace_root, trace);
    assert_eq!(policy.state_digest(env.controller_state()).unwrap(), state);
}

#[test]
fn only_absorbing_end_cuts_bootstrap() {
    let script = Script::new(vec![]);
    let table = survival();
    let mut env = environment(&script, EnvMode::Discovery, 2031, false);
    let mut req = request(2029, &table);
    req.absorbing_at_closing = true;
    let result = take(
        env.step(&control(2029, 2), &script, req, allow, terms, observe)
            .unwrap(),
    );
    assert_eq!(result.end(), Some(EndKind::AbsorbingEnd));
    assert!(!result.end().unwrap().keeps_bootstrap());
    assert_eq!(env.observation().at, at(2030));
}

#[test]
fn checkpoint_restores_controller_forest_obligations_observation_and_trace_together() {
    let policy = policy();
    let table = survival();
    let mut env = environment(&policy, EnvMode::Discovery, 2032, false);
    advance(&mut env, &policy, 2029, &table);
    let checkpoint = env.checkpoint().unwrap();
    let second = advance(&mut env, &policy, 2030, &table);
    let ending = env.checkpoint().unwrap().digest();
    env.restore(&policy, &checkpoint).unwrap();
    assert_eq!(env.controller_state().slots(), &[Scalar::Bool(true)]);
    assert_eq!(
        env.slab()
            .stand(&key("north"))
            .unwrap()
            .density()
            .trees_per_acre,
        418.0
    );
    assert_eq!(env.observation().at, at(2030));
    assert!(matches!(
        env.obligations()[0].status,
        PlantByStatus::Satisfied { .. }
    ));
    let replay = advance(&mut env, &policy, 2030, &table);
    assert_eq!(replay.digest(), second.digest());
    assert_eq!(replay.trace_root(), second.trace_root());
    assert_eq!(env.checkpoint().unwrap().digest(), ending);
}

#[test]
fn evaluation_checkpoint_restore_and_foreign_discovery_snapshots_refuse() {
    let policy = policy();
    let discovery = environment(&policy, EnvMode::Discovery, 2031, false);
    let checkpoint = discovery.checkpoint().unwrap();
    let mut evaluation = environment(&policy, EnvMode::Evaluation, 2031, false);
    assert_eq!(evaluation.checkpoint().unwrap_err(), RefusalCode(622));
    assert_eq!(
        evaluation.restore(&policy, &checkpoint),
        Err(RefusalCode(622))
    );
    let mut other_horizon = environment(&policy, EnvMode::Discovery, 2032, false);
    let before = other_horizon.checkpoint().unwrap().digest();
    assert_eq!(
        other_horizon.restore(&policy, &checkpoint),
        Err(RefusalCode(612))
    );
    unchanged(&other_horizon, before);
}

#[test]
fn plant_by_obligations_persist_across_empty_stands_and_block_late_growth() {
    let script = Script::new(vec![vec![cut(0)]]);
    let table = survival();
    let mut env = environment(&script, EnvMode::Discovery, 2032, false);
    take(
        env.step(
            &control(2029, 2),
            &script,
            request(2029, &table),
            allow,
            terms,
            observe,
        )
        .unwrap(),
    );
    assert_eq!(
        env.slab()
            .stand(&key("north"))
            .unwrap()
            .density()
            .trees_per_acre,
        0.0
    );
    assert_eq!(env.obligations().len(), 1);
    assert_eq!(env.obligations()[0].status, PlantByStatus::Open);
    let before = env.checkpoint().unwrap().digest();
    let e = env
        .step(
            &control(2030, 2),
            &script,
            request(2030, &table),
            allow,
            terms,
            observe,
        )
        .unwrap_err();
    assert!(matches!(e.failure, StepFailure::RegenerationOverdue { .. }));
    unchanged(&env, before);
}

#[test]
fn next_boundary_planting_satisfies_pending_requirement_and_resets_management_age() {
    let script = Script::new(vec![vec![cut(0)], vec![plant(0)]]);
    let table = survival();
    let mut env = environment(&script, EnvMode::Discovery, 2032, false);
    env.step(
        &control(2029, 2),
        &script,
        request(2029, &table),
        allow,
        terms,
        observe,
    )
    .unwrap();
    let original_id = env.obligations()[0].id;
    env.step(
        &control(2030, 2),
        &script,
        request(2030, &table),
        allow,
        terms,
        observe,
    )
    .unwrap();
    assert_eq!(env.obligations()[0].id, original_id);
    assert!(
        matches!(env.obligations()[0].status, PlantByStatus::Satisfied { at: when, .. } if when == at(2030))
    );
    assert_eq!(env.stands()[0].rotation_age_y, 1);
    assert_eq!(
        env.slab()
            .stand(&key("north"))
            .unwrap()
            .density()
            .trees_per_acre,
        400.0
    );
    env.step(
        &control(2031, 2),
        &script,
        request(2031, &table),
        allow,
        terms,
        observe,
    )
    .unwrap();
    assert_eq!(
        env.slab()
            .stand(&key("north"))
            .unwrap()
            .density()
            .trees_per_acre,
        360.0
    );
}

#[test]
fn regeneration_intent_cannot_extend_an_existing_hard_deadline() {
    let script = Script::new(vec![
        vec![cut(0)],
        vec![proposed(
            0,
            Action::Regenerate {
                method: RegenMethod::Plant,
                within_d: 4000,
            },
        )],
    ]);
    let table = survival();
    let mut env = environment(&script, EnvMode::Discovery, 2032, false);
    env.step(
        &control(2029, 2),
        &script,
        request(2029, &table),
        allow,
        terms,
        observe,
    )
    .unwrap();
    let before = env.checkpoint().unwrap().digest();
    let e = env
        .step(
            &control(2030, 2),
            &script,
            request(2030, &table),
            allow,
            terms,
            observe,
        )
        .unwrap_err();
    assert_eq!(e.code(), Some(RefusalCode(141)));
    unchanged(&env, before);
}

#[test]
fn canonical_stand_action_and_due_tier_order_preserve_complete_results() {
    let table = survival();
    let mut retain = proposed(
        0,
        Action::Retain {
            share_permille: 200,
            kind: RetentionKind::Dispersed,
        },
    );
    retain.tier = DecisionTier::Company;
    let ordered = vec![retain.clone(), cut(1), plant(2)];
    let mut reversed = ordered.clone();
    reversed.reverse();
    let a = Script::new(vec![ordered]);
    let b = Script::new(vec![reversed]);
    let mut env_a = environment(&a, EnvMode::Discovery, 2031, false);
    let mut env_b = environment(&b, EnvMode::Discovery, 2031, true);
    let due_a = [DecisionTier::Company, DecisionTier::Stand];
    let due_b = [DecisionTier::Stand, DecisionTier::Company];
    let mut request_a = request(2029, &table);
    request_a.due = &due_a;
    let mut request_b = request(2029, &table);
    request_b.due = &due_b;
    let first = take(
        env_a
            .step(&control(2029, 2), &a, request_a, allow, terms, observe)
            .unwrap(),
    );
    let second = take(
        env_b
            .step(&control(2029, 2), &b, request_b, allow, terms, observe)
            .unwrap(),
    );
    assert_eq!(first.actions(), second.actions());
    assert_eq!(first.digest(), second.digest());
    assert_eq!(env_a.slab().digest(), env_b.slab().digest());
    assert_eq!(
        env_a.checkpoint().unwrap().digest(),
        env_b.checkpoint().unwrap().digest()
    );
}

#[test]
fn fixed_actor_bytes_keep_actions_identical_under_100_hidden_growth_variations() {
    let policy = policy();
    let table = survival();
    let mut reference = None;
    let mut state_digests = std::collections::BTreeSet::new();
    for model in 0..100_u32 {
        let mut env = environment(&policy, EnvMode::Discovery, 2031, false);
        let result = take(
            env.step(
                &control(2029, 2),
                &policy,
                request(2029, &table),
                allow,
                |slab, ctx, _| {
                    BoundFiveYearTerms::bind(
                        slab,
                        ctx.clone(),
                        MemberId::new("hidden-fixture").unwrap(),
                        Some(PartialCycleLaw::CompoundSurvivalLinearIncrements),
                        slab.stand(&ctx.list)
                            .unwrap()
                            .records()
                            .map(|r| FiveYearTerms {
                                rec_id: r.rec_id,
                                dds_in2: 1. + model as f32,
                                bark_ratio: 1.,
                                height_increment_ft: 1.,
                                mortality_probability: f64::from(model) / 200.,
                            })
                            .collect(),
                    )
                },
                observe,
            )
            .unwrap(),
        );
        let current = (result.decision(), result.actions().to_vec());
        if let Some(expected) = &reference {
            assert_eq!(&current, expected);
        } else {
            reference = Some(current);
        }
        state_digests.insert(env.slab().digest().0);
    }
    assert!(
        state_digests.len() > 1,
        "the hidden physical variation must actually change state"
    );
}

#[test]
fn unsupported_actions_and_bad_sequences_never_disappear_silently() {
    let unsupported = vec![
        ProposedAction {
            tier: DecisionTier::Stand,
            ordinal: 0,
            action: TierAction::Sell {
                stands: vec![key("north").stand],
                contract: ContractForm::LumpSumStanding,
            },
        },
        proposed(
            0,
            Action::Fertilize {
                n_lb_ac: 100,
                p_lb_ac: 50,
            },
        ),
        proposed(
            0,
            Action::Thin {
                kind: ThinKind::Row,
                target: ThinTarget::RemovalSharePermille(300),
                window: AgeWindow {
                    min_y: 20,
                    max_y: 40,
                },
            },
        ),
        proposed(
            0,
            Action::Retain {
                share_permille: 200,
                kind: RetentionKind::RipSmzBuffer,
            },
        ),
    ];
    let table = survival();
    for action in unsupported {
        let script = Script::new(vec![vec![action]]);
        let mut env = environment(&script, EnvMode::Discovery, 2031, false);
        let before = env.checkpoint().unwrap().digest();
        let e = env
            .step(
                &control(2029, 2),
                &script,
                request(2029, &table),
                allow,
                terms,
                observe,
            )
            .unwrap_err();
        assert_eq!(e.code(), Some(RefusalCode(606)));
        assert_eq!(e.actions.len(), 1);
        assert!(!e.actions[0].applied);
        unchanged(&env, before);
    }
    for actions in [
        vec![plant(0), cut(1)],
        vec![cut(0), cut(1)],
        vec![
            cut(0),
            proposed(
                1,
                Action::Retain {
                    share_permille: 100,
                    kind: RetentionKind::Dispersed,
                },
            ),
        ],
    ] {
        let script = Script::new(vec![actions]);
        let mut env = environment(&script, EnvMode::Discovery, 2031, false);
        let before = env.checkpoint().unwrap().digest();
        let e = env
            .step(
                &control(2029, 2),
                &script,
                request(2029, &table),
                allow,
                terms,
                observe,
            )
            .unwrap_err();
        assert_eq!(e.code(), Some(RefusalCode(606)));
        unchanged(&env, before);
    }
}

#[test]
fn supported_from_below_thinning_consumes_residual_stock_without_resetting_rotation() {
    let script = Script::new(vec![vec![proposed(
        0,
        Action::Thin {
            kind: ThinKind::FromBelow,
            target: ThinTarget::ResidualTpa(60),
            window: AgeWindow {
                min_y: 20,
                max_y: 40,
            },
        },
    )]]);
    let table = survival();
    let mut env = environment(&script, EnvMode::Discovery, 2031, false);
    let first = take(
        env.step(
            &control(2029, 2),
            &script,
            request(2029, &table),
            allow,
            terms,
            observe,
        )
        .unwrap(),
    );
    assert_eq!(
        first.growth().stands()[0]
            .harvest()
            .unwrap()
            .report()
            .summary
            .removed_tpa,
        40.0
    );
    assert_eq!(
        env.slab()
            .stand(&key("north"))
            .unwrap()
            .density()
            .trees_per_acre,
        54.0
    );
    assert_eq!(env.stands()[0].rotation_age_y, 31);
    assert!(env.obligations().is_empty());
}

#[test]
fn late_output_limits_refuse_before_publication() {
    let policy = policy();
    let table = survival();
    for cap in 0..2 {
        let mut declared = spec(EnvMode::Discovery, 2031, false);
        if cap == 0 {
            declared.limits.max_step_bytes = 1;
        } else {
            declared.limits.max_obligations = 0;
        }
        let mut env = configured(&policy, declared);
        let before = env.checkpoint().unwrap().digest();
        let e = env
            .step(
                &control(2029, 2),
                &policy,
                request(2029, &table),
                allow,
                terms,
                observe,
            )
            .unwrap_err();
        assert_eq!(e.code(), Some(RefusalCode(624)));
        assert!(e.actions.iter().all(|a| !a.applied));
        unchanged(&env, before);
    }
}

#[test]
fn wrong_epoch_horizon_determinism_and_future_survival_refuse_atomically() {
    let policy = policy();
    let table = survival();
    for case in 0..5 {
        let mut env = environment(&policy, EnvMode::Discovery, 2031, false);
        let before = env.checkpoint().unwrap().digest();
        let mut ctl = control(2029, 2);
        let mut req = request(2029, &table);
        match case {
            0 => ctl.now = at(2028),
            1 => req.closing = boundary(2031),
            2 => req.closing.at = at(2031),
            3 => ctl.determinism = DeterminismClass::Exact,
            _ => req.survival.as_mut().unwrap().available_at = at(2030),
        }
        let e = env
            .step(&ctl, &policy, req, allow, terms, observe)
            .unwrap_err();
        assert!(e.code().is_some());
        unchanged(&env, before);
    }
}
