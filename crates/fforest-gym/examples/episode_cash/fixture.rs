#![allow(dead_code)]
#[path = "../annual_policy/fixture.rs"]
pub mod forest;
#[path = "../../../fforest-market/examples/harvest_bucking_probe/fixture.rs"]
pub mod market;

use fforest_core::{
    ids::{
        BaselineId, ContractId, EvidenceRef, FamilyDigest, HostId, NodeRef, Principal,
        RightsBundleRef, RoundingSiteId, ScenarioDrawId, SupportRef, TruthCommitment, WorldId,
        WorldKind,
    },
    kernelctl::{DeterminismClass, KernelCtl, NeverCancel, WorkBudget as LogicalBudget},
    money::{
        Compounding, DayCount, RateClaim, RateSource, Rounding, RoundingRule,
        wide::DEFAULT_WORK_LIMIT,
    },
    time::ForestTime,
    units::{EvidenceClass, MeasUnit, Ratio, ValidityBox},
};
use fforest_growth::{
    cycle::{CycleClock, DatedStepContext},
    state::{PackedOrigin, TreeOrigin, WorldTreeSlab},
};
use fforest_gym::{
    env::*,
    policy::{CheckContext, CheckedPolicy, PolicyState, check},
    score::episode::*,
    wire::*,
};
use fforest_market::{
    contracts::*,
    value::{
        CashBasis,
        dcf::{DcfBasis, ValueSource},
    },
    woodflow::{
        harvest_bucking::{HarvestBuckingReport, HarvestProfileBatch, buck_committed_harvest},
        *,
    },
};
pub use forest::{at, id};

pub fn evidence(n: u8) -> ValueSource {
    ValueSource {
        reference: EvidenceRef { digest: id(n) },
        class: EvidenceClass::Assumed,
    }
}
fn haul_proof(n: u8) -> HaulEvidence {
    HaulEvidence {
        source: EvidenceRef { digest: id(n) },
        class: EvidenceClass::Assumed,
    }
}
fn contract_proof(n: u8) -> ContractEvidence {
    ContractEvidence {
        source: EvidenceRef { digest: id(n) },
        class: EvidenceClass::Assumed,
    }
}
pub fn day(n: i64) -> ForestTime {
    at(2029).checked_add_days(n).unwrap()
}
pub fn hold_policy() -> CheckedPolicy {
    let channels = [ChannelSpec {
        id: ChannelId("age_years".into()),
        access: AccessClass::Actor,
        kind: ScalarType::Ratio,
        axis: None,
    }];
    check(
        PolicyProgram {
            author: Principal::Baseline {
                id: BaselineId::new("episode-hold-probe").unwrap(),
            },
            tiers: vec![TierPolicy {
                tier: DecisionTier::Stand,
                entry: 0,
            }],
            domain: DeclaredDomain {
                boxes: vec![ValidityBox::new(vec![]).unwrap()],
            },
            state: BoundedState::new(65536, vec![]).unwrap(),
            hooks: vec![],
            limits: InterpreterLimits::default(),
            rung_min: Rung::TreeList,
            dag: vec![Node::Seq(vec![])],
        },
        CheckContext {
            channels: &channels,
            quantities: &[],
            units: &fforest_core::units::UnitRegistry::embedded().unwrap(),
            money: &fforest_core::money::MoneyBasisBook::default(),
            fa: &fforest_core::money::FaUnitScales::from_rows(vec![]).unwrap(),
        },
    )
    .unwrap()
}

pub struct Run {
    pub market: market::Fixture,
    pub policy: CheckedPolicy,
    pub environment: AnnualEnvironment<PolicyState>,
    pub steps: Vec<StepReceipt>,
    pub harvests: Vec<HarvestBuckingReport>,
    pub ingresses: Vec<HarvestCustodyReport>,
    pub custody: CustodyState,
    pub invoicing: Vec<DeliveryInvoicingReport>,
    pub cash: Vec<CashReport>,
    pub terms: Option<ContractTerms>,
    pub invoice_events: Vec<ContractEvent>,
    pub endpoint: OperatingCashEndpoint,
    pub expenses: Vec<ActionExpense>,
    pub carry: Vec<EpisodeCarryCost>,
}
impl Run {
    /// One synthetic Sim world; true means checked cut+plant policy, false hold.
    /// pay=false intentionally leaves the full delivered invoice unpaid.
    pub fn new(cut: bool, pay: bool, payment_day: i64, rate: Ratio) -> Self {
        Self::with_regeneration(cut, pay, payment_day, rate, true, 366)
    }
    pub fn with_regeneration(
        cut: bool,
        pay: bool,
        payment_day: i64,
        rate: Ratio,
        plant: bool,
        plant_by_days: u32,
    ) -> Self {
        Self::build(cut, plant, plant_by_days, rate, Some((pay, payment_day)))
    }
    /// Leave the selected lots at the landing for a caller-supplied sale.
    pub fn before_sale(cut: bool, plant: bool, plant_by_days: u32, rate: Ratio) -> Self {
        Self::build(cut, plant, plant_by_days, rate, None)
    }
    fn build(
        cut: bool,
        plant: bool,
        plant_by_days: u32,
        rate: Ratio,
        first_delivery: Option<(bool, i64)>,
    ) -> Self {
        let market = market::Fixture::new();
        let policy = if cut {
            forest::policy_with_planting(plant)
        } else {
            hold_policy()
        };
        let mut context = forest::context("north", 2029);
        context.world = WorldKind::Sim {
            world: WorldId(id(40)),
            truth: TruthCommitment::new(
                FamilyDigest(id(41)),
                id(44),
                vec![],
                HostId::new("episode-supplied-fixture").unwrap(),
            )
            .unwrap(),
        };
        let mut tree = market::tree(1, 100.0);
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
        let mut environment = AnnualEnvironment::new(
            &policy,
            slab,
            clock,
            forest::frame(2029, 30),
            EnvironmentSpec {
                source: id(42),
                mode: EnvMode::Discovery,
                horizon: forest::boundary(2031),
                stands: vec![StandSetup {
                    list: context.list.clone(),
                    rotation_age_y: 30,
                    site_prep: SitePrepKind::None,
                    retention_permille: 0,
                    thin_waste: WastePolicy::LeaveOnSite,
                    plant_by: Some(PlantByRule {
                        within_days: plant_by_days,
                        source: id(43),
                    }),
                }],
                limits: EnvLimits::default(),
            },
        )
        .unwrap();
        let table = forest::survival();
        let mut steps = Vec::new();
        for year in [2029, 2030] {
            let next = environment
                .step(
                    &forest::control(year, 1),
                    &policy,
                    forest::request(year, &table),
                    forest::allow,
                    forest::terms,
                    forest::observe,
                )
                .unwrap();
            let Transition::Advanced(step) = next else {
                panic!("expected annual step")
            };
            steps.push(step);
        }
        let mut custody = CustodyState::new(
            CustodyContext::new(
                context.world.clone(),
                MeasUnit(4),
                market.measure.clone(),
                &market.units,
            )
            .unwrap(),
            at(2029),
            at(2029),
            &[],
            &market.units,
            DEFAULT_WORK_LIMIT,
        )
        .unwrap();
        let landing = NodeRef::new("landing").unwrap();
        let mut harvests = Vec::new();
        let mut ingresses = Vec::new();
        for step in &steps {
            for stand in step.growth().stands() {
                if let Some(cut) = stand.harvest().filter(|h| !h.report().removals.is_empty()) {
                    let report = cut.report();
                    let profiles = HarvestProfileBatch {
                        context: report.context.clone(),
                        opening: report.opening,
                        stand_acres: market.area(20),
                        evidence: market::proof(6),
                        profiles: report
                            .removals
                            .iter()
                            .map(|r| market.profile(r.opening))
                            .collect(),
                    };
                    let bucked = buck_committed_harvest(
                        cut,
                        &report.context,
                        profiles,
                        &market.products,
                        &market.economics(),
                        DEFAULT_WORK_LIMIT,
                    )
                    .unwrap();
                    let ingress = receive_harvest_custody(
                        &HarvestCustodyRequest {
                            opening: &custody,
                            harvest: &bucked,
                            landing: &landing,
                            available_at: report.context.from,
                            as_of: report.context.from,
                            evidence: &haul_proof(50),
                        },
                        &market.units,
                        DEFAULT_WORK_LIMIT,
                    )
                    .unwrap();
                    custody = ingress.state().clone();
                    harvests.push(bucked);
                    ingresses.push(ingress);
                }
            }
        }
        let mut delivery_events = Vec::new();
        if let (Some(ingress), Some(_)) = (ingresses.first(), first_delivery) {
            let lot = &ingress.lots()[0];
            delivery_events.push(CustodyEvent {
                id: id(51),
                world: context.world.clone(),
                at: day(1),
                available_at: day(1),
                evidence: haul_proof(51),
                action: CustodyAction::AcceptedDelivery {
                    lot: lot.lot(),
                    route: CustodyRoute {
                        digest: id(52),
                        from: landing,
                        to: NodeRef::new(lot.destination().outlet.as_str()).unwrap(),
                        evidence: haul_proof(52),
                    },
                    acceptance: haul_proof(53),
                },
            });
        }
        custody = replay_custody(
            &custody,
            &CustodyBatch {
                world: context.world.clone(),
                through: at(2031),
                as_of: at(2031),
                events: delivery_events,
            },
            &market.units,
            DEFAULT_WORK_LIMIT,
        )
        .unwrap()
        .into_next_state();
        let mut invoicing = Vec::new();
        let mut cash = Vec::new();
        let mut terms = None;
        let mut invoice_events = Vec::new();
        if let (Some(ingress), Some((pay, payment_day))) = (ingresses.first(), first_delivery) {
            let lot = &ingress.lots()[0];
            let contract = ContractTerms {
                contract: ContractId::new("episode-delivered-probe").unwrap(),
                world: context.world.clone(),
                form: SaleForm::Delivered,
                price: ContractPrice::Measured {
                    product: lot.destination().product,
                    amount: market.money(10_000),
                    per: market.quantity(1),
                },
                payment: PaymentTerms {
                    net_days: 60,
                    holdback: Ratio::ZERO,
                },
                valid_from: day(0),
                valid_until: at(2031),
                available_at: day(0),
                evidence: contract_proof(54),
            };
            let ctx = ContractContext {
                products: Some(&market.products),
                quantities: &market.units,
                money_bases: &market.bases,
                currency_units: &market.currencies,
            };
            let billed = invoice_deliveries(
                &DeliveryInvoicingRequest {
                    custody: &custody,
                    terms: &contract,
                    outlet: &NodeRef::new(lot.destination().outlet.as_str()).unwrap(),
                    outlet_evidence: &contract_proof(55),
                    prior_events: &[],
                    invoices: &[DeliveryInvoiceInstruction {
                        delivery_event: id(51),
                        invoice: id(56),
                        event: id(57),
                        issued_at: day(1),
                        available_at: day(1),
                        advance_offset: market.money(0),
                        evidence: contract_proof(57),
                    }],
                    through: at(2031),
                    as_of: at(2031),
                },
                &ctx,
                DEFAULT_WORK_LIMIT,
            )
            .unwrap();
            invoice_events = billed.generated_events().to_vec();
            let mut events = invoice_events.clone();
            if pay {
                events.push(ContractEvent {
                    id: id(58),
                    source_id: id(59),
                    at: day(payment_day),
                    available_at: day(payment_day),
                    evidence: contract_proof(59),
                    action: ContractAction::Payment {
                        invoice: id(56),
                        principal: billed.cash_report().invoices()[0].open_principal().clone(),
                        holdback_release: market.money(0),
                    },
                });
            }
            let paid = replay_contract_cash(
                &CashReplayRequest {
                    terms: &contract,
                    events: &events,
                    through: at(2031),
                    as_of: at(2031),
                },
                &ctx,
                DEFAULT_WORK_LIMIT,
            )
            .unwrap();
            invoicing.push(billed);
            cash.push(paid);
            terms = Some(contract);
        }
        let endpoint = OperatingCashEndpoint {
            basis: DcfBasis {
                world: context.world,
                cash: CashBasis {
                    support: SupportRef(id(60)),
                    per: None,
                },
                unit: market.usd.clone(),
                money: market.basis,
            },
            draw: ScenarioDrawId(id(61)),
            rights: vec![RightsBundleRef(id(62))],
            rate: RateClaim {
                value: rate,
                basis: market.basis,
                valuation_at: at(2029),
                compounding: Compounding::Annual,
                day_count: DayCount::Act365Fixed,
                source: RateSource::Assumed,
            },
            rate_source: evidence(63),
            rate_available_at: at(2029),
            source: evidence(64),
            available_at: at(2029),
            rounding: Rounding {
                rule: RoundingRule::HalfEven,
                scale: 2,
                site: RoundingSiteId::new("episode-operating-cash").unwrap(),
            },
        };
        let mut expenses = Vec::new();
        for step in &steps {
            for action in step.actions() {
                if matches!(action.proposed.action, TierAction::Abstain { .. }) {
                    continue;
                }
                let amount = match action.proposed.action {
                    TierAction::Stand {
                        action: Action::FinalHarvest { .. },
                        ..
                    } => 500_000,
                    TierAction::Stand {
                        action: Action::Plant { .. },
                        ..
                    } => 200_000,
                    _ => 0,
                };
                expenses.push(ActionExpense {
                    action: ActionExpenseKey {
                        step: step.digest(),
                        tier: action.proposed.tier,
                        ordinal: action.proposed.ordinal,
                    },
                    at: day(0),
                    amount: market.money(amount),
                    source: evidence(65),
                    available_at: day(0),
                });
            }
        }
        let carry = [2029, 2030]
            .into_iter()
            .map(|year| EpisodeCarryCost {
                from: at(year),
                to: at(year + 1),
                amount: market.money(35_000),
                source: evidence(66),
                available_at: at(2029),
            })
            .collect();
        Self {
            market,
            policy,
            environment,
            steps,
            harvests,
            ingresses,
            custody,
            invoicing,
            cash,
            terms,
            invoice_events,
            endpoint,
            expenses,
            carry,
        }
    }
    pub fn evaluate(&self) -> Result<OperatingCashReport, EpisodeCashError> {
        self.with_request(|request| {
            evaluate_operating_cash(
                &control(),
                request,
                &self.market.bases,
                &self.market.currencies,
                &self.market.units,
                DEFAULT_WORK_LIMIT,
            )
        })
    }
    pub fn with_request<T>(
        &self,
        run: impl FnOnce(&OperatingCashRequest<'_, PolicyState>) -> T,
    ) -> T {
        let steps: Vec<_> = self.steps.iter().collect();
        let harvests: Vec<_> = self
            .harvests
            .iter()
            .zip(&self.ingresses)
            .map(|(bucking, ingress)| EpisodeHarvest { bucking, ingress })
            .collect();
        let contracts: Vec<_> = self
            .invoicing
            .iter()
            .zip(&self.cash)
            .map(|(invoicing, cash)| EpisodeContract { invoicing, cash })
            .collect();
        run(&OperatingCashRequest {
            environment: &self.environment,
            steps: &steps,
            harvests: &harvests,
            custody: &self.custody,
            contracts: &contracts,
            action_expenses: &self.expenses,
            carry: EpisodeCarry::Included(&self.carry),
            endpoint: &self.endpoint,
            report_at: at(2031),
        })
    }
}
static NEVER: NeverCancel = NeverCancel;
pub fn control() -> KernelCtl<'static> {
    KernelCtl {
        seed: fforest_core::rand::PhiloxKey {
            seed: 0,
            kernel: 0,
            tile: 0,
        },
        now: at(2031),
        budget: LogicalBudget {
            stand_years: 0,
            solver_iters: 100_000,
        },
        determinism: DeterminismClass::DeterministicPerIsa,
        cancel: &NEVER,
    }
}
