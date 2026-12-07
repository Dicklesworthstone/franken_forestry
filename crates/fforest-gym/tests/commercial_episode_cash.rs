#[path = "../examples/episode_cash/fixture.rs"]
mod fixture;

use fforest_core::{
    ids::{Digest32, EvidenceRef, MarketNodeId},
    kernelctl::KernelCtl,
    money::wide::DEFAULT_WORK_LIMIT,
    refusal::RefusalCode,
    time::TimeInterval,
    units::{Basis, EvidenceClass, ExactQty, MassGreen, MeasUnit, ProductClass, Ratio},
};
use fforest_growth::{
    cycle::{CycleClock, DatedStepContext},
    state::{PackedOrigin, TreeOrigin, WorldTreeSlab},
};
use fforest_gym::{
    env::{commerce::*, *},
    policy::PolicyState,
    score::{continuation::*, episode::*, terminal::*},
    wire::*,
};
use fforest_market::{contracts::*, value::dcf::CarryTreatment};
use fixture::{Run, at, control, day, evidence, forest, id};

#[derive(Clone)]
struct ReservePolicy;
impl Controller for ReservePolicy {
    type State = u32;
    fn identity(&self) -> Digest32 {
        id(121)
    }
    fn bind(&self) -> Self::State {
        0
    }
    fn state_digest(&self, state: &Self::State) -> Result<Digest32, ControllerFailure> {
        Ok(Digest32::derive("FMT-POLICY-1", &state.to_le_bytes()))
    }
    fn validate_frame(&self, frame: &ActorFrame) -> Result<(), ControllerFailure> {
        if frame.observations.iter().any(|o| o.available_at > frame.at) {
            return Err(ControllerFailure {
                code: RefusalCode(108),
                field: "commercial_fixture.frame",
                detail: "future observation",
            });
        }
        Ok(())
    }
    fn decide(
        &self,
        state: &mut Self::State,
        _: &ActorFrame,
        _: &[DecisionTier],
    ) -> Result<ControllerDecision, ControllerFailure> {
        *state += 1;
        Ok(ControllerDecision {
            source: id(122),
            actions: vec![ProposedAction {
                tier: DecisionTier::Stand,
                ordinal: 0,
                action: reserve(),
            }],
        })
    }
}

fn reserve() -> TierAction {
    TierAction::Reserve {
        node: MarketNodeId::new("commercial-score-mill").unwrap(),
        product: ProductClass::Sawlog,
        volume: ExactQty::new(30, 0, MeasUnit(4)),
    }
}

fn fresh<C: Controller>(base: &Run, controller: &C) -> AnnualEnvironment<C::State> {
    let context = base.steps[0].growth().stands()[0].opening().context.clone();
    let mut tree = fixture::market::tree(1, 100.0);
    tree.origin = PackedOrigin::new(TreeOrigin::Planted, 100).unwrap();
    let slab = WorldTreeSlab::new(vec![(context.list.clone(), vec![tree])]).unwrap();
    let clock = CycleClock::new(
        &slab,
        vec![DatedStepContext {
            context: context.clone(),
            on: forest::date(2029),
        }],
    )
    .unwrap();
    AnnualEnvironment::new(
        controller,
        slab,
        clock,
        forest::frame(2029, 30),
        EnvironmentSpec {
            source: id(42),
            mode: EnvMode::Discovery,
            horizon: forest::boundary(2031),
            stands: vec![StandSetup {
                list: context.list,
                rotation_age_y: 30,
                site_prep: SitePrepKind::None,
                retention_permille: 0,
                thin_waste: WastePolicy::LeaveOnSite,
                plant_by: Some(PlantByRule {
                    within_days: 366,
                    source: id(43),
                }),
            }],
            limits: EnvLimits::default(),
        },
    )
    .unwrap()
}

fn step_control(year: i32) -> KernelCtl<'static> {
    let mut ctl = forest::control(year, 1);
    ctl.budget.solver_iters = 100_000;
    ctl
}

fn carry(base: &Run) -> CommercialCarry {
    CommercialCarry::Included(
        base.carry
            .iter()
            .map(|c| CommercialCarryCost {
                from: c.from,
                to: c.to,
                amount: c.amount.clone(),
                source: c.source.clone(),
                available_at: c.available_at,
            })
            .collect(),
    )
}

fn reserve_run(capacity_end: i32) -> (Run, AnnualEnvironment<u32>, Vec<StepReceipt>) {
    let base = Run::new(false, false, 61, Ratio::ZERO);
    let policy = ReservePolicy;
    let window = TimeInterval::new(at(2029), at(capacity_end)).unwrap();
    let book = CommercialBookSpec {
        source: evidence(123),
        available_at: at(2029),
        opening_cash: base.market.money(100_000),
        action_costs: vec![CommercialActionCost {
            action: reserve(),
            window,
            amount: base.market.money(1_000),
            source: evidence(124),
            available_at: at(2029),
        }],
        carry: carry(&base),
        capacities: vec![CapacityWindow {
            id: id(125),
            node: MarketNodeId::new("commercial-score-mill").unwrap(),
            product: ProductClass::Sawlog,
            window,
            capacity: base
                .market
                .units
                .bind_exact(ExactQty::new(100, 0, MeasUnit(4)), MassGreen::tags())
                .unwrap(),
            source: evidence(126),
            available_at: at(2029),
        }],
        opening_reservations: vec![],
    };
    let mut environment = fresh(&base, &policy)
        .with_commerce(
            book,
            &base.market.bases,
            &base.market.currencies,
            &base.market.units,
        )
        .unwrap();
    let table = forest::survival();
    let mut steps = Vec::new();
    for year in [2029, 2030] {
        let transition = environment
            .step_with_commerce(
                &step_control(year),
                &policy,
                forest::request(year, &table),
                CommercialStepInput { cash_reports: &[] },
                forest::allow,
                forest::terms,
                |slab, clock, stands, _| forest::observe(slab, clock, stands),
            )
            .unwrap();
        let Transition::Advanced(step) = transition else {
            panic!("annual step")
        };
        steps.push(step);
    }
    (base, environment, steps)
}

fn with_request<S: Clone, T>(
    base: &Run,
    environment: &AnnualEnvironment<S>,
    steps: &[StepReceipt],
    run: impl FnOnce(&OperatingCashRequest<'_, S>) -> T,
) -> T {
    let refs: Vec<_> = steps.iter().collect();
    let recorded = recorded_commercial_costs(&control(), &refs).unwrap();
    let harvests: Vec<_> = base
        .harvests
        .iter()
        .zip(&base.ingresses)
        .map(|(bucking, ingress)| EpisodeHarvest { bucking, ingress })
        .collect();
    let contracts: Vec<_> = base
        .invoicing
        .iter()
        .zip(&base.cash)
        .map(|(invoicing, cash)| EpisodeContract { invoicing, cash })
        .collect();
    run(&OperatingCashRequest {
        environment,
        steps: &refs,
        harvests: &harvests,
        custody: &base.custody,
        contracts: &contracts,
        action_expenses: recorded.action_expenses(),
        carry: recorded.carry(),
        endpoint: &base.endpoint,
        report_at: at(2031),
    })
}

fn evaluate<S: Clone>(
    base: &Run,
    request: &OperatingCashRequest<'_, S>,
) -> Result<OperatingCashReport, EpisodeCashError> {
    evaluate_operating_cash(
        &control(),
        request,
        &base.market.bases,
        &base.market.currencies,
        &base.market.units,
        DEFAULT_WORK_LIMIT,
    )
}

fn frozen(base: &Run) -> FrozenEpisodeValuation {
    let context = base.steps[0].growth().stands()[0].opening().context.clone();
    let mut ctl = control();
    ctl.now = at(2029);
    let spec = ContinuationSpec {
        header: ContinuationHeader {
            source: evidence(127),
            context: stand_continuation_context(&context, &[131]).unwrap(),
            known_at: at(2029),
            rate: base.endpoint.rate.clone(),
            unit: base.endpoint.basis.unit.clone(),
            scale: 2,
            basis: base.endpoint.basis.money,
            carry: CarryTreatment::Included,
        },
        axes: vec![ContinuationAxis {
            kind: AxisKind::TreesPerAcre,
            knots: vec![Ratio::ZERO, Ratio::new(500, 1).unwrap()],
            direction: AxisDirection::Increasing,
        }],
        corners: vec![base.market.money(500_000); 2],
        corner_kind: CornerKind::Exact,
        separable: true,
    };
    let error = base.market.money(0);
    let review = ReviewedContinuationError {
        statement: spec.error_statement(&error).unwrap(),
        artifact: id(128),
        max_abs_error: error,
    };
    let table = FrozenContinuation::new(
        &ctl,
        spec,
        Some(review),
        &base.market.bases,
        &base.market.currencies,
        DEFAULT_WORK_LIMIT,
    )
    .unwrap();
    FrozenEpisodeValuation::new(
        &ctl,
        base.endpoint.clone(),
        CarryTreatment::Included,
        vec![StandContinuation {
            list: context.list.clone(),
            physical_context: context,
            supported_species: vec![131],
            rights: base.endpoint.rights.clone(),
            table,
            regeneration_cost: None,
        }],
        evidence(129),
        at(2029),
        &base.market.bases,
        &base.market.currencies,
    )
    .unwrap()
}

#[test]
fn committed_reservation_and_carry_costs_reconcile_with_operating_cash() {
    let (base, environment, steps) = reserve_run(2031);
    assert_eq!(environment.commerce().unwrap().balance().mantissa, 28_000);
    assert!(
        environment
            .commerce()
            .unwrap()
            .pending_reservations()
            .is_empty()
    );
    assert_eq!(
        steps[0].commerce().unwrap().charges()[0].amount.mantissa,
        1_000
    );
    with_request(&base, &environment, &steps, |request| {
        let report = evaluate(&base, request).unwrap();
        assert_eq!(report.operating_enclosure().lower.mantissa, -72_000);
        assert_eq!(report.operating_enclosure().upper.mantissa, -72_000);
        assert_eq!(report.cash().lines().len(), 4);
        let value = evaluate_episode_value(
            &control(),
            request,
            &frozen(&base),
            &base.market.bases,
            &base.market.currencies,
            &base.market.units,
            DEFAULT_WORK_LIMIT,
        )
        .unwrap();
        assert!(value.incomplete().is_empty());
        assert_eq!(value.total().unwrap().enclosure().lower.mantissa, 428_000);
    });
}

#[test]
fn scoring_cannot_discount_committed_action_costs_or_replace_their_evidence() {
    let (base, environment, steps) = reserve_run(2031);
    with_request(&base, &environment, &steps, |request| {
        for field in 0..4 {
            let mut costs = request.action_expenses.to_vec();
            match field {
                0 => costs[0].amount = base.market.money(0),
                1 => costs[0].at = at(2030),
                2 => costs[0].source = evidence(130),
                _ => costs[0].available_at = at(2030),
            }
            let changed = OperatingCashRequest {
                action_expenses: &costs,
                ..request.clone()
            };
            let error = evaluate(&base, &changed).unwrap_err();
            assert_eq!(error.code().0, 218, "changed field {field}");
        }
    });
}

#[test]
fn scoring_cannot_remove_or_reprice_paid_carry() {
    let (base, environment, steps) = reserve_run(2031);
    with_request(&base, &environment, &steps, |request| {
        let EpisodeCarry::Included(original) = request.carry else {
            panic!("paid carry")
        };
        let mut costs = original.to_vec();
        costs[1].amount = base.market.money(0);
        let changed = OperatingCashRequest {
            carry: EpisodeCarry::Included(&costs),
            ..request.clone()
        };
        assert_eq!(evaluate(&base, &changed).unwrap_err().code().0, 218);
        let source = evidence(131);
        let changed = OperatingCashRequest {
            carry: EpisodeCarry::Excluded {
                source: &source,
                available_at: at(2029),
            },
            ..request.clone()
        };
        assert_eq!(evaluate(&base, &changed).unwrap_err().code().0, 218);
    });
}

#[test]
fn unexpired_capacity_commitments_withhold_terminal_total() {
    let (base, environment, steps) = reserve_run(2032);
    assert_eq!(
        environment.commerce().unwrap().pending_reservations().len(),
        2
    );
    with_request(&base, &environment, &steps, |request| {
        let report = evaluate_episode_value(
            &control(),
            request,
            &frozen(&base),
            &base.market.bases,
            &base.market.currencies,
            &base.market.units,
            DEFAULT_WORK_LIMIT,
        )
        .unwrap();
        assert!(report.total().is_none());
        assert!(report.mark_pv().is_some());
        assert!(matches!(
            report.incomplete(),
            [IncompleteValue::PendingReservations { reservations: 2 }]
        ));
    });
}

fn intermediate_payment(base: &Run, amount: i128) -> CashReport {
    let mut events = base.invoice_events.clone();
    events.push(ContractEvent {
        id: id(58),
        source_id: id(59),
        at: day(61),
        available_at: day(61),
        evidence: ContractEvidence {
            source: EvidenceRef { digest: id(59) },
            class: EvidenceClass::Assumed,
        },
        action: ContractAction::Payment {
            invoice: id(56),
            principal: base.market.money(amount),
            holdback_release: base.market.money(0),
        },
    });
    replay_contract_cash(
        &CashReplayRequest {
            terms: base.terms.as_ref().unwrap(),
            events: &events,
            through: at(2030),
            as_of: at(2030),
        },
        &ContractContext {
            products: Some(&base.market.products),
            quantities: &base.market.units,
            money_bases: &base.market.bases,
            currency_units: &base.market.currencies,
        },
        DEFAULT_WORK_LIMIT,
    )
    .unwrap()
}

fn funded_run() -> (Run, AnnualEnvironment<PolicyState>, Vec<StepReceipt>) {
    let base = Run::new(true, true, 61, Ratio::ZERO);
    let mut action_costs: Vec<CommercialActionCost> = Vec::new();
    for step in &base.steps {
        for log in step.actions() {
            if matches!(log.proposed.action, TierAction::Abstain { .. }) {
                continue;
            }
            let cost = base
                .expenses
                .iter()
                .find(|c| {
                    c.action.step == step.digest()
                        && c.action.tier == log.proposed.tier
                        && c.action.ordinal == log.proposed.ordinal
                })
                .unwrap();
            if !action_costs.iter().any(|c| c.action == log.proposed.action) {
                action_costs.push(CommercialActionCost {
                    action: log.proposed.action.clone(),
                    window: TimeInterval::new(at(2029), at(2031)).unwrap(),
                    amount: cost.amount.clone(),
                    source: cost.source.clone(),
                    available_at: cost.available_at,
                });
            }
        }
    }
    let book = CommercialBookSpec {
        source: evidence(132),
        available_at: at(2029),
        opening_cash: base.market.money(735_000),
        action_costs,
        carry: carry(&base),
        capacities: vec![],
        opening_reservations: vec![],
    };
    let mut environment = fresh(&base, &base.policy)
        .with_commerce(
            book,
            &base.market.bases,
            &base.market.currencies,
            &base.market.units,
        )
        .unwrap();
    let paid = intermediate_payment(&base, 16_000_000);
    assert_eq!(paid.receipts(), base.cash[0].receipts());
    let table = forest::survival();
    let mut steps = Vec::new();
    for year in [2029, 2030] {
        let reports = if year == 2029 { vec![] } else { vec![&paid] };
        let transition = environment
            .step_with_commerce(
                &step_control(year),
                &base.policy,
                forest::request(year, &table),
                CommercialStepInput {
                    cash_reports: &reports,
                },
                forest::allow,
                forest::terms,
                |slab, clock, stands, _| forest::observe(slab, clock, stands),
            )
            .unwrap();
        let Transition::Advanced(step) = transition else {
            panic!("annual step")
        };
        steps.push(step);
    }
    (base, environment, steps)
}

#[test]
fn actual_settled_timber_payment_funds_later_work_and_scores_once() {
    let (base, environment, steps) = funded_run();
    assert_eq!(steps[0].commerce().unwrap().closing_balance().mantissa, 0);
    assert!(steps[0].commerce().unwrap().credits().is_empty());
    assert_eq!(steps[1].commerce().unwrap().credits().len(), 1);
    assert_eq!(
        environment.commerce().unwrap().balance().mantissa,
        15_965_000
    );
    with_request(&base, &environment, &steps, |request| {
        let report = evaluate(&base, request).unwrap();
        assert_eq!(report.operating_enclosure().lower.mantissa, 15_230_000);
        assert_eq!(
            environment.commerce().unwrap().balance().mantissa - 735_000,
            report.operating_enclosure().lower.mantissa,
        );
    });
}

#[test]
fn credited_payment_cannot_disappear_from_retrospective_score() {
    let (base, environment, steps) = funded_run();
    let before = environment.commerce().unwrap().digest();
    with_request(&base, &environment, &steps, |request| {
        let changed = OperatingCashRequest {
            contracts: &[],
            ..request.clone()
        };
        assert_eq!(evaluate(&base, &changed).unwrap_err().code().0, 218);
        let altered = intermediate_payment(&base, 15_000_000);
        let contracts = [EpisodeContract {
            invoicing: &base.invoicing[0],
            cash: &altered,
        }];
        let changed = OperatingCashRequest {
            contracts: &contracts,
            ..request.clone()
        };
        assert_eq!(evaluate(&base, &changed).unwrap_err().code().0, 218);
    });
    assert_eq!(environment.commerce().unwrap().digest(), before);
}

#[test]
fn commercial_cost_extraction_is_bounded_and_rejects_broken_account_chains() {
    let (_, _, steps) = reserve_run(2031);
    let refs: Vec<_> = steps.iter().collect();
    let mut ctl = control();
    ctl.budget.solver_iters = 0;
    assert_eq!(
        recorded_commercial_costs(&ctl, &refs).unwrap_err().code().0,
        624
    );
    let repeated = [&steps[0], &steps[0]];
    assert_eq!(
        recorded_commercial_costs(&control(), &repeated)
            .unwrap_err()
            .code()
            .0,
        612
    );
    let reversed = [&steps[1], &steps[0]];
    assert_eq!(
        recorded_commercial_costs(&control(), &reversed)
            .unwrap_err()
            .code()
            .0,
        612
    );
}
