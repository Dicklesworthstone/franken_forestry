#[path = "../examples/annual_policy/fixture.rs"]
mod fixture;

use fforest_core::{
    ids::Digest32,
    kernelctl::{CancelProbe, KernelCtl},
    money::wide::DEFAULT_WORK_LIMIT,
    refusal::RefusalCode,
};
use fforest_growth::{
    projection::{BoundFiveYearTerms, ProjectionError},
    state::WorldTreeSlab,
};
use fforest_gym::{
    env::{requirements::*, *},
    wire::*,
};
use fixture::*;
use std::cell::Cell;

struct Script(Vec<Vec<ProposedAction>>);
impl Controller for Script {
    type State = u32;
    fn identity(&self) -> Digest32 {
        id(40)
    }
    fn bind(&self) -> u32 {
        0
    }
    fn state_digest(&self, state: &u32) -> Result<Digest32, ControllerFailure> {
        Ok(Digest32::derive(
            "harvest-requirement-test-state",
            &state.to_le_bytes(),
        ))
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
        let source = Digest32::derive("harvest-requirement-test-decision", &state.to_le_bytes());
        let actions = self.0.get(*state as usize).cloned().unwrap_or_default();
        *state += 1;
        Ok(ControllerDecision { source, actions })
    }
}
fn proposed(name: &str, ordinal: u32, action: Action) -> ProposedAction {
    ProposedAction {
        tier: DecisionTier::Stand,
        ordinal,
        action: TierAction::Stand {
            stand: key(name).stand,
            action,
        },
    }
}
fn cut(name: &str, ordinal: u32) -> ProposedAction {
    proposed(
        name,
        ordinal,
        Action::FinalHarvest {
            window: AgeWindow {
                min_y: 0,
                max_y: 100,
            },
            waste: WastePolicy::LeaveOnSite,
        },
    )
}
fn retain(name: &str, ordinal: u32, share_permille: u16) -> ProposedAction {
    proposed(
        name,
        ordinal,
        Action::Retain {
            share_permille,
            kind: RetentionKind::Dispersed,
        },
    )
}
fn plant(name: &str, ordinal: u32) -> ProposedAction {
    proposed(
        name,
        ordinal,
        Action::Plant {
            species: SpeciesCode(131),
            tpa: 500,
            stock: StockClass::BareRootCmc,
        },
    )
}
fn control_with_work(year: i32) -> KernelCtl<'static> {
    let mut ctl = control(year, 2);
    ctl.budget.solver_iters = 1_000_000;
    ctl
}
fn rule_spec() -> HarvestRequirementSpec {
    HarvestRequirementSpec {
        source: id(41),
        available_at: at(2028),
        green_up_years: 3,
        annual_clearcut_limit: 2,
        adjacency: Some(vec![StandAdjacency {
            left: key("north").stand,
            right: key("south").stand,
        }]),
        opening_history: Some(OpeningHarvestHistory {
            source: id(42),
            available_at: at(2029),
            from_year: 2026,
            through: boundary(2029),
            clearcuts: vec![],
        }),
        stands: ["north", "south"]
            .map(|name| StandRequirement {
                stand: key(name).stand,
                minimum_residual_ba_permille: Some(0),
                reforestation: ReforestationRule::PlantWithinDays(730),
            })
            .to_vec(),
    }
}
fn take(result: GuardedTransition) -> GuardedStep {
    match result {
        GuardedTransition::Advanced(step) => step,
        GuardedTransition::Ended(_) => panic!("expected annual step"),
    }
}
fn context<'a>(
    rules: &'a CheckedHarvestRequirements,
    history: &'a [&'a GuardedStep],
) -> RequirementContext<'a> {
    RequirementContext {
        rules,
        history,
        exact_work_limit: DEFAULT_WORK_LIMIT,
    }
}
fn configured(script: &Script, spec: EnvironmentSpec) -> AnnualEnvironment<u32> {
    let (slab, clock) = world(false);
    AnnualEnvironment::new(script, slab, clock, frame(2029, 30), spec).unwrap()
}
fn refuses_before_growth(
    env: &mut AnnualEnvironment<u32>,
    script: &Script,
    rules: &CheckedHarvestRequirements,
    history: &[&GuardedStep],
    year: i32,
    code: u16,
) -> GuardedStepError<ProjectionError> {
    let before = env.checkpoint().unwrap().digest();
    let error = env
        .step_with_requirements(
            &control_with_work(year),
            script,
            request(year, &survival()),
            context(rules, history),
            allow,
            |_, _, _| -> Result<BoundFiveYearTerms, ProjectionError> {
                panic!("refused requirements reached growth")
            },
            observe,
        )
        .unwrap_err();
    assert_eq!(error.step.code(), Some(RefusalCode(code)));
    assert!(error.step.actions.iter().all(|a| !a.applied));
    assert_eq!(env.checkpoint().unwrap().digest(), before);
    error
}

#[test]
fn a_retained_refusal_keeps_the_complete_assessment_after_the_step_is_dropped() {
    let script = Script(vec![vec![cut("north", 0), cut("south", 1)]]);
    let mut env = environment(&script, EnvMode::Discovery, 2032, false);
    let rules = CheckedHarvestRequirements::freeze(rule_spec(), &env).unwrap();
    let error = refuses_before_growth(&mut env, &script, &rules, &[], 2029, 606);
    let report = error.requirements.as_ref().unwrap();
    let retained = report.clone();
    assert!(std::ptr::eq(report.findings(), retained.findings()));
    let failed: StepError<ProjectionError> = *error.step;
    drop(error.requirements);
    assert_eq!(failed.code(), Some(RefusalCode(606)));
    assert_eq!(failed.actions.len(), 2);
    assert!(failed.actions.iter().all(|action| !action.applied));
    drop(failed);
    assert!(!retained.permits_step());
    assert_eq!(retained.supplied_checks().len(), 2);
    assert_eq!(retained.opening_trace(), env.trace_root());
    assert_eq!(retained.at(), env.boundary());
}

#[test]
fn simultaneous_adjacent_cuts_cannot_pass_individual_all_pass_guards() {
    let script = Script(vec![vec![cut("north", 0), cut("south", 1)]]);
    let mut env = environment(&script, EnvMode::Discovery, 2032, false);
    let rules = CheckedHarvestRequirements::freeze(rule_spec(), &env).unwrap();
    let error = refuses_before_growth(&mut env, &script, &rules, &[], 2029, 606);
    assert_eq!(error.step.actions.len(), 2);
    let report = error.requirements.unwrap();
    let blocked = report
        .findings()
        .iter()
        .filter(|f| {
            f.kind == RequirementKind::GreenUp
                && matches!(
                    f.status,
                    RequirementStatus::NonCompliant {
                        reason: RequirementReason::AdjacentCut { .. },
                        ..
                    }
                )
        })
        .count();
    assert_eq!(blocked, 2);
    assert!(!report.permits_step());
}

#[test]
fn annual_cut_limit_counts_all_proposals_and_zero_removal_is_not_a_cut() {
    let script = Script(vec![vec![cut("north", 0), cut("south", 1)]]);
    let mut env = environment(&script, EnvMode::Discovery, 2032, false);
    let mut spec = rule_spec();
    spec.adjacency = Some(vec![]);
    spec.annual_clearcut_limit = 1;
    let rules = CheckedHarvestRequirements::freeze(spec, &env).unwrap();
    let error = refuses_before_growth(&mut env, &script, &rules, &[], 2029, 606);
    assert!(
        error
            .requirements
            .unwrap()
            .findings()
            .iter()
            .any(|f| matches!(
                f.status,
                RequirementStatus::NonCompliant {
                    reason: RequirementReason::AnnualLimitExceeded { cuts: 2, limit: 1 },
                    ..
                }
            ))
    );

    let script = Script(vec![vec![
        retain("north", 0, 1000),
        cut("north", 1),
        cut("south", 2),
    ]]);
    let mut env = environment(&script, EnvMode::Discovery, 2032, false);
    let mut spec = rule_spec();
    spec.annual_clearcut_limit = 1;
    let rules = CheckedHarvestRequirements::freeze(spec, &env).unwrap();
    let step = take(
        env.step_with_requirements(
            &control_with_work(2029),
            &script,
            request(2029, &survival()),
            context(&rules, &[]),
            allow,
            terms,
            observe,
        )
        .unwrap(),
    );
    assert!(step.requirements().permits_step());
    assert_eq!(
        step.requirements()
            .findings()
            .iter()
            .filter(|f| f.kind == RequirementKind::AnnualClearcutLimit)
            .count(),
        1
    );
}

#[test]
fn prehistory_green_up_refuses_two_years_and_allows_exact_three_years() {
    for (year, allowed) in [(2027, false), (2026, true)] {
        let script = Script(vec![vec![cut("north", 0)]]);
        let mut env = environment(&script, EnvMode::Discovery, 2032, false);
        let mut spec = rule_spec();
        spec.opening_history
            .as_mut()
            .unwrap()
            .clearcuts
            .push(HistoricalClearcut {
                occurrence: id(43),
                stand: key("south").stand,
                at: boundary(year),
            });
        let rules = CheckedHarvestRequirements::freeze(spec, &env).unwrap();
        if allowed {
            let step = take(
                env.step_with_requirements(
                    &control_with_work(2029),
                    &script,
                    request(2029, &survival()),
                    context(&rules, &[]),
                    allow,
                    terms,
                    observe,
                )
                .unwrap(),
            );
            assert!(step.requirements().permits_step());
        } else {
            refuses_before_growth(&mut env, &script, &rules, &[], 2029, 606);
        }
    }
}

#[test]
fn missing_topology_history_and_retention_are_indeterminate() {
    for missing in 0..4 {
        let script = Script(vec![vec![cut("north", 0)]]);
        let mut env = environment(&script, EnvMode::Discovery, 2032, false);
        let mut spec = rule_spec();
        match missing {
            0 => spec.adjacency = None,
            1 => spec.opening_history = None,
            2 => spec.opening_history.as_mut().unwrap().from_year = 2028,
            _ => spec.stands[0].minimum_residual_ba_permille = None,
        }
        let rules = CheckedHarvestRequirements::freeze(spec, &env).unwrap();
        let error = refuses_before_growth(&mut env, &script, &rules, &[], 2029, 607);
        assert!(
            error
                .requirements
                .unwrap()
                .findings()
                .iter()
                .any(|f| matches!(f.status, RequirementStatus::Indeterminate { .. }))
        );
    }
}

#[test]
fn actual_residual_basal_area_not_requested_retention_controls_admission() {
    for retained in [99, 100] {
        let script = Script(vec![vec![retain("north", 0, retained), cut("north", 1)]]);
        let mut env = environment(&script, EnvMode::Discovery, 2032, false);
        let mut spec = rule_spec();
        spec.stands[0].minimum_residual_ba_permille = Some(100);
        let rules = CheckedHarvestRequirements::freeze(spec, &env).unwrap();
        if retained == 99 {
            let error = refuses_before_growth(&mut env, &script, &rules, &[], 2029, 606);
            let report = error.requirements.unwrap();
            assert_eq!(report.retention_proofs().len(), 1);
            assert!(report.findings().iter().any(|f| matches!(
                f.status,
                RequirementStatus::NonCompliant {
                    reason: RequirementReason::ResidualBelowMinimum,
                    ..
                }
            )));
        } else {
            let step = take(
                env.step_with_requirements(
                    &control_with_work(2029),
                    &script,
                    request(2029, &survival()),
                    context(&rules, &[]),
                    allow,
                    terms,
                    observe,
                )
                .unwrap(),
            );
            let proof = &step.requirements().retention_proofs()[0];
            let harvest = step.step().growth().stands()[0].harvest().unwrap().report();
            assert_eq!(proof.residual_records.0, harvest.closing.0);
            assert!(step.requirements().exact_work_used() > 0);
            assert_eq!(harvest.summary.residual_tpa, 10.);
        }
    }
}

#[test]
fn packed_residual_rounding_cannot_slip_below_a_hard_minimum() {
    // 7 * 10% is packed below exact 0.7, although the prescription says 10%.
    let script = Script(vec![vec![retain("north", 0, 100), cut("north", 1)]]);
    let (_, clock) = world(false);
    let slab = WorldTreeSlab::new(vec![
        (key("north"), vec![tree(7.)]),
        (key("south"), vec![tree(50.)]),
    ])
    .unwrap();
    let clock = fforest_growth::cycle::CycleClock::new(&slab, clock.entries().to_vec()).unwrap();
    let mut env = AnnualEnvironment::new(
        &script,
        slab,
        clock,
        frame(2029, 30),
        spec(EnvMode::Discovery, 2032, false),
    )
    .unwrap();
    let mut spec = rule_spec();
    spec.stands[0].minimum_residual_ba_permille = Some(100);
    let rules = CheckedHarvestRequirements::freeze(spec, &env).unwrap();
    refuses_before_growth(&mut env, &script, &rules, &[], 2029, 606);
}

#[test]
fn actual_guarded_history_is_required_and_reordered_or_raw_steps_cannot_replace_it() {
    let script = Script(vec![
        vec![cut("north", 0), plant("north", 1)],
        vec![],
        vec![cut("south", 0)],
    ]);
    let mut env = environment(&script, EnvMode::Discovery, 2033, false);
    let rules = CheckedHarvestRequirements::freeze(rule_spec(), &env).unwrap();
    let first = take(
        env.step_with_requirements(
            &control_with_work(2029),
            &script,
            request(2029, &survival()),
            context(&rules, &[]),
            allow,
            terms,
            observe,
        )
        .unwrap(),
    );
    refuses_before_growth(&mut env, &script, &rules, &[], 2030, 612);
    let second = take(
        env.step_with_requirements(
            &control_with_work(2030),
            &script,
            request(2030, &survival()),
            context(&rules, &[&first]),
            allow,
            terms,
            observe,
        )
        .unwrap(),
    );
    refuses_before_growth(&mut env, &script, &rules, &[&second, &first], 2031, 612);
    let error = refuses_before_growth(&mut env, &script, &rules, &[&first, &second], 2031, 606);
    assert!(
        error
            .requirements
            .unwrap()
            .findings()
            .iter()
            .any(|f| matches!(
                f.status,
                RequirementStatus::NonCompliant {
                    reason: RequirementReason::AdjacentCut { year: 2029, .. },
                    ..
                }
            ))
    );

    let mut raw = environment(&script, EnvMode::Discovery, 2033, false);
    let rules = CheckedHarvestRequirements::freeze(rule_spec(), &raw).unwrap();
    raw.step(
        &control(2029, 2),
        &script,
        request(2029, &survival()),
        allow,
        terms,
        observe,
    )
    .unwrap();
    refuses_before_growth(&mut raw, &script, &rules, &[], 2030, 612);
}

#[test]
fn planting_is_enforced_and_terminal_pending_obligations_stay_indeterminate() {
    let script = Script(vec![vec![cut("north", 0)]]);
    let mut env = environment(&script, EnvMode::Discovery, 2030, false);
    let rules = CheckedHarvestRequirements::freeze(rule_spec(), &env).unwrap();
    let first = take(
        env.step_with_requirements(
            &control_with_work(2029),
            &script,
            request(2029, &survival()),
            context(&rules, &[]),
            allow,
            terms,
            observe,
        )
        .unwrap(),
    );
    let audit = rules
        .audit(&control_with_work(2030), &env, &[&first])
        .unwrap();
    assert!(!audit.is_compliant());
    assert!(audit.findings().iter().any(|f| matches!(
        f.status,
        RequirementStatus::Indeterminate {
            reason: RequirementReason::OutstandingPlanting { .. }
        }
    )));

    let mut spec = spec(EnvMode::Discovery, 2032, false);
    spec.stands[0].plant_by = None;
    let mut env = configured(&script, spec);
    let rules = CheckedHarvestRequirements::freeze(rule_spec(), &env).unwrap();
    refuses_before_growth(&mut env, &script, &rules, &[], 2029, 607);
}

#[test]
fn due_planting_blocks_before_growth_and_a_timely_plant_resolves_audit() {
    let script = Script(vec![vec![cut("north", 0)]]);
    let mut env = environment(&script, EnvMode::Discovery, 2032, false);
    let rules = CheckedHarvestRequirements::freeze(rule_spec(), &env).unwrap();
    let first = take(
        env.step_with_requirements(
            &control_with_work(2029),
            &script,
            request(2029, &survival()),
            context(&rules, &[]),
            allow,
            terms,
            observe,
        )
        .unwrap(),
    );
    refuses_before_growth(&mut env, &script, &rules, &[&first], 2030, 141);

    let script = Script(vec![vec![cut("north", 0)], vec![plant("north", 0)]]);
    let mut env = environment(&script, EnvMode::Discovery, 2031, false);
    let rules = CheckedHarvestRequirements::freeze(rule_spec(), &env).unwrap();
    let first = take(
        env.step_with_requirements(
            &control_with_work(2029),
            &script,
            request(2029, &survival()),
            context(&rules, &[]),
            allow,
            terms,
            observe,
        )
        .unwrap(),
    );
    let second = take(
        env.step_with_requirements(
            &control_with_work(2030),
            &script,
            request(2030, &survival()),
            context(&rules, &[&first]),
            allow,
            terms,
            observe,
        )
        .unwrap(),
    );
    assert!(
        rules
            .audit(&control_with_work(2031), &env, &[&first, &second])
            .unwrap()
            .is_compliant()
    );
}

#[test]
fn planting_in_the_harvest_batch_satisfies_rule_without_a_future_deadline() {
    let script = Script(vec![vec![cut("north", 0), plant("north", 1)]]);
    let mut declared = spec(EnvMode::Discovery, 2030, false);
    declared.stands[0].plant_by = None;
    let mut env = configured(&script, declared);
    let rules = CheckedHarvestRequirements::freeze(rule_spec(), &env).unwrap();
    let step = take(
        env.step_with_requirements(
            &control_with_work(2029),
            &script,
            request(2029, &survival()),
            context(&rules, &[]),
            allow,
            terms,
            observe,
        )
        .unwrap(),
    );
    assert!(step.requirements().permits_step());
    assert!(
        rules
            .audit(&control_with_work(2030), &env, &[&step])
            .unwrap()
            .is_compliant()
    );
}

#[test]
fn stand_requirements_never_approve_missing_cash_or_authority_evidence() {
    for (index, code) in [(5, 607), (6, 305)] {
        let script = Script(vec![vec![cut("north", 0)]]);
        let mut env = environment(&script, EnvMode::Discovery, 2032, false);
        let rules = CheckedHarvestRequirements::freeze(rule_spec(), &env).unwrap();
        let before = env.checkpoint().unwrap().digest();
        let error = env
            .step_with_requirements(
                &control_with_work(2029),
                &script,
                request(2029, &survival()),
                context(&rules, &[]),
                |frame, action| {
                    let mut checks = allow(frame, action);
                    checks[index].verdict = if index == 5 {
                        CheckVerdict::Indeterminate
                    } else {
                        CheckVerdict::Fail
                    };
                    checks
                },
                |_, _, _| -> Result<BoundFiveYearTerms, ProjectionError> {
                    panic!("unauthorized growth")
                },
                observe,
            )
            .unwrap_err();
        assert_eq!(error.step.code(), Some(RefusalCode(code)));
        assert_eq!(env.checkpoint().unwrap().digest(), before);
    }
}

#[test]
fn frozen_rules_and_checkpoint_replay_preserve_rules_and_receipts() {
    let script = Script(vec![vec![cut("north", 0), plant("north", 1)]]);
    let mut env = environment(&script, EnvMode::Discovery, 2032, false);
    let mut reversed = rule_spec();
    reversed.stands.reverse();
    let edge = &mut reversed.adjacency.as_mut().unwrap()[0];
    std::mem::swap(&mut edge.left, &mut edge.right);
    let rules = CheckedHarvestRequirements::freeze(rule_spec(), &env).unwrap();
    let canonical = CheckedHarvestRequirements::freeze(reversed, &env).unwrap();
    assert_eq!(rules.rules(), canonical.rules());
    let checkpoint = env.checkpoint().unwrap();
    let first = take(
        env.step_with_requirements(
            &control_with_work(2029),
            &script,
            request(2029, &survival()),
            context(&rules, &[]),
            allow,
            terms,
            observe,
        )
        .unwrap(),
    );
    assert!(CheckedHarvestRequirements::freeze(rule_spec(), &env).is_err());
    env.restore(&script, &checkpoint).unwrap();
    let replay = take(
        env.step_with_requirements(
            &control_with_work(2029),
            &script,
            request(2029, &survival()),
            context(&rules, &[]),
            allow,
            terms,
            observe,
        )
        .unwrap(),
    );
    assert_eq!(first.step().digest(), replay.step().digest());
    assert_eq!(
        first.requirements().findings(),
        replay.requirements().findings()
    );
    assert_eq!(
        first.requirements().retention_proofs(),
        replay.requirements().retention_proofs()
    );
    assert_eq!(first.requirements().rules(), replay.requirements().rules());
}

struct Trip {
    trip: usize,
    polls: Cell<usize>,
}

#[test]
fn a_thin_that_packs_to_zero_is_a_physical_clearcut_for_green_up_and_aac() {
    for adjacent_cut in [false, true] {
        let mut actions = vec![proposed(
            "north",
            0,
            Action::Thin {
                kind: ThinKind::FromBelow,
                target: ThinTarget::ResidualBaFt2Ac(1),
                window: AgeWindow {
                    min_y: 0,
                    max_y: 100,
                },
            },
        )];
        if adjacent_cut {
            actions.push(cut("south", 1));
        }
        let script = Script(vec![actions]);
        let (_, clock) = world(false);
        let mut huge = tree(100.);
        huge.dbh_in = f32::MAX;
        let slab = WorldTreeSlab::new(vec![
            (key("north"), vec![huge]),
            (key("south"), vec![tree(50.)]),
        ])
        .unwrap();
        let clock =
            fforest_growth::cycle::CycleClock::new(&slab, clock.entries().to_vec()).unwrap();
        let mut env = AnnualEnvironment::new(
            &script,
            slab,
            clock,
            frame(2029, 30),
            spec(EnvMode::Discovery, 2032, false),
        )
        .unwrap();
        let mut declared = rule_spec();
        if !adjacent_cut {
            declared.annual_clearcut_limit = 0;
        }
        let rules = CheckedHarvestRequirements::freeze(declared, &env).unwrap();
        let error = refuses_before_growth(&mut env, &script, &rules, &[], 2029, 606);
        let kind = if adjacent_cut {
            RequirementKind::GreenUp
        } else {
            RequirementKind::AnnualClearcutLimit
        };
        assert!(
            error
                .requirements
                .unwrap()
                .findings()
                .iter()
                .any(|f| f.stand == key("north").stand
                    && f.kind == kind
                    && matches!(f.status, RequirementStatus::NonCompliant { .. }))
        );
    }
}

#[test]
fn absent_rule_or_history_sources_do_not_attest_to_complete_evidence() {
    let script = Script(vec![]);
    let env = environment(&script, EnvMode::Discovery, 2032, false);
    for missing in 0..3 {
        let mut spec = rule_spec();
        match missing {
            0 => spec.source = Digest32::default(),
            1 => spec.opening_history.as_mut().unwrap().source = Digest32::default(),
            _ => spec
                .opening_history
                .as_mut()
                .unwrap()
                .clearcuts
                .push(HistoricalClearcut {
                    occurrence: Digest32::default(),
                    stand: key("south").stand,
                    at: boundary(2028),
                }),
        }
        assert_eq!(
            CheckedHarvestRequirements::freeze(spec, &env)
                .unwrap_err()
                .code(),
            RefusalCode(607)
        );
    }
}
impl CancelProbe for Trip {
    fn requested(&self) -> bool {
        let n = self.polls.get() + 1;
        self.polls.set(n);
        n >= self.trip
    }
}
#[test]
fn cancellation_work_and_exact_arithmetic_refusals_leave_the_transaction_unpublished() {
    let script = Script(vec![vec![cut("north", 0)]]);
    for mode in 0..3 {
        let mut env = environment(&script, EnvMode::Discovery, 2032, false);
        let rules = CheckedHarvestRequirements::freeze(rule_spec(), &env).unwrap();
        let before = env.checkpoint().unwrap().digest();
        let mut ctl = control_with_work(2029);
        let trip = Trip {
            trip: 9,
            polls: Cell::new(0),
        };
        let mut ctx = context(&rules, &[]);
        match mode {
            0 => ctl.budget.solver_iters = 0,
            1 => ctx.exact_work_limit = 0,
            _ => ctl.cancel = &trip,
        }
        let error = env
            .step_with_requirements(
                &ctl,
                &script,
                request(2029, &survival()),
                ctx,
                allow,
                terms,
                observe,
            )
            .unwrap_err();
        assert!(error.step.actions.iter().all(|a| !a.applied));
        assert_eq!(env.checkpoint().unwrap().digest(), before);
    }
}
