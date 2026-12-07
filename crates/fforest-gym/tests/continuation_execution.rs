#[allow(dead_code)]
#[path = "../../fforest-market/examples/contract_cash_probe.rs"]
mod cash_fixture;
#[path = "../examples/annual_policy/fixture.rs"]
mod fixture;

use cash_fixture::Fixture;
use fforest_core::{
    ids::{ContractId, Digest32, EvidenceRef, MarketNodeId},
    kernelctl::{CancelProbe, KernelCtl, KernelStop},
    money::wide::DEFAULT_WORK_LIMIT,
    refusal::RefusalCode,
    time::{ForestTime, TimeInterval},
    units::{
        Basis, EvidenceClass, ExactQty, ExactValue, MassGreen, MassOvenDry, MeasUnit, ProductClass,
        Ratio,
    },
};
use fforest_gym::{
    env::{commerce::*, continuation::*, *},
    wire::*,
};
use fforest_market::{contracts::*, value::dcf::ValueSource};
use fixture::*;
use std::cell::Cell;

#[derive(Clone)]
struct Script {
    source: u8,
    decisions: Vec<Vec<ProposedAction>>,
}
impl Script {
    fn hold(source: u8) -> Self {
        Self {
            source,
            decisions: vec![],
        }
    }
    fn once(source: u8, actions: Vec<ProposedAction>) -> Self {
        Self {
            source,
            decisions: vec![actions],
        }
    }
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
        let mut bytes = [self.source; 32];
        bytes[..4].copy_from_slice(&state.to_le_bytes());
        Ok(Digest32(bytes))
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
        let actions = self
            .decisions
            .get(*state as usize)
            .cloned()
            .unwrap_or_default();
        *state += 1;
        Ok(ControllerDecision {
            source: id(self.source.wrapping_add(1)),
            actions,
        })
    }
}
fn ctl(year: i32) -> KernelCtl<'static> {
    let mut c = control(year, 100);
    c.budget.solver_iters = 1_000_000;
    c
}
fn stand(ordinal: u32, action: Action) -> ProposedAction {
    ProposedAction {
        tier: DecisionTier::Stand,
        ordinal,
        action: TierAction::Stand {
            stand: key("north").stand,
            action,
        },
    }
}
fn retain(share_permille: u16) -> ProposedAction {
    stand(
        0,
        Action::Retain {
            share_permille,
            kind: RetentionKind::Dispersed,
        },
    )
}
fn cut() -> ProposedAction {
    stand(
        0,
        Action::FinalHarvest {
            window: AgeWindow {
                min_y: 16,
                max_y: 60,
            },
            waste: WastePolicy::LeaveOnSite,
        },
    )
}
fn plant(ordinal: u32) -> ProposedAction {
    stand(
        ordinal,
        Action::Plant {
            species: SpeciesCode(131),
            tpa: 500,
            stock: StockClass::BareRootCmc,
        },
    )
}
fn reserve(volume: i128) -> ProposedAction {
    ProposedAction {
        tier: DecisionTier::Company,
        ordinal: 0,
        action: TierAction::Reserve {
            node: MarketNodeId::new("mill-a").unwrap(),
            product: ProductClass::Sawlog,
            volume: ExactQty::new(volume, 0, MeasUnit(1)),
        },
    }
}
fn plan_spec(to: i32) -> ContinuationSpec {
    ContinuationSpec {
        source: id(80),
        available_at: at(2029),
        horizon: boundary(to),
        commerce: None,
    }
}
fn freeze(parent: &AnnualEnvironment<u32>, reference: &Script, to: i32) -> FrozenContinuation {
    FrozenContinuation::freeze(&ctl(2029), parent, reference, plan_spec(to)).unwrap()
}
fn take(result: Transition) -> StepReceipt {
    match result {
        Transition::Advanced(s) => s,
        _ => panic!("expected an annual advance"),
    }
}
fn advance(parent: &mut AnnualEnvironment<u32>, policy: &Script, year: i32) -> StepReceipt {
    let survival = survival();
    take(
        parent
            .step(
                &ctl(year),
                policy,
                request(year, &survival),
                allow,
                terms,
                observe,
            )
            .unwrap(),
    )
}
fn proof(n: u8) -> ValueSource {
    ValueSource {
        reference: EvidenceRef { digest: id(n) },
        class: EvidenceClass::Assumed,
    }
}
fn interval(from: i32, to: i32) -> TimeInterval {
    TimeInterval::new(at(from), at(to)).unwrap()
}
fn exact(f: &Fixture, n: i128) -> ExactValue {
    f.quantities
        .bind_exact(ExactQty::new(n, 0, MeasUnit(1)), MassGreen::tags())
        .unwrap()
}
fn cost(
    f: &Fixture,
    action: &ProposedAction,
    from: i32,
    to: i32,
    amount: i128,
) -> CommercialActionCost {
    CommercialActionCost {
        action: action.action.clone(),
        window: interval(from, to),
        amount: f.minor(amount),
        source: proof(81),
        available_at: at(2029),
    }
}
fn book(f: &Fixture, actions: &[ProposedAction], opening: i128) -> CommercialBookSpec {
    CommercialBookSpec {
        source: proof(82),
        available_at: at(2029),
        opening_cash: f.minor(opening),
        action_costs: actions
            .iter()
            .map(|a| cost(f, a, 2029, 2030, 1_000))
            .collect(),
        carry: CommercialCarry::Included(vec![CommercialCarryCost {
            from: at(2029),
            to: at(2030),
            amount: f.minor(5_000),
            source: proof(83),
            available_at: at(2029),
        }]),
        capacities: vec![CapacityWindow {
            id: id(84),
            node: MarketNodeId::new("mill-a").unwrap(),
            product: ProductClass::Sawlog,
            window: interval(2029, 2032),
            capacity: exact(f, 100),
            source: proof(85),
            available_at: at(2029),
        }],
        opening_reservations: vec![],
    }
}
fn commercial_parent(
    f: &Fixture,
    policy: &Script,
    actions: &[ProposedAction],
    opening: i128,
) -> AnnualEnvironment<u32> {
    environment(policy, EnvMode::Discovery, 2030, false)
        .with_commerce(
            book(f, actions, opening),
            &f.bases,
            &f.currencies,
            &f.quantities,
        )
        .unwrap()
}
fn extension(f: &Fixture, actions: &[ProposedAction], to: i32) -> CommercialContinuationTerms {
    CommercialContinuationTerms {
        action_costs: actions
            .iter()
            .map(|a| cost(f, a, 2030, to, 1_000))
            .collect(),
        carry: (2030..to)
            .map(|year| CommercialCarryCost {
                from: at(year),
                to: at(year + 1),
                amount: f.minor(7_000),
                source: proof(86),
                available_at: at(2029),
            })
            .collect(),
        capacities: vec![],
    }
}
fn commercial_plan(
    f: &Fixture,
    parent: &AnnualEnvironment<u32>,
    reference: &Script,
    actions: &[ProposedAction],
    to: i32,
) -> FrozenContinuation {
    FrozenContinuation::freeze(
        &ctl(2029),
        parent,
        reference,
        ContinuationSpec {
            commerce: Some(extension(f, actions, to)),
            ..plan_spec(to)
        },
    )
    .unwrap()
}
static TIERS: [DecisionTier; 2] = [DecisionTier::Company, DecisionTier::Stand];
fn commercial_step(
    parent: &mut AnnualEnvironment<u32>,
    policy: &Script,
    year: i32,
    reports: &[&CashReport],
) -> Result<Transition, StepError<fforest_growth::projection::ProjectionError>> {
    let survival = survival();
    parent.step_with_commerce(
        &ctl(year),
        policy,
        AnnualStep {
            due: &TIERS,
            ..request(year, &survival)
        },
        CommercialStepInput {
            cash_reports: reports,
        },
        allow,
        terms,
        |slab, clock, stands, _| observe(slab, clock, stands),
    )
}
fn cash(f: &Fixture, through: i32, include_old: bool, include_new: bool) -> CashReport {
    let evidence = |n| ContractEvidence {
        source: EvidenceRef { digest: id(n) },
        class: EvidenceClass::Assumed,
    };
    let terms = ContractTerms {
        contract: ContractId::new("continued-operating-cash").unwrap(),
        world: context("north", 2029).world,
        form: SaleForm::LumpSumStanding,
        price: ContractPrice::LumpSum {
            amount: f.minor(100_000),
        },
        payment: PaymentTerms {
            net_days: 0,
            holdback: Ratio::ZERO,
        },
        valid_from: at(2028),
        valid_until: at(2034),
        available_at: at(2028),
        evidence: evidence(100),
    };
    let event = |n, year, action| ContractEvent {
        id: id(n),
        source_id: id(n + 10),
        at: at(year),
        available_at: at(year),
        evidence: evidence(n + 20),
        action,
    };
    let mut events = vec![event(
        101,
        2029,
        ContractAction::IssueInvoice {
            invoice: id(130),
            basis: InvoiceBasis::Closing { at: at(2029) },
            advance_offset: f.minor(0),
        },
    )];
    if include_old {
        events.push(event(
            102,
            2029,
            ContractAction::Payment {
                invoice: id(130),
                principal: f.minor(50_000),
                holdback_release: f.minor(0),
            },
        ));
    }
    if include_new {
        events.push(event(
            103,
            2030,
            ContractAction::Payment {
                invoice: id(130),
                principal: f.minor(50_000),
                holdback_release: f.minor(0),
            },
        ));
    }
    replay_contract_cash(
        &CashReplayRequest {
            terms: &terms,
            events: &events,
            through: at(through),
            as_of: at(through),
        },
        &f.context(),
        DEFAULT_WORK_LIMIT,
    )
    .unwrap()
}

#[test]
fn actual_handoff_preserves_forest_clock_management_and_observation() {
    let policy = Script::once(40, vec![retain(250)]);
    let reference = Script::once(42, vec![retain(500)]);
    let mut parent = environment(&policy, EnvMode::Discovery, 2030, false);
    let plan = freeze(&parent, &reference, 2032);
    advance(&mut parent, &policy, 2029);
    let original = parent.checkpoint().unwrap().digest();
    let fork = plan.fork(&ctl(2030), &parent, &reference).unwrap();
    assert_eq!(fork.environment().slab().digest(), parent.slab().digest());
    assert_eq!(fork.environment().clock().digest(), parent.clock().digest());
    assert_eq!(fork.environment().stands(), parent.stands());
    assert_eq!(fork.environment().specification().stands, parent.stands());
    assert_eq!(fork.environment().observation(), parent.observation());
    assert_eq!(*parent.controller_state(), 1);
    assert_eq!(*fork.environment().controller_state(), 0);
    assert_eq!(fork.environment().end(), None);
    assert_eq!(fork.receipt().parent_trace(), parent.trace_root());
    assert_eq!(fork.receipt().parent_opening(), boundary(2029));
    assert_eq!(fork.receipt().child_binding(), fork.environment().binding());
    assert_eq!(fork.receipt().horizon(), boundary(2032));
    fork.receipt().matches_source(&ctl(2032), &parent).unwrap();
    let opening = fork.receipt().child_opening();
    let mut tail = fork.into_environment();
    let first = advance(&mut tail, &reference, 2030);
    assert_eq!(first.opening(), opening);
    assert_eq!(first.growth().opening_slab(), parent.slab().digest());
    assert_eq!(tail.stands()[0].retention_permille, 500);
    advance(&mut tail, &reference, 2031);
    assert_eq!(tail.end(), Some(EndKind::ExternalTruncation));
    assert_eq!(tail.boundary(), boundary(2032));
    assert_eq!(parent.checkpoint().unwrap().digest(), original);
    let ended = parent
        .step(
            &ctl(2030),
            &policy,
            request(2030, &survival()),
            allow,
            terms,
            observe,
        )
        .unwrap();
    assert!(matches!(ended, Transition::Ended(_)));
    assert_eq!(parent.checkpoint().unwrap().digest(), original);
}

#[test]
fn inherited_open_duty_keeps_its_identity_deadline_and_can_be_fulfilled() {
    let policy = Script::once(40, vec![cut()]);
    let reference = Script::once(42, vec![plant(0)]);
    let mut parent = environment(&policy, EnvMode::Discovery, 2030, false);
    let plan = freeze(&parent, &reference, 2031);
    advance(&mut parent, &policy, 2029);
    let duty = parent.obligations()[0].clone();
    assert_eq!(duty.status, PlantByStatus::Open);
    let fork = plan.fork(&ctl(2030), &parent, &reference).unwrap();
    assert_eq!(fork.receipt().inherited_obligations(), parent.obligations());
    let mut tail = fork.into_environment();
    assert_eq!(tail.obligations(), parent.obligations());
    advance(&mut tail, &reference, 2030);
    let carried = &tail.obligations()[0];
    assert_eq!(
        (
            carried.id,
            carried.created_at,
            carried.due_at,
            carried.source
        ),
        (duty.id, duty.created_at, duty.due_at, duty.source)
    );
    assert!(matches!(carried.status, PlantByStatus::Satisfied { at: t, .. } if t == at(2030)));
    assert_eq!(parent.obligations()[0], duty);
}

#[test]
fn an_unfulfilled_inherited_deadline_blocks_the_continuation_atomically() {
    let policy = Script::once(40, vec![cut()]);
    let reference = Script::hold(42);
    let mut parent = environment(&policy, EnvMode::Discovery, 2030, false);
    let plan = freeze(&parent, &reference, 2031);
    advance(&mut parent, &policy, 2029);
    let mut tail = plan
        .fork(&ctl(2030), &parent, &reference)
        .unwrap()
        .into_environment();
    let before = tail.checkpoint().unwrap().digest();
    let error = tail
        .step(
            &ctl(2030),
            &reference,
            request(2030, &survival()),
            allow,
            terms,
            observe,
        )
        .unwrap_err();
    assert_eq!(error.code(), Some(RefusalCode(141)));
    assert_eq!(tail.checkpoint().unwrap().digest(), before);
    assert_eq!(tail.obligations(), parent.obligations());
}

#[test]
fn satisfied_duty_retains_the_actual_past_planting_evidence() {
    let policy = Script::once(40, vec![cut(), plant(1)]);
    let reference = Script::hold(42);
    let mut parent = environment(&policy, EnvMode::Discovery, 2030, false);
    let plan = freeze(&parent, &reference, 2031);
    advance(&mut parent, &policy, 2029);
    assert!(matches!(
        parent.obligations()[0].status,
        PlantByStatus::Satisfied { .. }
    ));
    let mut tail = plan
        .fork(&ctl(2030), &parent, &reference)
        .unwrap()
        .into_environment();
    advance(&mut tail, &reference, 2030);
    assert_eq!(tail.obligations(), parent.obligations());
}

#[test]
fn reference_freeze_is_predecision_and_cannot_extend_a_nested_tail() {
    let policy = Script::hold(40);
    let reference = Script::hold(42);
    let mut parent = environment(&policy, EnvMode::Discovery, 2030, false);
    let plan = freeze(&parent, &reference, 2031);
    let mut future = plan_spec(2031);
    future.available_at = at(2030);
    assert_eq!(
        FrozenContinuation::freeze(&ctl(2029), &parent, &reference, future)
            .unwrap_err()
            .code()
            .0,
        108
    );
    assert_eq!(
        FrozenContinuation::freeze(&ctl(2029), &parent, &reference, plan_spec(2030))
            .unwrap_err()
            .code()
            .0,
        108
    );
    advance(&mut parent, &policy, 2029);
    assert_eq!(
        FrozenContinuation::freeze(&ctl(2030), &parent, &reference, plan_spec(2032))
            .unwrap_err()
            .code()
            .0,
        108
    );
    let tail = plan
        .fork(&ctl(2030), &parent, &reference)
        .unwrap()
        .into_environment();
    assert_eq!(
        FrozenContinuation::freeze(&ctl(2030), &tail, &reference, plan_spec(2032))
            .unwrap_err()
            .code()
            .0,
        108
    );
}

#[test]
fn only_the_frozen_source_truncation_and_reference_controller_can_fork() {
    let policy = Script::hold(40);
    let reference = Script::hold(42);
    let mut parent = environment(&policy, EnvMode::Discovery, 2030, false);
    let plan = freeze(&parent, &reference, 2031);
    assert_eq!(
        plan.fork(&ctl(2029), &parent, &reference)
            .unwrap_err()
            .code()
            .0,
        218
    );
    let other_policy = Script::hold(44);
    let mut other = environment(&other_policy, EnvMode::Discovery, 2030, false);
    advance(&mut other, &other_policy, 2029);
    assert_eq!(
        plan.fork(&ctl(2030), &other, &reference)
            .unwrap_err()
            .code()
            .0,
        218
    );
    advance(&mut parent, &policy, 2029);
    assert_eq!(
        plan.fork(&ctl(2030), &parent, &other_policy)
            .unwrap_err()
            .code()
            .0,
        218
    );
    assert_eq!(
        plan.fork(&ctl(2031), &parent, &reference)
            .unwrap_err()
            .code()
            .0,
        218
    );
    let mut absorbing = environment(&policy, EnvMode::Discovery, 2030, false);
    let survival = survival();
    absorbing
        .step(
            &ctl(2029),
            &policy,
            AnnualStep {
                absorbing_at_closing: true,
                ..request(2029, &survival)
            },
            allow,
            terms,
            observe,
        )
        .unwrap();
    assert_eq!(
        plan.fork(&ctl(2030), &absorbing, &reference)
            .unwrap_err()
            .code()
            .0,
        218
    );
}

#[test]
fn same_rule_has_common_recipe_but_distinct_parent_and_handoff_bindings() {
    let a = Script::hold(40);
    let b = Script::hold(44);
    let reference = Script::hold(42);
    let mut first = environment(&a, EnvMode::Discovery, 2030, false);
    let mut second = environment(&b, EnvMode::Discovery, 2030, false);
    let pa = freeze(&first, &reference, 2031);
    let pb = freeze(&second, &reference, 2031);
    assert_eq!(pa.recipe(), pb.recipe());
    assert_ne!(pa.digest(), pb.digest());
    advance(&mut first, &a, 2029);
    advance(&mut second, &b, 2029);
    let fa = pa.fork(&ctl(2030), &first, &reference).unwrap();
    let replay = pa.fork(&ctl(2030), &first, &reference).unwrap();
    let fb = pb.fork(&ctl(2030), &second, &reference).unwrap();
    assert_eq!(fa.receipt().p8_bytes(), replay.receipt().p8_bytes());
    assert_eq!(fa.environment().binding(), replay.environment().binding());
    assert_eq!(
        fa.environment().slab().digest(),
        fb.environment().slab().digest()
    );
    assert_ne!(fa.environment().binding(), fb.environment().binding());
    assert_eq!(
        fa.receipt()
            .matches_source(&ctl(2031), &second)
            .unwrap_err()
            .code()
            .0,
        218
    );
}

#[test]
fn source_match_checks_actual_trace_even_when_the_initial_binding_is_equal() {
    let policy = Script::hold(40);
    let changed = Script::once(40, vec![retain(200)]);
    let reference = Script::hold(42);
    let mut parent = environment(&policy, EnvMode::Discovery, 2030, false);
    let mut other = environment(&changed, EnvMode::Discovery, 2030, false);
    assert_eq!(parent.binding(), other.binding());
    let plan = freeze(&parent, &reference, 2031);
    advance(&mut parent, &policy, 2029);
    advance(&mut other, &changed, 2029);
    let fork = plan.fork(&ctl(2030), &parent, &reference).unwrap();
    assert_eq!(
        fork.receipt()
            .matches_source(&ctl(2031), &other)
            .unwrap_err()
            .code()
            .0,
        218
    );
}

#[test]
fn evaluation_fork_does_not_create_a_checkpoint_or_restore_bypass() {
    let policy = Script::hold(40);
    let reference = Script::hold(42);
    let mut parent = environment(&policy, EnvMode::Evaluation, 2030, false);
    let plan = freeze(&parent, &reference, 2031);
    advance(&mut parent, &policy, 2029);
    let mut tail = plan
        .fork(&ctl(2030), &parent, &reference)
        .unwrap()
        .into_environment();
    assert_eq!(tail.specification().mode, EnvMode::Evaluation);
    assert_eq!(parent.checkpoint().unwrap_err(), RefusalCode(622));
    assert_eq!(tail.checkpoint().unwrap_err(), RefusalCode(622));
    advance(&mut tail, &reference, 2030);
    assert_eq!(tail.end(), Some(EndKind::ExternalTruncation));
    assert_eq!(parent.boundary(), boundary(2030));
}

#[test]
fn actual_cash_and_pending_reservations_survive_into_future_costed_execution() {
    let f = Fixture::new();
    let action = reserve(40);
    let next = reserve(60);
    let policy = Script::once(40, vec![action.clone()]);
    let reference = Script::once(42, vec![next.clone()]);
    let mut parent = commercial_parent(&f, &policy, &[action], 100_000);
    let plan = commercial_plan(&f, &parent, &reference, &[next], 2032);
    take(commercial_step(&mut parent, &policy, 2029, &[]).unwrap());
    assert_eq!(parent.commerce().unwrap().balance().mantissa, 94_000);
    let reservation = parent.commerce().unwrap().pending_reservations()[0].clone();
    let fork = plan.fork(&ctl(2030), &parent, &reference).unwrap();
    assert_eq!(
        fork.environment().commerce().unwrap().balance(),
        parent.commerce().unwrap().balance()
    );
    assert_eq!(
        fork.environment()
            .commerce()
            .unwrap()
            .pending_reservations(),
        parent.commerce().unwrap().pending_reservations()
    );
    assert_ne!(
        fork.receipt().inherited_commerce(),
        fork.receipt().child_commerce()
    );
    let child_book = fork.receipt().child_commerce().unwrap();
    let mut tail = fork.into_environment();
    let first = take(commercial_step(&mut tail, &reference, 2030, &[]).unwrap());
    assert_eq!(first.commerce().unwrap().opening_book(), child_book);
    assert_eq!(tail.commerce().unwrap().balance().mantissa, 86_000);
    assert_eq!(tail.commerce().unwrap().pending_reservations().len(), 2);
    assert!(
        tail.commerce()
            .unwrap()
            .pending_reservations()
            .contains(&reservation)
    );
    take(commercial_step(&mut tail, &reference, 2031, &[]).unwrap());
    assert_eq!(tail.commerce().unwrap().balance().mantissa, 79_000);
    assert!(tail.commerce().unwrap().pending_reservations().is_empty());
    assert_eq!(parent.commerce().unwrap().balance().mantissa, 94_000);
    assert_eq!(
        parent.commerce().unwrap().pending_reservations(),
        &[reservation]
    );
}

#[test]
fn inherited_capacity_and_cash_cannot_be_reset_to_make_reference_actions_fit() {
    let f = Fixture::new();
    let action = reserve(40);
    let next = reserve(70);
    let policy = Script::once(40, vec![action.clone()]);
    let reference = Script::once(42, vec![next.clone()]);
    let mut parent = commercial_parent(&f, &policy, &[action], 100_000);
    let plan = commercial_plan(&f, &parent, &reference, &[next], 2032);
    take(commercial_step(&mut parent, &policy, 2029, &[]).unwrap());
    let mut tail = plan
        .fork(&ctl(2030), &parent, &reference)
        .unwrap()
        .into_environment();
    let before = tail.checkpoint().unwrap().digest();
    assert_eq!(
        commercial_step(&mut tail, &reference, 2030, &[])
            .unwrap_err()
            .code(),
        Some(RefusalCode(606))
    );
    assert_eq!(tail.checkpoint().unwrap().digest(), before);
    assert_eq!(
        tail.clone()
            .with_commerce(
                book(&f, &[], 1_000_000),
                &f.bases,
                &f.currencies,
                &f.quantities
            )
            .unwrap_err()
            .code()
            .0,
        612
    );

    let hold = Script::hold(50);
    let mut poor = commercial_parent(&f, &hold, &[], 10_000);
    let poor_plan = commercial_plan(&f, &poor, &hold, &[], 2031);
    take(commercial_step(&mut poor, &hold, 2029, &[]).unwrap());
    let mut poor_tail = poor_plan
        .fork(&ctl(2030), &poor, &hold)
        .unwrap()
        .into_environment();
    assert_eq!(poor_tail.commerce().unwrap().balance().mantissa, 5_000);
    assert_eq!(
        commercial_step(&mut poor_tail, &hold, 2030, &[])
            .unwrap_err()
            .code(),
        Some(RefusalCode(606))
    );
    assert_eq!(poor_tail.commerce().unwrap().balance().mantissa, 5_000);
}

#[test]
fn historical_payments_remain_idempotent_and_new_settlement_funds_the_tail() {
    let f = Fixture::new();
    let policy = Script::hold(40);
    let reference = Script::hold(42);
    let mut parent = commercial_parent(&f, &policy, &[], 1_000);
    let plan = commercial_plan(&f, &parent, &reference, &[], 2032);
    let paid = cash(&f, 2029, true, false);
    take(commercial_step(&mut parent, &policy, 2029, &[&paid]).unwrap());
    assert_eq!(parent.commerce().unwrap().balance().mantissa, 46_000);
    let fork = plan.fork(&ctl(2030), &parent, &reference).unwrap();
    assert_eq!(fork.receipt().inherited_credits().len(), 1);
    let mut tail = fork.into_environment();
    let full = cash(&f, 2030, true, true);
    let first = take(commercial_step(&mut tail, &reference, 2030, &[&full]).unwrap());
    assert_eq!(first.commerce().unwrap().credits().len(), 1);
    assert_eq!(tail.commerce().unwrap().balance().mantissa, 89_000);
    assert_eq!(tail.commerce().unwrap().credited_receipts().count(), 2);
    let second = take(commercial_step(&mut tail, &reference, 2031, &[&full]).unwrap());
    assert!(second.commerce().unwrap().credits().is_empty());
    assert_eq!(tail.commerce().unwrap().balance().mantissa, 82_000);
    assert_eq!(parent.commerce().unwrap().credited_receipts().count(), 1);
}

#[test]
fn tail_replays_cannot_forget_pre_horizon_payment_history() {
    let f = Fixture::new();
    let policy = Script::hold(40);
    let reference = Script::hold(42);
    let mut parent = commercial_parent(&f, &policy, &[], 1_000);
    let plan = commercial_plan(&f, &parent, &reference, &[], 2031);
    take(commercial_step(&mut parent, &policy, 2029, &[&cash(&f, 2029, true, false)]).unwrap());
    let mut tail = plan
        .fork(&ctl(2030), &parent, &reference)
        .unwrap()
        .into_environment();
    let before = tail.checkpoint().unwrap().digest();
    let rewritten = cash(&f, 2030, false, true);
    assert_eq!(
        commercial_step(&mut tail, &reference, 2030, &[&rewritten])
            .unwrap_err()
            .code(),
        Some(RefusalCode(612))
    );
    assert_eq!(tail.checkpoint().unwrap().digest(), before);
}

#[test]
fn future_commercial_terms_must_be_complete_preknown_and_append_only() {
    let f = Fixture::new();
    let policy = Script::hold(40);
    let reference = Script::once(42, vec![reserve(10)]);
    let parent = commercial_parent(&f, &policy, &[], 100_000);
    let try_terms = |terms| {
        FrozenContinuation::freeze(
            &ctl(2029),
            &parent,
            &reference,
            ContinuationSpec {
                commerce: Some(terms),
                ..plan_spec(2032)
            },
        )
    };
    assert_eq!(
        try_terms(CommercialContinuationTerms::default())
            .unwrap_err()
            .code()
            .0,
        607
    );
    let mut late = extension(&f, &[reserve(10)], 2032);
    late.action_costs[0].available_at = at(2030);
    assert_eq!(try_terms(late).unwrap_err().code().0, 108);
    let mut rewrite = extension(&f, &[reserve(10)], 2032);
    rewrite.action_costs[0].window = interval(2029, 2032);
    assert_eq!(try_terms(rewrite).unwrap_err().code().0, 108);
    assert_eq!(
        FrozenContinuation::freeze(&ctl(2029), &parent, &reference, plan_spec(2032))
            .unwrap_err()
            .code()
            .0,
        607
    );
    let plain = environment(&policy, EnvMode::Discovery, 2030, false);
    assert_eq!(
        FrozenContinuation::freeze(
            &ctl(2029),
            &plain,
            &reference,
            ContinuationSpec {
                commerce: Some(CommercialContinuationTerms::default()),
                ..plan_spec(2032)
            }
        )
        .unwrap_err()
        .code()
        .0,
        607
    );
}

#[test]
fn future_capacity_cannot_change_basis_and_excluded_carry_cannot_be_repriced() {
    let f = Fixture::new();
    let policy = Script::hold(40);
    let reference = Script::hold(42);
    let parent = commercial_parent(&f, &policy, &[], 100_000);
    let mut future = extension(&f, &[], 2033);
    future.capacities.push(CapacityWindow {
        id: id(87),
        node: MarketNodeId::new("mill-a").unwrap(),
        product: ProductClass::Sawlog,
        window: interval(2032, 2033),
        capacity: f
            .quantities
            .bind_exact(ExactQty::new(100, 0, MeasUnit(1)), MassOvenDry::tags())
            .unwrap(),
        source: proof(88),
        available_at: at(2029),
    });
    assert_eq!(
        FrozenContinuation::freeze(
            &ctl(2029),
            &parent,
            &reference,
            ContinuationSpec {
                commerce: Some(future),
                ..plan_spec(2033)
            }
        )
        .unwrap_err()
        .code()
        .0,
        105
    );
    let mut excluded = book(&f, &[], 100_000);
    excluded.carry = CommercialCarry::Excluded {
        source: proof(89),
        available_at: at(2029),
    };
    let mut parent = environment(&policy, EnvMode::Discovery, 2030, false)
        .with_commerce(excluded, &f.bases, &f.currencies, &f.quantities)
        .unwrap();
    assert_eq!(
        FrozenContinuation::freeze(
            &ctl(2029),
            &parent,
            &reference,
            ContinuationSpec {
                commerce: Some(extension(&f, &[], 2031)),
                ..plan_spec(2031)
            }
        )
        .unwrap_err()
        .code()
        .0,
        218
    );
    let plan = FrozenContinuation::freeze(
        &ctl(2029),
        &parent,
        &reference,
        ContinuationSpec {
            commerce: Some(CommercialContinuationTerms::default()),
            ..plan_spec(2031)
        },
    )
    .unwrap();
    take(commercial_step(&mut parent, &policy, 2029, &[]).unwrap());
    let mut tail = plan
        .fork(&ctl(2030), &parent, &reference)
        .unwrap()
        .into_environment();
    take(commercial_step(&mut tail, &reference, 2030, &[]).unwrap());
    assert_eq!(tail.commerce().unwrap().balance().mantissa, 100_000);
}

#[test]
fn no_new_cash_endowment_can_attach_to_a_noncommercial_continuation() {
    let f = Fixture::new();
    let policy = Script::hold(40);
    let reference = Script::hold(42);
    let mut parent = environment(&policy, EnvMode::Discovery, 2030, false);
    let plan = freeze(&parent, &reference, 2031);
    advance(&mut parent, &policy, 2029);
    let tail = plan
        .fork(&ctl(2030), &parent, &reference)
        .unwrap()
        .into_environment();
    assert_eq!(
        tail.with_commerce(
            book(&f, &[], 1_000_000),
            &f.bases,
            &f.currencies,
            &f.quantities
        )
        .unwrap_err()
        .code()
        .0,
        612
    );
}

#[test]
fn inherited_state_and_commercial_history_charge_the_fork_budget() {
    let f = Fixture::new();
    let policy = Script::hold(40);
    let reference = Script::hold(42);
    let mut parent = commercial_parent(&f, &policy, &[], 1_000);
    let plan = commercial_plan(&f, &parent, &reference, &[], 2031);
    take(commercial_step(&mut parent, &policy, 2029, &[&cash(&f, 2029, true, false)]).unwrap());
    let original = parent.checkpoint().unwrap().digest();
    let successful = plan.fork(&ctl(2030), &parent, &reference).unwrap();
    let needed = ctl(2030).budget.solver_iters - successful.remaining_budget().solver_iters;
    assert!(needed > 2);
    let mut short = ctl(2030);
    short.budget.solver_iters = needed - 1;
    assert!(matches!(
        plan.fork(&short, &parent, &reference),
        Err(ContinuationError::Stopped(
            KernelStop::BudgetExhausted { .. }
        ))
    ));
    short.now = at(2031);
    short.budget.solver_iters = 0;
    assert!(matches!(
        successful.receipt().matches_source(&short, &parent),
        Err(ContinuationError::Stopped(
            KernelStop::BudgetExhausted { .. }
        ))
    ));
    assert_eq!(parent.checkpoint().unwrap().digest(), original);
}

struct CountCancel {
    calls: Cell<usize>,
    stop: usize,
}
impl CancelProbe for CountCancel {
    fn requested(&self) -> bool {
        let count = self.calls.get() + 1;
        self.calls.set(count);
        count >= self.stop
    }
}
#[test]
fn final_fork_cancellation_publishes_no_child_and_never_mutates_the_source() {
    let policy = Script::hold(40);
    let reference = Script::hold(42);
    let mut parent = environment(&policy, EnvMode::Discovery, 2030, false);
    let plan = freeze(&parent, &reference, 2031);
    advance(&mut parent, &policy, 2029);
    let original = parent.checkpoint().unwrap().digest();
    let count = CountCancel {
        calls: Cell::new(0),
        stop: usize::MAX,
    };
    let count_ctl = KernelCtl {
        cancel: &count,
        ..ctl(2030)
    };
    plan.fork(&count_ctl, &parent, &reference).unwrap();
    let cancel = CountCancel {
        calls: Cell::new(0),
        stop: count.calls.get(),
    };
    let cancel_ctl = KernelCtl {
        cancel: &cancel,
        ..ctl(2030)
    };
    assert!(matches!(
        plan.fork(&cancel_ctl, &parent, &reference),
        Err(ContinuationError::Stopped(KernelStop::Cancelled { .. }))
    ));
    assert_eq!(parent.checkpoint().unwrap().digest(), original);
}
