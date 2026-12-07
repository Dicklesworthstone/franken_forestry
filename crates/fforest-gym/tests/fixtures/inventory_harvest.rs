#![allow(dead_code)]

use crate::{
    continued_fixture::{ContinuedRun, Options, ctl, report_ctl},
    fixture::{at, day, evidence, forest, id, market},
    inventory_fixture::{advance, haul_proof, occurrence},
};
use fforest_core::{
    ids::{ContractId, Digest32, EvidenceRef, NodeRef},
    money::wide::DEFAULT_WORK_LIMIT,
    units::{EvidenceClass, Ratio},
};
use fforest_growth::{
    cycle::{CycleClock, DatedStepContext},
    state::{PackedOrigin, TreeOrigin, WorldTreeSlab},
};
use fforest_gym::{
    env::{
        continuation::{ContinuationSpec, FrozenContinuation},
        requirements::*,
        *,
    },
    policy::PolicyState,
    score::{episode::*, terminal::*},
    wire::*,
};
use fforest_market::{
    contracts::*,
    woodflow::{
        harvest_bucking::{HarvestBuckingReport, HarvestProfileBatch, buck_committed_harvest},
        *,
    },
};

struct HarvestReference {
    cut_year: i32,
    identity: u8,
    retention: Option<u16>,
}
impl Controller for HarvestReference {
    type State = u32;
    fn identity(&self) -> Digest32 {
        id(self.identity)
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
        let actions = if frame.at == at(self.cut_year) {
            let mut actions = Vec::new();
            if let Some(share_permille) = self.retention {
                actions.push(Action::Retain {
                    share_permille,
                    kind: RetentionKind::Dispersed,
                });
            }
            actions.extend([
                Action::FinalHarvest {
                    window: AgeWindow {
                        min_y: 0,
                        max_y: 50,
                    },
                    waste: WastePolicy::LeaveOnSite,
                },
                Action::Plant {
                    species: SpeciesCode(131),
                    tpa: 500,
                    stock: StockClass::BareRootOpenPollinated,
                },
            ]);
            actions
                .into_iter()
                .enumerate()
                .map(|(ordinal, action)| ProposedAction {
                    tier: DecisionTier::Stand,
                    ordinal: ordinal as u32,
                    action: TierAction::Stand {
                        stand: forest::key("north").stand,
                        action,
                    },
                })
                .collect()
        } else {
            vec![]
        };
        Ok(ControllerDecision {
            source: id(220),
            actions,
        })
    }
}

fn source_opening(run: &ContinuedRun) -> AnnualEnvironment<PolicyState> {
    let context = run.base.steps[0].growth().stands()[0]
        .opening()
        .context
        .clone();
    let mut tree = market::tree(1, 100.0);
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
    let mut spec = run.base.environment.specification().clone();
    spec.source = id(run.options.source_id);
    AnnualEnvironment::new(&run.base.policy, slab, clock, forest::frame(2029, 30), spec).unwrap()
}
fn contract_proof() -> ContractEvidence {
    ContractEvidence {
        source: EvidenceRef { digest: id(222) },
        class: EvidenceClass::Assumed,
    }
}

/// Actual second forest removal executes under a reference frozen at the
/// original opening. Its merchandising joins the still-unsold original cut.
pub(crate) struct HarvestInventoryRun {
    pub(crate) run: ContinuedRun,
    pub(crate) harvests: Vec<HarvestBuckingReport>,
    pub(crate) ingresses: Vec<HarvestCustodyReport>,
    pub(crate) invoicing: Vec<DeliveryInvoicingReport>,
    pub(crate) cash: Vec<CashReport>,
}
impl HarvestInventoryRun {
    pub(crate) fn new() -> Self {
        Self::with_cut_year(2032)
    }

    pub(crate) fn with_cut_year(cut_year: i32) -> Self {
        Self::with_reference(cut_year, if cut_year == 2032 { 219 } else { 224 }, None)
    }

    pub(crate) fn with_reference(cut_year: i32, identity: u8, retention: Option<u16>) -> Self {
        assert!([2031, 2032].contains(&cut_year));
        let mut run = ContinuedRun::new(Options {
            cut: true,
            source_plant: false,
            // The shared helper builds an initial complete tail before this
            // fixture replaces it with the newly frozen harvesting reference.
            tail_plant: true,
            settled: false,
            ..Options::default()
        });
        let reference = HarvestReference {
            cut_year,
            identity,
            retention,
        };
        let opening = source_opening(&run);
        assert_eq!(opening.binding(), run.source.binding());
        let plan = FrozenContinuation::freeze(
            &ctl(2029),
            &opening,
            &reference,
            ContinuationSpec {
                source: id(221),
                available_at: at(2029),
                horizon: forest::boundary(2033),
                commerce: None,
            },
        )
        .unwrap();
        let mut tail = plan
            .fork(&ctl(2031), &run.source, &reference)
            .unwrap()
            .into_environment();
        let source_history: Vec<_> = run.source_steps.iter().collect();
        let requirements = ContinuationRequirements::derive(
            &ctl(2031),
            run.requirements.source_rules(),
            &run.source,
            &source_history,
            &tail,
        )
        .unwrap();
        let survival = forest::survival();
        let mut tail_steps = Vec::new();
        for year in 2031..2033 {
            let history: Vec<_> = tail_steps.iter().collect();
            let transition = tail
                .step_with_requirements(
                    &ctl(year),
                    &reference,
                    forest::request(year, &survival),
                    RequirementContext {
                        rules: requirements.rules(),
                        history: &history,
                        exact_work_limit: DEFAULT_WORK_LIMIT,
                    },
                    forest::allow,
                    forest::terms,
                    forest::observe,
                )
                .unwrap();
            let GuardedTransition::Advanced(step) = transition else {
                panic!("tail harvest step")
            };
            tail_steps.push(step);
        }
        let mut custody = run.base.custody.clone();
        let mut harvests = Vec::new();
        let mut ingresses = Vec::new();
        let mut expenses = Vec::new();
        for guarded in &tail_steps {
            let step = guarded.step();
            for action in step.actions() {
                let amount = match action.proposed.action {
                    TierAction::Stand {
                        action: Action::FinalHarvest { .. },
                        ..
                    } => 500_000,
                    TierAction::Stand {
                        action: Action::Plant { .. },
                        ..
                    } => 200_000,
                    TierAction::Stand {
                        action: Action::Retain { .. },
                        ..
                    } => 0,
                    _ => continue,
                };
                expenses.push(ActionExpense {
                    action: ActionExpenseKey {
                        step: step.digest(),
                        tier: action.proposed.tier,
                        ordinal: action.proposed.ordinal,
                    },
                    at: at(cut_year),
                    amount: run.base.market.money(amount),
                    source: evidence(223),
                    available_at: at(2029),
                });
            }
            for stand in step.growth().stands() {
                let Some(cut) = stand
                    .harvest()
                    .filter(|cut| !cut.report().removals.is_empty())
                else {
                    continue;
                };
                let report = cut.report();
                let profiles = HarvestProfileBatch {
                    context: report.context.clone(),
                    opening: report.opening,
                    stand_acres: run.base.market.area(20),
                    evidence: market::proof(6),
                    profiles: report
                        .removals
                        .iter()
                        .map(|row| {
                            let mut profile = run.base.market.profile(row.opening);
                            // These retained mature trees grow by exactly one foot
                            // annually in the supplied fixture. Preserve all log
                            // boundaries and extend only the explicit top waste.
                            assert_eq!(row.opening.ht_ft.fract(), 0.0);
                            let top = (row.opening.ht_ft as u32) * 3048 / 10;
                            profile.stations.last_mut().unwrap().height_mm = top;
                            profile.waste[0].to_mm = top;
                            profile
                        })
                        .collect(),
                };
                let bucking = buck_committed_harvest(
                    cut,
                    &report.context,
                    profiles,
                    &run.base.market.products,
                    &run.base.market.economics(),
                    DEFAULT_WORK_LIMIT,
                )
                .unwrap();
                let ingress = receive_harvest_custody(
                    &HarvestCustodyRequest {
                        opening: &custody,
                        harvest: &bucking,
                        landing: &NodeRef::new("landing").unwrap(),
                        available_at: report.context.from,
                        as_of: report.context.from,
                        evidence: &haul_proof(),
                    },
                    &run.base.market.units,
                    DEFAULT_WORK_LIMIT,
                )
                .unwrap();
                custody = ingress.state().clone();
                harvests.push(bucking);
                ingresses.push(ingress);
            }
        }
        run.tail = tail;
        run.tail_steps = tail_steps;
        run.tail_expenses = expenses;
        run.requirements = requirements;
        assert_eq!(harvests.len(), 1);
        assert_eq!(custody.harvest_receipts().len(), 2);
        let deliveries: Vec<_> = custody
            .active_lots()
            .values()
            .enumerate()
            .map(|(index, lot)| CustodyEvent {
                id: occurrence(index, "mixed-delivery"),
                world: run.base.endpoint.basis.world.clone(),
                at: at(2033),
                available_at: at(2033),
                evidence: haul_proof(),
                action: CustodyAction::AcceptedDelivery {
                    lot: lot.id(),
                    route: CustodyRoute {
                        digest: occurrence(index, "mixed-route"),
                        from: lot.location().node.clone(),
                        to: NodeRef::new("mill").unwrap(),
                        evidence: haul_proof(),
                    },
                    acceptance: haul_proof(),
                },
            })
            .collect();
        run.tail_custody = advance(&run, &custody, deliveries);
        let context = ContractContext {
            products: Some(&run.base.market.products),
            quantities: &run.base.market.units,
            money_bases: &run.base.market.bases,
            currency_units: &run.base.market.currencies,
        };
        let mut invoicing = Vec::new();
        let mut cash = Vec::new();
        for (index, exit) in run
            .tail_custody
            .exits()
            .iter()
            .filter(|exit| exit.at() > at(2031))
            .enumerate()
        {
            let terms = ContractTerms {
                contract: ContractId::new(format!("mixed-inventory-sale-{index}")).unwrap(),
                world: run.base.endpoint.basis.world.clone(),
                form: SaleForm::Delivered,
                price: ContractPrice::Measured {
                    product: exit.lot().product(),
                    amount: run.base.market.money(10_000),
                    per: run.base.market.quantity(1),
                },
                payment: PaymentTerms {
                    net_days: 60,
                    holdback: Ratio::ZERO,
                },
                valid_from: day(0),
                valid_until: at(2034),
                available_at: day(0),
                evidence: contract_proof(),
            };
            let billed = invoice_deliveries(
                &DeliveryInvoicingRequest {
                    custody: &run.tail_custody,
                    terms: &terms,
                    outlet: &exit.route().to,
                    outlet_evidence: &contract_proof(),
                    prior_events: &[],
                    invoices: &[DeliveryInvoiceInstruction {
                        delivery_event: exit.event(),
                        invoice: occurrence(index, "mixed-invoice"),
                        event: occurrence(index, "mixed-issue"),
                        issued_at: at(2033),
                        available_at: at(2033),
                        advance_offset: run.base.market.money(0),
                        evidence: contract_proof(),
                    }],
                    through: at(2033),
                    as_of: at(2033),
                },
                &context,
                DEFAULT_WORK_LIMIT,
            )
            .unwrap();
            let invoice = &billed.cash_report().invoices()[0];
            let mut events = billed.generated_events().to_vec();
            events.push(ContractEvent {
                id: occurrence(index, "mixed-payment-event"),
                source_id: occurrence(index, "mixed-payment-source"),
                at: at(2033),
                available_at: at(2033),
                evidence: contract_proof(),
                action: ContractAction::Payment {
                    invoice: invoice.invoice(),
                    principal: invoice.open_principal().clone(),
                    holdback_release: run.base.market.money(0),
                },
            });
            cash.push(
                replay_contract_cash(
                    &CashReplayRequest {
                        terms: &terms,
                        events: &events,
                        through: at(2033),
                        as_of: at(2033),
                    },
                    &context,
                    DEFAULT_WORK_LIMIT,
                )
                .unwrap(),
            );
            invoicing.push(billed);
        }
        Self {
            run,
            harvests,
            ingresses,
            invoicing,
            cash,
        }
    }

    pub(crate) fn with_requests<T>(
        &self,
        f: impl FnOnce(&OperatingCashRequest<'_, PolicyState>, &OperatingCashRequest<'_, u32>) -> T,
    ) -> T {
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
        self.run.with_requests(|source, tail| {
            f(
                source,
                &OperatingCashRequest {
                    harvests: &harvests,
                    contracts: &contracts,
                    ..tail.clone()
                },
            )
        })
    }
    pub(crate) fn evaluate(&self) -> Result<ContinuedEpisodeValue, TerminalError> {
        self.with_requests(|source, tail| {
            self.run.evaluate_requests(
                &report_ctl(2033),
                source,
                tail,
                &self.run.frozen(0, true),
                true,
            )
        })
    }
}
