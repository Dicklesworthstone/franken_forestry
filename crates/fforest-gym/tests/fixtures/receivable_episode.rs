#![allow(dead_code)]

use crate::{
    continued_fixture::{ContinuedRun, Options as ContinuedOptions, ctl, report_ctl},
    fixture::{self, at, day, evidence, forest, id},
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
    wire::{Action, ActorFrame, DecisionTier, TierAction},
};
use fforest_market::{contracts::*, woodflow::*};

#[derive(Clone)]
pub(crate) struct ReceivableOptions {
    pub(crate) source_half: bool,
    pub(crate) source_at_h: bool,
    pub(crate) final_half: bool,
    pub(crate) no_future_payment: bool,
    pub(crate) holdback: Ratio,
    pub(crate) pay_holdback: bool,
    pub(crate) future_at: ForestTime,
    pub(crate) rate: Ratio,
    pub(crate) commerce: bool,
}
impl Default for ReceivableOptions {
    fn default() -> Self {
        Self {
            source_half: false,
            source_at_h: false,
            final_half: false,
            no_future_payment: false,
            holdback: Ratio::ZERO,
            pay_holdback: true,
            future_at: at(2032),
            rate: Ratio::ZERO,
            commerce: false,
        }
    }
}

fn proof(n: u8) -> ContractEvidence {
    ContractEvidence {
        source: EvidenceRef { digest: id(n) },
        class: EvidenceClass::Assumed,
    }
}
pub(crate) fn occurrence(contract: usize, stage: &str) -> Digest32 {
    Digest32::derive(
        "FMT-CAPPROG-1",
        format!("receivable-fixture-{contract}-{stage}").as_bytes(),
    )
}

/// All inventory is actually delivered and invoiced before H. Only settlement
/// extends beyond H; no old custody snapshot is relabelled as a tail inventory.
pub(crate) struct ReceivableRun {
    pub(crate) run: ContinuedRun,
    pub(crate) terms: Vec<ContractTerms>,
    pub(crate) source_events: Vec<Vec<ContractEvent>>,
    pub(crate) later_events: Vec<Vec<ContractEvent>>,
    pub(crate) later: Vec<CashReport>,
}
impl ReceivableRun {
    pub(crate) fn new(options: ReceivableOptions) -> Self {
        let mut run = ContinuedRun::new(ContinuedOptions {
            cut: true,
            source_plant: true,
            rate: options.rate,
            ..ContinuedOptions::default()
        });
        let mut terms = Vec::new();
        let mut source_events = Vec::new();
        let mut later_events = Vec::new();
        let mut invoicing = Vec::new();
        let mut source_cash = Vec::new();
        let mut later = Vec::new();
        let context = ContractContext {
            products: Some(&run.base.market.products),
            quantities: &run.base.market.units,
            money_bases: &run.base.market.bases,
            currency_units: &run.base.market.currencies,
        };
        for (index, lot) in run.base.ingresses[0].lots().iter().enumerate() {
            let n = 200 + u8::try_from(index).unwrap() * 10;
            let rule = ContractTerms {
                contract: ContractId::new(format!("guarded-sale-{index}")).unwrap(),
                world: run.base.endpoint.basis.world.clone(),
                form: SaleForm::Delivered,
                price: ContractPrice::Measured {
                    product: lot.destination().product,
                    amount: run.base.market.money(10_000),
                    per: run.base.market.quantity(1),
                },
                payment: PaymentTerms {
                    net_days: 60,
                    holdback: options.holdback,
                },
                valid_from: day(0),
                valid_until: at(2031),
                available_at: day(0),
                evidence: proof(n + 3),
            };
            let billed = invoice_deliveries(
                &DeliveryInvoicingRequest {
                    custody: &run.base.custody,
                    terms: &rule,
                    outlet: &NodeRef::new(lot.destination().outlet.as_str()).unwrap(),
                    outlet_evidence: &proof(n + 3),
                    prior_events: &[],
                    invoices: &[DeliveryInvoiceInstruction {
                        delivery_event: id(n),
                        invoice: id(n + 4),
                        event: id(n + 5),
                        issued_at: day(1),
                        available_at: day(1),
                        advance_offset: run.base.market.money(0),
                        evidence: proof(n + 6),
                    }],
                    through: at(2031),
                    as_of: at(2031),
                },
                &context,
                DEFAULT_WORK_LIMIT,
            )
            .unwrap();
            let invoice = &billed.cash_report().invoices()[0];
            let mut prefix = billed.generated_events().to_vec();
            let first_payment = if options.source_half {
                invoice.open_principal().mantissa / 2
            } else {
                0
            };
            if options.source_half {
                let when = if options.source_at_h {
                    at(2031)
                } else {
                    day(61)
                };
                prefix.push(ContractEvent {
                    id: occurrence(index, "source-event"),
                    source_id: occurrence(index, "source-payment"),
                    at: when,
                    available_at: when,
                    // Separate installments deliberately share documentary
                    // evidence; event/source occurrence ids remain distinct.
                    evidence: proof(250),
                    action: ContractAction::Payment {
                        invoice: invoice.invoice(),
                        principal: run.base.market.money(first_payment),
                        holdback_release: run.base.market.money(0),
                    },
                });
            }
            let source = replay_contract_cash(
                &CashReplayRequest {
                    terms: &rule,
                    events: &prefix,
                    through: at(2031),
                    as_of: at(2031),
                },
                &context,
                DEFAULT_WORK_LIMIT,
            )
            .unwrap();
            let mut events = prefix.clone();
            if !options.no_future_payment {
                let remaining = invoice.open_principal().mantissa - first_payment;
                events.push(ContractEvent {
                    id: occurrence(index, "tail-event"),
                    source_id: occurrence(index, "tail-payment"),
                    at: options.future_at,
                    available_at: options.future_at,
                    evidence: proof(250),
                    action: ContractAction::Payment {
                        invoice: invoice.invoice(),
                        principal: run.base.market.money(if options.final_half {
                            remaining / 2
                        } else {
                            remaining
                        }),
                        holdback_release: run.base.market.money(if options.pay_holdback {
                            invoice.held().mantissa
                        } else {
                            0
                        }),
                    },
                });
            }
            let ending = replay_contract_cash(
                &CashReplayRequest {
                    terms: &rule,
                    events: &events,
                    through: at(2033),
                    as_of: at(2033),
                },
                &context,
                DEFAULT_WORK_LIMIT,
            )
            .unwrap();
            terms.push(rule);
            source_events.push(prefix);
            later_events.push(events);
            invoicing.push(billed);
            source_cash.push(source);
            later.push(ending);
        }
        run.base.invoicing = invoicing;
        run.base.cash = source_cash;
        let mut result = Self {
            run,
            terms,
            source_events,
            later_events,
            later,
        };
        if options.commerce {
            result.install_commerce();
        }
        result
    }

    pub(crate) fn replay(
        &self,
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
            &ContractContext {
                products: Some(&self.run.base.market.products),
                quantities: &self.run.base.market.units,
                money_bases: &self.run.base.market.bases,
                currency_units: &self.run.base.market.currencies,
            },
            DEFAULT_WORK_LIMIT,
        )
        .unwrap()
    }

    pub(crate) fn with_requests<T>(
        &self,
        f: impl FnOnce(&OperatingCashRequest<'_, PolicyState>, &OperatingCashRequest<'_, u32>) -> T,
    ) -> T {
        let contracts: Vec<_> = self
            .run
            .base
            .invoicing
            .iter()
            .zip(&self.later)
            .map(|(invoicing, cash)| EpisodeContract { invoicing, cash })
            .collect();
        self.run.with_requests(|source, tail| {
            let tail = OperatingCashRequest {
                contracts: &contracts,
                ..tail.clone()
            };
            f(source, &tail)
        })
    }

    pub(crate) fn evaluate(&self, guarded: bool) -> Result<ContinuedEpisodeValue, TerminalError> {
        let frozen = self.run.frozen(0, true);
        self.with_requests(|source, tail| {
            self.run
                .evaluate_requests(&report_ctl(2033), source, tail, &frozen, guarded)
        })
    }

    /// Re-execute the same physical policies with an attached real account.
    /// Opening cash pays original cut/plant/carry and exactly the first tail
    /// carry. Only later supplied receipts can fund the final annual carry.
    fn install_commerce(&mut self) {
        let base = &self.run.base;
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
        let mut source = AnnualEnvironment::new(
            &base.policy,
            slab,
            clock,
            forest::frame(2029, 30),
            self.run.source.specification().clone(),
        )
        .unwrap();
        let mut costs = Vec::<CommercialActionCost>::new();
        for step in &base.steps {
            for action in step.actions() {
                let amount = match &action.proposed.action {
                    TierAction::Stand {
                        action: Action::FinalHarvest { .. },
                        ..
                    } => 500_000,
                    TierAction::Stand {
                        action: Action::Plant { .. },
                        ..
                    } => 200_000,
                    TierAction::Abstain { .. } => continue,
                    _ => 0,
                };
                if !costs
                    .iter()
                    .any(|cost| cost.action == action.proposed.action)
                {
                    costs.push(CommercialActionCost {
                        action: action.proposed.action.clone(),
                        window: TimeInterval::new(at(2029), at(2031)).unwrap(),
                        amount: base.market.money(amount),
                        source: evidence(65),
                        available_at: at(2029),
                    });
                }
            }
        }
        let carry = |rows: &[EpisodeCarryCost]| {
            rows.iter()
                .map(|row| CommercialCarryCost {
                    from: row.from,
                    to: row.to,
                    amount: row.amount.clone(),
                    source: row.source.clone(),
                    available_at: row.available_at,
                })
                .collect()
        };
        source = source
            .with_commerce(
                CommercialBookSpec {
                    source: evidence(164),
                    available_at: at(2029),
                    opening_cash: base.market.money(805_000),
                    action_costs: costs,
                    carry: CommercialCarry::Included(carry(&base.carry)),
                    capacities: vec![],
                    opening_reservations: vec![],
                },
                &base.market.bases,
                &base.market.currencies,
                &base.market.units,
            )
            .unwrap();
        let rules = CheckedHarvestRequirements::freeze(
            self.run.requirements.source_rules().rules().clone(),
            &source,
        )
        .unwrap();
        let reference = HoldReference;
        let plan = FrozenContinuation::freeze(
            &ctl(2029),
            &source,
            &reference,
            ContinuationSpec {
                source: id(169),
                available_at: at(2029),
                horizon: forest::boundary(2033),
                commerce: Some(CommercialContinuationTerms {
                    action_costs: vec![],
                    carry: carry(&self.run.tail_carry),
                    capacities: vec![],
                }),
            },
        )
        .unwrap();
        let survival = forest::survival();
        let mut source_steps = Vec::new();
        for year in [2029, 2030] {
            let history: Vec<_> = source_steps.iter().collect();
            let step = source
                .step_with_requirements_and_commerce(
                    &ctl(year),
                    &base.policy,
                    forest::request(year, &survival),
                    RequirementContext {
                        rules: &rules,
                        history: &history,
                        exact_work_limit: DEFAULT_WORK_LIMIT,
                    },
                    CommercialStepInput { cash_reports: &[] },
                    forest::allow,
                    forest::terms,
                    |slab, clock, stands, _| forest::observe(slab, clock, stands),
                )
                .unwrap();
            let GuardedTransition::Advanced(step) = step else {
                panic!("source step")
            };
            source_steps.push(step);
        }
        assert_eq!(source.commerce().unwrap().balance().mantissa, 35_000);
        let mut tail = plan
            .fork(&ctl(2031), &source, &reference)
            .unwrap()
            .into_environment();
        let history: Vec<_> = source_steps.iter().collect();
        let requirements =
            ContinuationRequirements::derive(&ctl(2031), &rules, &source, &history, &tail).unwrap();
        let mut tail_steps = Vec::new();
        for year in [2031, 2032] {
            let cash: Vec<_> = self
                .terms
                .iter()
                .zip(&self.later_events)
                .map(|(rule, events)| {
                    let available: Vec<_> = events
                        .iter()
                        .filter(|event| event.available_at <= at(year))
                        .cloned()
                        .collect();
                    self.replay(rule, &available, at(year))
                })
                .collect();
            let payments: Vec<_> = cash.iter().collect();
            let history: Vec<_> = tail_steps.iter().collect();
            let step = tail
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
                        cash_reports: &payments,
                    },
                    forest::allow,
                    forest::terms,
                    |slab, clock, stands, _| forest::observe(slab, clock, stands),
                )
                .unwrap();
            let GuardedTransition::Advanced(step) = step else {
                panic!("tail step")
            };
            tail_steps.push(step);
        }
        assert_eq!(source.slab().digest(), self.run.source.slab().digest());
        assert_eq!(tail.slab().digest(), self.run.tail.slab().digest());
        self.run.source = source;
        self.run.source_steps = source_steps;
        self.run.tail = tail;
        self.run.tail_steps = tail_steps;
        self.run.requirements = requirements;
        self.run.options.commerce = true;
        self.run.options.opening_cash = 805_000;
    }
}

struct HoldReference;
impl Controller for HoldReference {
    type State = u32;
    fn identity(&self) -> Digest32 {
        id(161)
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
        *state += 1;
        Ok(ControllerDecision {
            source: id(162),
            actions: vec![],
        })
    }
}
