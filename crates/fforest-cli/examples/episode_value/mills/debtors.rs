//! Supplied Sim exposure limits. The shift issues all new invoices before
//! any day-one receipts. Old collections affect room, never the cut's score.
use super::{AllocationReport, Bid, Result, Value, obj, receipts::Prices, routes::Quote};
use std::collections::{BTreeMap, BTreeSet};

#[path = "debtors/complete.rs"]
mod complete;

struct Buyer {
    name: String,
    limit: i128,
    principal: i128,
    held: i128,
    paid: i128,
    released: i128,
    day: u16,
    mills: BTreeSet<String>,
}

impl Buyer {
    fn parse(input: &str) -> Option<Self> {
        let fields = input.split(':').collect::<Vec<_>>();
        let &[name, cap, open, held, paid, released, day, mills] = fields.as_slice() else {
            return None;
        };
        if name.is_empty() || name.len() > 32 || !name.bytes().all(|b| b.is_ascii_alphanumeric()) {
            return None;
        }
        let cents = |s: &str| s.parse::<u64>().ok().map(i128::from);
        let mut names = BTreeSet::new();
        for mill in mills.split('+') {
            if mill.is_empty() || !names.insert(mill.to_owned()) {
                return None;
            }
        }
        let buyer = Self {
            name: name.to_owned(),
            limit: cents(cap)?,
            principal: cents(open)?,
            held: cents(held)?,
            paid: cents(paid)?,
            released: cents(released)?,
            day: day.parse().ok().filter(|d| *d <= 730)?,
            mills: names,
        };
        (buyer.paid <= buyer.principal
            && buyer.released <= buyer.held
            && buyer.principal + buyer.held <= i128::from(u64::MAX)
            && buyer.room() >= 0)
            .then_some(buyer)
    }

    fn room(&self) -> i128 {
        self.limit - self.principal - self.held
            + if self.day == 0 {
                self.paid + self.released
            } else {
                0
            }
    }

    // A holdback is never a source of additional principal. Only a
    // day-zero payment has already reduced the opening principal.
    fn outstanding_principal(&self) -> i128 {
        self.principal - if self.day == 0 { self.paid } else { 0 }
    }
}

pub(super) struct Limits {
    buyers: Vec<Buyer>,
    owner: Vec<usize>,
    pub(super) carry: Option<Carry>,
}

pub(super) struct Carry {
    outlays: u64,
    receipts: u64,
    spendable: i128,
    eligible: BTreeMap<String, i128>,
}

pub(super) struct Deadline {
    gap: i128,
    earlier: [i128; 3],
}

impl Deadline {
    fn shortage(&self, tonnes: [i128; 3]) -> i128 {
        self.gap
            - self
                .earlier
                .iter()
                .zip(tonnes)
                .map(|(p, n)| p * n)
                .sum::<i128>()
    }
}

impl Carry {
    fn parse(args: &[String], buyers: &[Buyer], funds: super::PropertyFunding) -> Option<Self> {
        let [outlays, receipts, rows @ ..] = args else {
            return None;
        };
        let outlays = outlays.parse::<u64>().ok()?;
        let receipts = receipts.parse::<u64>().ok()?;
        if rows.len() != buyers.len() {
            return None;
        }
        let mut eligible = BTreeMap::new();
        for row in rows {
            let (name, value) = row.split_once(':')?;
            let buyer = buyers.iter().find(|b| b.name == name)?;
            let cents = i128::from(value.parse::<u64>().ok()?);
            if buyer.paid != 0
                || buyer.released != 0
                || buyer.day != 0
                || cents > buyer.principal
                || eligible.insert(name.to_owned(), cents).is_some()
            {
                return None;
            }
        }
        let spendable = i128::from(funds.opening_cents) - i128::from(funds.floor_cents)
            + i128::from(receipts)
            - i128::from(outlays);
        Some(Self {
            outlays,
            receipts,
            spendable,
            eligible,
        })
    }

    pub(super) fn inputs(&self) -> Value {
        obj([
            ("prior_outlays_cents", Value::Int(self.outlays.into())),
            ("prior_receipts_cents", Value::Int(self.receipts.into())),
            (
                "buyers",
                Value::Array(
                    self.eligible
                        .iter()
                        .map(|(name, cents)| {
                            obj([
                                ("debtor", Value::str(name)),
                                ("open_timber_cents", Value::Int(*cents)),
                            ])
                        })
                        .collect(),
                ),
            ),
        ])
    }

    pub(super) fn deadlines(
        &self,
        arm: &crate::EpisodeValueReport,
        bids: &[Bid],
        quotes: &[Quote],
    ) -> Result<Vec<Deadline>> {
        let mut bills = BTreeMap::from([(crate::fixture::day(0), 0)]);
        for line in arm.operating().cash().lines() {
            if line.cash.amount.mantissa < 0 {
                *bills.entry(line.cash.settlement_at).or_default() -= line.cash.amount.mantissa;
            }
        }
        let mut gap = -self.spendable;
        let mut deadlines = Vec::new();
        for (at, amount) in bills {
            gap += amount;
            let mut earlier = [0; 3];
            for (i, (bid, quote)) in bids.iter().zip(quotes).enumerate() {
                let paid = bid.paid.ok_or("missing receipt date")?;
                if crate::fixture::day(i64::from(paid)) < at {
                    earlier[i] = quote.eligible_price().unwrap_or(0);
                }
            }
            deadlines.push(Deadline { gap, earlier });
        }
        Ok(deadlines)
    }
}

impl Limits {
    pub(super) fn parse(
        input: &[String],
        bids: &[Bid],
        funds: Option<super::PropertyFunding>,
    ) -> Option<Self> {
        let (input, prior) = match input.iter().position(|s| s == "--collectible") {
            Some(i) => (&input[..i], Some(&input[i + 1..])),
            None => (input, None),
        };
        if bids.len() > 3 || input.is_empty() || input.len() > bids.len() {
            return None;
        }
        let mut buyers = input
            .iter()
            .map(|s| Buyer::parse(s))
            .collect::<Option<Vec<_>>>()?;
        buyers.sort_by(|a, b| a.name.cmp(&b.name));
        if buyers.windows(2).any(|w| w[0].name == w[1].name) {
            return None;
        }
        let mut links = BTreeMap::new();
        for (i, buyer) in buyers.iter().enumerate() {
            for mill in &buyer.mills {
                if links.insert(mill.as_str(), i).is_some() {
                    return None;
                }
            }
        }
        if links.len() != bids.len() {
            return None;
        }
        let owner = bids
            .iter()
            .map(|b| links.get(b.node.as_str()).copied())
            .collect::<Option<_>>()?;
        let carry = match prior {
            Some(args) => Some(Carry::parse(args, &buyers, funds?)?),
            None => None,
        };
        Some(Self {
            buyers,
            owner,
            carry,
        })
    }

    pub(super) fn inputs(&self) -> Value {
        Value::Array(
            self.buyers
                .iter()
                .map(|b| {
                    obj([
                        ("debtor", Value::str(&b.name)),
                        (
                            "mills",
                            Value::Array(b.mills.iter().map(Value::str).collect()),
                        ),
                        ("limit_cents", Value::Int(b.limit)),
                        ("principal_cents", Value::Int(b.principal)),
                        ("held_cents", Value::Int(b.held)),
                        ("principal_paid_cents", Value::Int(b.paid)),
                        ("released_cents", Value::Int(b.released)),
                        ("collection_day", Value::Int(b.day.into())),
                    ])
                })
                .collect(),
        )
    }

    fn offers(
        &self,
        bids: &[Bid],
        quotes: &[Quote],
        physical: &AllocationReport,
    ) -> Result<Vec<Offer>> {
        let mut offers = vec![];
        for (i, (bid, quote)) in bids.iter().zip(quotes).enumerate() {
            let row = physical
                .headrooms()
                .iter()
                .find(|r| r.node == bid.node)
                .ok_or("missing physical outlet")?;
            if let Some(price) = quote.eligible_price() {
                offers.push(Offer {
                    index: i,
                    buyer: self.owner[i],
                    price,
                    tonnes: row.rounded_headroom.value().mantissa,
                });
            }
        }
        // Bids are already ordered by mill ID. Stable price order makes ties
        // prefer tonnes at the earliest outlet in the ordinary netback order.
        offers.sort_by_key(|o| std::cmp::Reverse(o.price));
        Ok(offers)
    }

    pub(super) fn select(
        &self,
        bids: &[Bid],
        quotes: &[Quote],
        physical: &AllocationReport,
        unconstrained: &AllocationReport,
        prices: Option<&Prices>,
    ) -> Result<(Vec<i128>, Value)> {
        let supply = physical.total_allocated().value().mantissa;
        if !(0..=3200).contains(&supply) {
            return Err("buyer comparison exceeds the 3200 tonne search bound".into());
        }
        let mut original = vec![0; self.buyers.len()];
        let mut selected = Vec::with_capacity(bids.len());
        for (i, (bid, quote)) in bids.iter().zip(quotes).enumerate() {
            let tonnes = unconstrained
                .headrooms()
                .iter()
                .find(|r| r.node == bid.node)
                .ok_or("missing unconstrained outlet")?
                .allocated
                .value()
                .mantissa;
            original[self.owner[i]] += quote.invoice(tonnes)?;
            selected.push(tonnes);
        }
        let mut room = self.buyers.iter().map(Buyer::room).collect::<Vec<_>>();
        // If the optimum already fits, restricting the feasible set cannot
        // improve it. Otherwise retain every eligible outlet in the search.
        if original.iter().zip(&room).any(|(owed, cap)| owed > cap) {
            let offers = self.offers(bids, quotes, physical)?;
            let (_, tonnes) = choose(&offers, supply, &mut room, prices)?;
            selected.copy_from_slice(&tonnes[..bids.len()]);
        }
        let buyers = self.exposure(bids, quotes, &selected, Some(&original))?;
        Ok((selected, buyers))
    }

    // The ordinary plan compares against its unconstrained invoices.
    // A conditional full sale instead brings forward only the shortfall.
    fn exposure(
        &self,
        bids: &[Bid],
        quotes: &[Quote],
        selected: &[i128],
        original: Option<&[i128]>,
    ) -> Result<Value> {
        let mut rows = Vec::new();
        for (id, b) in self.buyers.iter().enumerate() {
            let mut added = 0;
            let mut payments = BTreeMap::<u16, i128>::new();
            for (i, bid) in bids
                .iter()
                .enumerate()
                .filter(|(i, _)| self.owner[*i] == id)
            {
                let invoice = quotes[i].invoice(selected[i])?;
                added += invoice;
                if let Some(day) = bid.paid.filter(|_| invoice > 0) {
                    *payments.entry(day).or_default() += invoice;
                }
            }
            let extra = if original.is_some() {
                0
            } else {
                (added - b.room()).max(0)
            };
            if extra > b.outstanding_principal() {
                return Err("required collection exceeds outstanding principal".into());
            }
            let moved = if b.day == 0 { 0 } else { extra.min(b.paid) };
            let later = b.paid - moved + b.released;
            if b.day != 0 && later > 0 {
                *payments.entry(b.day).or_default() += later;
            }
            let room = b.room() + extra;
            let mut outstanding = b.limit - room + added;
            if outstanding > b.limit {
                return Err("assigned loads breach the buyer limit".into());
            }
            let mut dates = Vec::new();
            for (day, cash) in payments {
                outstanding -= cash;
                if outstanding < 0 {
                    return Err("payment exceeds the amount owed".into());
                }
                dates.push(obj([
                    ("day", Value::Int(day.into())),
                    ("collection_cents", Value::Int(cash)),
                    ("open_cents", Value::Int(outstanding)),
                    ("room_cents", Value::Int(b.limit - outstanding)),
                ]));
            }
            let mut fields = vec![
                ("debtor", Value::str(&b.name)),
                ("room_before_delivery_cents", Value::Int(room)),
                ("new_invoice_cents", Value::Int(added)),
                ("room_after_delivery_cents", Value::Int(room - added)),
                ("subsequent_collections", Value::Array(dates)),
            ];
            if let Some(original) = original {
                let shortfall = (original[id] - room).max(0);
                // Accelerating all remaining principal cannot release a holdback.
                let residual = (shortfall - b.outstanding_principal()).max(0);
                fields.extend([
                    ("original_invoice_cents", Value::Int(original[id])),
                    ("original_shortfall_cents", Value::Int(shortfall)),
                    ("shortfall_after_principal_cents", Value::Int(residual)),
                    ("prior_collection_can_restore", Value::Bool(residual == 0)),
                ]);
            } else {
                fields.extend([
                    ("additional_day0_cents", Value::Int(extra)),
                    ("moved_from_later_cents", Value::Int(moved)),
                ]);
            }
            rows.push(obj(fields));
        }
        Ok(Value::Array(rows))
    }
}

struct Offer {
    index: usize,
    buyer: usize,
    price: i128,
    tonnes: i128,
}

// Exact search over up to three outlets. Once the earlier amounts are
// fixed, saturating the last nonnegative bid is optimal. At most 5,124,801
// pairs of first and second quantities fit a 3,200 tonne shift.
fn choose(
    offers: &[Offer],
    supply: i128,
    room: &mut [i128],
    prices: Option<&Prices>,
) -> Result<(i128, [i128; 3])> {
    let Some((o, rest)) = offers.split_first() else {
        return Ok((0, [0; 3]));
    };
    let mut maximum = supply.min(o.tonnes);
    if o.price > 0 {
        maximum = maximum.min(room[o.buyer] / o.price);
    }
    let mut selected = [0; 3];
    if rest.is_empty() {
        selected[o.index] = maximum;
        return Ok((maximum * o.price, selected));
    }
    let mut best = -1;
    for n in (0..=maximum).rev() {
        let amount = n * o.price;
        room[o.buyer] -= amount;
        let (later, mut trial) = choose(rest, supply - n, room, prices)?;
        room[o.buyer] += amount;
        trial[o.index] = n;
        let value = amount + later;
        if best < 0
            || match prices {
                Some(p) => p.beats(&trial, &selected)?,
                None => value > best,
            }
        {
            best = value;
            selected = trial;
        }
    }
    Ok((best, selected))
}
