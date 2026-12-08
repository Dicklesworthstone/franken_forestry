#[path = "../examples/annual_policy/fixture.rs"]
mod fixture;

use fforest_core::{
    ids::{Digest32, MethodEditionId},
    kernelctl::KernelCtl,
    money::wide::{DEFAULT_WORK_LIMIT, WideFrac},
    time::TimeInterval,
    units::{MeasUnit, MeasurandId, MeasuredQty, QuantityKind, Ratio, UnitRegistry},
};
use fforest_gym::{
    env::{continuation::*, harvest_resources::*, *},
    wire::*,
};
use fixture::*;

#[derive(Clone)]
struct Script {
    source: u8,
    actions: Vec<ProposedAction>,
}
impl Controller for Script {
    type State = u32;
    fn identity(&self) -> Digest32 {
        id(self.source)
    }
    fn bind(&self) -> u32 {
        0
    }
    fn state_digest(&self, state: &u32) -> Result<Digest32, ControllerFailure> {
        Ok(Digest32::derive("FMT-POLICY-1", &state.to_le_bytes()))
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
        let actions = if *state == 0 {
            self.actions.clone()
        } else {
            vec![]
        };
        *state += 1;
        Ok(ControllerDecision {
            source: id(self.source + 1),
            actions,
        })
    }
}
fn script(source: u8, stand: Option<&str>) -> Script {
    Script {
        source,
        actions: stand
            .map(|name| ProposedAction {
                tier: DecisionTier::Stand,
                ordinal: 0,
                action: TierAction::Stand {
                    stand: key(name).stand,
                    action: Action::Thin {
                        kind: ThinKind::FromBelow,
                    target: ThinTarget::ResidualTpa(20),
                        window: AgeWindow {
                            min_y: 16,
                            max_y: 60,
                        },
                    },
                },
            })
            .into_iter()
            .collect(),
    }
}
fn ctl(year: i32) -> KernelCtl<'static> {
    let mut ctl = control(year, 100);
    ctl.budget.solver_iters = 1_000_000;
    ctl
}
fn area(registry: &UnitRegistry, acres: i128) -> MeasuredQty {
    MeasuredQty::from_fraction(
        WideFrac::integer(acres),
        MeasUnit(9),
        MeasurandId::new(
            QuantityKind::Area,
            MethodEditionId::new("continued.resource-area-v1").unwrap(),
            Default::default(),
        )
        .unwrap(),
        registry,
    )
    .unwrap()
}
fn resource_spec(registry: &UnitRegistry, split: bool, limit: i64) -> HarvestResourceSpec {
    let mut windows = vec![HarvestResourceWindow {
        id: id(83),
        window: TimeInterval::new(at(2029), at(if split { 2030 } else { 2032 })).unwrap(),
        limit: Ratio::new(limit, 1).unwrap(),
        opening_used: None,
    }];
    if split {
        windows.push(HarvestResourceWindow {
            id: id(84),
            window: TimeInterval::new(at(2030), at(2032)).unwrap(),
            limit: Ratio::new(limit, 1).unwrap(),
            opening_used: None,
        });
    }
    HarvestResourceSpec {
        source: id(81),
        available_at: at(2029),
        stand_areas: ["north", "south"]
            .into_iter()
            .map(|name| HarvestStandArea {
                stand: key(name).stand,
                acres: area(registry, 1),
            })
            .collect(),
        resources: vec![HarvestResource {
            id: id(82),
            kind: HarvestResourceKind::Capacity,
            metric: HarvestMetric::TreatedStandArea,
            stands: vec![key("north").stand, key("south").stand],
            windows,
        }],
    }
}
fn parent(
    policy: &Script,
    registry: &UnitRegistry,
    spec: HarvestResourceSpec,
) -> AnnualEnvironment<u32> {
    environment(policy, EnvMode::Discovery, 2030, false)
        .with_harvest_resources(spec, registry, DEFAULT_WORK_LIMIT)
        .unwrap()
}
fn freeze(env: &AnnualEnvironment<u32>, reference: &Script) -> FrozenContinuation {
    FrozenContinuation::freeze(
        &ctl(2029),
        env,
        reference,
        ContinuationSpec {
            source: id(85),
            available_at: at(2029),
            horizon: boundary(2032),
            commerce: None,
        },
    )
    .unwrap()
}
fn advance(env: &mut AnnualEnvironment<u32>, policy: &Script, year: i32) -> StepReceipt {
    let table = survival();
    let result = env
        .step(
            &ctl(year),
            policy,
            request(year, &table),
            allow,
            terms,
            observe,
        )
        .unwrap();
    let Transition::Advanced(step) = result else {
        panic!("annual advance expected")
    };
    step
}

#[test]
fn shared_window_usage_survives_handoff_and_refuses_a_second_stand_atomically() {
    let registry = UnitRegistry::embedded().unwrap();
    let policy = script(40, Some("north"));
    let reference = script(42, Some("south"));
    let mut source = parent(&policy, &registry, resource_spec(&registry, false, 1));
    let plan = freeze(&source, &reference);
    let cut = advance(&mut source, &policy, 2029);
    assert_eq!(cut.harvest_resources().unwrap().charges().len(), 1);
    let digest = source.harvest_resources().unwrap().digest();
    let fork = plan.fork(&ctl(2030), &source, &reference).unwrap();
    assert_eq!(fork.receipt().inherited_harvest_resources(), Some(digest));
    assert_eq!(
        fork.environment().harvest_resources().unwrap().digest(),
        digest
    );
    assert_eq!(
        fork.environment().harvest_resources().unwrap().used(id(83)),
        Some(&WideFrac::integer(1))
    );
    fork.receipt().matches_source(&ctl(2030), &source).unwrap();
    let mut tail = fork.into_environment();
    let before = tail.checkpoint().unwrap().digest();
    let table = survival();
    let error = tail
        .step(
            &ctl(2030),
            &reference,
            request(2030, &table),
            allow,
            terms,
            observe,
        )
        .unwrap_err();
    assert_eq!(error.code().unwrap().0, 606);
    assert_eq!(tail.checkpoint().unwrap().digest(), before);
    assert_eq!(source.harvest_resources().unwrap().digest(), digest);
}

#[test]
fn new_window_is_available_at_handoff_without_erasing_old_usage() {
    let registry = UnitRegistry::embedded().unwrap();
    let policy = script(40, Some("north"));
    let reference = script(42, Some("south"));
    let mut source = parent(&policy, &registry, resource_spec(&registry, true, 1));
    let plan = freeze(&source, &reference);
    advance(&mut source, &policy, 2029);
    let mut tail = plan
        .fork(&ctl(2030), &source, &reference)
        .unwrap()
        .into_environment();
    let before = tail.checkpoint().unwrap();
    let step = advance(&mut tail, &reference, 2030);
    let resources = tail.harvest_resources().unwrap();
    assert_eq!(resources.used(id(83)), Some(&WideFrac::integer(1)));
    assert_eq!(resources.used(id(84)), Some(&WideFrac::integer(1)));
    assert_eq!(
        step.harvest_resources().unwrap().charges()[0].window,
        id(84)
    );
    tail.restore(&reference, &before).unwrap();
    let replay = advance(&mut tail, &reference, 2030);
    assert_eq!(step.supplied_bytes(), replay.supplied_bytes());
    assert_eq!(
        tail.harvest_resources().unwrap().used(id(83)),
        Some(&WideFrac::integer(1))
    );
}

#[test]
fn recipe_binds_resource_terms_but_not_the_candidate_policy() {
    let registry = UnitRegistry::embedded().unwrap();
    let a = script(40, None);
    let b = script(44, None);
    let reference = script(42, None);
    let first = parent(&a, &registry, resource_spec(&registry, false, 1));
    let second = parent(&b, &registry, resource_spec(&registry, false, 1));
    let changed = parent(&a, &registry, resource_spec(&registry, false, 2));
    assert_eq!(
        freeze(&first, &reference).recipe(),
        freeze(&second, &reference).recipe()
    );
    assert_ne!(
        freeze(&first, &reference).digest(),
        freeze(&second, &reference).digest()
    );
    assert_ne!(
        freeze(&first, &reference).recipe(),
        freeze(&changed, &reference).recipe()
    );
    let plain = environment(&a, EnvMode::Discovery, 2030, false);
    assert_ne!(
        freeze(&first, &reference).recipe(),
        freeze(&plain, &reference).recipe()
    );
}

#[test]
fn a_child_cannot_replace_its_inherited_resources_with_new_limits() {
    let registry = UnitRegistry::embedded().unwrap();
    let policy = script(40, None);
    let reference = script(42, None);
    let mut source = parent(&policy, &registry, resource_spec(&registry, false, 1));
    let plan = freeze(&source, &reference);
    advance(&mut source, &policy, 2029);
    let tail = plan
        .fork(&ctl(2030), &source, &reference)
        .unwrap()
        .into_environment();
    let error = tail
        .with_harvest_resources(
            resource_spec(&registry, false, 100),
            &registry,
            DEFAULT_WORK_LIMIT,
        )
        .unwrap_err();
    assert_eq!(error.code().0, 612);
}
