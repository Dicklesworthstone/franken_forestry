#![allow(dead_code)]

use crate::{
    continued_fixture::{ContinuedRun, Options, report_ctl},
    fixture::{at, day, id},
    inventory_fixture::{InventoryRun, advance},
};
use fforest_core::{
    ids::{ContractId, Digest32, EvidenceRef},
    money::wide::DEFAULT_WORK_LIMIT,
    time::ForestTime,
    units::{EvidenceClass, Ratio},
};
use fforest_gym::{
    policy::PolicyState,
    score::{episode::*, terminal::*},
};
use fforest_market::{contracts::*, woodflow::*};

pub(crate) fn occurrence(stage: &str) -> Digest32 {
    Digest32::derive(
        "FMT-CAPPROG-1",
        format!("recurring-inventory-{stage}").as_bytes(),
    )
}
pub(crate) fn proof() -> ContractEvidence {
    ContractEvidence {
        source: EvidenceRef { digest: id(250) },
        class: EvidenceClass::Assumed,
    }
}

pub(crate) struct RecurringOptions {
    pub(crate) delivered_before_handoff: bool,
    pub(crate) source_paid: bool,
    pub(crate) pay_new: bool,
    pub(crate) issued_at: ForestTime,
    pub(crate) paid_at: ForestTime,
    pub(crate) rate: Ratio,
}
impl Default for RecurringOptions {
    fn default() -> Self {
        Self {
            delivered_before_handoff: false,
            source_paid: true,
            pay_new: true,
            issued_at: at(2032),
            paid_at: at(2033),
            rate: Ratio::ZERO,
        }
    }
}

/// Two real harvest lots share one delivered-sale contract. One is invoiced
/// before H; the second is invoiced on the cumulative custody after H. Both the
/// original receipt and any new receipts remain in one complete cash replay.
pub(crate) struct RecurringRun {
    pub(crate) run: ContinuedRun,
    pub(crate) terms: ContractTerms,
    pub(crate) source_events: Vec<ContractEvent>,
    pub(crate) later_events: Vec<ContractEvent>,
    pub(crate) invoicing: DeliveryInvoicingReport,
    pub(crate) cash: CashReport,
}

fn context(run: &ContinuedRun) -> ContractContext<'_> {
    ContractContext {
        products: Some(&run.base.market.products),
        quantities: &run.base.market.units,
        money_bases: &run.base.market.bases,
        currency_units: &run.base.market.currencies,
    }
}

fn bill(
    run: &ContinuedRun,
    terms: &ContractTerms,
    custody: &CustodyState,
    prior_events: &[ContractEvent],
    source: bool,
    issued_at: ForestTime,
) -> DeliveryInvoicingReport {
    let exit = &custody.exits()[usize::from(!source)];
    invoice_deliveries(
        &DeliveryInvoicingRequest {
            custody,
            terms,
            outlet: &exit.route().to,
            outlet_evidence: &proof(),
            prior_events,
            invoices: &[DeliveryInvoiceInstruction {
                delivery_event: exit.event(),
                invoice: occurrence(if source {
                    "source-invoice"
                } else {
                    "new-invoice"
                }),
                event: occurrence(if source { "source-issue" } else { "new-issue" }),
                issued_at,
                available_at: issued_at,
                advance_offset: run.base.market.money(0),
                evidence: proof(),
            }],
            through: if source { at(2031) } else { at(2033) },
            as_of: if source { at(2031) } else { at(2033) },
        },
        &context(run),
        DEFAULT_WORK_LIMIT,
    )
    .unwrap()
}

impl RecurringRun {
    pub(crate) fn new(options: RecurringOptions) -> Self {
        let mut run = ContinuedRun::new(Options {
            cut: true,
            source_plant: true,
            settled: options.delivered_before_handoff,
            rate: options.rate,
            ..Options::default()
        });
        let original = &run.base.custody.exits()[0];
        let terms = ContractTerms {
            contract: ContractId::new("continued-recurring-sale").unwrap(),
            world: run.base.endpoint.basis.world.clone(),
            form: SaleForm::Delivered,
            price: ContractPrice::Measured {
                product: original.lot().product(),
                amount: run.base.market.money(10_000),
                per: run.base.market.quantity(1),
            },
            payment: PaymentTerms {
                net_days: 60,
                holdback: Ratio::ZERO,
            },
            valid_from: day(0),
            valid_until: if options.delivered_before_handoff {
                at(2031)
            } else {
                at(2033)
            },
            available_at: day(0),
            evidence: proof(),
        };
        let source_invoice = bill(&run, &terms, &run.base.custody, &[], true, day(1));
        let mut source_events = source_invoice.generated_events().to_vec();
        if options.source_paid {
            source_events.push(ContractEvent {
                id: occurrence("source-payment-event"),
                source_id: occurrence("source-payment-occurrence"),
                at: day(61),
                available_at: day(61),
                evidence: proof(),
                action: ContractAction::Payment {
                    invoice: occurrence("source-invoice"),
                    principal: source_invoice.cash_report().invoices()[0]
                        .open_principal()
                        .clone(),
                    holdback_release: run.base.market.money(0),
                },
            });
        }
        let source_cash = replay_contract_cash(
            &CashReplayRequest {
                terms: &terms,
                events: &source_events,
                through: at(2031),
                as_of: at(2031),
            },
            &context(&run),
            DEFAULT_WORK_LIMIT,
        )
        .unwrap();
        run.base.invoice_events = source_invoice.generated_events().to_vec();
        run.base.terms = Some(terms.clone());
        run.base.invoicing = vec![source_invoice];
        run.base.cash = vec![source_cash];

        let deliveries = InventoryRun::deliveries(&run, at(2032));
        run.tail_custody = advance(&run, &run.base.custody, deliveries);
        assert_eq!(run.tail_custody.exits().len(), 2);
        let first = &run.tail_custody.exits()[0];
        let second = &run.tail_custody.exits()[1];
        assert_eq!(first.lot().product(), second.lot().product());
        assert_eq!(first.route().to, second.route().to);
        let invoicing = bill(
            &run,
            &terms,
            &run.tail_custody,
            &source_events,
            false,
            options.issued_at,
        );
        let mut later_events = source_events.clone();
        later_events.extend_from_slice(invoicing.generated_events());
        for invoice in invoicing.cash_report().invoices() {
            let old = invoice.invoice() == occurrence("source-invoice");
            if invoice.open_principal().mantissa == 0 || (!old && !options.pay_new) {
                continue;
            }
            later_events.push(ContractEvent {
                id: occurrence(if old {
                    "old-tail-payment-event"
                } else {
                    "new-payment-event"
                }),
                source_id: occurrence(if old {
                    "old-tail-payment-occurrence"
                } else {
                    "new-payment-occurrence"
                }),
                at: options.paid_at,
                available_at: options.paid_at,
                evidence: proof(),
                action: ContractAction::Payment {
                    invoice: invoice.invoice(),
                    principal: invoice.open_principal().clone(),
                    holdback_release: run.base.market.money(0),
                },
            });
        }
        let cash = replay_contract_cash(
            &CashReplayRequest {
                terms: &terms,
                events: &later_events,
                through: at(2033),
                as_of: at(2033),
            },
            &context(&run),
            DEFAULT_WORK_LIMIT,
        )
        .unwrap();
        Self {
            run,
            terms,
            source_events,
            later_events,
            invoicing,
            cash,
        }
    }

    pub(crate) fn replay(&self, terms: &ContractTerms, events: &[ContractEvent]) -> CashReport {
        replay_contract_cash(
            &CashReplayRequest {
                terms,
                events,
                through: at(2033),
                as_of: at(2033),
            },
            &context(&self.run),
            DEFAULT_WORK_LIMIT,
        )
        .unwrap()
    }

    pub(crate) fn reinvoice(
        &self,
        terms: &ContractTerms,
        prior_events: &[ContractEvent],
        issued_at: ForestTime,
    ) -> DeliveryInvoicingReport {
        bill(
            &self.run,
            terms,
            &self.run.tail_custody,
            prior_events,
            false,
            issued_at,
        )
    }

    pub(crate) fn with_requests<T>(
        &self,
        f: impl FnOnce(&OperatingCashRequest<'_, PolicyState>, &OperatingCashRequest<'_, u32>) -> T,
    ) -> T {
        let contracts = [EpisodeContract {
            invoicing: &self.invoicing,
            cash: &self.cash,
        }];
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
