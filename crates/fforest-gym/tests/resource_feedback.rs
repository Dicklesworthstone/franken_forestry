#[path = "../examples/annual_policy/fixture.rs"]
mod fixture;

use fforest_core::{
    ids::{BaselineId, ClaimId, ClaimRef, MemberId, MethodEditionId, Principal},
    money::{
        FaUnitScales, MoneyBasisBook,
        wide::{DEFAULT_WORK_LIMIT, WideFrac, WideInt, WorkBudget},
    },
    refusal::RefusalCode,
    time::{ForestTime, TimeInterval},
    units::{MeasUnit, MeasurandId, MeasuredQty, QuantityKind, Ratio, UnitRegistry, ValidityBox},
};
use fforest_growth::{
    projection::{
        BoundFiveYearTerms, FiveYearTerms, PartialCycleLaw, ProjectionError, StepContext,
    },
    state::WorldTreeSlab,
};
use fforest_gym::{
    env::{continuation::*, harvest_resources::*, *},
    policy::{CheckContext, CheckedPolicy, PolicyState, check},
    wire::*,
};
use fixture::*;
use std::cell::Cell;

const CHANNEL: &str = "physical_capacity_at_least_one";

fn push(dag: &mut Vec<Node>, node: Node) -> u32 {
    let index = dag.len() as u32;
    dag.push(node);
    index
}

fn emit_cut(dag: &mut Vec<Node>, stand: &str) -> u32 {
    let values = [
        Scalar::Id(stand.into()),
        Scalar::Id("FinalHarvest".into()),
        Scalar::Ratio(Ratio::ZERO),
        Scalar::Ratio(Ratio::new(100, 1).unwrap()),
        Scalar::Id("LeaveOnSite".into()),
    ];
    let args = values
        .into_iter()
        .map(|value| push(dag, Node::Const(value)))
        .collect();
    push(
        dag,
        Node::Emit {
            action: TierActionKind::Stand,
            args,
        },
    )
}

/// A checked DAG, not a scripted controller: cut each stand once, in this
/// order, but only when the admitted current resource observation permits it.
fn adaptive(first: &str, second: &str) -> CheckedPolicy {
    let mut dag = vec![
        Node::Obs(ChannelId(CHANNEL.into())), // 0: current resource predicate
        Node::State(0),                       // 1: first stand already cut?
        Node::State(1),                       // 2: second stand already cut?
        Node::Const(Scalar::Bool(true)),      // 3
        Node::Seq(vec![]),                    // 4: wait
    ];
    let first_cut = emit_cut(&mut dag, first);
    let first_done = push(&mut dag, Node::SetState(0, 3));
    let first_action = push(&mut dag, Node::Seq(vec![first_cut, first_done]));
    let second_cut = emit_cut(&mut dag, second);
    let second_done = push(&mut dag, Node::SetState(1, 3));
    let second_action = push(&mut dag, Node::Seq(vec![second_cut, second_done]));
    let second_if_needed = push(&mut dag, Node::Select(2, 4, second_action));
    let next = push(&mut dag, Node::Select(1, second_if_needed, first_action));
    let entry = push(&mut dag, Node::Select(0, next, 4));
    let registry = UnitRegistry::embedded().unwrap();
    check(
        PolicyProgram {
            author: Principal::Baseline {
                id: BaselineId::new("resource-feedback").unwrap(),
            },
            tiers: vec![TierPolicy {
                tier: DecisionTier::Stand,
                entry,
            }],
            domain: DeclaredDomain {
                boxes: vec![ValidityBox::new(vec![]).unwrap()],
            },
            state: BoundedState::new(65536, vec![Scalar::Bool(false); 2]).unwrap(),
            hooks: vec![],
            limits: InterpreterLimits::default(),
            rung_min: Rung::TreeList,
            dag,
        },
        CheckContext {
            channels: &[ChannelSpec {
                id: ChannelId(CHANNEL.into()),
                access: AccessClass::Actor,
                kind: ScalarType::Bool,
                axis: None,
            }],
            quantities: &[],
            units: &registry,
            money: &MoneyBasisBook::default(),
            fa: &FaUnitScales::from_rows(vec![]).unwrap(),
        },
    )
    .unwrap()
}

fn resource_frame(at: ForestTime, enough: Option<bool>) -> ActorFrame {
    ActorFrame {
        at,
        rung: Rung::TreeList,
        observations: vec![ActorObservation {
            channel: ChannelId(CHANNEL.into()),
            claim: ClaimRef {
                id: ClaimId(id(90)),
                assessment: None,
            },
            available_at: at,
            value: enough.map(Scalar::Bool),
        }],
    }
}

fn capacity_frame(view: ObservationState<'_>) -> Result<ActorFrame, ControllerFailure> {
    let book = view
        .harvest_resources()
        .expect("attached physical resources");
    assert_eq!(book.at(), view.boundary().at);
    assert_eq!(view.clock().entries()[0].context.from, view.boundary().at);
    assert_eq!(view.stands().len(), view.slab().keys().len());
    assert!(view.commerce().is_none());
    let enough = book.current_window(id(82)).map(|window| {
        let remaining = book
            .remaining(window.id, DEFAULT_WORK_LIMIT)
            .unwrap()
            .unwrap();
        remaining
            .cmp(&WideFrac::integer(1), &mut WorkBudget::default())
            .unwrap()
            .is_ge()
    });
    // Only this explicitly selected Bool reaches the actor. The full book,
    // stand geometry, future windows and world context remain provider inputs.
    Ok(resource_frame(view.boundary().at, enough))
}

fn area(registry: &UnitRegistry, value: WideFrac) -> MeasuredQty {
    MeasuredQty::from_fraction(
        value,
        MeasUnit(9),
        MeasurandId::new(
            QuantityKind::Area,
            MethodEditionId::new("resource-feedback-area-v1").unwrap(),
            Default::default(),
        )
        .unwrap(),
        registry,
    )
    .unwrap()
}

fn window(id_byte: u8, from: i32, through: i32) -> HarvestResourceWindow {
    HarvestResourceWindow {
        id: id(id_byte),
        window: TimeInterval::new(at(from), at(through)).unwrap(),
        limit: Ratio::ONE,
        opening_used: None,
    }
}

fn configured(
    policy: &CheckedPolicy,
    horizon: i32,
    metric: HarvestMetric,
    stand_area: WideFrac,
    windows: Vec<HarvestResourceWindow>,
) -> AnnualEnvironment<PolicyState> {
    let registry = UnitRegistry::embedded().unwrap();
    let (slab, clock) = world(false);
    let mut environment_spec = spec(EnvMode::Discovery, horizon, false);
    for stand in &mut environment_spec.stands {
        stand.plant_by = None;
    }
    AnnualEnvironment::new(
        policy,
        slab,
        clock,
        resource_frame(at(2029), Some(true)),
        environment_spec,
    )
    .unwrap()
    .with_harvest_resources(
        HarvestResourceSpec {
            source: id(81),
            available_at: at(2029),
            stand_areas: ["north", "south"]
                .into_iter()
                .map(|stand| HarvestStandArea {
                    stand: key(stand).stand,
                    acres: area(&registry, stand_area.clone()),
                })
                .collect(),
            resources: vec![HarvestResource {
                id: id(82),
                kind: HarvestResourceKind::Capacity,
                metric,
                stands: vec![key("north").stand, key("south").stand],
                windows,
            }],
        },
        &registry,
        DEFAULT_WORK_LIMIT,
    )
    .unwrap()
}

fn stationary(
    slab: &WorldTreeSlab,
    context: &StepContext,
    _: &[ActionLog],
) -> Result<BoundFiveYearTerms, ProjectionError> {
    BoundFiveYearTerms::bind(
        slab,
        context.clone(),
        MemberId::new("resource-feedback-static-fixture").unwrap(),
        Some(PartialCycleLaw::CompoundSurvivalLinearIncrements),
        slab.stand(&context.list)
            .unwrap()
            .records()
            .map(|tree| FiveYearTerms {
                rec_id: tree.rec_id,
                dds_in2: 0.,
                bark_ratio: 1.,
                height_increment_ft: 0.,
                mortality_probability: 0.,
            })
            .collect(),
    )
}

fn ctl(year: i32) -> fforest_core::kernelctl::KernelCtl<'static> {
    let mut result = control(year, 100);
    result.budget.solver_iters = DEFAULT_WORK_LIMIT;
    result
}

fn advance(
    env: &mut AnnualEnvironment<PolicyState>,
    policy: &CheckedPolicy,
    year: i32,
) -> StepReceipt {
    let table = survival();
    match env
        .step_observed(
            &ctl(year),
            policy,
            request(year, &table),
            None,
            allow,
            stationary,
            capacity_frame,
        )
        .unwrap()
    {
        Transition::Advanced(step) => step,
        Transition::Ended(_) => panic!("expected annual advance"),
    }
}

fn cut_stand(step: &StepReceipt) -> &str {
    assert_eq!(step.actions().len(), 1);
    let TierAction::Stand {
        stand,
        action: Action::FinalHarvest { .. },
    } = &step.actions()[0].proposed.action
    else {
        panic!("checked final-harvest action expected")
    };
    stand.as_str()
}

#[test]
fn checked_policy_changes_its_next_action_from_the_actual_closing_resource_book() {
    let policy = adaptive("north", "south");
    let mut env = configured(
        &policy,
        2032,
        HarvestMetric::TreatedStandArea,
        WideFrac::integer(1),
        vec![window(83, 2029, 2033)],
    );
    let opening = capacity_frame(env.observation_state()).unwrap();
    assert_eq!(opening, *env.observation());
    assert_eq!(cut_stand(&advance(&mut env, &policy, 2029)), "north");
    assert_eq!(env.observation(), &resource_frame(at(2030), Some(false)));
    assert_eq!(
        env.harvest_resources()
            .unwrap()
            .remaining(id(83), DEFAULT_WORK_LIMIT)
            .unwrap(),
        Some(WideFrac::integer(0))
    );
    // The controller's own remembered phase would allow south. It is the
    // resource observation, not a predetermined script, that changes the choice.
    let mut counterfactual = env.controller_state().clone();
    let stale = policy
        .decide(
            &mut counterfactual,
            &resource_frame(at(2030), Some(true)),
            &DUE,
        )
        .unwrap();
    assert_eq!(stale.actions().len(), 1);
    let next = advance(&mut env, &policy, 2030);
    assert!(next.actions().is_empty());
    assert!(next.harvest_resources().unwrap().charges().is_empty());
    assert_eq!(
        env.slab().stand(&key("south")).unwrap().trees_per_acre(),
        &[50.]
    );
    assert_eq!(
        env.controller_state().slots(),
        &[Scalar::Bool(true), Scalar::Bool(false)]
    );
}

#[test]
fn current_window_rollover_releases_only_the_new_windows_capacity() {
    let policy = adaptive("north", "south");
    let mut env = configured(
        &policy,
        2032,
        HarvestMetric::TreatedStandArea,
        WideFrac::integer(1),
        vec![window(83, 2029, 2030), window(84, 2030, 2032)],
    );
    assert_eq!(
        env.harvest_resources()
            .unwrap()
            .current_window(id(82))
            .unwrap()
            .id,
        id(83)
    );
    assert_eq!(cut_stand(&advance(&mut env, &policy, 2029)), "north");
    let book = env.harvest_resources().unwrap();
    assert_eq!(book.current_window(id(82)).unwrap().id, id(84));
    assert_eq!(
        book.remaining(id(83), DEFAULT_WORK_LIMIT).unwrap(),
        Some(WideFrac::integer(0))
    );
    assert_eq!(
        book.remaining(id(84), DEFAULT_WORK_LIMIT).unwrap(),
        Some(WideFrac::integer(1))
    );
    assert_eq!(env.observation(), &resource_frame(at(2030), Some(true)));
    assert_eq!(cut_stand(&advance(&mut env, &policy, 2030)), "south");
    assert_eq!(env.observation(), &resource_frame(at(2031), Some(false)));
    let final_step = advance(&mut env, &policy, 2031);
    assert!(final_step.actions().is_empty());
    assert!(
        env.harvest_resources()
            .unwrap()
            .current_window(id(82))
            .is_none()
    );
    assert_eq!(env.observation(), &resource_frame(at(2032), None));
    assert!(
        env.harvest_resources()
            .unwrap()
            .current_window(id(99))
            .is_none()
    );
}

#[test]
fn an_unrepresentable_ratio_remainder_still_produces_an_exact_actor_threshold() {
    let mut work = WorkBudget::default();
    let denominator = WideInt::from_u128(1).shl(100, &mut work).unwrap();
    let tiny_area = WideFrac::new(WideInt::from_u128(1), denominator, &mut work).unwrap();
    let policy = adaptive("north", "south");
    let mut env = configured(
        &policy,
        2031,
        HarvestMetric::RepresentedStems,
        tiny_area,
        vec![window(83, 2029, 2032)],
    );
    assert_eq!(cut_stand(&advance(&mut env, &policy, 2029)), "north");
    let book = env.harvest_resources().unwrap();
    let remaining = book.remaining(id(83), DEFAULT_WORK_LIMIT).unwrap().unwrap();
    let book_before = book.digest();
    assert_eq!(book.remaining(id(99), DEFAULT_WORK_LIMIT).unwrap(), None);
    assert_eq!(
        book.remaining(id(83), 0).unwrap_err().code(),
        RefusalCode(242)
    );
    assert_eq!(book.digest(), book_before);
    assert!(u64::try_from(remaining.denominator().to_i128().unwrap()).is_err());
    assert!(
        remaining
            .cmp(&WideFrac::integer(1), &mut work)
            .unwrap()
            .is_lt()
    );
    assert!(!remaining.is_zero());
    assert_eq!(env.observation(), &resource_frame(at(2030), Some(false)));
    assert!(advance(&mut env, &policy, 2030).actions().is_empty());
}

#[test]
fn observer_failure_rolls_back_the_cut_resource_charge_and_controller_choice() {
    let policy = adaptive("north", "south");
    let mut env = configured(
        &policy,
        2031,
        HarvestMetric::TreatedStandArea,
        WideFrac::integer(1),
        vec![window(83, 2029, 2032)],
    );
    let before = env.checkpoint().unwrap().digest();
    let trace = env.trace_root();
    let called = Cell::new(false);
    let table = survival();
    let failure = env
        .step_observed(
            &ctl(2029),
            &policy,
            request(2029, &table),
            None,
            allow,
            stationary,
            |view| {
                called.set(true);
                assert_eq!(view.boundary(), boundary(2030));
                assert_eq!(
                    view.slab().stand(&key("north")).unwrap().trees_per_acre(),
                    &[0.]
                );
                assert_eq!(
                    view.harvest_resources().unwrap().used(id(83)),
                    Some(&WideFrac::integer(1))
                );
                Err(ControllerFailure {
                    code: RefusalCode(605),
                    field: "resource_observation",
                    detail: "synthetic observation refusal",
                })
            },
        )
        .unwrap_err();
    assert!(called.get());
    assert_eq!(failure.code(), Some(RefusalCode(605)));
    assert_eq!(env.checkpoint().unwrap().digest(), before);
    assert_eq!(env.trace_root(), trace);
    assert_eq!(
        env.controller_state().slots(),
        &[Scalar::Bool(false), Scalar::Bool(false)]
    );
    assert_eq!(cut_stand(&advance(&mut env, &policy, 2029)), "north");
    assert_eq!(
        env.harvest_resources().unwrap().used(id(83)),
        Some(&WideFrac::integer(1))
    );
}

#[test]
fn an_unavailable_future_actor_frame_cannot_publish_staged_resource_usage() {
    let policy = adaptive("north", "south");
    let mut env = configured(
        &policy,
        2031,
        HarvestMetric::TreatedStandArea,
        WideFrac::integer(1),
        vec![window(83, 2029, 2032)],
    );
    let before = env.checkpoint().unwrap().digest();
    let table = survival();
    let failure = env
        .step_observed(
            &ctl(2029),
            &policy,
            request(2029, &table),
            None,
            allow,
            stationary,
            |view| {
                let mut frame = capacity_frame(view)?;
                frame.observations[0].available_at = at(2031);
                Ok(frame)
            },
        )
        .unwrap_err();
    assert_eq!(failure.code(), Some(RefusalCode(108)));
    assert_eq!(env.checkpoint().unwrap().digest(), before);
    assert_eq!(env.observation(), &resource_frame(at(2029), Some(true)));
}

#[test]
fn continuation_decisions_inherit_the_depleted_observation_and_exact_usage() {
    let policy = adaptive("north", "south");
    let reference = adaptive("south", "north");
    let mut source = configured(
        &policy,
        2030,
        HarvestMetric::TreatedStandArea,
        WideFrac::integer(1),
        vec![window(83, 2029, 2033)],
    );
    let plan = FrozenContinuation::freeze(
        &ctl(2029),
        &source,
        &reference,
        ContinuationSpec {
            source: id(85),
            available_at: at(2029),
            horizon: boundary(2032),
            commerce: None,
        },
    )
    .unwrap();
    assert_eq!(cut_stand(&advance(&mut source, &policy, 2029)), "north");
    assert_eq!(source.end(), Some(EndKind::ExternalTruncation));
    let parent_trace = source.trace_root();
    let parent_book = source.harvest_resources().unwrap().digest();
    let fork = plan.fork(&ctl(2030), &source, &reference).unwrap();
    assert_eq!(
        fork.receipt().inherited_harvest_resources(),
        Some(parent_book)
    );
    assert_eq!(fork.environment().observation(), source.observation());
    assert_eq!(
        fork.environment().controller_state().slots(),
        &[Scalar::Bool(false), Scalar::Bool(false)]
    );
    let mut tail = fork.into_environment();
    assert_eq!(
        capacity_frame(tail.observation_state()).unwrap(),
        *tail.observation()
    );
    assert!(advance(&mut tail, &reference, 2030).actions().is_empty());
    assert_eq!(
        tail.slab().stand(&key("south")).unwrap().trees_per_acre(),
        &[50.]
    );
    assert_eq!(
        tail.harvest_resources().unwrap().used(id(83)),
        Some(&WideFrac::integer(1))
    );
    assert_eq!(tail.observation(), &resource_frame(at(2031), Some(false)));
    assert_eq!(source.trace_root(), parent_trace);
    assert_eq!(source.harvest_resources().unwrap().digest(), parent_book);
}
