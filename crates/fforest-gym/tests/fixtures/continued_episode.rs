#![allow(dead_code)]

use crate::{fixture, guarded_fixture};
use fforest_core::{
    ids::{ContractId, Digest32, EvidenceRef, MarketNodeId},
    kernelctl::KernelCtl,
    money::wide::DEFAULT_WORK_LIMIT,
    time::{ForestTime, TimeInterval},
    units::{Basis, EvidenceClass, ExactQty, MassGreen, MeasUnit, ProductClass, Ratio},
};
use fforest_growth::{
    cycle::{CycleClock, DatedStepContext},
    state::{PackedOrigin, TreeOrigin, WorldTreeSlab},
};
use fforest_gym::{
    env::{
        commerce::*,
        continuation::{ContinuationSpec as ExecutionSpec, FrozenContinuation as FrozenExecution},
        harvest_resources::*,
        requirements::*,
        *,
    },
    policy::PolicyState,
    score::{
        continuation::{
            AxisDirection, AxisKind, ContinuationAxis, ContinuationHeader,
            ContinuationSpec as TableSpec, CornerKind, FrozenContinuation as FrozenTable,
            ReviewedContinuationError,
        },
        episode::*,
        terminal::*,
    },
    wire::*,
};
use fforest_market::{contracts::*, value::dcf::CarryTreatment, woodflow::*};
use fixture::{Run, at, control, day, evidence, forest, id};

#[derive(Clone)]
struct ReferencePolicy {
    plant: bool,
}
impl Controller for ReferencePolicy {
    type State = u32;
    fn identity(&self) -> Digest32 {
        id(if self.plant { 160 } else { 161 })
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
        frame: &ActorFrame,
        _: &[DecisionTier],
    ) -> Result<ControllerDecision, ControllerFailure> {
        *state += 1;
        Ok(ControllerDecision {
            source: id(162),
            actions: if self.plant && frame.at == at(2031) {
                vec![ProposedAction {
                    tier: DecisionTier::Stand,
                    ordinal: 0,
                    action: plant(),
                }]
            } else {
                vec![]
            },
        })
    }
}
fn plant() -> TierAction {
    TierAction::Stand {
        stand: forest::key("north").stand,
        action: Action::Plant {
            species: SpeciesCode(131),
            tpa: 500,
            stock: StockClass::BareRootOpenPollinated,
        },
    }
}

#[derive(Clone)]
pub(crate) struct Options {
    pub(crate) cut: bool,
    pub(crate) source_plant: bool,
    pub(crate) tail_plant: bool,
    pub(crate) commerce: bool,
    pub(crate) settled: bool,
    pub(crate) payment_at_handoff: bool,
    pub(crate) credit_before_handoff: bool,
    pub(crate) opening_cash: i128,
    pub(crate) reservation_end: Option<i32>,
    pub(crate) harvest_resource_start: i32,
    pub(crate) harvest_resource_end: Option<i32>,
    pub(crate) harvest_stand_acres: i128,
    pub(crate) end_year: i32,
    pub(crate) plant_by_days: u32,
    pub(crate) rate: Ratio,
    pub(crate) tail_seed: u64,
    pub(crate) tail_growth: Digest32,
    pub(crate) source_id: u8,
}
impl Default for Options {
    fn default() -> Self {
        Self {
            cut: false,
            source_plant: false,
            tail_plant: false,
            commerce: false,
            settled: true,
            payment_at_handoff: false,
            credit_before_handoff: false,
            opening_cash: 1_000_000,
            reservation_end: None,
            harvest_resource_start: 2029,
            harvest_resource_end: None,
            harvest_stand_acres: 20,
            end_year: 2033,
            plant_by_days: 1096,
            rate: Ratio::ZERO,
            tail_seed: 42,
            tail_growth: id(6),
            source_id: 42,
        }
    }
}

pub(crate) fn ctl(year: i32) -> KernelCtl<'static> {
    let mut value = forest::control(year, 1);
    value.budget.solver_iters = 1_000_000;
    value
}
pub(crate) fn report_ctl(year: i32) -> KernelCtl<'static> {
    let mut value = control();
    value.now = at(year);
    value.budget.solver_iters = 1_000_000;
    value
}

fn contract_proof(n: u8) -> ContractEvidence {
    ContractEvidence {
        source: EvidenceRef { digest: id(n) },
        class: EvidenceClass::Assumed,
    }
}

/// Replays the existing all-lots fixture at an explicit payment/report boundary.
/// The physical ingress, accepted deliveries and invoice reports remain real.
fn payment_reports(base: &Run, payment_at: ForestTime, through: ForestTime) -> Vec<CashReport> {
    let ctx = ContractContext {
        products: Some(&base.market.products),
        quantities: &base.market.units,
        money_bases: &base.market.bases,
        currency_units: &base.market.currencies,
    };
    base.ingresses[0]
        .lots()
        .iter()
        .zip(&base.invoicing)
        .enumerate()
        .map(|(index, (lot, invoice))| {
            let n = 200 + u8::try_from(index).unwrap() * 10;
            let terms = ContractTerms {
                contract: ContractId::new(format!("guarded-sale-{index}")).unwrap(),
                world: base.endpoint.basis.world.clone(),
                form: SaleForm::Delivered,
                price: ContractPrice::Measured {
                    product: lot.destination().product,
                    amount: base.market.money(10_000),
                    per: base.market.quantity(1),
                },
                payment: PaymentTerms {
                    net_days: 60,
                    holdback: Ratio::ZERO,
                },
                valid_from: day(0),
                valid_until: at(2031),
                available_at: day(0),
                evidence: contract_proof(n + 3),
            };
            let mut events = invoice.generated_events().to_vec();
            events.push(ContractEvent {
                id: id(n + 7),
                source_id: id(n + 8),
                at: payment_at,
                available_at: payment_at,
                evidence: contract_proof(n + 8),
                action: ContractAction::Payment {
                    invoice: id(n + 4),
                    principal: invoice.cash_report().invoices()[0].open_principal().clone(),
                    holdback_release: base.market.money(0),
                },
            });
            replay_contract_cash(
                &CashReplayRequest {
                    terms: &terms,
                    events: &events,
                    through,
                    as_of: through,
                },
                &ctx,
                DEFAULT_WORK_LIMIT,
            )
            .unwrap()
        })
        .collect()
}

fn fresh(base: &Run, source_id: u8) -> AnnualEnvironment<PolicyState> {
    let context = base.steps[0].growth().stands()[0].opening().context.clone();
    let mut tree = fixture::market::tree(1, 100.0);
    tree.origin = PackedOrigin::new(TreeOrigin::Planted, 100).unwrap();
    let slab = WorldTreeSlab::new(vec![(context.list.clone(), vec![tree])]).unwrap();
    let clock = CycleClock::new(
        &slab,
        vec![DatedStepContext {
            context,
            on: forest::date(2029),
        }],
    )
    .unwrap();
    let mut spec = base.environment.specification().clone();
    spec.source = id(source_id);
    AnnualEnvironment::new(&base.policy, slab, clock, forest::frame(2029, 30), spec).unwrap()
}

fn cost(action: &TierAction, tail: bool) -> i128 {
    match action {
        TierAction::Stand {
            action: Action::FinalHarvest { .. },
            ..
        } => 500_000,
        TierAction::Stand {
            action: Action::Plant { .. },
            ..
        } => {
            if tail {
                300_000
            } else {
                200_000
            }
        }
        _ => 0,
    }
}
fn expenses(base: &Run, steps: &[GuardedStep], tail: bool) -> Vec<ActionExpense> {
    steps
        .iter()
        .flat_map(|step| {
            step.step()
                .actions()
                .iter()
                .filter(|a| !matches!(a.proposed.action, TierAction::Abstain { .. }))
                .map(|action| ActionExpense {
                    action: ActionExpenseKey {
                        step: step.step().digest(),
                        tier: action.proposed.tier,
                        ordinal: action.proposed.ordinal,
                    },
                    at: step.step().growth().stands()[0].opening().context.from,
                    amount: base.market.money(cost(&action.proposed.action, tail)),
                    source: evidence(if tail { 163 } else { 65 }),
                    available_at: at(2029),
                })
        })
        .collect()
}

fn carry(base: &Run, from: i32, through: i32) -> Vec<EpisodeCarryCost> {
    (from..through)
        .map(|year| EpisodeCarryCost {
            from: at(year),
            to: at(year + 1),
            amount: base.market.money(35_000),
            source: evidence(66),
            available_at: at(2029),
        })
        .collect()
}
fn commercial_carry(rows: &[EpisodeCarryCost]) -> Vec<CommercialCarryCost> {
    rows.iter()
        .map(|row| CommercialCarryCost {
            from: row.from,
            to: row.to,
            amount: row.amount.clone(),
            source: row.source.clone(),
            available_at: row.available_at,
        })
        .collect()
}

pub(crate) struct ContinuedRun {
    pub(crate) base: Run,
    pub(crate) options: Options,
    pub(crate) source: AnnualEnvironment<PolicyState>,
    pub(crate) source_steps: Vec<GuardedStep>,
    pub(crate) source_expenses: Vec<ActionExpense>,
    pub(crate) tail: AnnualEnvironment<u32>,
    pub(crate) tail_steps: Vec<GuardedStep>,
    pub(crate) tail_expenses: Vec<ActionExpense>,
    pub(crate) tail_carry: Vec<EpisodeCarryCost>,
    pub(crate) tail_custody: CustodyState,
    pub(crate) requirements: ContinuationRequirements,
}
impl ContinuedRun {
    pub(crate) fn new(options: Options) -> Self {
        let mut base = Run::with_regeneration(
            options.cut,
            true,
            61,
            options.rate,
            options.source_plant,
            options.plant_by_days,
        );
        if options.settled {
            guarded_fixture::settle_all_lots(&mut base);
        }
        if options.cut && options.payment_at_handoff {
            assert!(options.settled && !options.credit_before_handoff);
            base.cash = payment_reports(&base, at(2031), at(2031));
        }
        let precredit = if options.cut && options.credit_before_handoff {
            assert!(options.settled);
            payment_reports(&base, day(61), at(2030))
        } else {
            vec![]
        };
        let tail_carry = carry(&base, 2031, options.end_year);
        let mut source = fresh(&base, options.source_id);
        if let Some(end) = options.harvest_resource_end {
            source = source
                .with_harvest_resources(
                    HarvestResourceSpec {
                        source: id(186),
                        available_at: at(2029),
                        stand_areas: vec![HarvestStandArea {
                            stand: forest::key("north").stand,
                            acres: base.market.area(options.harvest_stand_acres),
                        }],
                        resources: vec![HarvestResource {
                            id: id(187),
                            kind: HarvestResourceKind::Capacity,
                            metric: HarvestMetric::RepresentedStems,
                            stands: vec![forest::key("north").stand],
                            windows: vec![HarvestResourceWindow {
                                id: id(188),
                                window: TimeInterval::new(
                                    at(options.harvest_resource_start),
                                    at(end),
                                )
                                .unwrap(),
                                limit: Ratio::new(1_000_000, 1).unwrap(),
                                opening_used: None,
                            }],
                        }],
                    },
                    &base.market.units,
                    DEFAULT_WORK_LIMIT,
                )
                .unwrap();
        }
        if options.commerce {
            let window = TimeInterval::new(at(2029), at(2031)).unwrap();
            let mut costs = Vec::<CommercialActionCost>::new();
            for step in &base.steps {
                for action in step.actions() {
                    if !matches!(action.proposed.action, TierAction::Abstain { .. })
                        && !costs.iter().any(|row| row.action == action.proposed.action)
                    {
                        costs.push(CommercialActionCost {
                            action: action.proposed.action.clone(),
                            window,
                            amount: base.market.money(cost(&action.proposed.action, false)),
                            source: evidence(65),
                            available_at: at(2029),
                        });
                    }
                }
            }
            let mut capacities = Vec::new();
            let mut opening_reservations = Vec::new();
            if let Some(end) = options.reservation_end {
                capacities.push(CapacityWindow {
                    id: id(165),
                    node: MarketNodeId::new("continued-mill").unwrap(),
                    product: ProductClass::Sawlog,
                    window: TimeInterval::new(at(2029), at(end)).unwrap(),
                    capacity: base
                        .market
                        .units
                        .bind_exact(ExactQty::new(100, 0, MeasUnit(4)), MassGreen::tags())
                        .unwrap(),
                    source: evidence(166),
                    available_at: at(2029),
                });
                opening_reservations.push(OpeningReservation {
                    id: id(167),
                    capacity: id(165),
                    volume: base
                        .market
                        .units
                        .bind_exact(ExactQty::new(40, 0, MeasUnit(4)), MassGreen::tags())
                        .unwrap(),
                    source: evidence(168),
                    available_at: at(2029),
                });
            }
            source = source
                .with_commerce(
                    CommercialBookSpec {
                        source: evidence(164),
                        available_at: at(2029),
                        opening_cash: base.market.money(options.opening_cash),
                        action_costs: costs,
                        carry: CommercialCarry::Included(commercial_carry(&base.carry)),
                        capacities,
                        opening_reservations,
                    },
                    &base.market.bases,
                    &base.market.currencies,
                    &base.market.units,
                )
                .unwrap();
        }
        let rules = CheckedHarvestRequirements::freeze(
            HarvestRequirementSpec {
                source: id(180),
                available_at: at(2029),
                green_up_years: 3,
                annual_clearcut_limit: 1,
                adjacency: Some(vec![]),
                opening_history: Some(OpeningHarvestHistory {
                    source: id(181),
                    available_at: at(2029),
                    from_year: 2026,
                    through: forest::boundary(2029),
                    clearcuts: vec![],
                }),
                stands: vec![StandRequirement {
                    stand: forest::key("north").stand,
                    minimum_residual_ba_permille: Some(0),
                    reforestation: ReforestationRule::PlantWithinDays(options.plant_by_days),
                }],
            },
            &source,
        )
        .unwrap();
        let reference = ReferencePolicy {
            plant: options.tail_plant,
        };
        let plan = FrozenExecution::freeze(
            &ctl(2029),
            &source,
            &reference,
            ExecutionSpec {
                source: id(169),
                available_at: at(2029),
                horizon: forest::boundary(options.end_year),
                commerce: options.commerce.then(|| CommercialContinuationTerms {
                    action_costs: if options.tail_plant {
                        vec![CommercialActionCost {
                            action: plant(),
                            window: TimeInterval::new(at(2031), at(options.end_year)).unwrap(),
                            amount: base.market.money(300_000),
                            source: evidence(163),
                            available_at: at(2029),
                        }]
                    } else {
                        vec![]
                    },
                    carry: commercial_carry(&tail_carry),
                    capacities: vec![],
                }),
            },
        )
        .unwrap();
        let survival = forest::survival();
        let mut source_steps = Vec::new();
        for year in [2029, 2030] {
            let history: Vec<_> = source_steps.iter().collect();
            let rc = RequirementContext {
                rules: &rules,
                history: &history,
                exact_work_limit: DEFAULT_WORK_LIMIT,
            };
            let transition = if options.commerce {
                let payments: Vec<_> = if year == 2030 {
                    precredit.iter().collect()
                } else {
                    vec![]
                };
                source
                    .step_with_requirements_and_commerce(
                        &ctl(year),
                        &base.policy,
                        forest::request(year, &survival),
                        rc,
                        CommercialStepInput {
                            cash_reports: &payments,
                        },
                        forest::allow,
                        forest::terms,
                        |slab, clock, stands, _| forest::observe(slab, clock, stands),
                    )
                    .unwrap()
            } else {
                source
                    .step_with_requirements(
                        &ctl(year),
                        &base.policy,
                        forest::request(year, &survival),
                        rc,
                        forest::allow,
                        forest::terms,
                        forest::observe,
                    )
                    .unwrap()
            };
            let GuardedTransition::Advanced(step) = transition else {
                panic!("source annual step")
            };
            source_steps.push(step);
        }
        assert_eq!(source.slab().digest(), base.environment.slab().digest());
        let mut tail = plan
            .fork(&ctl(2031), &source, &reference)
            .unwrap()
            .into_environment();
        let source_history: Vec<_> = source_steps.iter().collect();
        let requirements =
            ContinuationRequirements::derive(&ctl(2031), &rules, &source, &source_history, &tail)
                .unwrap();
        let mut tail_steps = Vec::new();
        for year in 2031..options.end_year {
            let history: Vec<_> = tail_steps.iter().collect();
            let rc = RequirementContext {
                rules: requirements.rules(),
                history: &history,
                exact_work_limit: DEFAULT_WORK_LIMIT,
            };
            let mut step_ctl = ctl(year);
            step_ctl.seed.seed = options.tail_seed;
            let mut request = forest::request(year, &survival);
            request.growth_source = options.tail_growth;
            let transition = if options.commerce {
                let payments: Vec<_> = if year == 2031 {
                    base.cash.iter().collect()
                } else {
                    vec![]
                };
                tail.step_with_requirements_and_commerce(
                    &step_ctl,
                    &reference,
                    request,
                    rc,
                    CommercialStepInput {
                        cash_reports: &payments,
                    },
                    forest::allow,
                    forest::terms,
                    |slab, clock, stands, _| forest::observe(slab, clock, stands),
                )
                .unwrap()
            } else {
                tail.step_with_requirements(
                    &step_ctl,
                    &reference,
                    request,
                    rc,
                    forest::allow,
                    forest::terms,
                    forest::observe,
                )
                .unwrap()
            };
            let GuardedTransition::Advanced(step) = transition else {
                panic!("tail annual step")
            };
            tail_steps.push(step);
        }
        let opening_custody = CustodyState::new(
            base.custody.context().clone(),
            at(2031),
            at(2031),
            &[],
            &base.market.units,
            DEFAULT_WORK_LIMIT,
        )
        .unwrap();
        let tail_custody = replay_custody(
            &opening_custody,
            &CustodyBatch {
                world: base.endpoint.basis.world.clone(),
                through: at(options.end_year),
                as_of: at(options.end_year),
                events: vec![],
            },
            &base.market.units,
            DEFAULT_WORK_LIMIT,
        )
        .unwrap()
        .into_next_state();
        let source_expenses = expenses(&base, &source_steps, false);
        let tail_expenses = expenses(&base, &tail_steps, true);
        Self {
            base,
            options,
            source,
            source_steps,
            source_expenses,
            tail,
            tail_steps,
            tail_expenses,
            tail_carry,
            tail_custody,
            requirements,
        }
    }

    pub(crate) fn with_requests<T>(
        &self,
        f: impl FnOnce(&OperatingCashRequest<'_, PolicyState>, &OperatingCashRequest<'_, u32>) -> T,
    ) -> T {
        let source_steps: Vec<_> = self.source_steps.iter().map(GuardedStep::step).collect();
        let tail_steps: Vec<_> = self.tail_steps.iter().map(GuardedStep::step).collect();
        let source_costs = self.options.commerce.then(|| {
            recorded_commercial_costs(&report_ctl(self.options.end_year), &source_steps).unwrap()
        });
        let tail_costs = self.options.commerce.then(|| {
            recorded_commercial_costs(&report_ctl(self.options.end_year), &tail_steps).unwrap()
        });
        self.base.with_request(|base| {
            let source = OperatingCashRequest {
                environment: &self.source,
                steps: &source_steps,
                action_expenses: source_costs.as_ref().map_or(
                    self.source_expenses.as_slice(),
                    RecordedCommercialCosts::action_expenses,
                ),
                carry: source_costs
                    .as_ref()
                    .map_or(base.carry, RecordedCommercialCosts::carry),
                ..base.clone()
            };
            let tail = OperatingCashRequest {
                environment: &self.tail,
                steps: &tail_steps,
                harvests: &[],
                custody: &self.tail_custody,
                contracts: &[],
                action_expenses: tail_costs.as_ref().map_or(
                    self.tail_expenses.as_slice(),
                    RecordedCommercialCosts::action_expenses,
                ),
                carry: tail_costs.as_ref().map_or(
                    EpisodeCarry::Included(&self.tail_carry),
                    RecordedCommercialCosts::carry,
                ),
                endpoint: &self.base.endpoint,
                report_at: at(self.options.end_year),
            };
            f(&source, &tail)
        })
    }

    pub(crate) fn frozen(&self, minimum_age: i64, reviewed: bool) -> FrozenEpisodeValuation {
        let context = self.base.steps[0].growth().stands()[0]
            .opening()
            .context
            .clone();
        let spec = TableSpec {
            header: ContinuationHeader {
                source: evidence(182),
                context: stand_continuation_context(&context, &[131]).unwrap(),
                known_at: at(2029),
                rate: self.base.endpoint.rate.clone(),
                unit: self.base.endpoint.basis.unit.clone(),
                scale: self.base.endpoint.rounding.scale,
                basis: self.base.endpoint.basis.money,
                carry: CarryTreatment::Included,
            },
            axes: vec![
                ContinuationAxis {
                    kind: AxisKind::ManagementAgeYears,
                    knots: vec![
                        Ratio::new(minimum_age, 1).unwrap(),
                        Ratio::new(40, 1).unwrap(),
                    ],
                    direction: AxisDirection::Increasing,
                },
                ContinuationAxis {
                    kind: AxisKind::TreesPerAcre,
                    knots: [0, 500].map(|n| Ratio::new(n, 1).unwrap()).to_vec(),
                    direction: AxisDirection::Increasing,
                },
            ],
            // A disclosed flat synthetic price isolates actual dated cash and
            // duty accounting. Both age and actual stock must stay supported.
            corners: vec![self.base.market.money(500_000); 4],
            corner_kind: CornerKind::Exact,
            separable: true,
        };
        let margin = self.base.market.money(0);
        let proof = reviewed.then(|| ReviewedContinuationError {
            statement: spec.error_statement(&margin).unwrap(),
            artifact: id(183),
            max_abs_error: margin,
        });
        let table = FrozenTable::new(
            &report_ctl(2029),
            spec,
            proof,
            &self.base.market.bases,
            &self.base.market.currencies,
            DEFAULT_WORK_LIMIT,
        )
        .unwrap();
        FrozenEpisodeValuation::new(
            &report_ctl(2029),
            self.base.endpoint.clone(),
            CarryTreatment::Included,
            vec![StandContinuation {
                list: context.list.clone(),
                physical_context: context,
                supported_species: vec![131],
                rights: self.base.endpoint.rights.clone(),
                table,
                regeneration_cost: Some(FrozenRegenerationCost {
                    amount: self.base.market.money(200_000),
                    source: evidence(184),
                    known_at: at(2029),
                }),
            }],
            evidence(185),
            at(2029),
            &self.base.market.bases,
            &self.base.market.currencies,
        )
        .unwrap()
    }

    pub(crate) fn evaluate(
        &self,
        frozen: &FrozenEpisodeValuation,
        guarded: bool,
    ) -> Result<ContinuedEpisodeValue, TerminalError> {
        self.with_requests(|source, tail| {
            self.evaluate_requests(
                &report_ctl(self.options.end_year),
                source,
                tail,
                frozen,
                guarded,
            )
        })
    }
    pub(crate) fn evaluate_requests(
        &self,
        ctl: &KernelCtl<'_>,
        source: &OperatingCashRequest<'_, PolicyState>,
        tail: &OperatingCashRequest<'_, u32>,
        frozen: &FrozenEpisodeValuation,
        guarded: bool,
    ) -> Result<ContinuedEpisodeValue, TerminalError> {
        if guarded {
            let source_history: Vec<_> = self.source_steps.iter().collect();
            let tail_history: Vec<_> = self.tail_steps.iter().collect();
            evaluate_guarded_continued_episode_value(
                ctl,
                source,
                tail,
                frozen,
                ContinuedRequirementHistory {
                    continuation: &self.requirements,
                    source: &source_history,
                    tail: &tail_history,
                },
                &self.base.market.bases,
                &self.base.market.currencies,
                &self.base.market.units,
                DEFAULT_WORK_LIMIT,
            )
        } else {
            evaluate_continued_episode_value(
                ctl,
                source,
                tail,
                frozen,
                &self.base.market.bases,
                &self.base.market.currencies,
                &self.base.market.units,
                DEFAULT_WORK_LIMIT,
            )
        }
    }
}

pub(crate) fn total(report: &ContinuedEpisodeValue) -> (i128, i128) {
    let value = report.total().unwrap().enclosure();
    (value.lower.mantissa, value.upper.mantissa)
}
