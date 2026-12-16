//! Reprice exactly the loads that moved. The allocation stays frozen even
//! if the cheaper tariff would have changed which outlet won the cut.
use super::{Bid, Result, payment_day, positive, routes};
use crate::{
    bounds,
    fixture::{Run, at, day, id},
    guarded::{DeliveryTerms, replay_deliveries, tonnes},
};
use fforest_core::{
    canonical::{Canonical, Value, encode, obj},
    data_contract::{CaptureCosts, CaptureParty},
    ids::{ClaimId, ClaimRef, ContractId, Digest32, EvidenceRef},
    money::{
        DatedCash,
        discount::discount,
        wide::{DEFAULT_WORK_LIMIT, WorkBudget},
    },
    time::SeasonMask,
    units::{EvidenceClass, Ratio},
};
use fforest_gym::score::discounted_enclosure;
use fforest_market::{
    contracts::*, market::MarketContext, value::capture::*, woodflow::AllocationScope,
};

pub(super) struct Terms {
    freight: u32,
    cost: u64,
    lump: u64,
    scale: u32,
    paid: Option<u16>,
}

pub(super) struct Sensitivity {
    pub inputs: Value,
    terms: Terms,
    quotes: Vec<routes::Quote>,
    standing: CashReport,
    scaled: CashReport,
}

impl Terms {
    pub(super) fn parse(args: &[String], old: u32) -> Option<Self> {
        let [new, cost, lump, scale, paid] = args else {
            return None;
        };
        Some(Self {
            freight: positive(new).filter(|p| *p < old)?,
            cost: cost.parse().ok()?,
            lump: lump.parse().ok().filter(|v| *v > 0)?,
            scale: positive(scale)?,
            paid: payment_day(paid)?,
        })
    }

    pub(super) fn prepare(
        self,
        run: &Run,
        bids: &[Bid],
        scope: &AllocationScope,
        season: SeasonMask,
        network: &routes::Network,
    ) -> Result<Sensitivity> {
        let quotes = bids
            .iter()
            .map(|bid| routes::assess(bid, self.freight, &run.market, scope, season, network))
            .collect::<Result<Vec<_>>>()?;
        let inputs = obj([
            (
                "lower_freight_cents_per_tonne_km",
                Value::Int(self.freight.into()),
            ),
            (
                "delivered_implementation_cents",
                Value::Int(self.cost.into()),
            ),
            ("lump_sum_cents", Value::Int(self.lump.into())),
            ("scale_cents_per_tonne", Value::Int(self.scale.into())),
            (
                "stumpage_paid_day",
                self.paid.map_or(Value::Null, |p| Value::Int(p.into())),
            ),
            (
                "scope",
                Value::str(
                    "fixed loads, supplied scale at cut, buyer keeps stumpage savings, delivered cost at cut, all other incremental costs zero",
                ),
            ),
        ]);
        let standing = self.fixed(run, SaleForm::LumpSumStanding)?;
        let scaled = self.fixed(run, SaleForm::PayAsCut)?;
        Ok(Sensitivity {
            inputs,
            terms: self,
            quotes,
            standing,
            scaled,
        })
    }

    // Two independent owner sales. The downstream mill cannot alter the
    // closing amount or the quantity measured at the landing.
    fn fixed(&self, run: &Run, form: SaleForm) -> Result<CashReport> {
        let f = &run.market;
        let cut = &run.ingresses[0];
        let (n, name, price, basis) = match form {
            SaleForm::LumpSumStanding => (
                40,
                "standing",
                ContractPrice::LumpSum {
                    amount: f.money(self.lump.into()),
                },
                InvoiceBasis::Closing { at: day(0) },
            ),
            SaleForm::PayAsCut => {
                let product = cut
                    .lots()
                    .first()
                    .ok_or("empty harvest scale")?
                    .destination()
                    .product;
                if cut
                    .lots()
                    .iter()
                    .any(|lot| lot.destination().product != product)
                {
                    return Err("expected one product on the scale".into());
                }
                (
                    60,
                    "pay-as-cut",
                    ContractPrice::Measured {
                        product,
                        amount: f.money(self.scale.into()),
                        per: f.quantity(1),
                    },
                    InvoiceBasis::Measured {
                        kind: MeasurementSource::Scale,
                        product,
                        at: day(0),
                        quantity: cut.commercial_quantity().clone(),
                        lots: cut.lots().iter().map(|l| l.lot()).collect(),
                    },
                )
            }
            SaleForm::Delivered => return Err("use accepted delivery replay".into()),
        };
        let proof = ContractEvidence {
            source: EvidenceRef {
                digest: cut.digest(),
            },
            class: EvidenceClass::Assumed,
        };
        let terms = ContractTerms {
            contract: ContractId::new(name)?,
            world: run.endpoint.basis.world.clone(),
            form,
            price,
            payment: PaymentTerms {
                net_days: 60,
                holdback: Ratio::ZERO,
            },
            valid_from: day(0),
            valid_until: at(2031),
            available_at: day(0),
            evidence: proof.clone(),
        };
        let event = |key, date, action| ContractEvent {
            id: id(key),
            source_id: id(key + 1),
            at: date,
            available_at: date,
            evidence: proof.clone(),
            action,
        };
        let mut events = vec![event(
            n,
            day(0),
            ContractAction::IssueInvoice {
                invoice: id(n + 2),
                basis,
                advance_offset: f.money(0),
            },
        )];
        let ctx = ContractContext {
            products: Some(&f.products),
            quantities: &f.units,
            money_bases: &f.bases,
            currency_units: &f.currencies,
        };
        let replay = |events: &[ContractEvent]| {
            replay_contract_cash(
                &CashReplayRequest {
                    terms: &terms,
                    events,
                    through: at(2031),
                    as_of: at(2031),
                },
                &ctx,
                DEFAULT_WORK_LIMIT,
            )
        };
        let invoice = replay(&events)?;
        if let Some(paid) = self.paid {
            events.push(event(
                n + 3,
                day(i64::from(paid)),
                ContractAction::Payment {
                    invoice: id(n + 2),
                    principal: invoice.totals().open_principal.clone(),
                    holdback_release: f.money(0),
                },
            ));
            Ok(replay(&events)?)
        } else {
            Ok(invoice)
        }
    }
}

impl Sensitivity {
    pub(super) fn compare(
        &self,
        run: &Run,
        mut sales: Vec<DeliveryTerms>,
        bids: &[Bid],
        baseline: Digest32,
    ) -> Result<Value> {
        let custody = run.custody.digest()?;
        let base = Digest32::derive("episode-mills/baseline", &[baseline.0, custody.0].concat());
        let mut loads = Vec::new();
        let mut savings = 0;
        for (sale, exit) in sales.iter_mut().zip(run.custody.exits()) {
            let (bid, quote) = bids
                .iter()
                .zip(&self.quotes)
                .find(|(b, _)| b.node.as_str() == sale.outlet.as_str())
                .ok_or("missing alternative route")?;
            let quantity = tonnes(&run.market, exit.lot().quantity())?;
            let net = quote
                .eligible_price()
                .ok_or("missing lower freight price")?;
            let gain = (net - i128::from(sale.price)) * quantity;
            // A sub-cent change on a short road may leave the invoice unchanged.
            if gain < 0 || (gain == 0 && bid.km.is_some()) {
                return Err("lower freight failed to reconcile".into());
            }
            savings += gain;
            let route = quote.assessment.digest()?;
            sale.price = net.try_into()?;
            sale.paid_day = bid.paid.filter(|_| sale.price > 0);
            sale.proof.source.digest =
                Digest32::derive("episode-mills/reprice", &[base.0, route.0].concat());
            loads.push(obj([
                ("delivery", exit.event().to_value()),
                ("mill", Value::str(bid.node.as_str())),
                ("tonnes", Value::Int(quantity)),
                ("km", bid.km.map_or(Value::Null, |km| Value::Int(km.into()))),
                ("alternative_route_assessment", route.to_value()),
                ("alternative_net_cents_per_tonne", Value::Int(net)),
                ("saving_cents", Value::Int(gain)),
            ]));
        }
        let physical = Digest32::derive(
            "episode-mills/physical",
            &encode(&obj([
                ("custody", custody.to_value()),
                ("loads", Value::Array(loads.clone())),
                ("lower_freight", Value::Int(self.terms.freight.into())),
            ]))?,
        );
        let alternative = replay_deliveries(run, &run.custody, &sales)?.cash;
        let f = &run.market;
        let source = |digest| CaptureSource {
            reference: EvidenceRef { digest },
            class: EvidenceClass::Assumed,
            available_at: at(2031),
        };
        let cost = i128::from(self.terms.cost);
        let bridge = |fixed: Option<&CashReport>| -> Result<Value> {
            let (rule, cash, charge, terms, before, after) = if let Some(report) = fixed {
                let same = std::slice::from_ref(report);
                (
                    CaptureRule::FixedStumpage {
                        beneficiary: CaptureParty::Buyer,
                    },
                    OwnerCash::ContractDifference {
                        baseline: report,
                        alternative: report,
                    },
                    0,
                    report.digest(),
                    same,
                    same,
                )
            } else {
                (
                    CaptureRule::DeliveredSale,
                    OwnerCash::MatchedDeliveries {
                        baseline: &run.cash,
                        alternative: &alternative,
                    },
                    cost,
                    base,
                    run.cash.as_slice(),
                    alternative.as_slice(),
                )
            };
            let costs = CaptureCosts {
                implementation: f.money(charge),
                transaction: f.money(0),
                working_capital: f.money(0),
                financing: f.money(0),
                inventory_exposure: f.money(0),
                counterparty_risk: f.money(0),
            };
            let result = capture_value(
                &CaptureRequest {
                    baseline: terms,
                    physical: ClaimRef {
                        id: ClaimId(physical),
                        assessment: None,
                    },
                    world: &run.endpoint.basis.world,
                    cash_basis: &run.endpoint.basis.cash,
                    through: at(2031),
                    as_known_at: at(2031),
                    surplus: CaptureSurplus::Supplied(&f.money(savings)),
                    rule,
                    cash,
                    costs: &costs,
                    physical_source: &source(physical),
                    capture_source: &source(terms),
                    cost_source: &source(Digest32::derive(
                        "episode-mills/cost",
                        &charge.to_be_bytes(),
                    )),
                },
                &MarketContext {
                    quantities: &f.units,
                    money_bases: &f.bases,
                    currency_units: &f.currencies,
                },
                &run.endpoint.rounding,
                DEFAULT_WORK_LIMIT,
            )?;
            let checked = result.bridge();
            let old = balance(before);
            let new = balance(after);
            if new.gross - old.gross != checked.owner_allocation().mantissa
                || new.cash - old.cash != checked.owner_cash().mantissa
                || new.open + new.cash != new.gross
                || old.open + old.cash != old.gross
            {
                return Err("capture does not reconcile to invoices and receipts".into());
            }
            Ok(obj([
                ("capture_report", result.digest().to_value()),
                (
                    "owner_allocation_cents",
                    Value::Int(checked.owner_allocation().mantissa),
                ),
                (
                    "buyer_allocation_cents",
                    Value::Int(
                        checked
                            .party_splits()
                            .iter()
                            .find(|(party, _)| *party == CaptureParty::Buyer)
                            .map_or(0, |(_, m)| m.mantissa),
                    ),
                ),
                (
                    "owner_cash_change_cents",
                    Value::Int(checked.owner_cash().mantissa),
                ),
                ("implementation_cents", Value::Int(charge)),
                (
                    "net_change_cents",
                    Value::Int(checked.net_after_costs_and_risk().mantissa),
                ),
                ("net_change_pv_cents", net_pv(run, before, after, charge)?),
                ("baseline", old.report),
                ("alternative", new.report),
            ]))
        };
        Ok(obj([
            ("physical", physical.to_value()),
            ("loads", Value::Array(loads)),
            ("total_surplus_cents", Value::Int(savings)),
            ("lump_sum", bridge(Some(&self.standing))?),
            ("pay_as_cut", bridge(Some(&self.scaled))?),
            ("delivered", bridge(None)?),
        ]))
    }
}

struct Balance {
    gross: i128,
    cash: i128,
    open: i128,
    report: Value,
}

fn balance(reports: &[CashReport]) -> Balance {
    let mut gross = 0;
    let mut cash = 0;
    let mut open = 0;
    let mut receipts = Vec::new();
    for report in reports {
        gross += report.totals().invoiced_gross.mantissa;
        cash += report.totals().actual_cash.mantissa;
        open += report.totals().open_principal.mantissa;
        receipts.extend(report.cashflows().iter().map(|p| {
            obj([
                ("settled_at", p.settlement_at.to_value()),
                ("cents", Value::Int(p.amount.mantissa)),
            ])
        }));
    }
    Balance {
        gross,
        cash,
        open,
        report: obj([
            ("invoiced_cents", Value::Int(gross)),
            ("received_cents", Value::Int(cash)),
            ("open_cents", Value::Int(open)),
            ("receipts", Value::Array(receipts)),
        ]),
    }
}

pub(super) fn net_pv(
    run: &Run,
    before: &[CashReport],
    after: &[CashReport],
    cost: i128,
) -> Result<Value> {
    let f = &run.market;
    // Net receipts on the same day before discounting so an unchanged
    // payment cancels exactly even at fractional-year horizons.
    let mut by_date = std::collections::BTreeMap::from([(day(0), -cost)]);
    for receipt in before.iter().flat_map(CashReport::cashflows) {
        *by_date.entry(receipt.settlement_at).or_default() -= receipt.amount.mantissa;
    }
    for receipt in after.iter().flat_map(CashReport::cashflows) {
        *by_date.entry(receipt.settlement_at).or_default() += receipt.amount.mantissa;
    }
    let flows = by_date
        .into_iter()
        .map(|(settlement_at, amount)| DatedCash {
            amount: f.money(amount),
            settlement_at,
        })
        .collect::<Vec<_>>();
    let pv = discount(
        &flows,
        &run.endpoint.rate,
        &f.bases,
        &f.currencies,
        Some(&run.endpoint.rounding),
        DEFAULT_WORK_LIMIT,
    )?;
    Ok(bounds(&discounted_enclosure(
        &pv,
        &f.bases,
        &f.currencies,
        &mut WorkBudget::default(),
    )?))
}
