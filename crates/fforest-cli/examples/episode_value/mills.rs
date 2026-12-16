//! Compare competing delivered bids and the loss of each individual outlet.
#[path = "mills/capture.rs"]
mod capture;
#[path = "mills/debtors.rs"]
mod debtors;
#[path = "mills/receipts.rs"]
mod receipts;
#[path = "mills/routes.rs"]
mod routes;
#[path = "mills/settlement.rs"]
mod settlement;
#[cfg(test)]
#[path = "mills/tests.rs"]
mod tests;
use super::{GuardedRun, Quote, fixture, fleet, guarded, payment_day, report};
use fforest_core::{
    canonical::{Canonical, Value, decode, encode, obj},
    ids::{Digest32, EvidenceRef, MarketNodeId, RoundingSiteId, UnitId},
    money::{Rounding, RoundingRule, wide::DEFAULT_WORK_LIMIT},
    time::SeasonMask,
    units::{EvidenceClass, ExactQty, MeasUnit, Ratio},
};
use fforest_market::{
    value::stand_cash::{PropertyFunding, dated_property_cash},
    woodflow::*,
};
use std::{error::Error, num::NonZeroU32};

type Result<T> = std::result::Result<T, Box<dyn Error>>;
const UNIT: UnitId = UnitId(1);

fn terms_id(inputs: &Value) -> Result<Digest32> {
    Ok(Digest32::derive("episode-mills/terms-v1", &encode(inputs)?))
}

// The identity covers the supplied inputs only. Cash and exposure are
// independently checked by the caller against the saved sale details.
pub(super) fn check_terms(bytes: &[u8]) -> Result<Value> {
    let report = decode(bytes.strip_suffix(b"\n").unwrap_or(bytes))?;
    let Some(inputs @ Value::Object(_)) = report.get("inputs") else {
        return Err("missing mill inputs".into());
    };
    let expected = terms_id(inputs)?.to_value();
    if report.get("terms") != Some(&expected) {
        return Err("mill terms do not match inputs".into());
    }
    Ok(expected)
}

fn proof(label: &str) -> HaulEvidence {
    HaulEvidence {
        source: EvidenceRef {
            digest: Digest32::derive("episode-mills/assumption", label.as_bytes()),
        },
        class: EvidenceClass::Assumed,
    }
}

struct Bid {
    node: MarketNodeId,
    price: u32,
    km: Option<u32>,
    tonnes: u32,
    paid: Option<u16>,
}

fn positive(s: &str) -> Option<u32> {
    Some(s.parse::<NonZeroU32>().ok()?.get())
}
impl Bid {
    fn parse(s: &str, mapped: bool) -> Option<Self> {
        let mut parts = s.split(':');
        let name = parts.next()?;
        if name.is_empty()
            || name.len() > 32
            || name == "landing"
            || !name.bytes().all(|b| b.is_ascii_alphanumeric())
        {
            return None;
        }
        let bid = Self {
            node: MarketNodeId::new(name).ok()?,
            price: positive(parts.next()?)?,
            km: if mapped {
                None
            } else {
                Some(positive(parts.next()?)?)
            },
            tonnes: parts.next()?.parse().ok()?,
            paid: payment_day(parts.next()?)?,
        };
        parts.next().is_none().then_some(bid)
    }
    fn terms(&self) -> Value {
        obj([
            ("mill", Value::str(self.node.as_str())),
            ("bid_cents_per_tonne", Value::Int(self.price.into())),
            (
                "km",
                self.km.map_or(Value::Null, |km| Value::Int(km.into())),
            ),
            ("tonnes", Value::Int(self.tonnes.into())),
            (
                "paid_day",
                self.paid.map_or(Value::Null, |d| Value::Int(d.into())),
            ),
        ])
    }
}

pub(super) struct Market {
    funds: Option<PropertyFunding>,
    shift: fleet::Shift,
    bps: u16,
    freight: u32,
    bids: Vec<Bid>,
    roads: Option<Box<routes::Source>>,
    capture: Option<capture::Terms>,
    debtors: Option<debtors::Limits>,
    receipt_pv: bool,
    full_cut: bool,
}

impl Market {
    pub(super) fn parse(args: &[String]) -> Option<Self> {
        let (funds, args) = match args {
            [flag, opening, floor, rest @ ..] if flag == "--funds" => (
                Some(PropertyFunding {
                    opening_cents: opening.parse().ok()?,
                    floor_cents: floor.parse().ok()?,
                }),
                rest,
            ),
            _ => (None, args),
        };
        let [trucks, queue, rate, freight, offers @ ..] = args else {
            return None;
        };
        let freight = positive(freight)?;
        let (offers, roads) = match offers.iter().position(|a| a == "--roads") {
            Some(i) => (
                &offers[..i],
                Some(Box::new(routes::Source::parse(&offers[i + 1..])?)),
            ),
            None => (offers, None),
        };
        let (offers, capture, limits) = match offers
            .iter()
            .position(|a| a == "--capture" || a == "--debtors")
        {
            Some(i) if offers[i] == "--capture" => (
                &offers[..i],
                Some(capture::Terms::parse(&offers[i + 1..], freight)?),
                None,
            ),
            Some(i) => (&offers[..i], None, Some(&offers[i + 1..])),
            None => (offers, None, None),
        };
        let full_cut = offers.last().is_some_and(|s| s == "--full-cut");
        if full_cut && limits.is_none() {
            return None;
        }
        let receipt_pv = full_cut || offers.last().is_some_and(|s| s == "--receipt-pv");
        let offers = &offers[..offers.len() - usize::from(receipt_pv)];
        if !(1..=5).contains(&offers.len()) || (receipt_pv && capture.is_some()) {
            return None;
        }
        let mut bids = offers
            .iter()
            .map(|s| Bid::parse(s, roads.is_some()))
            .collect::<Option<Vec<_>>>()?;
        bids.sort_by(|a, b| a.node.cmp(&b.node));
        if bids.windows(2).any(|w| w[0].node == w[1].node)
            || (receipt_pv && bids.iter().any(|b| b.paid.is_none()))
        {
            return None;
        }
        let debtors = match limits {
            None => None,
            Some(rows) => Some(debtors::Limits::parse(
                rows,
                &bids,
                funds.filter(|_| full_cut),
            )?),
        };
        Some(Self {
            funds,
            shift: fleet::Shift::parse(1, trucks, queue)?,
            bps: rate.parse().ok().filter(|v| *v <= 10000)?,
            freight,
            bids,
            roads,
            capture,
            debtors,
            receipt_pv,
            full_cut,
        })
    }

    pub(super) fn evaluate(self) -> Result<Value> {
        let rate = Ratio::new(i64::from(self.bps), 10000)?;
        let hold = GuardedRun::before_sale(false, false, 366, rate);
        let frozen = hold.frozen(true);
        let mut harvest = GuardedRun::before_sale(true, true, 366, rate);
        let f = &harvest.cash.market;
        let [ingress] = harvest.cash.ingresses.as_slice() else {
            return Err("expected one cut".into());
        };
        let as_of = fixture::day(1);
        let date = as_of.to_civil().0;
        let season = SeasonMask(1 << (date.month() - 1));
        let scope = AllocationScope {
            product: f
                .products
                .named("saw")
                .ok_or("missing sawlog product")?
                .id(),
            period: AllocationPeriod::new(
                date,
                date.checked_add_days(1).ok_or("invalid shift date")?,
            )?,
            as_of,
            per: HaulDenominator::new(
                f.measure.clone(),
                f.units
                    .bind_exact(ExactQty::new(1, 0, MeasUnit(4)), f.measure.bases.clone())?,
            )?,
            quantity_rounding: Rounding {
                rule: RoundingRule::HalfEven,
                scale: 0,
                site: RoundingSiteId::new("episode.mill-tonnes")?,
            },
        };
        let network = routes::Network::load(self.roads.as_deref(), &self.bids, season)?;
        let stocks = ingress.allocation_stocks(network.unit, scope.product)?;
        let cut = guarded::tonnes(f, ingress.commercial_quantity())?;
        if stocks.len() != 2 || stocks.len() != ingress.lots().len() {
            return Err("expected two commercial sawlog lots".into());
        }
        let capacity = self.shift.capacity(&harvest.cash)?;
        let limit = guarded::tonnes(f, capacity.total_capacity())?;
        let mut inputs = vec![
            ("ingress", ingress.digest().to_value()),
            ("cut_tonnes", Value::Int(cut)),
            ("fleet", capacity.digest()?.to_value()),
            (
                "trips_per_truck",
                Value::Int(capacity.trips_per_truck_day().to_i128()?),
            ),
            ("capacity_tonnes", Value::Int(limit)),
            ("annual_bps", Value::Int(self.bps.into())),
            (
                "freight_cents_per_tonne_km",
                Value::Int(self.freight.into()),
            ),
            (
                "bids",
                Value::Array(self.bids.iter().map(Bid::terms).collect()),
            ),
        ];
        if let Some(limits) = &self.debtors {
            inputs.push(("debtor_limits", limits.inputs()));
        }
        let quotes = self
            .bids
            .iter()
            .map(|b| routes::assess(b, self.freight, f, &scope, season, &network))
            .collect::<Result<Vec<_>>>()?;
        if let Some(source) = &self.roads {
            inputs.push(("roads", network.binding(source, date.month(), &quotes)?));
        }
        let inputs = obj(inputs);
        let terms = terms_id(&inputs)?;
        let sensitivity = self
            .capture
            .map(|terms| terms.prepare(&harvest.cash, &self.bids, &scope, season, &network))
            .transpose()?;
        let routes = quotes
            .iter()
            .map(|q| AllocationRoute {
                economics: &q.economics,
                assessment: &q.assessment,
            })
            .collect::<Vec<_>>();
        let fleet = [DatedFleetInput {
            fleet: fixture::id(224),
            capacity: &capacity,
            operating_days: &[date],
            available_at: fixture::day(0),
            evidence: proof("one-shared-shift"),
        }];
        let prices = self
            .receipt_pv
            .then(|| receipts::Prices::new(&harvest.cash, &self.bids, &quotes))
            .transpose()?;
        let mut cases = Vec::new();
        let mut dated = Vec::new();
        let mut complete = Vec::new();
        let mut deadlines = None;
        let mut baseline = [None; 2];
        for closed in std::iter::once(None).chain(self.bids.iter().map(|b| Some(&b.node))) {
            // Both arms use the same fixed unit and money tables. Keep
            // their immutable source independent of each harvest replay.
            let f = &hold.cash.market;
            let outlets = self
                .bids
                .iter()
                .map(|bid| OutletHeadroom {
                    node: bid.node.clone(),
                    product: scope.product,
                    period: scope.period,
                    quantity: f.quantity(bid.tonnes.into()),
                    running_shifts: 1,
                    adjustments: if Some(&bid.node) == closed {
                        vec![OutletAdjustment {
                            available_at: fixture::day(0),
                            effect: OutletEffect::Closure { from: date },
                            evidence: proof("closure"),
                        }]
                    } else {
                        Vec::new()
                    },
                    evidence: proof("supplied-volume"),
                })
                .collect::<Vec<_>>();
            let allocate = |outlets: &[OutletHeadroom]| {
                allocate_fixed_with_fleet(
                    &AllocationRequest {
                        scope: &scope,
                        stocks: &stocks,
                        outlets,
                        routes: &routes,
                    },
                    &fleet,
                    &f.units,
                    &f.bases,
                    &f.currencies,
                    DEFAULT_WORK_LIMIT,
                )
            };
            let physical = allocate(&outlets)?;
            let replay = |tonnes: &[i128], label: &str| -> Result<_> {
                // Let the original allocator divide the selected quantities
                // between actual lots, verifying fleet and route eligibility.
                let mut outlets = outlets.clone();
                for (outlet, &n) in outlets.iter_mut().zip(tonnes) {
                    outlet.quantity = f.quantity(n);
                    outlet.evidence = proof(label);
                }
                let plan = allocate(&outlets)?;
                for (bid, &n) in self.bids.iter().zip(tonnes) {
                    if !plan
                        .headrooms()
                        .iter()
                        .any(|r| r.node == bid.node && r.allocated.value().mantissa == n)
                    {
                        return Err("buyer selection and physical replay differ".into());
                    }
                }
                Ok(plan)
            };
            let select = |prices: Option<&receipts::Prices>| -> Result<_> {
                // Measure the credit gap against this objective's own winner.
                // Its chosen quantities must never replace the outlet caps
                // when searching for alternatives within shared limits.
                let original = if let Some(prices) = prices {
                    replay(
                        &prices.allocate(&self.bids, &quotes, &physical)?,
                        "simulated-dated-receipts",
                    )?
                } else {
                    physical.clone()
                };
                let Some(limits) = &self.debtors else {
                    return Ok((original, None));
                };
                let (tonnes, buyers) =
                    limits.select(&self.bids, &quotes, &physical, &original, prices)?;
                let plan = replay(
                    &tonnes,
                    if prices.is_some() {
                        "simulated-dated-buyer-limit"
                    } else {
                        "simulated-buyer-limit"
                    },
                )?;
                let exposure = obj([
                    ("status", Value::str("Sim, not booked")),
                    (
                        "timing",
                        Value::str("day 1 invoices before same-day collections"),
                    ),
                    ("unconstrained_allocation", original.digest()?.to_value()),
                    ("buyers", buyers),
                ]);
                Ok((plan, Some(exposure)))
            };
            let nominal = select(None)?;
            let alternative = prices.as_ref().map(|p| select(Some(p))).transpose()?;
            let closed = closed.map_or(Value::Null, |n| Value::str(n.as_str()));
            let settle = |harvest: &mut GuardedRun,
                          plan: &AllocationReport,
                          availability: &AllocationReport|
             -> Result<_> {
                // Each replay starts at the immutable ingress. Replace all prior
                // exits and cash together before asking the paired scorer.
                let sales = settlement::ship(&mut harvest.cash, plan, &self.bids, &quotes, terms)?;
                let balances =
                    settlement::reconcile(&harvest.cash, plan, availability, &self.bids, &quotes)?;
                let shipped = plan.total_allocated().value().mantissa;
                let stranded = plan.total_stranded().value().mantissa;
                if shipped > limit
                    || cut != shipped + stranded
                    || plan.total_cut().value().mantissa != cut
                {
                    return Err("cut or shared shift does not balance".into());
                }
                let (comparison, outcome) = report(
                    harvest,
                    &hold,
                    &frozen,
                    Quote::Mills(self.funds),
                    Some(self.bps),
                )?;
                let fields = vec![
                    ("allocation", plan.digest()?.to_value()),
                    ("custody", harvest.cash.custody.digest()?.to_value()),
                    ("mills", Value::Array(balances.mills)),
                    ("shipped_tonnes", Value::Int(shipped)),
                    ("stranded_tonnes", Value::Int(stranded)),
                    (
                        "invoiced_cents",
                        Value::Int(balances.received + balances.open),
                    ),
                    ("received_cents", Value::Int(balances.received)),
                    ("open_cents", Value::Int(balances.open)),
                    ("comparison", comparison),
                ];
                Ok((fields, sales, balances.received, outcome))
            };
            let mut original_cash = Vec::new();
            for (index, (plan, exposure)) in std::iter::once(nominal).chain(alternative).enumerate()
            {
                // Replaying a buyer-limited plan fixes each outlet to its assigned
                // load. Only the original allocation still knows the mill caps.
                let (mut fields, sales, cash, outcome) = settle(&mut harvest, &plan, &physical)?;
                let (received, preferred) = *baseline[index].get_or_insert((cash, outcome));
                let reversal = matches!(
                    (preferred, outcome),
                    ("hold", "harvest") | ("harvest", "hold")
                );
                fields.extend([
                    ("closed", closed.clone()),
                    ("lost_receipts_cents", Value::Int(received - cash)),
                    ("ranking_reversal", Value::Bool(reversal)),
                ]);
                if let Some(value) = exposure {
                    fields.push(("exposure", value));
                }
                if let Some(sensitivity) = &sensitivity {
                    fields.push((
                        "capture",
                        sensitivity.compare(&harvest.cash, sales, &self.bids, terms)?,
                    ));
                }
                if index == 0 {
                    if self.receipt_pv {
                        original_cash = std::mem::take(&mut harvest.cash.cash);
                    }
                    cases.push(obj(fields));
                } else {
                    fields.push((
                        "receipt_gain_cents",
                        capture::net_pv(&harvest.cash, &original_cash, &harvest.cash.cash, 0)?,
                    ));
                    dated.push(obj(fields));
                }
            }
            if self.full_cut {
                let limits = self.debtors.as_ref().ok_or("missing debtor limits")?;
                let prices = prices.as_ref().ok_or("missing payment dates")?;
                // The same cut and outlays apply under every closure. Take
                // only bills from the paired run, never its chosen receipts.
                if deadlines.is_none()
                    && let Some(carry) = &limits.carry
                {
                    let pair = guarded::guarded_pair(&harvest, &hold, &frozen)?;
                    deadlines = Some(carry.deadlines(pair.candidate(), &self.bids, &quotes)?);
                }
                complete.push(limits.complete(
                    (&self.bids, &quotes),
                    &physical,
                    prices,
                    deadlines.as_deref(),
                    closed,
                    |tonnes| {
                        let plan = replay(tonnes, "simulated-complete-sale")?;
                        let (fields, _, _, outcome) = settle(&mut harvest, &plan, &physical)?;
                        Ok((fields, outcome))
                    },
                )?);
            }
        }
        let mut output = vec![
            (
                "scope",
                Value::str(
                    "synthetic fixed bids, buyer deducts freight, common truck cycle, nominal netback order",
                ),
            ),
            ("inputs", inputs),
            ("terms", terms.to_value()),
            ("cases", Value::Array(cases)),
        ];
        // The owner's opening is separate from bid terms and invoice identity.
        if let Some(funds) = self.funds {
            output.push((
                "funds",
                obj([
                    ("opening_cents", funds.opening_cents.to_value()),
                    ("floor_cents", funds.floor_cents.to_value()),
                ]),
            ));
        }
        if let Some(sensitivity) = sensitivity {
            output.push(("capture_terms", sensitivity.inputs));
        }
        if let Some(carry) = self.debtors.as_ref().and_then(|l| l.carry.as_ref()) {
            output.push(("collectible", carry.inputs()));
        }
        if self.receipt_pv {
            output.push(("receipt_pv", obj([
                ("scope", Value::str("Sim, discounted net receipts at assumed payment dates, nominal buyer limits")),
                ("cases", Value::Array(dated)),
            ])));
        }
        if self.full_cut {
            output.push(("full_cut", obj([
                ("scope", Value::str("Sim, additional principal on day 0 only, held amounts unchanged, no booked cash")),
                ("cases", Value::Array(complete)),
            ])));
        }
        Ok(obj(output))
    }
}

// Use the very same operating lines that entered the paired score. Terminal
// values and outstanding principal are never spendable at dispatch.
pub(super) fn funding(
    pair: &super::PairedEpisodeValue,
    funds: PropertyFunding,
    outcome: &str,
) -> Result<Value> {
    let replay = |value: &super::EpisodeValueReport| {
        let payments = value
            .operating()
            .cash()
            .lines()
            .iter()
            .map(|row| (row.cash.settlement_at, row.cash.amount.mantissa))
            .collect::<Vec<_>>();
        dated_property_cash(fixture::day(0), funds, &payments)
    };
    let harvest = replay(pair.candidate())?;
    let hold = replay(pair.comparator())?;
    let choice = match outcome {
        "harvest" if harvest.minimum_headroom_units >= 0 => Value::str("harvest"),
        "hold" if hold.minimum_headroom_units >= 0 => Value::str("hold"),
        _ => Value::Null,
    };
    Ok(obj([
        ("funded_choice", choice),
        ("harvest", harvest.report),
        ("hold", hold.report),
    ]))
}
