#![allow(dead_code)]

use crate::{
    continued_fixture::{ContinuedRun, Options, report_ctl},
    fixture::{at, day, id},
};
use fforest_core::{
    ids::{ContractId, Digest32, EvidenceRef, NodeRef},
    money::wide::DEFAULT_WORK_LIMIT,
    time::ForestTime,
    units::{EvidenceClass, Ratio},
};
use fforest_gym::{
    policy::PolicyState,
    score::{episode::*, terminal::*},
};
use fforest_market::{contracts::*, woodflow::*};

pub(crate) fn occurrence(index: usize, stage: &str) -> Digest32 {
    Digest32::derive(
        "FMT-CAPPROG-1",
        format!("continued-inventory-{index}-{stage}").as_bytes(),
    )
}
pub(crate) fn haul_proof() -> HaulEvidence {
    HaulEvidence {
        source: EvidenceRef { digest: id(249) },
        class: EvidenceClass::Assumed,
    }
}
fn contract_proof() -> ContractEvidence {
    ContractEvidence {
        source: EvidenceRef { digest: id(250) },
        class: EvidenceClass::Assumed,
    }
}
pub(crate) fn advance(
    run: &ContinuedRun,
    opening: &CustodyState,
    events: Vec<CustodyEvent>,
) -> CustodyState {
    replay_custody(
        opening,
        &CustodyBatch {
            world: run.base.endpoint.basis.world.clone(),
            through: at(2033),
            as_of: at(2033),
            events,
        },
        &run.base.market.units,
        DEFAULT_WORK_LIMIT,
    )
    .unwrap()
    .into_next_state()
}

/// A real original cut crosses H either as unsold wood or as uninvoiced
/// accepted deliveries. Fresh tail contracts settle those exact physical lots.
pub(crate) struct InventoryRun {
    pub(crate) run: ContinuedRun,
    pub(crate) invoicing: Vec<DeliveryInvoicingReport>,
    pub(crate) cash: Vec<CashReport>,
}
impl InventoryRun {
    pub(crate) fn new(delivered_before_handoff: bool, rate: Ratio) -> Self {
        Self::with_dates(delivered_before_handoff, rate, at(2032), at(2033))
    }

    pub(crate) fn with_dates(
        delivered_before_handoff: bool,
        rate: Ratio,
        issued_at: ForestTime,
        paid_at: ForestTime,
    ) -> Self {
        let mut run = ContinuedRun::new(Options {
            cut: true,
            source_plant: true,
            settled: delivered_before_handoff,
            rate,
            ..Options::default()
        });
        if delivered_before_handoff {
            run.base.invoicing.clear();
            run.base.cash.clear();
        }
        let events = Self::deliveries(&run, at(2032));
        run.tail_custody = advance(&run, &run.base.custody, events);
        let context = ContractContext {
            products: Some(&run.base.market.products),
            quantities: &run.base.market.units,
            money_bases: &run.base.market.bases,
            currency_units: &run.base.market.currencies,
        };
        let mut invoicing = Vec::new();
        let mut cash = Vec::new();
        for (index, exit) in run.tail_custody.exits().iter().enumerate() {
            if exit.at() <= at(2031) && !delivered_before_handoff {
                continue;
            }
            let terms = ContractTerms {
                contract: ContractId::new(format!("continued-inventory-sale-{index}")).unwrap(),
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
                valid_until: at(2033),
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
                        invoice: occurrence(index, "invoice"),
                        event: occurrence(index, "issue"),
                        issued_at,
                        available_at: issued_at,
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
                id: occurrence(index, "payment-event"),
                source_id: occurrence(index, "payment-source"),
                at: paid_at,
                available_at: paid_at,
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
            invoicing,
            cash,
        }
    }

    pub(crate) fn deliveries(run: &ContinuedRun, when: ForestTime) -> Vec<CustodyEvent> {
        run.base
            .custody
            .active_lots()
            .values()
            .enumerate()
            .map(|(index, lot)| {
                let link = run.base.ingresses[0]
                    .lots()
                    .iter()
                    .find(|link| link.lot() == lot.id())
                    .unwrap();
                CustodyEvent {
                    id: occurrence(index, "delivery"),
                    world: run.base.endpoint.basis.world.clone(),
                    at: when,
                    available_at: when,
                    evidence: haul_proof(),
                    action: CustodyAction::AcceptedDelivery {
                        lot: lot.id(),
                        route: CustodyRoute {
                            digest: occurrence(index, "route"),
                            from: lot.location().node.clone(),
                            to: NodeRef::new(link.destination().outlet.as_str()).unwrap(),
                            evidence: haul_proof(),
                        },
                        acceptance: haul_proof(),
                    },
                }
            })
            .collect()
    }

    pub(crate) fn with_requests<T>(
        &self,
        f: impl FnOnce(&OperatingCashRequest<'_, PolicyState>, &OperatingCashRequest<'_, u32>) -> T,
    ) -> T {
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
