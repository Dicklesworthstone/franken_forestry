#[path = "../examples/annual_policy/fixture.rs"]
mod fixture;

use fforest_core::{
    ids::Digest32,
    kernelctl::{CancelProbe, KernelCtl},
    money::wide::DEFAULT_WORK_LIMIT,
    refusal::RefusalCode,
    time::ForestTime,
};
use fforest_growth::{
    projection::{BoundFiveYearTerms, ProjectionError},
    state::WorldTreeSlab,
};
use fforest_gym::{
    env::{
        continuation::{ContinuationSpec, FrozenContinuation},
        requirements::*,
        *,
    },
    wire::*,
};
use fixture::*;
use std::{cell::Cell, collections::BTreeMap};

#[derive(Clone)]
struct Script {
    id: u8,
    actions: BTreeMap<ForestTime, Vec<ProposedAction>>,
}
impl Script {
    fn new(id: u8, rows: Vec<(i32, Vec<ProposedAction>)>) -> Self {
        Self {
            id,
            actions: rows
                .into_iter()
                .map(|(year, actions)| (at(year), actions))
                .collect(),
        }
    }
}
impl Controller for Script {
    type State = u32;
    fn identity(&self) -> Digest32 {
        id(self.id)
    }
    fn bind(&self) -> u32 {
        0
    }
    fn state_digest(&self, state: &u32) -> Result<Digest32, ControllerFailure> {
        let mut bytes = [self.id; 32];
        bytes[..4].copy_from_slice(&state.to_le_bytes());
        Ok(Digest32(bytes))
    }
    fn validate_frame(&self, _: &ActorFrame) -> Result<(), ControllerFailure> {
        Ok(())
    }
    fn decide(
        &self,
        state: &mut u32,
        frame: &ActorFrame,
        _: &[DecisionTier],
    ) -> Result<ControllerDecision, ControllerFailure> {
        *state += 1;
        Ok(ControllerDecision {
            source: self.state_digest(state)?,
            actions: self.actions.get(&frame.at).cloned().unwrap_or_default(),
        })
    }
}
fn cut(name: &str, ordinal: u32) -> ProposedAction {
    ProposedAction {
        tier: DecisionTier::Stand,
        ordinal,
        action: TierAction::Stand {
            stand: key(name).stand,
            action: Action::FinalHarvest {
                window: AgeWindow {
                    min_y: 0,
                    max_y: 100,
                },
                waste: WastePolicy::LeaveOnSite,
            },
        },
    }
}
fn control_work(year: i32) -> KernelCtl<'static> {
    let mut ctl = control(year, 2);
    ctl.budget.solver_iters = 2_000_000;
    ctl
}
fn rule_spec() -> HarvestRequirementSpec {
    HarvestRequirementSpec {
        source: id(71),
        available_at: at(2028),
        green_up_years: 3,
        annual_clearcut_limit: 2,
        adjacency: Some(vec![StandAdjacency {
            left: key("north").stand,
            right: key("south").stand,
        }]),
        opening_history: Some(OpeningHarvestHistory {
            source: id(72),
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
fn requirement_context<'a>(
    rules: &'a CheckedHarvestRequirements,
    history: &'a [&'a GuardedStep],
) -> RequirementContext<'a> {
    RequirementContext {
        rules,
        history,
        exact_work_limit: DEFAULT_WORK_LIMIT,
    }
}
fn take(result: GuardedTransition) -> GuardedStep {
    match result {
        GuardedTransition::Advanced(step) => step,
        GuardedTransition::Ended(_) => panic!("annual step"),
    }
}
struct Run {
    source: AnnualEnvironment<u32>,
    original: CheckedHarvestRequirements,
    history: Vec<GuardedStep>,
    child: AnnualEnvironment<u32>,
    reference: Script,
    handoff_year: i32,
}
impl Run {
    fn new(
        parent: Script,
        reference: Script,
        rules: HarvestRequirementSpec,
        handoff_year: i32,
    ) -> Self {
        let mut config = spec(EnvMode::Discovery, handoff_year, false);
        for stand in &mut config.stands {
            stand.plant_by.as_mut().unwrap().within_days = 730;
        }
        let (slab, clock) = world(false);
        let mut source =
            AnnualEnvironment::new(&parent, slab, clock, frame(2029, 30), config).unwrap();
        let original = CheckedHarvestRequirements::freeze(rules, &source).unwrap();
        let plan = FrozenContinuation::freeze(
            &control_work(2029),
            &source,
            &reference,
            ContinuationSpec {
                source: id(73),
                available_at: at(2029),
                horizon: boundary(handoff_year + 3),
                commerce: None,
            },
        )
        .unwrap();
        let survival = survival();
        let mut history = Vec::new();
        for year in 2029..handoff_year {
            let refs: Vec<_> = history.iter().collect();
            let result = source
                .step_with_requirements(
                    &control_work(year),
                    &parent,
                    request(year, &survival),
                    requirement_context(&original, &refs),
                    allow,
                    terms,
                    observe,
                )
                .unwrap();
            history.push(take(result));
        }
        let child = plan
            .fork(&control_work(handoff_year), &source, &reference)
            .unwrap()
            .into_environment();
        Self {
            source,
            original,
            history,
            child,
            reference,
            handoff_year,
        }
    }
    fn held(handoff: i32) -> Self {
        Self::new(
            Script::new(74, vec![]),
            Script::new(75, vec![]),
            rule_spec(),
            handoff,
        )
    }
    fn derive(&self) -> ContinuationRequirements {
        ContinuationRequirements::derive(
            &control_work(self.handoff_year),
            &self.original,
            &self.source,
            &self.history.iter().collect::<Vec<_>>(),
            &self.child,
        )
        .unwrap()
    }
    fn reject_first(
        &mut self,
        derived: &ContinuationRequirements,
        code: u16,
    ) -> GuardedStepError<ProjectionError> {
        let source_before = self.source.checkpoint().unwrap().digest();
        let child_before = self.child.checkpoint().unwrap().digest();
        let error = self
            .child
            .step_with_requirements(
                &control_work(self.handoff_year),
                &self.reference,
                request(self.handoff_year, &survival()),
                requirement_context(derived.rules(), &[]),
                allow,
                |_, _, _| -> Result<BoundFiveYearTerms, ProjectionError> {
                    panic!("refused continuation reached growth")
                },
                observe,
            )
            .unwrap_err();
        assert_eq!(error.step.code(), Some(RefusalCode(code)));
        assert_eq!(self.source.checkpoint().unwrap().digest(), source_before);
        assert_eq!(self.child.checkpoint().unwrap().digest(), child_before);
        error
    }
}

#[test]
fn actual_clearcut_and_open_duty_survive_the_horizon() {
    let mut run = Run::new(
        Script::new(74, vec![(2029, vec![cut("north", 0)])]),
        Script::new(75, vec![(2030, vec![cut("south", 0)])]),
        rule_spec(),
        2030,
    );
    let derived = run.derive();
    assert_eq!(derived.source_rules().environment(), run.source.binding());
    assert_eq!(derived.rules().environment(), run.child.binding());
    assert_eq!(
        derived.handoff(),
        run.child.continuation().unwrap().digest()
    );
    assert_eq!(
        derived.source_audit().history(),
        &[run.history[0].step().digest()]
    );
    assert!(!derived.source_audit().is_compliant());
    assert!(derived.source_audit().findings().iter().any(|f| matches!(
        f.status,
        RequirementStatus::Indeterminate {
            reason: RequirementReason::OutstandingPlanting { .. }
        }
    )));
    assert_eq!(run.source.obligations(), run.child.obligations());
    let history = derived.rules().rules().opening_history.as_ref().unwrap();
    assert_eq!(history.through, boundary(2030));
    assert_eq!(history.from_year, 2026);
    assert_eq!(history.clearcuts.len(), 1);
    assert_eq!(history.clearcuts[0].stand, key("north").stand);
    assert_eq!(history.clearcuts[0].at, boundary(2029));
    let again = run.derive();
    assert_eq!(derived.p8_bytes(), again.p8_bytes());
    assert_eq!(derived.digest(), again.digest());
    let error = run.reject_first(&derived, 606);
    assert!(error.requirements.unwrap().findings().iter().any(|f| matches!(&f.status,
        RequirementStatus::NonCompliant { reason: RequirementReason::AdjacentCut { neighbour, year: 2029 }, .. }
        if neighbour == &key("north").stand)));
}

#[test]
fn original_pre_episode_clearcuts_are_carried_with_actual_history() {
    let mut spec = rule_spec();
    spec.opening_history
        .as_mut()
        .unwrap()
        .clearcuts
        .push(HistoricalClearcut {
            occurrence: id(80),
            stand: key("north").stand,
            at: boundary(2028),
        });
    let mut run = Run::new(
        Script::new(74, vec![]),
        Script::new(75, vec![(2030, vec![cut("south", 0)])]),
        spec,
        2030,
    );
    let derived = run.derive();
    assert_eq!(
        derived
            .rules()
            .rules()
            .opening_history
            .as_ref()
            .unwrap()
            .clearcuts[0]
            .occurrence,
        id(80)
    );
    let error = run.reject_first(&derived, 606);
    assert!(
        error
            .requirements
            .unwrap()
            .findings()
            .iter()
            .any(|f| matches!(
                f.status,
                RequirementStatus::NonCompliant {
                    reason: RequirementReason::AdjacentCut { year: 2028, .. },
                    ..
                }
            ))
    );
}

#[test]
fn unknown_pre_episode_history_does_not_become_an_empty_known_past() {
    let mut spec = rule_spec();
    spec.opening_history = None;
    let mut run = Run::new(
        Script::new(74, vec![]),
        Script::new(75, vec![(2030, vec![cut("south", 0)])]),
        spec,
        2030,
    );
    let derived = run.derive();
    let history = derived.rules().rules().opening_history.as_ref().unwrap();
    assert_eq!(history.from_year, 2029);
    assert!(history.clearcuts.is_empty());
    let error = run.reject_first(&derived, 607);
    assert!(
        error
            .requirements
            .unwrap()
            .findings()
            .iter()
            .any(|f| matches!(
                f.status,
                RequirementStatus::Indeterminate {
                    reason: RequirementReason::IncompleteOpeningHistory
                }
            ))
    );
}

#[test]
fn complete_observed_years_can_eventually_cover_the_green_up_window() {
    let mut spec = rule_spec();
    spec.opening_history = None;
    let mut run = Run::new(
        Script::new(74, vec![]),
        Script::new(75, vec![(2032, vec![cut("south", 0)])]),
        spec,
        2032,
    );
    let derived = run.derive();
    assert_eq!(
        derived
            .rules()
            .rules()
            .opening_history
            .as_ref()
            .unwrap()
            .from_year,
        2029
    );
    let step = take(
        run.child
            .step_with_requirements(
                &control_work(2032),
                &run.reference,
                request(2032, &survival()),
                requirement_context(derived.rules(), &[]),
                allow,
                terms,
                observe,
            )
            .unwrap(),
    );
    assert!(step.requirements().permits_step());
    assert!(
        step.step()
            .growth()
            .stands()
            .iter()
            .any(|s| s.harvest().is_some())
    );
}

#[test]
fn unchanged_hard_limits_still_apply_to_the_entire_tail_batch() {
    let mut spec = rule_spec();
    spec.adjacency = Some(vec![]);
    spec.annual_clearcut_limit = 1;
    spec.stands[0].minimum_residual_ba_permille = Some(100);
    let mut run = Run::new(
        Script::new(74, vec![]),
        Script::new(75, vec![(2030, vec![cut("north", 0), cut("south", 1)])]),
        spec,
        2030,
    );
    let derived = run.derive();
    assert_eq!(derived.rules().rules().stands, run.original.rules().stands);
    assert_eq!(
        derived.rules().rules().adjacency,
        run.original.rules().adjacency
    );
    assert_eq!(derived.rules().rules().annual_clearcut_limit, 1);
    let error = run.reject_first(&derived, 606);
    let findings = error.requirements.unwrap();
    assert!(findings.findings().iter().any(|f| matches!(
        f.status,
        RequirementStatus::NonCompliant {
            reason: RequirementReason::AnnualLimitExceeded { cuts: 2, limit: 1 },
            ..
        }
    )));
    assert!(findings.findings().iter().any(|f| matches!(
        f.status,
        RequirementStatus::NonCompliant {
            reason: RequirementReason::ResidualBelowMinimum,
            ..
        }
    )));
}

#[test]
fn source_history_must_be_complete_and_in_the_original_order() {
    let run = Run::held(2031);
    for refs in [
        vec![&run.history[0]],
        vec![&run.history[1], &run.history[0]],
        vec![&run.history[0], &run.history[0]],
    ] {
        let error = ContinuationRequirements::derive(
            &control_work(2031),
            &run.original,
            &run.source,
            &refs,
            &run.child,
        )
        .unwrap_err();
        assert_eq!(error.code(), RefusalCode(612));
    }
}

#[test]
fn matching_physical_state_without_fork_lineage_cannot_inherit_qualification() {
    let run = Run::held(2030);
    let slab = WorldTreeSlab::new(
        run.source
            .slab()
            .keys()
            .iter()
            .map(|key| {
                (
                    key.clone(),
                    run.source.slab().stand(key).unwrap().records().collect(),
                )
            })
            .collect(),
    )
    .unwrap();
    let mut config = run.source.specification().clone();
    config.horizon = boundary(2033);
    config.stands = run.source.stands().to_vec();
    let unrelated = AnnualEnvironment::new(
        &run.reference,
        slab,
        run.source.clock().clone(),
        run.source.observation().clone(),
        config,
    )
    .unwrap();
    let error = ContinuationRequirements::derive(
        &control_work(2030),
        &run.original,
        &run.source,
        &run.history.iter().collect::<Vec<_>>(),
        &unrelated,
    )
    .unwrap_err();
    assert_eq!(error.code(), RefusalCode(612));
}

#[test]
fn derivation_cannot_replace_rules_after_a_tail_decision() {
    let mut run = Run::held(2030);
    let derived = run.derive();
    take(
        run.child
            .step_with_requirements(
                &control_work(2030),
                &run.reference,
                request(2030, &survival()),
                requirement_context(derived.rules(), &[]),
                allow,
                terms,
                observe,
            )
            .unwrap(),
    );
    let error = ContinuationRequirements::derive(
        &control_work(2030),
        &run.original,
        &run.source,
        &run.history.iter().collect::<Vec<_>>(),
        &run.child,
    )
    .unwrap_err();
    assert_eq!(error.code(), RefusalCode(108));
}

#[test]
fn source_rules_cannot_be_borrowed_from_another_policy_binding() {
    let run = Run::held(2030);
    let foreign = Run::new(
        Script::new(90, vec![]),
        Script::new(75, vec![]),
        rule_spec(),
        2030,
    );
    let error = ContinuationRequirements::derive(
        &control_work(2030),
        &foreign.original,
        &run.source,
        &run.history.iter().collect::<Vec<_>>(),
        &run.child,
    )
    .unwrap_err();
    assert_eq!(error.code(), RefusalCode(612));
}

struct CountCancel {
    seen: Cell<usize>,
    at: Option<usize>,
}
impl CancelProbe for CountCancel {
    fn requested(&self) -> bool {
        let n = self.seen.get() + 1;
        self.seen.set(n);
        self.at == Some(n)
    }
}

#[test]
fn resource_exhaustion_and_final_cancellation_publish_no_derived_rules() {
    let run = Run::held(2031);
    let refs: Vec<_> = run.history.iter().collect();
    let source = run.source.checkpoint().unwrap().digest();
    let child = run.child.checkpoint().unwrap().digest();
    let mut low = control_work(2031);
    low.budget.solver_iters = 0;
    assert!(matches!(
        ContinuationRequirements::derive(&low, &run.original, &run.source, &refs, &run.child),
        Err(RequirementError::Stopped(_))
    ));
    let count = CountCancel {
        seen: Cell::new(0),
        at: None,
    };
    let ctl = KernelCtl {
        cancel: &count,
        ..control_work(2031)
    };
    let value =
        ContinuationRequirements::derive(&ctl, &run.original, &run.source, &refs, &run.child)
            .unwrap();
    assert!(value.remaining_budget().solver_iters < ctl.budget.solver_iters);
    let cancel = CountCancel {
        seen: Cell::new(0),
        at: Some(count.seen.get()),
    };
    let ctl = KernelCtl {
        cancel: &cancel,
        ..control_work(2031)
    };
    assert!(matches!(
        ContinuationRequirements::derive(&ctl, &run.original, &run.source, &refs, &run.child),
        Err(RequirementError::Stopped(_))
    ));
    assert_eq!(run.source.checkpoint().unwrap().digest(), source);
    assert_eq!(run.child.checkpoint().unwrap().digest(), child);
}
