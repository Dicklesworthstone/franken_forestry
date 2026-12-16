//! Consume awards in allocator order against the original lot order.
//! An award may cross a lot boundary and a lot may supply several mills.
use super::{Bid, Result, routes::Quote};
use crate::{
    fixture::{self, Run, at, day},
    guarded::{DeliveryTerms, settle_deliveries, tonnes},
};
use fforest_core::{
    canonical::{Canonical, Value, obj},
    ids::{Digest32, EvidenceRef, LotId, NodeRef},
    money::wide::DEFAULT_WORK_LIMIT,
    units::EvidenceClass,
};
use fforest_market::{contracts::ContractEvidence, woodflow::*};

pub(super) fn ship(
    run: &mut Run,
    plan: &AllocationReport,
    bids: &[Bid],
    quotes: &[Quote],
    terms: Digest32,
) -> Result<Vec<DeliveryTerms>> {
    let ingress = &run.ingresses[0];
    let allocation = plan.digest()?;
    let world = run.endpoint.basis.world.clone();
    let event = |id, action| CustodyEvent {
        id,
        world: world.clone(),
        at: day(1),
        available_at: day(1),
        evidence: HaulEvidence {
            source: EvidenceRef { digest: allocation },
            class: EvidenceClass::Assumed,
        },
        action,
    };
    let mut events = Vec::new();
    let mut sales = Vec::new();
    let mut awards = plan
        .allocated()
        .iter()
        .map(|a| (a, a.quantity.value().mantissa))
        .peekable();
    for link in ingress.lots() {
        let mut left = tonnes(&run.market, link.quantity())?;
        let mut pieces = Vec::new();
        while left > 0 {
            let Some((award, room)) = awards.peek_mut() else {
                pieces.push((left, None));
                break;
            };
            let load = left.min(*room);
            pieces.push((load, Some(*award)));
            left -= load;
            *room -= load;
            if *room == 0 {
                awards.next();
            }
        }
        let parent = link.lot();
        let mut ids = vec![parent];
        if pieces.len() > 1 {
            let LotId(Digest32(origin)) = parent;
            let mut key = [origin, allocation.0].concat();
            let split = Digest32::derive("episode-mills/split", &key);
            ids.clear();
            let mut children = Vec::new();
            for (index, (amount, _)) in pieces.iter().enumerate() {
                key.push(u8::try_from(index)?);
                let id = LotId(Digest32::derive("episode-mills/share", &key));
                key.pop();
                ids.push(id);
                children.push(LotShare::new(id, run.market.quantity(*amount)));
            }
            events.push(event(
                split,
                CustodyAction::Split {
                    lot: parent,
                    children,
                },
            ));
        }
        for (lot, (_, award)) in ids.into_iter().zip(pieces) {
            let Some(award) = award else { continue };
            let (bid, quote) = bids
                .iter()
                .zip(quotes)
                .find(|(b, _)| b.node == award.outlet)
                .ok_or("unquoted buyer")?;
            if award.route_assessment != quote.assessment.digest()? {
                return Err("award changed route".into());
            }
            let price = u32::try_from(quote.eligible_price().ok_or("ineligible award")?)?;
            let outlet = NodeRef::new(bid.node.as_str())?;
            // Ten fixture IDs per delivery. Two lots and five outlets
            // yield at most six nonempty intersections.
            let n = 100 + 10 * u8::try_from(sales.len())?;
            events.push(event(
                fixture::id(n),
                CustodyAction::AcceptedDelivery {
                    lot,
                    route: CustodyRoute {
                        from: award.landing.clone(),
                        to: outlet.clone(),
                        digest: award.route_assessment,
                        evidence: HaulEvidence {
                            source: EvidenceRef {
                                digest: award.route_assessment,
                            },
                            class: award.evidence.clone(),
                        },
                    },
                    acceptance: HaulEvidence {
                        source: EvidenceRef {
                            digest: fixture::id(n + 2),
                        },
                        class: EvidenceClass::Assumed,
                    },
                },
            ));
            sales.push(DeliveryTerms {
                n,
                contract: format!("mill-{}-{n}", bid.node.as_str()),
                outlet,
                price,
                paid_day: bid.paid.filter(|_| price > 0),
                quoted_at: day(0),
                proof: ContractEvidence {
                    source: EvidenceRef { digest: terms },
                    class: EvidenceClass::Assumed,
                },
            });
        }
    }
    if awards.next().is_some() {
        return Err("awards exceed original cut".into());
    }
    let closing = replay_custody(
        ingress.state(),
        &CustodyBatch {
            world,
            through: at(2031),
            as_of: at(2031),
            events,
        },
        &run.market.units,
        DEFAULT_WORK_LIMIT,
    )?
    .into_next_state();
    settle_deliveries(run, closing, &sales)?;
    Ok(sales)
}

#[derive(Default)]
pub(super) struct Balances {
    pub mills: Vec<Value>,
    pub received: i128,
    pub open: i128,
}

pub(super) fn reconcile(
    run: &Run,
    plan: &AllocationReport,
    availability: &AllocationReport,
    bids: &[Bid],
    quotes: &[Quote],
) -> Result<Balances> {
    let mut result = Balances::default();
    let mut shipped = 0;
    let mut remaining = 0;
    for lot in run.custody.active_lots().values() {
        remaining += tonnes(&run.market, lot.quantity())?;
    }
    let mut counted = 0;
    for (bid, quote) in bids.iter().zip(quotes) {
        let room = plan
            .headrooms()
            .iter()
            .find(|h| h.node == bid.node)
            .ok_or("missing headroom")?;
        let available = availability
            .headrooms()
            .iter()
            .find(|h| h.node == bid.node)
            .ok_or("missing physical headroom")?
            .rounded_headroom
            .value()
            .mantissa;
        let mut sent = 0;
        let mut paid = 0;
        let mut open = 0;
        for (exit, cash) in run.custody.exits().iter().zip(&run.cash) {
            if exit.route().to.as_str() != bid.node.as_str() {
                continue;
            }
            let [invoice] = cash.invoices() else {
                return Err("missing delivery invoice".into());
            };
            let load = tonnes(&run.market, exit.lot().quantity())?;
            let gross = invoice.gross().mantissa;
            let received = cash.totals().actual_cash.mantissa;
            let due = invoice.open_principal().mantissa;
            let settled = match cash.receipts() {
                [] => None,
                [r] => Some(r.cash().settlement_at),
                _ => return Err("unexpected payment count".into()),
            };
            if invoice.operational_source() != exit.event()
                || gross != quote.invoice(load)?
                || received + due != gross
                || settled != bid.paid.filter(|_| gross > 0).map(|d| day(i64::from(d)))
            {
                return Err("delivery, freight or settlement does not reconcile".into());
            }
            sent += load;
            paid += received;
            open += due;
            counted += 1;
        }
        if room.allocated.value().mantissa != sent
            || sent > room.rounded_headroom.value().mantissa
            || sent > available
        {
            return Err("accepted load does not match mill allocation".into());
        }
        shipped += sent;
        result.received += paid;
        result.open += open;
        result.mills.push(obj([
            ("mill", Value::str(bid.node.as_str())),
            ("route", quote.assessment.digest()?.to_value()),
            (
                "net_cents_per_tonne",
                quote.net.map_or(Value::Null, Value::Int),
            ),
            ("available_tonnes", Value::Int(available)),
            ("assigned_tonnes", Value::Int(sent)),
            ("invoiced_cents", Value::Int(paid + open)),
            ("received_cents", Value::Int(paid)),
            ("open_cents", Value::Int(open)),
        ]));
    }
    if counted != run.cash.len()
        || counted != run.custody.exits().len()
        || shipped != plan.total_allocated().value().mantissa
        || remaining != plan.total_stranded().value().mantissa
    {
        return Err("custody and allocation differ".into());
    }
    Ok(result)
}
