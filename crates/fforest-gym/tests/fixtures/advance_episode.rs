#![allow(dead_code)]

use crate::{
    continued_fixture::{ContinuedRun, Options, ctl, report_ctl},
    fixture::{at, evidence, forest, id, market},
    inventory_fixture::{advance, haul_proof},
};
use fforest_core::{
    ids::{ContractId, Digest32, EvidenceRef, NodeRef},
    money::wide::DEFAULT_WORK_LIMIT,
    time::{ForestTime, TimeInterval},
    units::{EvidenceClass, Ratio},
};
use fforest_growth::{
    cycle::{CycleClock, DatedStepContext},
    state::{PackedOrigin, TreeOrigin, WorldTreeSlab},
};
use fforest_gym::{
    env::{
        commerce::*,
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

#[derive(Clone, Copy)]
pub(crate) struct AdvanceOptions {
    pub source_advance: i128,
    pub tail_advance: i128,
    pub apply: Option<i128>,
}
impl Default for AdvanceOptions {
    fn default() -> Self {
        Self {
            source_advance: 1_000_000,
            tail_advance: 0,
            apply: None,
        }
    }
}
pub(crate) fn occurrence(stage: &str, index: usize) -> Digest32 {
    Digest32::derive(
        "FMT-CAPPROG-1",
        format!("advance-financed-{stage}-{index}").as_bytes(),
    )
}
pub(crate) fn proof() -> ContractEvidence {
    ContractEvidence {
        source: EvidenceRef { digest: id(245) },
        class: EvidenceClass::Assumed,
    }
}
fn cut() -> TierAction {
    TierAction::Stand {
        stand: forest::key("north").stand,
        action: Action::FinalHarvest {
            window: AgeWindow {
                min_y: 0,
                max_y: 50,
            },
            waste: WastePolicy::LeaveOnSite,
        },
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
struct FinancedReference;
impl Controller for FinancedReference {
    type State = u32;
    fn identity(&self) -> Digest32 {
        id(240)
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
            source: id(241),
            actions: if frame.at == at(2032) {
                [cut(), plant()]
                    .into_iter()
                    .enumerate()
                    .map(|(ordinal, action)| ProposedAction {
                        tier: DecisionTier::Stand,
                        ordinal: ordinal as u32,
                        action,
                    })
                    .collect()
            } else {
                vec![]
            },
        })
    }
}
fn carry(rows: &[EpisodeCarryCost]) -> Vec<CommercialCarryCost> {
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
fn context(run: &ContinuedRun) -> ContractContext<'_> {
    ContractContext {
        products: Some(&run.base.market.products),
        quantities: &run.base.market.units,
        money_bases: &run.base.market.bases,
        currency_units: &run.base.market.currencies,
    }
}
fn replay(
    run: &ContinuedRun,
    terms: &ContractTerms,
    events: &[ContractEvent],
    through: ForestTime,
) -> CashReport {
    replay_contract_cash(
        &CashReplayRequest {
            terms,
            events,
            through,
            as_of: through,
        },
        &context(run),
        DEFAULT_WORK_LIMIT,
    )
    .unwrap()
}

/// An advance-only original episode has no wood or invoices at H. With zero
/// endowed cash, its actual carried balance finances a later cut and planting;
/// the first delivered invoices apply credit only after physical acceptance.
pub(crate) struct AdvanceRun {
    pub run: ContinuedRun,
    pub options: AdvanceOptions,
    pub terms: ContractTerms,
    pub source_events: Vec<ContractEvent>,
    pub before_delivery_events: Vec<ContractEvent>,
    pub final_events: Vec<ContractEvent>,
    pub early: CashReport,
    pub before_delivery: CashReport,
    pub invoicing: DeliveryInvoicingReport,
    pub cash: CashReport,
    pub instructions: Vec<DeliveryInvoiceInstruction>,
    pub harvests: Vec<HarvestBuckingReport>,
    pub ingresses: Vec<HarvestCustodyReport>,
}
impl AdvanceRun {
    pub(crate) fn new(options: AdvanceOptions) -> Self {
        let mut run = ContinuedRun::new(Options::default());
        let terms = ContractTerms {
            contract: ContractId::new("advance-financed-delivered-sale").unwrap(),
            world: run.base.endpoint.basis.world.clone(),
            form: SaleForm::Delivered,
            price: ContractPrice::Measured {
                product: run.base.market.products.named("saw").unwrap().id(),
                amount: run.base.market.money(10_000),
                per: run.base.market.quantity(1),
            },
            payment: PaymentTerms {
                net_days: 0,
                holdback: Ratio::ZERO,
            },
            valid_from: at(2029),
            valid_until: at(2034),
            available_at: at(2029),
            evidence: proof(),
        };
        let source_events = vec![ContractEvent {
            id: occurrence("source-event", 0),
            source_id: occurrence("source-cash", 0),
            at: at(2029),
            available_at: at(2029),
            evidence: proof(),
            action: ContractAction::Advance {
                cash: run.base.market.money(options.source_advance),
            },
        }];
        let early = replay(&run, &terms, &source_events, at(2029));
        let source_admission = reconcile_delivery_contract(
            &DeliveryInvoicingRequest {
                custody: &run.base.custody,
                terms: &terms,
                outlet: &NodeRef::new("mill").unwrap(),
                outlet_evidence: &proof(),
                prior_events: &source_events,
                invoices: &[],
                through: at(2031),
                as_of: at(2031),
            },
            &context(&run),
            DEFAULT_WORK_LIMIT,
        )
        .unwrap();
        let mut before_delivery_events = source_events.clone();
        if options.tail_advance != 0 {
            before_delivery_events.push(ContractEvent {
                id: occurrence("tail-event", 0),
                source_id: occurrence("tail-cash", 0),
                at: at(2032),
                available_at: at(2032),
                evidence: proof(),
                action: ContractAction::Advance {
                    cash: run.base.market.money(options.tail_advance),
                },
            });
        }
        let before_delivery = replay(&run, &terms, &before_delivery_events, at(2032));

        let physical = run.base.steps[0].growth().stands()[0]
            .opening()
            .context
            .clone();
        let mut tree = market::tree(1, 100.0);
        tree.origin = PackedOrigin::new(TreeOrigin::Planted, 100).unwrap();
        let slab = WorldTreeSlab::new(vec![(physical.list.clone(), vec![tree])]).unwrap();
        let clock = CycleClock::new(
            &slab,
            vec![DatedStepContext {
                context: physical,
                on: forest::date(2029),
            }],
        )
        .unwrap();
        let mut source = AnnualEnvironment::new(
            &run.base.policy,
            slab,
            clock,
            forest::frame(2029, 30),
            run.source.specification().clone(),
        )
        .unwrap()
        .with_commerce(
            CommercialBookSpec {
                source: evidence(243),
                available_at: at(2029),
                opening_cash: run.base.market.money(0),
                action_costs: vec![],
                carry: CommercialCarry::Included(carry(&run.base.carry)),
                capacities: vec![],
                opening_reservations: vec![],
            },
            &run.base.market.bases,
            &run.base.market.currencies,
            &run.base.market.units,
        )
        .unwrap();
        let rules = CheckedHarvestRequirements::freeze(
            run.requirements.source_rules().rules().clone(),
            &source,
        )
        .unwrap();
        let reference = FinancedReference;
        let plan = FrozenContinuation::freeze(
            &ctl(2029),
            &source,
            &reference,
            ContinuationSpec {
                source: id(242),
                available_at: at(2029),
                horizon: forest::boundary(2033),
                commerce: Some(CommercialContinuationTerms {
                    action_costs: [(cut(), 500_000), (plant(), 200_000)]
                        .into_iter()
                        .map(|(action, amount)| CommercialActionCost {
                            action,
                            window: TimeInterval::new(at(2031), at(2033)).unwrap(),
                            amount: run.base.market.money(amount),
                            source: evidence(244),
                            available_at: at(2029),
                        })
                        .collect(),
                    carry: carry(&run.tail_carry),
                    capacities: vec![],
                }),
            },
        )
        .unwrap();
        let survival = forest::survival();
        let mut source_steps = Vec::new();
        for year in 2029..2031 {
            let history: Vec<_> = source_steps.iter().collect();
            let transition = source
                .step_with_requirements_and_commerce(
                    &ctl(year),
                    &run.base.policy,
                    forest::request(year, &survival),
                    RequirementContext {
                        rules: &rules,
                        history: &history,
                        exact_work_limit: DEFAULT_WORK_LIMIT,
                    },
                    CommercialStepInput {
                        cash_reports: &[&early],
                    },
                    forest::allow,
                    forest::terms,
                    |slab, clock, stands, _| forest::observe(slab, clock, stands),
                )
                .unwrap();
            let GuardedTransition::Advanced(step) = transition else {
                panic!("funded source step")
            };
            source_steps.push(step);
        }
        let mut tail = plan
            .fork(&ctl(2031), &source, &reference)
            .unwrap()
            .into_environment();
        let source_history: Vec<_> = source_steps.iter().collect();
        let requirements =
            ContinuationRequirements::derive(&ctl(2031), &rules, &source, &source_history, &tail)
                .unwrap();
        let mut tail_steps = Vec::new();
        for year in 2031..2033 {
            let history: Vec<_> = tail_steps.iter().collect();
            let report = if year == 2031 {
                source_admission.cash_report()
            } else {
                &before_delivery
            };
            let transition = tail
                .step_with_requirements_and_commerce(
                    &ctl(year),
                    &reference,
                    forest::request(year, &survival),
                    RequirementContext {
                        rules: requirements.rules(),
                        history: &history,
                        exact_work_limit: DEFAULT_WORK_LIMIT,
                    },
                    CommercialStepInput {
                        cash_reports: &[report],
                    },
                    forest::allow,
                    forest::terms,
                    |slab, clock, stands, _| forest::observe(slab, clock, stands),
                )
                .unwrap();
            let GuardedTransition::Advanced(step) = transition else {
                panic!("advance-financed tail step")
            };
            tail_steps.push(step);
        }
        let mut custody = run.base.custody.clone();
        let mut harvests = Vec::new();
        let mut ingresses = Vec::new();
        for guarded in &tail_steps {
            for stand in guarded.step().growth().stands() {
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
                            assert_eq!(row.opening.ht_ft.fract(), 0.0);
                            let top = (row.opening.ht_ft as u32) * 3048 / 10;
                            let mut profile = run.base.market.profile(row.opening);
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
        run.source = source;
        run.source_steps = source_steps;
        run.tail = tail;
        run.tail_steps = tail_steps;
        run.requirements = requirements;
        run.options.commerce = true;
        run.base.cash = vec![source_admission.cash_report().clone()];
        run.base.invoicing = vec![source_admission];
        let deliveries = custody
            .active_lots()
            .values()
            .enumerate()
            .map(|(index, lot)| CustodyEvent {
                id: occurrence("delivery", index),
                world: run.base.endpoint.basis.world.clone(),
                at: at(2033),
                available_at: at(2033),
                evidence: haul_proof(),
                action: CustodyAction::AcceptedDelivery {
                    lot: lot.id(),
                    route: CustodyRoute {
                        digest: occurrence("route", index),
                        from: lot.location().node.clone(),
                        to: NodeRef::new("mill").unwrap(),
                        evidence: haul_proof(),
                    },
                    acceptance: haul_proof(),
                },
            })
            .collect();
        run.tail_custody = advance(&run, &custody, deliveries);
        let mut instructions: Vec<_> = run
            .tail_custody
            .exits()
            .iter()
            .enumerate()
            .map(|(index, exit)| DeliveryInvoiceInstruction {
                delivery_event: exit.event(),
                invoice: occurrence("invoice", index),
                event: occurrence("issue", index),
                issued_at: at(2033),
                available_at: at(2033),
                advance_offset: run.base.market.money(0),
                evidence: proof(),
            })
            .collect();
        let bill = |instructions: &[DeliveryInvoiceInstruction]| {
            invoice_deliveries(
                &DeliveryInvoicingRequest {
                    custody: &run.tail_custody,
                    terms: &terms,
                    outlet: &NodeRef::new("mill").unwrap(),
                    outlet_evidence: &proof(),
                    prior_events: &before_delivery_events,
                    invoices: instructions,
                    through: at(2033),
                    as_of: at(2033),
                },
                &context(&run),
                DEFAULT_WORK_LIMIT,
            )
            .unwrap()
        };
        let unoffset = bill(&instructions);
        let mut remaining = options
            .apply
            .unwrap_or(options.source_advance + options.tail_advance);
        for instruction in &mut instructions {
            let invoice = unoffset
                .cash_report()
                .invoices()
                .iter()
                .find(|invoice| invoice.invoice() == instruction.invoice)
                .unwrap();
            let applied = remaining.min(invoice.open_principal().mantissa);
            instruction.advance_offset = run.base.market.money(applied);
            remaining -= applied;
        }
        assert_eq!(remaining, 0);
        let invoicing = bill(&instructions);
        let mut final_events = before_delivery_events.clone();
        final_events.extend_from_slice(invoicing.generated_events());
        for (index, invoice) in invoicing.cash_report().invoices().iter().enumerate() {
            if invoice.open_principal().mantissa == 0 {
                continue;
            }
            final_events.push(ContractEvent {
                id: occurrence("payment-event", index),
                source_id: occurrence("payment-cash", index),
                at: at(2033),
                available_at: at(2033),
                evidence: proof(),
                action: ContractAction::Payment {
                    invoice: invoice.invoice(),
                    principal: invoice.open_principal().clone(),
                    holdback_release: run.base.market.money(0),
                },
            });
        }
        let cash = replay(&run, &terms, &final_events, at(2033));
        Self {
            run,
            options,
            terms,
            source_events,
            before_delivery_events,
            final_events,
            early,
            before_delivery,
            invoicing,
            cash,
            instructions,
            harvests,
            ingresses,
        }
    }

    pub(crate) fn replay(&self, events: &[ContractEvent]) -> CashReport {
        replay(&self.run, &self.terms, events, at(2033))
    }
    pub(crate) fn context(&self) -> ContractContext<'_> {
        context(&self.run)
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
        let contracts = [EpisodeContract {
            invoicing: &self.invoicing,
            cash: &self.cash,
        }];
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
    pub(crate) fn evaluate(&self, guarded: bool) -> Result<ContinuedEpisodeValue, TerminalError> {
        self.with_requests(|source, tail| {
            self.run.evaluate_requests(
                &report_ctl(2033),
                source,
                tail,
                &self.run.frozen(0, true),
                guarded,
            )
        })
    }
}
