#[allow(dead_code)]
#[path = "../../fforest-market/examples/contract_cash_probe.rs"]
mod cash_fixture;
#[path = "../examples/annual_policy/fixture.rs"]
mod fixture;

use cash_fixture::Fixture;
use fforest_core::{
    ids::{ContractId, EvidenceRef, MarketNodeId},
    kernelctl::{CancelProbe, KernelCtl, KernelStop},
    money::wide::DEFAULT_WORK_LIMIT,
    refusal::RefusalCode,
    time::{ForestTime, TimeInterval},
    units::{Basis, ExactQty, ExactValue, MassGreen, MassOvenDry, MeasUnit, ProductClass, Ratio},
};
use fforest_gym::{
    env::{commerce::*, requirements::*, *},
    wire::*,
};
use fforest_market::{contracts::*, value::dcf::ValueSource};
use fixture::*;
use std::cell::Cell;

#[derive(Clone, Debug)]
struct State {
    epoch: usize,
    seen_cash: Vec<i128>,
}
#[derive(Clone)]
struct Script {
    steps: Vec<Vec<ProposedAction>>,
}
impl Controller for Script {
    type State = State;
    fn identity(&self) -> fforest_core::ids::Digest32 {
        id(40)
    }
    fn bind(&self) -> State {
        State {
            epoch: 0,
            seen_cash: vec![],
        }
    }
    fn state_digest(&self, s: &State) -> Result<fforest_core::ids::Digest32, ControllerFailure> {
        let mut b = (s.epoch as u64).to_le_bytes().to_vec();
        for cash in &s.seen_cash {
            b.extend_from_slice(&cash.to_le_bytes());
        }
        Ok(fforest_core::ids::Digest32::derive(
            "annual-commerce-test-state",
            &b,
        ))
    }
    fn validate_frame(&self, _: &ActorFrame) -> Result<(), ControllerFailure> {
        Ok(())
    }
    fn decide(
        &self,
        state: &mut State,
        frame: &ActorFrame,
        _: &[DecisionTier],
    ) -> Result<ControllerDecision, ControllerFailure> {
        if let Some(cash) = frame.observations.iter().find_map(|o| {
            if o.channel.0 == "available_cash" {
                if let Some(Scalar::Money(m)) = &o.value {
                    return Some(m.mantissa);
                }
            }
            None
        }) {
            state.seen_cash.push(cash);
        }
        let actions = self.steps.get(state.epoch).cloned().unwrap_or_default();
        let source = fforest_core::ids::Digest32::derive(
            "annual-commerce-decision",
            &(state.epoch as u64).to_le_bytes(),
        );
        state.epoch += 1;
        Ok(ControllerDecision { source, actions })
    }
}
fn proof(n: u8) -> ValueSource {
    ValueSource {
        reference: EvidenceRef { digest: id(n) },
        class: fforest_core::units::EvidenceClass::Assumed,
    }
}
fn interval(from: i32, to: i32) -> TimeInterval {
    TimeInterval::new(at(from), at(to)).unwrap()
}
fn reserve(ordinal: u32, volume: i128) -> ProposedAction {
    ProposedAction {
        tier: DecisionTier::Company,
        ordinal,
        action: TierAction::Reserve {
            node: MarketNodeId::new("mill-a").unwrap(),
            product: ProductClass::Sawlog,
            volume: ExactQty::new(volume, 0, MeasUnit(1)),
        },
    }
}
fn exact(f: &Fixture, n: i128) -> ExactValue {
    f.quantities
        .bind_exact(ExactQty::new(n, 0, MeasUnit(1)), MassGreen::tags())
        .unwrap()
}
fn book(
    f: &Fixture,
    actions: &[ProposedAction],
    opening: i128,
    charge: i128,
    carry: i128,
    capacity: i128,
) -> CommercialBookSpec {
    let mut priced = Vec::new();
    for a in actions {
        if !priced
            .iter()
            .any(|c: &CommercialActionCost| c.action == a.action)
        {
            priced.push(CommercialActionCost {
                action: a.action.clone(),
                window: interval(2029, 2031),
                amount: f.minor(charge),
                source: proof(41),
                available_at: at(2029),
            });
        }
    }
    CommercialBookSpec {
        source: proof(42),
        available_at: at(2029),
        opening_cash: f.minor(opening),
        action_costs: priced,
        carry: CommercialCarry::Included(
            (2029..2031)
                .map(|year| CommercialCarryCost {
                    from: at(year),
                    to: at(year + 1),
                    amount: f.minor(carry),
                    source: proof(43),
                    available_at: at(2029),
                })
                .collect(),
        ),
        capacities: vec![CapacityWindow {
            id: id(44),
            node: MarketNodeId::new("mill-a").unwrap(),
            product: ProductClass::Sawlog,
            window: interval(2029, 2031),
            capacity: exact(f, capacity),
            source: proof(45),
            available_at: at(2029),
        }],
        opening_reservations: vec![],
    }
}
fn env(script: &Script, f: &Fixture, spec: CommercialBookSpec) -> AnnualEnvironment<State> {
    environment(script, EnvMode::Discovery, 2031, false)
        .with_commerce(spec, &f.bases, &f.currencies, &f.quantities)
        .unwrap()
}
fn ctl(year: i32) -> KernelCtl<'static> {
    let mut c = control(year, 2);
    c.budget.solver_iters = 1_000_000;
    c
}
static ALL_TIERS: [DecisionTier; 2] = [DecisionTier::Company, DecisionTier::Stand];
fn annual(year: i32, table: &fforest_growth::regen::SurvivalTable) -> AnnualStep<'_> {
    AnnualStep {
        due: &ALL_TIERS,
        ..request(year, table)
    }
}
fn observe_commerce(
    slab: &fforest_growth::state::WorldTreeSlab,
    clock: &fforest_growth::cycle::CycleClock,
    stands: &[StandSetup],
    state: &CommerceState,
) -> Result<ActorFrame, ControllerFailure> {
    let mut frame = observe(slab, clock, stands)?;
    frame.observations.push(ActorObservation {
        channel: ChannelId("available_cash".into()),
        claim: frame.observations[0].claim.clone(),
        available_at: frame.at,
        value: Some(Scalar::Money(state.balance().clone())),
    });
    Ok(frame)
}
fn take(t: Transition) -> StepReceipt {
    match t {
        Transition::Advanced(r) => r,
        _ => panic!("advance expected"),
    }
}
fn step(
    env: &mut AnnualEnvironment<State>,
    script: &Script,
    year: i32,
    reports: &[&CashReport],
) -> Result<Transition, StepError<fforest_growth::projection::ProjectionError>> {
    let table = survival();
    env.step_with_commerce(
        &ctl(year),
        script,
        annual(year, &table),
        CommercialStepInput {
            cash_reports: reports,
        },
        allow,
        terms,
        observe_commerce,
    )
}
fn unchanged(env: &AnnualEnvironment<State>, digest: fforest_core::ids::Digest32) {
    assert_eq!(env.checkpoint().unwrap().digest(), digest);
}
fn contract(
    f: &Fixture,
    received_at: ForestTime,
    invoice_at: ForestTime,
    as_of: ForestTime,
    payment: Option<i128>,
    recognition: bool,
) -> CashReport {
    let terms = ContractTerms {
        contract: ContractId::new("operating-cash").unwrap(),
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
        valid_until: at(2032),
        available_at: at(2028),
        evidence: ContractEvidence {
            source: EvidenceRef { digest: id(50) },
            class: fforest_core::units::EvidenceClass::Assumed,
        },
    };
    let event = |n: u8, date: ForestTime, action| ContractEvent {
        id: id(n),
        source_id: id(n + 20),
        at: date,
        available_at: date,
        evidence: ContractEvidence {
            source: EvidenceRef { digest: id(n + 40) },
            class: fforest_core::units::EvidenceClass::Assumed,
        },
        action,
    };
    let mut events = vec![event(
        51,
        invoice_at,
        ContractAction::IssueInvoice {
            invoice: id(60),
            basis: InvoiceBasis::Closing { at: invoice_at },
            advance_offset: f.minor(0),
        },
    )];
    if recognition {
        events.push(event(
            52,
            invoice_at,
            ContractAction::Recognize {
                invoice: id(60),
                amount: f.minor(100_000),
            },
        ));
    }
    if let Some(amount) = payment {
        events.push(event(
            53,
            received_at,
            ContractAction::Payment {
                invoice: id(60),
                principal: f.minor(amount),
                holdback_release: f.minor(0),
            },
        ));
    }
    replay_contract_cash(
        &CashReplayRequest {
            terms: &terms,
            events: &events,
            through: as_of,
            as_of,
        },
        &f.context(),
        DEFAULT_WORK_LIMIT,
    )
    .unwrap()
}

#[test]
fn reservations_costs_carry_and_actor_cash_feedback_publish_with_real_growth() {
    let f = Fixture::new();
    let actions = vec![reserve(0, 40)];
    let script = Script {
        steps: vec![actions.clone(), actions.clone()],
    };
    let mut e = env(&script, &f, book(&f, &actions, 100_000, 20_000, 5_000, 100));
    let first = take(step(&mut e, &script, 2029, &[]).unwrap());
    let commercial = first.commerce().unwrap();
    assert_eq!(commercial.opening_balance().mantissa, 100_000);
    assert_eq!(commercial.closing_balance().mantissa, 75_000);
    assert_eq!(commercial.charges()[0].amount.mantissa, 20_000);
    assert_eq!(commercial.charges()[0].at, at(2029));
    assert!(
        matches!(commercial.carry(), CommercialCarryCharge::Paid { from, to, amount, .. }
        if *from == at(2029) && *to == at(2030) && amount.mantissa == 5_000)
    );
    assert_eq!(e.commerce().unwrap().pending_reservations().len(), 1);
    assert_eq!(first.growth().stands().len(), 2);
    assert!(first.actions().iter().all(|a| a.applied));
    let second = take(step(&mut e, &script, 2030, &[]).unwrap());
    assert_eq!(
        second.commerce().unwrap().opening_book(),
        commercial.closing_book()
    );
    assert_eq!(e.commerce().unwrap().balance().mantissa, 50_000);
    assert_eq!(e.controller_state().seen_cash, vec![75_000]);
    assert!(e.commerce().unwrap().pending_reservations().is_empty());
    assert_eq!(second.end(), Some(EndKind::ExternalTruncation));
}

#[test]
fn simultaneous_reservations_check_the_whole_batch_without_an_order_winner() {
    let f = Fixture::new();
    for reverse in [false, true] {
        let mut actions = vec![reserve(0, 60), reserve(1, 60)];
        if reverse {
            actions.reverse();
        }
        let script = Script {
            steps: vec![actions.clone()],
        };
        let mut e = env(&script, &f, book(&f, &actions, 100_000, 0, 0, 100));
        let before = e.checkpoint().unwrap().digest();
        let err = step(&mut e, &script, 2029, &[]).unwrap_err();
        assert_eq!(err.code(), Some(RefusalCode(606)));
        assert!(err.actions.iter().all(|a| !a.applied
            && a.refusal == Some(RefusalCode(606))
            && a.checks[4].verdict == CheckVerdict::Fail));
        unchanged(&e, before);
    }
}

#[test]
fn opening_commitments_and_prior_year_reservations_consume_the_same_capacity() {
    let f = Fixture::new();
    let a = reserve(0, 40);
    let script = Script {
        steps: vec![vec![a.clone()], vec![a.clone()]],
    };
    let mut spec = book(&f, &[a], 100_000, 0, 0, 100);
    spec.opening_reservations.push(OpeningReservation {
        id: id(80),
        capacity: id(44),
        volume: exact(&f, 30),
        source: proof(81),
        available_at: at(2029),
    });
    let mut e = env(&script, &f, spec);
    step(&mut e, &script, 2029, &[]).unwrap();
    assert_eq!(e.commerce().unwrap().pending_reservations().len(), 2);
    let before = e.checkpoint().unwrap().digest();
    assert_eq!(
        step(&mut e, &script, 2030, &[]).unwrap_err().code(),
        Some(RefusalCode(606))
    );
    unchanged(&e, before);
}

#[test]
fn insufficient_cash_including_closing_carry_refuses_every_action_atomically() {
    let f = Fixture::new();
    let actions = vec![reserve(0, 20), reserve(1, 20)];
    let script = Script {
        steps: vec![actions.clone()],
    };
    let mut e = env(&script, &f, book(&f, &actions, 44_999, 20_000, 5_000, 100));
    let before = e.checkpoint().unwrap().digest();
    let err = step(&mut e, &script, 2029, &[]).unwrap_err();
    assert_eq!(err.code(), Some(RefusalCode(606)));
    assert!(
        err.actions
            .iter()
            .all(|a| a.checks[5].verdict == CheckVerdict::Fail && !a.applied)
    );
    unchanged(&e, before);
}

#[test]
fn even_a_hold_must_fund_its_explicit_interval_carry() {
    let f = Fixture::new();
    let script = Script {
        steps: vec![vec![]],
    };
    let mut e = env(&script, &f, book(&f, &[], 4_999, 0, 5_000, 100));
    let before = e.checkpoint().unwrap().digest();
    assert_eq!(
        step(&mut e, &script, 2029, &[]).unwrap_err().code(),
        Some(RefusalCode(606))
    );
    unchanged(&e, before);
}

#[test]
fn invoices_and_recognized_revenue_cannot_fund_current_decisions() {
    let f = Fixture::new();
    let actions = vec![reserve(0, 40)];
    let script = Script {
        steps: vec![actions.clone()],
    };
    let report = contract(&f, at(2029), at(2029), at(2029), None, true);
    assert_eq!(report.totals().recognized.mantissa, 100_000);
    assert!(report.receipts().is_empty());
    let mut e = env(&script, &f, book(&f, &actions, 0, 20_000, 0, 100));
    let before = e.checkpoint().unwrap().digest();
    assert_eq!(
        step(&mut e, &script, 2029, &[&report]).unwrap_err().code(),
        Some(RefusalCode(606))
    );
    unchanged(&e, before);
}

#[test]
fn actual_payment_funds_costs_and_extended_replay_never_credits_it_twice() {
    let f = Fixture::new();
    let actions = vec![reserve(0, 40)];
    let script = Script {
        steps: vec![actions.clone(), actions.clone()],
    };
    let first_report = contract(&f, at(2029), at(2029), at(2029), Some(100_000), false);
    let later_report = contract(&f, at(2029), at(2029), at(2030), Some(100_000), false);
    let mut e = env(&script, &f, book(&f, &actions, 0, 20_000, 5_000, 100));
    let first = take(step(&mut e, &script, 2029, &[&first_report]).unwrap());
    assert_eq!(first.commerce().unwrap().credits().len(), 1);
    assert_eq!(
        first.commerce().unwrap().credits()[0].receipt,
        first_report.receipts()[0]
    );
    let second = take(step(&mut e, &script, 2030, &[&later_report]).unwrap());
    assert!(second.commerce().unwrap().credits().is_empty());
    assert_eq!(e.commerce().unwrap().balance().mantissa, 50_000);
    assert_eq!(e.commerce().unwrap().credited_receipts().count(), 1);
}

#[test]
fn retained_cash_history_is_metered_without_new_cash_input() {
    let f = Fixture::new();
    let script = Script {
        steps: vec![vec![], vec![]],
    };
    let report = contract(&f, at(2029), at(2029), at(2029), Some(100_000), false);
    let mut funded = env(&script, &f, book(&f, &[], 0, 0, 0, 100));
    let mut empty = env(&script, &f, book(&f, &[], 0, 0, 0, 100));
    step(&mut funded, &script, 2029, &[&report]).unwrap();
    step(&mut empty, &script, 2029, &[]).unwrap();
    assert_eq!(funded.commerce().unwrap().credited_receipts().count(), 1);
    let before = funded.checkpoint().unwrap().digest();
    let table = survival();
    let mut control = ctl(2030);
    control.budget.solver_iters = 0;
    let advance = |env: &mut AnnualEnvironment<State>, control: &KernelCtl<'_>| {
        env.step_with_commerce(
            control,
            &script,
            annual(2030, &table),
            CommercialStepInput::default(),
            allow,
            terms,
            observe_commerce,
        )
    };
    advance(&mut empty, &control).unwrap();
    assert!(matches!(
        advance(&mut funded, &control).unwrap_err().failure,
        StepFailure::Stopped(KernelStop::BudgetExhausted { .. })
    ));
    unchanged(&funded, before);
    // One receipt, one watermark, and the immutable report whose declarations
    // and complete financial history funded the account must all be retained.
    control.budget.solver_iters =
        3 + report.inputs_p8().len() as u64 + report.p8_bytes().len() as u64;
    let receipt = take(advance(&mut funded, &control).unwrap());
    assert_eq!(receipt.remaining_budget().solver_iters, 0);
    assert!(receipt.commerce().unwrap().credits().is_empty());
    assert_eq!(funded.commerce().unwrap().credited_receipts().count(), 1);
    assert_eq!(funded.commerce().unwrap().balance().mantissa, 100_000);
}

#[test]
fn changed_or_omitted_old_payments_and_duplicate_contract_replays_refuse() {
    let f = Fixture::new();
    let a = reserve(0, 10);
    let script = Script {
        steps: vec![vec![a.clone()], vec![a.clone()]],
    };
    let old = contract(&f, at(2029), at(2029), at(2029), Some(80_000), false);
    let changed = contract(&f, at(2029), at(2029), at(2030), Some(90_000), false);
    let omitted = contract(&f, at(2029), at(2029), at(2030), None, false);
    for bad in [&changed, &omitted] {
        let mut e = env(
            &script,
            &f,
            book(&f, std::slice::from_ref(&a), 0, 10_000, 0, 100),
        );
        step(&mut e, &script, 2029, &[&old]).unwrap();
        let before = e.checkpoint().unwrap().digest();
        assert_eq!(
            step(&mut e, &script, 2030, &[bad]).unwrap_err().code(),
            Some(RefusalCode(612))
        );
        unchanged(&e, before);
    }
    let mut e = env(&script, &f, book(&f, &[a], 0, 10_000, 0, 100));
    let before = e.checkpoint().unwrap().digest();
    assert_eq!(
        step(&mut e, &script, 2029, &[&old, &old])
            .unwrap_err()
            .code(),
        Some(RefusalCode(612))
    );
    unchanged(&e, before);
}

#[test]
fn future_available_and_preopening_cash_cannot_be_borrowed() {
    let f = Fixture::new();
    let a = reserve(0, 10);
    let script = Script {
        steps: vec![vec![a.clone()]],
    };
    let before_opening = at(2029).checked_add_days(-1).unwrap();
    let future = contract(&f, at(2030), at(2029), at(2030), Some(100_000), false);
    let late_known = contract(&f, at(2029), at(2029), at(2030), Some(100_000), false);
    let prior = contract(
        &f,
        before_opening,
        before_opening,
        at(2029),
        Some(100_000),
        false,
    );
    for report in [&future, &late_known, &prior] {
        let mut e = env(
            &script,
            &f,
            book(&f, std::slice::from_ref(&a), 0, 10_000, 0, 100),
        );
        let before = e.checkpoint().unwrap().digest();
        assert_eq!(
            step(&mut e, &script, 2029, &[report]).unwrap_err().code(),
            Some(RefusalCode(108))
        );
        unchanged(&e, before);
    }
}

#[test]
fn exact_quantity_coordinates_and_half_open_capacity_windows_are_enforced() {
    let f = Fixture::new();
    let mut other_unit = reserve(0, 40);
    if let TierAction::Reserve { volume, .. } = &mut other_unit.action {
        volume.unit = MeasUnit(2);
    }
    let script = Script {
        steps: vec![vec![other_unit.clone()]],
    };
    let mut e = env(&script, &f, book(&f, &[other_unit], 100_000, 0, 0, 100));
    assert_eq!(
        step(&mut e, &script, 2029, &[]).unwrap_err().code(),
        Some(RefusalCode(109))
    );

    let a = reserve(0, 40);
    let script = Script {
        steps: vec![vec![a.clone()], vec![a.clone()]],
    };
    let mut spec = book(&f, &[a], 100_000, 0, 0, 100);
    spec.capacities[0].window = interval(2029, 2030);
    let mut e = env(&script, &f, spec);
    step(&mut e, &script, 2029, &[]).unwrap();
    assert!(e.commerce().unwrap().pending_reservations().is_empty());
    let before = e.checkpoint().unwrap().digest();
    assert_eq!(
        step(&mut e, &script, 2030, &[]).unwrap_err().code(),
        Some(RefusalCode(607))
    );
    unchanged(&e, before);
}

#[test]
fn adjacent_capacity_windows_cannot_reinterpret_one_reservation_coordinate() {
    let f = Fixture::new();
    let a = reserve(0, 40);
    let script = Script {
        steps: vec![vec![a.clone()], vec![a.clone()]],
    };
    let mut spec = book(&f, &[a], 100_000, 0, 0, 100);
    spec.capacities[0].window = interval(2029, 2030);
    let mut next = spec.capacities[0].clone();
    next.id = id(46);
    next.window = interval(2030, 2031);
    spec.capacities.push(next);
    let mut consistent = env(&script, &f, spec.clone());
    step(&mut consistent, &script, 2029, &[]).unwrap();
    step(&mut consistent, &script, 2030, &[]).unwrap();

    for (unit, basis, code) in [
        (MeasUnit(1), MassOvenDry::tags(), 105),
        (MeasUnit(4), MassGreen::tags(), 109),
    ] {
        let mut changed = spec.clone();
        changed.capacities[1].capacity = f
            .quantities
            .bind_exact(ExactQty::new(100, 0, unit), basis)
            .unwrap();
        let error = environment(&script, EnvMode::Discovery, 2031, false)
            .with_commerce(changed, &f.bases, &f.currencies, &f.quantities)
            .unwrap_err();
        assert_eq!(error.code(), RefusalCode(code));
    }
}

#[test]
fn exact_decimal_scales_sum_without_rounding_and_input_order_is_invariant() {
    let f = Fixture::new();
    let a = reserve(0, 50);
    let mut b = reserve(1, 50);
    if let TierAction::Reserve { volume, .. } = &mut b.action {
        volume.mantissa = 500;
        volume.scale = 1;
    }
    let mut answers = Vec::new();
    for actions in [vec![a.clone(), b.clone()], vec![b.clone(), a.clone()]] {
        let script = Script {
            steps: vec![actions.clone()],
        };
        let mut e = env(&script, &f, book(&f, &actions, 100_000, 0, 0, 100));
        let receipt = take(step(&mut e, &script, 2029, &[]).unwrap());
        answers.push((receipt.digest(), e.commerce().unwrap().digest()));
        let total = e
            .commerce()
            .unwrap()
            .pending_reservations()
            .iter()
            .fold(exact(&f, 0), |q, r| q.checked_add(&r.volume).unwrap());
        assert!(total.eq_value(&exact(&f, 100)).unwrap());
    }
    assert_eq!(answers[0], answers[1]);
}

#[test]
fn missing_and_expired_explicit_action_costs_fail_closed() {
    let f = Fixture::new();
    let a = reserve(0, 10);
    let script = Script {
        steps: vec![vec![a.clone()], vec![a.clone()]],
    };
    let mut missing = book(&f, std::slice::from_ref(&a), 100_000, 0, 0, 100);
    missing.action_costs.clear();
    let mut e = env(&script, &f, missing);
    assert_eq!(
        step(&mut e, &script, 2029, &[]).unwrap_err().code(),
        Some(RefusalCode(607))
    );
    let mut expired = book(&f, &[a], 100_000, 0, 0, 100);
    expired.action_costs[0].window = interval(2029, 2030);
    let mut e = env(&script, &f, expired);
    step(&mut e, &script, 2029, &[]).unwrap();
    assert_eq!(
        step(&mut e, &script, 2030, &[]).unwrap_err().code(),
        Some(RefusalCode(607))
    );
}

#[test]
fn checkpoint_restore_preserves_cash_receipt_history_capacity_and_trace() {
    let f = Fixture::new();
    let a = reserve(0, 40);
    let script = Script {
        steps: vec![vec![a.clone()], vec![a.clone()]],
    };
    let old = contract(&f, at(2029), at(2029), at(2029), Some(100_000), false);
    let later = contract(&f, at(2029), at(2029), at(2030), Some(100_000), false);
    let mut e = env(&script, &f, book(&f, &[a], 0, 20_000, 0, 100));
    step(&mut e, &script, 2029, &[&old]).unwrap();
    let checkpoint = e.checkpoint().unwrap();
    let expected = take(step(&mut e, &script, 2030, &[&later]).unwrap());
    let digest = e.commerce().unwrap().digest();
    e.restore(&script, &checkpoint).unwrap();
    assert_eq!(e.commerce().unwrap().balance().mantissa, 80_000);
    assert_eq!(e.commerce().unwrap().pending_reservations().len(), 1);
    let replay = take(step(&mut e, &script, 2030, &[&later]).unwrap());
    assert_eq!(expected.digest(), replay.digest());
    assert_eq!(e.commerce().unwrap().digest(), digest);
    assert_eq!(e.commerce().unwrap().balance().mantissa, 60_000);
}

#[test]
fn attached_books_cannot_be_refilled_or_bypassed_by_legacy_steps() {
    let f = Fixture::new();
    let a = reserve(0, 10);
    let script = Script {
        steps: vec![vec![a.clone()]],
    };
    let spec = book(&f, &[a], 100_000, 10_000, 0, 100);
    let mut e = env(&script, &f, spec.clone());
    assert_eq!(
        e.clone()
            .with_commerce(spec.clone(), &f.bases, &f.currencies, &f.quantities)
            .unwrap_err()
            .code(),
        RefusalCode(612)
    );
    let before = e.checkpoint().unwrap().digest();
    let table = survival();
    assert_eq!(
        e.step(
            &ctl(2029),
            &script,
            annual(2029, &table),
            allow,
            terms,
            observe
        )
        .unwrap_err()
        .code(),
        Some(RefusalCode(607))
    );
    unchanged(&e, before);
    step(&mut e, &script, 2029, &[]).unwrap();
    assert_eq!(
        e.with_commerce(spec, &f.bases, &f.currencies, &f.quantities)
            .unwrap_err()
            .code(),
        RefusalCode(612)
    );
}

#[test]
fn observation_failure_rolls_back_credited_cash_reservations_and_controller_state() {
    let f = Fixture::new();
    let a = reserve(0, 40);
    let script = Script {
        steps: vec![vec![a.clone()]],
    };
    let report = contract(&f, at(2029), at(2029), at(2029), Some(100_000), false);
    let mut e = env(&script, &f, book(&f, &[a], 0, 20_000, 0, 100));
    let before = e.checkpoint().unwrap().digest();
    let table = survival();
    let saw_staged_cash = Cell::new(false);
    let err = e
        .step_with_commerce(
            &ctl(2029),
            &script,
            annual(2029, &table),
            CommercialStepInput {
                cash_reports: &[&report],
            },
            allow,
            terms,
            |_, _, _, book| {
                saw_staged_cash.set(
                    book.balance().mantissa == 80_000 && book.pending_reservations().len() == 1,
                );
                Err(ControllerFailure {
                    code: RefusalCode(108),
                    field: "test.observation",
                    detail: "missing observation evidence",
                })
            },
        )
        .unwrap_err();
    assert!(saw_staged_cash.get());
    assert!(matches!(err.failure, StepFailure::Observation(_)));
    unchanged(&e, before);
}

struct Trip {
    at: usize,
    polls: Cell<usize>,
}
impl CancelProbe for Trip {
    fn requested(&self) -> bool {
        let p = self.polls.get() + 1;
        self.polls.set(p);
        p >= self.at
    }
}
#[test]
fn cancellation_including_final_publication_never_spends_or_reserves() {
    let f = Fixture::new();
    let a = reserve(0, 40);
    let script = Script {
        steps: vec![vec![a.clone()]],
    };
    let spec = book(&f, &[a], 100_000, 20_000, 5_000, 100);
    let probe = Trip {
        at: usize::MAX,
        polls: Cell::new(0),
    };
    let table = survival();
    let mut control = ctl(2029);
    control.cancel = &probe;
    let mut successful = env(&script, &f, spec.clone());
    successful
        .step_with_commerce(
            &control,
            &script,
            annual(2029, &table),
            CommercialStepInput::default(),
            allow,
            terms,
            observe_commerce,
        )
        .unwrap();
    for poll in [1, probe.polls.get() / 2, probe.polls.get()] {
        let trip = Trip {
            at: poll,
            polls: Cell::new(0),
        };
        let mut control = ctl(2029);
        control.cancel = &trip;
        let mut e = env(&script, &f, spec.clone());
        let before = e.checkpoint().unwrap().digest();
        let err = e
            .step_with_commerce(
                &control,
                &script,
                annual(2029, &table),
                CommercialStepInput::default(),
                allow,
                terms,
                observe_commerce,
            )
            .unwrap_err();
        assert!(err.actions.iter().all(|a| !a.applied));
        unchanged(&e, before);
    }
}

#[test]
fn independent_authority_failure_and_logical_budget_exhaustion_remain_atomic() {
    let f = Fixture::new();
    let a = reserve(0, 40);
    let script = Script {
        steps: vec![vec![a.clone()]],
    };
    let spec = book(&f, &[a], 100_000, 20_000, 0, 100);
    let table = survival();
    let mut e = env(&script, &f, spec.clone());
    let before = e.checkpoint().unwrap().digest();
    let err = e
        .step_with_commerce(
            &ctl(2029),
            &script,
            annual(2029, &table),
            CommercialStepInput::default(),
            |frame, action| {
                let mut checks = allow(frame, action);
                checks[6].verdict = CheckVerdict::Fail;
                checks
            },
            terms,
            observe_commerce,
        )
        .unwrap_err();
    assert_eq!(err.code(), Some(RefusalCode(305)));
    unchanged(&e, before);
    let mut control = ctl(2029);
    control.budget.solver_iters = 0;
    let err = e
        .step_with_commerce(
            &control,
            &script,
            annual(2029, &table),
            CommercialStepInput::default(),
            allow,
            terms,
            observe_commerce,
        )
        .unwrap_err();
    assert!(matches!(err.failure, StepFailure::Stopped(_)));
    unchanged(&e, before);
}

fn rules<S: Clone>(env: &AnnualEnvironment<S>, retention: u16) -> CheckedHarvestRequirements {
    CheckedHarvestRequirements::freeze(
        HarvestRequirementSpec {
            source: id(90),
            available_at: at(2029),
            green_up_years: 0,
            annual_clearcut_limit: 2,
            adjacency: Some(vec![]),
            opening_history: None,
            stands: env
                .stands()
                .iter()
                .map(|s| StandRequirement {
                    stand: s.list.stand.clone(),
                    minimum_residual_ba_permille: Some(retention),
                    reforestation: ReforestationRule::NotRequired,
                })
                .collect(),
        },
        env,
    )
    .unwrap()
}
#[test]
fn harvest_requirements_and_commercial_effects_share_one_atomic_transition() {
    let f = Fixture::new();
    let actions = vec![
        reserve(0, 40),
        ProposedAction {
            tier: DecisionTier::Stand,
            ordinal: 0,
            action: TierAction::Stand {
                stand: key("north").stand,
                action: Action::Thin {
                    kind: ThinKind::FromBelow,
                    target: ThinTarget::ResidualTpa(20),
                    window: AgeWindow {
                        min_y: 20,
                        max_y: 50,
                    },
                },
            },
        },
    ];
    let script = Script {
        steps: vec![actions.clone()],
    };
    let spec = book(&f, &actions, 100_000, 10_000, 0, 100);
    let table = survival();
    let mut e = env(&script, &f, spec.clone());
    let restricted = rules(&e, 500);
    let before = e.checkpoint().unwrap().digest();
    let error = e
        .step_with_requirements_and_commerce(
            &ctl(2029),
            &script,
            annual(2029, &table),
            RequirementContext {
                rules: &restricted,
                history: &[],
                exact_work_limit: DEFAULT_WORK_LIMIT,
            },
            CommercialStepInput::default(),
            allow,
            terms,
            observe_commerce,
        )
        .unwrap_err();
    assert_eq!(error.step.code(), Some(RefusalCode(606)));
    unchanged(&e, before);

    let permitted = rules(&e, 0);
    let result = e
        .step_with_requirements_and_commerce(
            &ctl(2029),
            &script,
            annual(2029, &table),
            RequirementContext {
                rules: &permitted,
                history: &[],
                exact_work_limit: DEFAULT_WORK_LIMIT,
            },
            CommercialStepInput::default(),
            allow,
            terms,
            observe_commerce,
        )
        .unwrap();
    let GuardedTransition::Advanced(receipt) = result else {
        panic!("advance expected")
    };
    assert_eq!(receipt.step().commerce().unwrap().charges().len(), 2);
    assert_eq!(e.commerce().unwrap().balance().mantissa, 80_000);
    assert!(
        permitted
            .audit(&ctl(2030), &e, &[&receipt])
            .unwrap()
            .is_compliant()
    );
}

fn feedback_thin(name: &str, residual: u16) -> ProposedAction {
    ProposedAction {
        tier: DecisionTier::Stand,
        ordinal: 0,
        action: TierAction::Stand {
            stand: key(name).stand,
            action: Action::Thin {
                kind: ThinKind::FromBelow,
                target: ThinTarget::ResidualTpa(residual),
                window: AgeWindow {
                    min_y: 0,
                    max_y: 100,
                },
            },
        },
    }
}
struct PhysicalFeedback;
impl Controller for PhysicalFeedback {
    type State = (u32, bool);
    fn identity(&self) -> fforest_core::ids::Digest32 {
        id(130)
    }
    fn bind(&self) -> Self::State {
        (0, false)
    }
    fn state_digest(
        &self,
        state: &Self::State,
    ) -> Result<fforest_core::ids::Digest32, ControllerFailure> {
        let mut bytes = state.0.to_le_bytes().to_vec();
        bytes.push(u8::from(state.1));
        Ok(fforest_core::ids::Digest32::derive(
            "observed-commercial-policy-state",
            &bytes,
        ))
    }
    fn validate_frame(&self, _: &ActorFrame) -> Result<(), ControllerFailure> {
        Ok(())
    }
    fn decide(
        &self,
        state: &mut Self::State,
        frame: &ActorFrame,
        _: &[DecisionTier],
    ) -> Result<ControllerDecision, ControllerFailure> {
        let ready = frame.observations.iter().any(|observation| {
            observation.channel.0 == "can_treat_south"
                && observation.value == Some(Scalar::Bool(true))
        });
        let actions = if state.0 == 0 {
            vec![feedback_thin("north", 80)]
        } else if ready {
            vec![feedback_thin("south", 20)]
        } else {
            vec![]
        };
        state.0 += 1;
        state.1 = ready;
        Ok(ControllerDecision {
            source: id(131),
            actions,
        })
    }
}
fn physical_resources<S: Clone>(
    env: AnnualEnvironment<S>,
    fixture: &Fixture,
    capacity: i64,
) -> AnnualEnvironment<S> {
    use fforest_core::{
        ids::MethodEditionId,
        units::{MeasurandId, MeasuredQty, QuantityKind},
    };
    use fforest_gym::env::harvest_resources::*;
    let stand_areas = [("north", 2), ("south", 3)]
        .into_iter()
        .map(|(name, acres)| HarvestStandArea {
            stand: key(name).stand,
            acres: MeasuredQty::from_ratio(
                Ratio::new(acres, 1).unwrap(),
                MeasUnit(9),
                MeasurandId::new(
                    QuantityKind::Area,
                    MethodEditionId::new("feedback-area-v1").unwrap(),
                    Default::default(),
                )
                .unwrap(),
                &fixture.quantities,
            )
            .unwrap(),
        })
        .collect();
    env.with_harvest_resources(
        HarvestResourceSpec {
            source: id(132),
            available_at: at(2029),
            stand_areas,
            resources: vec![HarvestResource {
                id: id(133),
                kind: HarvestResourceKind::Capacity,
                metric: HarvestMetric::TreatedStandArea,
                stands: vec![key("north").stand, key("south").stand],
                windows: vec![HarvestResourceWindow {
                    id: id(134),
                    window: interval(2029, 2031),
                    limit: Ratio::new(capacity, 1).unwrap(),
                    opening_used: None,
                }],
            }],
        },
        &fixture.quantities,
        DEFAULT_WORK_LIMIT,
    )
    .unwrap()
}
fn feedback_env(fixture: &Fixture, capacity: i64) -> AnnualEnvironment<(u32, bool)> {
    let priced = [feedback_thin("north", 80), feedback_thin("south", 20)];
    let env = environment(&PhysicalFeedback, EnvMode::Discovery, 2031, false)
        .with_commerce(
            book(fixture, &priced, 100, 40, 5, 1000),
            &fixture.bases,
            &fixture.currencies,
            &fixture.quantities,
        )
        .unwrap();
    physical_resources(env, fixture, capacity)
}
fn feedback_frame(state: ObservationState<'_>) -> Result<ActorFrame, ControllerFailure> {
    use fforest_core::money::wide::{WideFrac, WorkBudget};
    let physical = state.harvest_resources().unwrap();
    let commerce = state.commerce().unwrap();
    assert_eq!(physical.at(), state.boundary().at);
    assert_eq!(commerce.at(), state.boundary().at);
    assert!(
        state
            .clock()
            .entries()
            .iter()
            .all(|entry| entry.context.from == state.boundary().at)
    );
    let current = physical.current_window(id(133));
    let remaining = current.map(|window| {
        physical
            .remaining(window.id, DEFAULT_WORK_LIMIT)
            .unwrap()
            .unwrap()
    });
    let allowed = remaining.is_some_and(|remaining| {
        !remaining
            .cmp(&WideFrac::integer(3), &mut WorkBudget::default())
            .unwrap()
            .is_lt()
    }) && commerce.balance().mantissa >= 45;
    let mut frame = observe_commerce(state.slab(), state.clock(), state.stands(), commerce)?;
    frame.observations.push(ActorObservation {
        channel: ChannelId("can_treat_south".into()),
        claim: frame.observations[0].claim.clone(),
        available_at: frame.at,
        value: Some(Scalar::Bool(allowed)),
    });
    Ok(frame)
}

#[test]
fn observed_resources_and_cash_drive_next_year_under_complete_harvest_requirements() {
    use fforest_core::money::wide::WideFrac;
    let fixture = Fixture::new();
    for (capacity, next_cut, closing_cash) in [(2, false, 50), (5, true, 10)] {
        let mut env = feedback_env(&fixture, capacity);
        let frozen = rules(&env, 0);
        let opening = env.observation_state();
        assert_eq!(opening.boundary(), boundary(2029));
        assert_eq!(
            opening
                .harvest_resources()
                .unwrap()
                .remaining(id(134), DEFAULT_WORK_LIMIT)
                .unwrap(),
            Some(WideFrac::integer(capacity.into()))
        );
        assert_eq!(opening.commerce().unwrap().balance().mantissa, 100);
        let table = survival();
        let first = env
            .step_with_requirements_observed(
                &ctl(2029),
                &PhysicalFeedback,
                request(2029, &table),
                RequirementContext {
                    rules: &frozen,
                    history: &[],
                    exact_work_limit: DEFAULT_WORK_LIMIT,
                },
                Some(CommercialStepInput::default()),
                allow,
                terms,
                feedback_frame,
            )
            .unwrap();
        let GuardedTransition::Advanced(first) = first else {
            panic!("advance expected")
        };
        assert_eq!(first.step().commerce().unwrap().charges().len(), 1);
        assert_eq!(env.commerce().unwrap().balance().mantissa, 55);
        assert_eq!(
            env.harvest_resources().unwrap().used(id(134)),
            Some(&WideFrac::integer(2))
        );
        let second = env
            .step_with_requirements_observed(
                &ctl(2030),
                &PhysicalFeedback,
                request(2030, &table),
                RequirementContext {
                    rules: &frozen,
                    history: &[&first],
                    exact_work_limit: DEFAULT_WORK_LIMIT,
                },
                Some(CommercialStepInput::default()),
                allow,
                terms,
                feedback_frame,
            )
            .unwrap();
        let GuardedTransition::Advanced(second) = second else {
            panic!("advance expected")
        };
        assert_eq!(second.step().actions().len(), usize::from(next_cut));
        assert_eq!(env.controller_state(), &(2, next_cut));
        assert_eq!(env.commerce().unwrap().balance().mantissa, closing_cash);
        assert_eq!(
            env.harvest_resources().unwrap().used(id(134)),
            Some(&WideFrac::integer(if next_cut { 5 } else { 2 }))
        );
        assert!(
            frozen
                .audit(&ctl(2031), &env, &[&first, &second])
                .unwrap()
                .is_compliant()
        );
    }
}

#[test]
fn observed_composition_refuses_missing_account_input_and_rolls_back_all_books() {
    use fforest_core::money::wide::WideFrac;
    let fixture = Fixture::new();
    let mut env = feedback_env(&fixture, 5);
    let frozen = rules(&env, 0);
    let before = env.checkpoint().unwrap().digest();
    let table = survival();
    let error = env
        .step_observed(
            &ctl(2029),
            &PhysicalFeedback,
            request(2029, &table),
            None,
            allow,
            terms,
            |_| panic!("attached commercial input was bypassed"),
        )
        .unwrap_err();
    assert_eq!(error.code(), Some(RefusalCode(607)));
    assert_eq!(env.checkpoint().unwrap().digest(), before);
    let visited = Cell::new(false);
    let error = env
        .step_with_requirements_observed(
            &ctl(2029),
            &PhysicalFeedback,
            request(2029, &table),
            RequirementContext {
                rules: &frozen,
                history: &[],
                exact_work_limit: DEFAULT_WORK_LIMIT,
            },
            Some(CommercialStepInput::default()),
            allow,
            terms,
            |state| {
                visited.set(true);
                assert_eq!(
                    state.harvest_resources().unwrap().used(id(134)),
                    Some(&WideFrac::integer(2))
                );
                assert_eq!(state.commerce().unwrap().balance().mantissa, 55);
                feedback_frame(state)?;
                Err(ControllerFailure {
                    code: RefusalCode(607),
                    field: "feedback",
                    detail: "supplied closing observation unavailable",
                })
            },
        )
        .unwrap_err();
    assert!(visited.get());
    assert!(error.requirements.is_some());
    assert!(error.step.actions.iter().all(|action| !action.applied));
    assert_eq!(env.checkpoint().unwrap().digest(), before);
    assert_eq!(env.controller_state(), &(0, false));
    assert_eq!(
        env.harvest_resources().unwrap().used(id(134)),
        Some(&WideFrac::integer(0))
    );
    assert_eq!(env.commerce().unwrap().balance().mantissa, 100);
}

#[test]
fn legacy_and_composable_observers_preserve_identical_canonical_transitions() {
    let fixture = Fixture::new();
    let action = feedback_thin("north", 80);
    let script = Script {
        steps: vec![vec![action.clone()]],
    };
    let legacy = env(
        &script,
        &fixture,
        book(&fixture, &[action], 100, 40, 5, 1000),
    );
    let mut legacy = physical_resources(legacy, &fixture, 5);
    let mut modern = legacy.clone();
    let mut old_guarded = legacy.clone();
    let mut new_guarded = legacy.clone();
    let table = survival();
    let old = take(
        legacy
            .step_with_commerce(
                &ctl(2029),
                &script,
                request(2029, &table),
                CommercialStepInput::default(),
                allow,
                terms,
                observe_commerce,
            )
            .unwrap(),
    );
    let new = take(
        modern
            .step_observed(
                &ctl(2029),
                &script,
                request(2029, &table),
                Some(CommercialStepInput::default()),
                allow,
                terms,
                |state| {
                    observe_commerce(
                        state.slab(),
                        state.clock(),
                        state.stands(),
                        state.commerce().unwrap(),
                    )
                },
            )
            .unwrap(),
    );
    assert_eq!(old.supplied_bytes(), new.supplied_bytes());
    assert_eq!(
        legacy.checkpoint().unwrap().digest(),
        modern.checkpoint().unwrap().digest()
    );
    let frozen = rules(&old_guarded, 0);
    let requirement = || RequirementContext {
        rules: &frozen,
        history: &[],
        exact_work_limit: DEFAULT_WORK_LIMIT,
    };
    let old = old_guarded
        .step_with_requirements_and_commerce(
            &ctl(2029),
            &script,
            request(2029, &table),
            requirement(),
            CommercialStepInput::default(),
            allow,
            terms,
            observe_commerce,
        )
        .unwrap();
    let new = new_guarded
        .step_with_requirements_observed(
            &ctl(2029),
            &script,
            request(2029, &table),
            requirement(),
            Some(CommercialStepInput::default()),
            allow,
            terms,
            |state| {
                observe_commerce(
                    state.slab(),
                    state.clock(),
                    state.stands(),
                    state.commerce().unwrap(),
                )
            },
        )
        .unwrap();
    let (GuardedTransition::Advanced(old), GuardedTransition::Advanced(new)) = (old, new) else {
        panic!("advance expected")
    };
    assert_eq!(old.step().supplied_bytes(), new.step().supplied_bytes());
    assert_eq!(old.requirements().findings(), new.requirements().findings());
    assert_eq!(
        old_guarded.checkpoint().unwrap().digest(),
        new_guarded.checkpoint().unwrap().digest()
    );
}
