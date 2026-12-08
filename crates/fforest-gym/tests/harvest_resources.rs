#[path = "../examples/annual_policy/fixture.rs"]
mod fixture;

use fforest_core::{
    ids::{Digest32, MethodEditionId},
    kernelctl::{CancelProbe, KernelCtl},
    money::wide::{DEFAULT_WORK_LIMIT, WideFrac},
    refusal::RefusalCode,
    time::TimeInterval,
    units::{MeasUnit, MeasurandId, MeasuredQty, QuantityKind, Ratio, UnitRegistry},
};
use fforest_growth::{
    cycle::CycleClock,
    projection::{BoundFiveYearTerms, ProjectionError},
    state::WorldTreeSlab,
};
use fforest_gym::{
    env::{harvest_resources::*, *},
    wire::*,
};
use fixture::*;
use std::cell::Cell;

struct Script(Vec<Vec<ProposedAction>>);
impl Controller for Script {
    type State = u32;
    fn identity(&self) -> Digest32 {
        id(80)
    }
    fn bind(&self) -> u32 {
        0
    }
    fn state_digest(&self, state: &u32) -> Result<Digest32, ControllerFailure> {
        Ok(Digest32::derive(
            "physical-resource-test-state",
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
        let source = Digest32::derive("physical-resource-test-decision", &state.to_le_bytes());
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
fn thin(name: &str, ordinal: u32, residual: u16) -> ProposedAction {
    proposed(
        name,
        ordinal,
        Action::Thin {
            kind: ThinKind::FromBelow,
            target: ThinTarget::ResidualTpa(residual),
            window: AgeWindow {
                min_y: 0,
                max_y: 100,
            },
        },
    )
}
fn acres(amount: i64, registry: &UnitRegistry) -> MeasuredQty {
    MeasuredQty::from_ratio(
        Ratio::new(amount, 1).unwrap(),
        MeasUnit(9),
        MeasurandId::new(
            QuantityKind::Area,
            MethodEditionId::new("supplied-stand-area-v1").unwrap(),
            registry.row(MeasUnit(9)).unwrap().bases.clone(),
        )
        .unwrap(),
        registry,
    )
    .unwrap()
}
fn declared(metric: HarvestMetric, kind: HarvestResourceKind, limit: Ratio) -> HarvestResourceSpec {
    let registry = UnitRegistry::embedded().unwrap();
    HarvestResourceSpec {
        source: id(81),
        available_at: at(2028),
        stand_areas: vec![
            HarvestStandArea {
                stand: key("north").stand,
                acres: acres(2, &registry),
            },
            HarvestStandArea {
                stand: key("south").stand,
                acres: acres(3, &registry),
            },
        ],
        resources: vec![HarvestResource {
            id: id(82),
            kind,
            metric,
            stands: vec![key("north").stand, key("south").stand],
            windows: vec![HarvestResourceWindow {
                id: id(83),
                window: TimeInterval::new(at(2029), at(2033)).unwrap(),
                limit,
                opening_used: None,
            }],
        }],
    }
}
fn stems(limit: i64) -> HarvestResourceSpec {
    declared(
        HarvestMetric::RepresentedStems,
        HarvestResourceKind::Capacity,
        Ratio::new(limit, 1).unwrap(),
    )
}
fn bare(script: &Script, reverse: bool) -> AnnualEnvironment<u32> {
    let (slab, clock) = world(reverse);
    let mut declared = spec(EnvMode::Discovery, 2033, reverse);
    for stand in &mut declared.stands {
        stand.plant_by = None;
    }
    AnnualEnvironment::new(script, slab, clock, frame(2029, 30), declared).unwrap()
}
fn attached(script: &Script, declared: HarvestResourceSpec) -> AnnualEnvironment<u32> {
    bare(script, false)
        .with_harvest_resources(
            declared,
            &UnitRegistry::embedded().unwrap(),
            DEFAULT_WORK_LIMIT,
        )
        .unwrap()
}
fn ctl(year: i32) -> KernelCtl<'static> {
    let mut ctl = control(year, 2);
    ctl.budget.solver_iters = DEFAULT_WORK_LIMIT;
    ctl
}
fn take(transition: Transition) -> StepReceipt {
    match transition {
        Transition::Advanced(step) => step,
        Transition::Ended(_) => panic!("expected a physical annual step"),
    }
}
fn step(env: &mut AnnualEnvironment<u32>, script: &Script, year: i32) -> StepReceipt {
    take(
        env.step(
            &ctl(year),
            script,
            request(year, &survival()),
            allow,
            terms,
            observe,
        )
        .unwrap(),
    )
}
fn refuses(
    env: &mut AnnualEnvironment<u32>,
    script: &Script,
    year: i32,
    code: u16,
) -> StepError<ProjectionError> {
    let checkpoint = env.checkpoint().unwrap().digest();
    let book = env.harvest_resources().unwrap().digest();
    let error = env
        .step(
            &ctl(year),
            script,
            request(year, &survival()),
            allow,
            |_, _, _| -> Result<BoundFiveYearTerms, ProjectionError> {
                panic!("growth ran before physical resource refusal")
            },
            observe,
        )
        .unwrap_err();
    assert_eq!(error.code(), Some(RefusalCode(code)));
    assert!(error.actions.iter().all(|action| !action.applied));
    assert_eq!(env.checkpoint().unwrap().digest(), checkpoint);
    assert_eq!(env.harvest_resources().unwrap().digest(), book);
    error
}
fn total(step: &StepReceipt) -> WideFrac {
    let mut work = fforest_core::money::wide::WorkBudget::default();
    step.harvest_resources()
        .unwrap()
        .charges()
        .iter()
        .fold(WideFrac::integer(0), |sum, charge| {
            sum.add(&charge.amount, &mut work).unwrap()
        })
}

#[test]
fn every_joint_competitor_refuses_before_growth_and_exact_boundary_commits() {
    let script = Script(vec![vec![cut("south", 1), cut("north", 0)]]);
    let mut limited = attached(&script, stems(349));
    let error = refuses(&mut limited, &script, 2029, 606);
    assert_eq!(error.actions.len(), 2);
    for log in error.actions {
        assert_eq!(log.refusal, Some(RefusalCode(606)));
        assert_eq!(log.checks[4].verdict, CheckVerdict::Fail);
    }

    let mut enough = attached(&script, stems(350));
    let step = step(&mut enough, &script, 2029);
    let receipt = step.harvest_resources().unwrap();
    assert_eq!(receipt.proofs().len(), 2);
    assert_eq!(receipt.charges().len(), 2);
    assert_eq!(total(&step), WideFrac::integer(350));
    assert_eq!(
        enough.harvest_resources().unwrap().used(id(83)),
        Some(&WideFrac::integer(350))
    );
    assert_eq!(
        receipt.proofs()[0].represented_stems(),
        &WideFrac::integer(200)
    );
    assert_eq!(
        receipt.proofs()[1].represented_stems(),
        &WideFrac::integer(150)
    );
    assert_eq!(
        receipt.closing_book(),
        enough.harvest_resources().unwrap().digest()
    );
    assert!(step.actions().iter().all(|log| log.applied));
}

#[test]
fn thinning_and_final_harvest_share_the_same_exact_allowance() {
    let script = Script(vec![vec![thin("north", 0, 80), cut("south", 1)]]);
    let mut declared = stems(189);
    declared.resources[0].kind = HarvestResourceKind::Allowance;
    let mut limited = attached(&script, declared.clone());
    let error = refuses(&mut limited, &script, 2029, 606);
    assert!(
        error
            .actions
            .iter()
            .all(|log| log.checks[3].verdict == CheckVerdict::Fail)
    );
    declared.resources[0].windows[0].limit = Ratio::new(190, 1).unwrap();
    let mut enough = attached(&script, declared);
    let committed = step(&mut enough, &script, 2029);
    assert_eq!(total(&committed), WideFrac::integer(190));
    assert_eq!(
        committed.harvest_resources().unwrap().proofs()[0].represented_stems(),
        &WideFrac::integer(40)
    );
}

#[test]
fn treated_area_counts_the_full_unequal_stands_for_nonzero_thins() {
    let script = Script(vec![vec![thin("north", 0, 99), cut("south", 1)]]);
    let mut declared = declared(
        HarvestMetric::TreatedStandArea,
        HarvestResourceKind::Capacity,
        Ratio::new(4, 1).unwrap(),
    );
    let mut limited = attached(&script, declared.clone());
    refuses(&mut limited, &script, 2029, 606);
    declared.resources[0].windows[0].limit = Ratio::new(5, 1).unwrap();
    let mut enough = attached(&script, declared);
    let committed = step(&mut enough, &script, 2029);
    assert_eq!(total(&committed), WideFrac::integer(5));
    let north = &committed.harvest_resources().unwrap().proofs()[0];
    assert_eq!(north.represented_stems(), &WideFrac::integer(2));
    assert_eq!(north.treated_stand_acres(), &WideFrac::integer(2));
}

#[test]
fn actual_binary32_removal_cannot_be_rounded_down_to_the_displayed_decimal() {
    let script = Script(vec![vec![cut("north", 0)]]);
    let configure = |limit| {
        let (_, original) = world(false);
        let slab = WorldTreeSlab::new(vec![
            (key("north"), vec![tree(0.1_f32)]),
            (key("south"), vec![tree(50.)]),
        ])
        .unwrap();
        let clock = CycleClock::new(&slab, original.entries().to_vec()).unwrap();
        let env = AnnualEnvironment::new(
            &script,
            slab,
            clock,
            frame(2029, 30),
            spec(EnvMode::Discovery, 2033, false),
        )
        .unwrap();
        let registry = UnitRegistry::embedded().unwrap();
        let mut declared = stems(1);
        declared.stand_areas[0].acres = acres(1, &registry);
        declared.resources[0].windows[0].limit = limit;
        env.with_harvest_resources(declared, &registry, DEFAULT_WORK_LIMIT)
            .unwrap()
    };
    let mut rounded = configure(Ratio::new(1, 10).unwrap());
    refuses(&mut rounded, &script, 2029, 606);
    let exact = Ratio::new(13_421_773, 134_217_728).unwrap();
    let mut enough = configure(exact);
    let committed = step(&mut enough, &script, 2029);
    assert_eq!(total(&committed), WideFrac::from_ratio(exact));
}

#[test]
fn zero_removal_uses_nothing_and_needs_no_current_window() {
    let script = Script(vec![vec![
        thin("north", 0, 100),
        proposed(
            "south",
            1,
            Action::Retain {
                share_permille: 1000,
                kind: RetentionKind::Dispersed,
            },
        ),
        cut("south", 2),
    ]]);
    let mut declared = stems(0);
    declared.resources[0].windows[0].window = TimeInterval::new(at(2030), at(2033)).unwrap();
    let mut env = attached(&script, declared);
    let committed = step(&mut env, &script, 2029);
    let resources = committed.harvest_resources().unwrap();
    assert_eq!(resources.proofs().len(), 2);
    assert!(
        resources
            .proofs()
            .iter()
            .all(|proof| proof.represented_stems().is_zero()
                && proof.treated_stand_acres().is_zero())
    );
    assert!(resources.charges().is_empty());
    assert_eq!(
        env.harvest_resources().unwrap().used(id(83)),
        Some(&WideFrac::integer(0))
    );
}

#[test]
fn every_applicable_resource_needs_a_current_window_on_the_raw_step_path() {
    let script = Script(vec![vec![cut("north", 0)]]);
    let mut declared = stems(500);
    let mut second = declared.resources[0].clone();
    second.id = id(84);
    second.kind = HarvestResourceKind::Allowance;
    second.stands = vec![key("north").stand];
    second.windows[0].id = id(85);
    second.windows[0].window = TimeInterval::new(at(2030), at(2033)).unwrap();
    declared.resources.push(second);
    let mut env = attached(&script, declared);
    let error = refuses(&mut env, &script, 2029, 607);
    assert_eq!(
        error.actions[0].checks[3].verdict,
        CheckVerdict::Indeterminate
    );
    assert_eq!(error.actions[0].checks[4].verdict, CheckVerdict::Pass);
}

#[test]
fn shared_multiyear_usage_survives_holds_and_exhausts_later_cuts() {
    let script = Script(vec![
        vec![thin("north", 0, 80)],
        vec![],
        vec![cut("south", 0)],
    ]);
    let mut env = attached(&script, stems(150));
    step(&mut env, &script, 2029);
    assert_eq!(
        env.harvest_resources().unwrap().used(id(83)),
        Some(&WideFrac::integer(40))
    );
    step(&mut env, &script, 2030);
    assert_eq!(
        env.harvest_resources().unwrap().used(id(83)),
        Some(&WideFrac::integer(40))
    );
    refuses(&mut env, &script, 2031, 606);
    assert_eq!(env.boundary(), boundary(2031));
}

#[test]
fn an_expired_window_does_not_create_an_unlimited_later_harvest() {
    let script = Script(vec![vec![], vec![cut("north", 0)]]);
    let mut declared = stems(500);
    declared.resources[0].windows[0].window = TimeInterval::new(at(2029), at(2030)).unwrap();
    let mut env = attached(&script, declared);
    step(&mut env, &script, 2029);
    assert_eq!(
        env.harvest_resources()
            .unwrap()
            .outstanding_windows(at(2030)),
        0
    );
    refuses(&mut env, &script, 2030, 607);
}

#[test]
fn previous_window_usage_must_be_explicit_and_future_usage_cannot_be_fabricated() {
    let script = Script(vec![vec![cut("north", 0)]]);
    for (start, prior, limit, code) in [
        (2028, None, 300, 607),
        (2030, Some(1), 300, 108),
        (2029, Some(1), 300, 108),
        (2028, Some(-1), 300, 110),
        (2028, Some(301), 300, 606),
    ] {
        let mut declared = stems(limit);
        declared.resources[0].windows[0].window = TimeInterval::new(at(start), at(2033)).unwrap();
        declared.resources[0].windows[0].opening_used = prior.map(|n| Ratio::new(n, 1).unwrap());
        let error = bare(&script, false)
            .with_harvest_resources(
                declared,
                &UnitRegistry::embedded().unwrap(),
                DEFAULT_WORK_LIMIT,
            )
            .unwrap_err();
        assert_eq!(error.code(), RefusalCode(code));
    }
    let mut declared = stems(299);
    declared.resources[0].windows[0].window = TimeInterval::new(at(2028), at(2033)).unwrap();
    declared.resources[0].windows[0].opening_used = Some(Ratio::new(100, 1).unwrap());
    let mut env = attached(&script, declared);
    assert_eq!(
        env.harvest_resources().unwrap().used(id(83)),
        Some(&WideFrac::integer(100))
    );
    refuses(&mut env, &script, 2029, 606);
}

#[test]
fn frozen_sources_definitions_complete_coverage_and_window_identity_are_checked() {
    let script = Script(vec![]);
    for fault in 0..7 {
        let mut declared = stems(500);
        let code = match fault {
            0 => {
                declared.source = Digest32::default();
                607
            }
            1 => {
                declared.available_at = at(2030);
                108
            }
            2 => {
                declared.stand_areas[0].stand = key("foreign").stand;
                612
            }
            3 => {
                declared.resources[0].stands.pop();
                607
            }
            4 => {
                let duplicate = declared.resources[0].windows[0].clone();
                declared.resources[0].windows.push(duplicate);
                612
            }
            5 => {
                declared.stand_areas[0].acres = acres(0, &UnitRegistry::embedded().unwrap());
                107
            }
            _ => {
                declared.resources[0].id = Digest32::default();
                612
            }
        };
        assert_eq!(
            bare(&script, false)
                .with_harvest_resources(
                    declared,
                    &UnitRegistry::embedded().unwrap(),
                    DEFAULT_WORK_LIMIT
                )
                .unwrap_err()
                .code(),
            RefusalCode(code)
        );
    }
    let changed = include_str!("../../../registries/units.toml")
        .replace("si = \"316160658/78125\"", "si = \"1/1\"");
    let changed = UnitRegistry::parse(changed.as_bytes()).unwrap();
    let mut declared = stems(500);
    declared.stand_areas[0].acres = acres(2, &changed);
    assert_eq!(
        bare(&script, false)
            .with_harvest_resources(declared.clone(), &changed, DEFAULT_WORK_LIMIT)
            .unwrap_err()
            .code(),
        RefusalCode(109)
    );
    assert_eq!(
        bare(&script, false)
            .with_harvest_resources(
                declared,
                &UnitRegistry::embedded().unwrap(),
                DEFAULT_WORK_LIMIT
            )
            .unwrap_err()
            .code(),
        RefusalCode(109)
    );
}

#[test]
fn normalized_reordering_and_checkpoint_replay_preserve_exact_receipts() {
    let script = Script(vec![vec![cut("south", 1), thin("north", 0, 80)]]);
    let mut declared = stems(500);
    let mut second = declared.resources[0].clone();
    second.id = id(84);
    second.metric = HarvestMetric::TreatedStandArea;
    second.windows[0].id = id(85);
    second.windows.push(HarvestResourceWindow {
        id: id(86),
        window: TimeInterval::new(at(2033), at(2034)).unwrap(),
        limit: Ratio::new(7, 1).unwrap(),
        opening_used: Some(Ratio::ZERO),
    });
    declared.resources.push(second);
    let mut reordered = declared.clone();
    reordered.stand_areas.reverse();
    reordered.resources.reverse();
    for resource in &mut reordered.resources {
        resource.stands.reverse();
        resource.windows.reverse();
    }
    let mut env = attached(&script, declared);
    let mut other = bare(&script, true)
        .with_harvest_resources(
            reordered,
            &UnitRegistry::embedded().unwrap(),
            DEFAULT_WORK_LIMIT,
        )
        .unwrap();
    assert_eq!(env.binding(), other.binding());
    assert_eq!(
        env.harvest_resources().unwrap().binding(),
        other.harvest_resources().unwrap().binding()
    );
    let checkpoint = env.checkpoint().unwrap();
    let first = step(&mut env, &script, 2029);
    let reordered = step(&mut other, &script, 2029);
    assert_eq!(first.supplied_bytes(), reordered.supplied_bytes());
    assert_eq!(
        first.harvest_resources().unwrap().p8_bytes(),
        reordered.harvest_resources().unwrap().p8_bytes()
    );
    env.restore(&script, &checkpoint).unwrap();
    assert_eq!(
        env.harvest_resources().unwrap().used(id(83)),
        Some(&WideFrac::integer(0))
    );
    let replay = step(&mut env, &script, 2029);
    assert_eq!(first.supplied_bytes(), replay.supplied_bytes());
    assert_eq!(
        first.harvest_resources().unwrap().p8_bytes(),
        replay.harvest_resources().unwrap().p8_bytes()
    );
}

#[test]
fn failed_independent_guards_are_never_promoted_by_resource_capacity() {
    let script = Script(vec![vec![cut("north", 0)]]);
    for (index, verdict, code) in [
        (4, CheckVerdict::Fail, 606),
        (5, CheckVerdict::Indeterminate, 607),
        (6, CheckVerdict::Fail, 305),
    ] {
        let mut env = attached(&script, stems(500));
        let before = env.checkpoint().unwrap().digest();
        let error = env
            .step(
                &ctl(2029),
                &script,
                request(2029, &survival()),
                |frame, action| {
                    let mut checks = allow(frame, action);
                    checks[index].verdict = verdict;
                    checks
                },
                |_, _, _| -> Result<BoundFiveYearTerms, ProjectionError> {
                    panic!("independent guard bypassed")
                },
                observe,
            )
            .unwrap_err();
        assert_eq!(error.code(), Some(RefusalCode(code)));
        assert_eq!(error.actions[0].checks[index].verdict, verdict);
        assert_eq!(env.checkpoint().unwrap().digest(), before);
    }
}

struct Trip {
    after: usize,
    polls: Cell<usize>,
}
impl CancelProbe for Trip {
    fn requested(&self) -> bool {
        let count = self.polls.get() + 1;
        self.polls.set(count);
        count >= self.after
    }
}
#[test]
fn observer_failure_bounded_work_and_late_cancellation_rollback_every_owned_state() {
    let script = Script(vec![vec![thin("north", 0, 80)]]);
    let mut env = attached(&script, stems(500));
    let before = env.checkpoint().unwrap().digest();
    let observer_ran = Cell::new(false);
    let error = env
        .step(
            &ctl(2029),
            &script,
            request(2029, &survival()),
            allow,
            terms,
            |_, _, _| {
                observer_ran.set(true);
                Err(ControllerFailure {
                    code: RefusalCode(607),
                    field: "observer",
                    detail: "observer failed",
                })
            },
        )
        .unwrap_err();
    assert!(observer_ran.get());
    assert!(error.actions.iter().all(|log| !log.applied));
    assert_eq!(env.checkpoint().unwrap().digest(), before);

    let counting = Trip {
        after: usize::MAX,
        polls: Cell::new(0),
    };
    let mut count_ctl = ctl(2029);
    count_ctl.cancel = &counting;
    env.step(
        &count_ctl,
        &script,
        request(2029, &survival()),
        allow,
        terms,
        observe,
    )
    .unwrap();
    assert!(counting.polls.get() > 10);
    for (work, trip) in [
        (0, usize::MAX),
        (1000, usize::MAX),
        (DEFAULT_WORK_LIMIT, counting.polls.get()),
        (DEFAULT_WORK_LIMIT, counting.polls.get() - 1),
    ] {
        let mut env = attached(&script, stems(500));
        let before = env.checkpoint().unwrap().digest();
        let probe = Trip {
            after: trip,
            polls: Cell::new(0),
        };
        let mut control = ctl(2029);
        control.budget.solver_iters = work;
        control.cancel = &probe;
        let error = env
            .step(
                &control,
                &script,
                request(2029, &survival()),
                allow,
                terms,
                observe,
            )
            .unwrap_err();
        assert!(error.actions.iter().all(|log| !log.applied));
        assert_eq!(env.checkpoint().unwrap().digest(), before);
        assert_eq!(
            env.harvest_resources().unwrap().used(id(83)),
            Some(&WideFrac::integer(0))
        );
        assert_eq!(*env.controller_state(), 0);
    }
}

#[test]
fn attachment_is_frozen_before_the_original_first_decision() {
    let script = Script(vec![vec![]]);
    assert_eq!(
        bare(&script, false)
            .with_harvest_resources(stems(500), &UnitRegistry::embedded().unwrap(), 1)
            .unwrap_err()
            .code(),
        RefusalCode(242)
    );
    let env = attached(&script, stems(500));
    assert_eq!(
        env.with_harvest_resources(
            stems(600),
            &UnitRegistry::embedded().unwrap(),
            DEFAULT_WORK_LIMIT
        )
        .unwrap_err()
        .code(),
        RefusalCode(612)
    );
    let mut env = bare(&script, false);
    step(&mut env, &script, 2029);
    assert_eq!(
        env.with_harvest_resources(
            stems(500),
            &UnitRegistry::embedded().unwrap(),
            DEFAULT_WORK_LIMIT
        )
        .unwrap_err()
        .code(),
        RefusalCode(612)
    );
}
