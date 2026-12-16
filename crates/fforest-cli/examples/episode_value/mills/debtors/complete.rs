//! Compare complete sales on one shift. Principal received before invoicing
//! relaxes a debtor ceiling cent for cent, up to that debtor's open principal.
use super::{AllocationReport, Bid, Deadline, Limits, Offer, Prices, Quote, Result, Value, obj};

#[derive(Clone, Copy)]
struct Sale {
    tonnes: [i128; 3],
    extra: i128,
}

struct Winners {
    least: Sale,
    best: Sale,
}

impl Winners {
    // Earlier visits already win the final tie on netback, then name.
    fn consider(&mut self, sale: Sale, prices: &Prices) -> Result<()> {
        if sale.extra < self.least.extra
            || (sale.extra == self.least.extra && prices.beats(&sale.tonnes, &self.least.tonnes)?)
        {
            self.least = sale;
        }
        let value = prices.compare(&sale.tonnes, &self.best.tonnes)?;
        if value.is_gt() || (value.is_eq() && sale.extra < self.best.extra) {
            self.best = sale;
        }
        Ok(())
    }
}

struct Search<'a> {
    prices: &'a Prices,
    limits: &'a Limits,
    budget: i128,
    principal: [i128; 3],
    deadlines: &'a [Deadline],
    invoices: [i128; 3],
    tonnes: [i128; 3],
    winners: Option<Winners>,
}

impl Search<'_> {
    // With x tonnes at A and left-x at B, each debtor's shortage before
    // clipping to zero is affine. The sum of positive shortages is the
    // maximum sum over all subsets. At most seven inequalities therefore
    // constrain x, with each singleton also capped by its own principal.
    fn splits(&self, a: &Offer, b: &Offer, left: i128) -> Vec<i128> {
        let mut lo = (left - b.tonnes).max(0);
        let mut hi = left.min(a.tonnes);
        let mut points = Vec::with_capacity(8);
        // Intersect each affine bound with the integer interval. Bills
        // precede same-day receipts, including when only one mill is open.
        let mut constrain = |slope: i128, room: i128| {
            if slope > 0 {
                hi = hi.min(room.div_euclid(slope));
            } else if slope < 0 {
                lo = lo.max(-room.div_euclid(-slope));
            } else if room < 0 {
                return false;
            }
            lo <= hi
        };
        let mut base = self.tonnes;
        base[a.index] = 0;
        base[b.index] = left;
        for bill in self.deadlines {
            let slope = bill.earlier[b.index] - bill.earlier[a.index];
            if !constrain(slope, self.budget - bill.shortage(base)) {
                return Vec::new();
            }
        }
        for mask in 1usize..1 << self.limits.buyers.len() {
            let mut intercept = 0;
            let mut slope = 0_i128;
            let mut cap = self.budget;
            for (i, buyer) in self.limits.buyers.iter().enumerate() {
                if mask & (1 << i) == 0 {
                    continue;
                }
                intercept += self.invoices[i] - buyer.room();
                if mask.is_power_of_two() {
                    cap = cap.min(self.principal[i]);
                }
                if a.buyer == i {
                    slope += a.price;
                }
                if b.buyer == i {
                    intercept += left * b.price;
                    slope -= b.price;
                }
            }
            if !constrain(slope, cap - intercept) {
                return Vec::new();
            }
            // Discounted value is linear. For either objective, endpoints
            // and the two integers around each change of slope suffice.
            if mask.is_power_of_two() && slope != 0 {
                let kink = (-intercept * slope.signum()).div_euclid(slope.abs());
                points.extend([kink, kink + 1]);
            }
        }
        points.extend([lo, hi]);
        points.retain(|&n| (lo..=hi).contains(&n));
        points.sort_unstable_by(|a, b| b.cmp(a));
        points.dedup();
        points
    }

    // Enumerate the first mill when there are three. At two mills use
    // the exact interval above, and the remaining quantity fixes the last.
    fn visit(&mut self, offers: &[Offer], left: i128) -> Result<()> {
        let Some((offer, later)) = offers.split_first() else {
            if left != 0 {
                return Ok(());
            }
            let mut extra = 0;
            for (buyer, invoice) in self.limits.buyers.iter().zip(self.invoices) {
                extra += (invoice - buyer.room()).max(0);
            }
            if extra > self.budget
                || self
                    .deadlines
                    .iter()
                    .any(|d| d.shortage(self.tonnes) > self.budget)
            {
                return Ok(());
            }
            let sale = Sale {
                tonnes: self.tonnes,
                extra,
            };
            if let Some(winners) = &mut self.winners {
                winners.consider(sale, self.prices)?;
            } else {
                self.winners = Some(Winners {
                    least: sale,
                    best: sale,
                });
            }
            return Ok(());
        };
        let buyer = &self.limits.buyers[offer.buyer];
        let available = buyer.room() + self.principal[offer.buyer] - self.invoices[offer.buyer];
        let mut maximum = left.min(offer.tonnes);
        if offer.price > 0 {
            maximum = maximum.min(available / offer.price);
        }
        let minimum = (left - later.iter().map(|o| o.tonnes).sum::<i128>()).max(0);
        let take = |search: &mut Self, n: i128| -> Result<()> {
            search.tonnes[offer.index] = n;
            search.invoices[offer.buyer] += n * offer.price;
            search.visit(later, left - n)?;
            search.invoices[offer.buyer] -= n * offer.price;
            Ok(())
        };
        if let [last] = later {
            for n in self.splits(offer, last, left) {
                take(self, n)?;
            }
        } else {
            for n in (minimum..=maximum).rev() {
                take(self, n)?;
            }
        }
        Ok(())
    }
}

struct Scored {
    sale: Sale,
    wins: bool,
    report: Value,
}

type Settlement = (Vec<(&'static str, Value)>, &'static str);

// Each eligible payment covers its own buyer's shortage AND the owner's
// bills. Extra cash may come from any remaining item. At a fixed budget
// take the highest PV feasible split, then ask the actual paired scorer.
// A higher budget only adds splits, so a non-win excludes all lower sums.
fn funded_harvest(
    minimum_credit: i128,
    available: i128,
    deadlines: &[Deadline],
    mut search: impl FnMut(i128) -> Result<Option<Winners>>,
    mut score: impl FnMut(Sale) -> Result<Scored>,
) -> Result<Value> {
    let lower = deadlines
        .iter()
        .filter(|d| d.earlier == [0; 3])
        .fold(minimum_credit, |amount, d| amount.max(d.gap));
    if lower > available {
        return Ok(Value::Null);
    }
    let mut lo = lower - 1;
    let mut hi = available + 1;
    let mut first = Value::Null;
    let mut below = Value::Null;
    let mut budget = lower;
    while hi - lo > 1 {
        let trial = search(budget)?.map(|w| score(w.best)).transpose()?;
        match trial {
            Some(s) if s.wins => {
                // Buyer exposure records mandatory credit only. A larger
                // payment can be necessary to keep the reserve intact.
                hi = deadlines
                    .iter()
                    .fold(s.sale.extra, |need, d| need.max(d.shortage(s.sale.tonnes)));
                if hi <= lo || hi > budget {
                    return Err("inconsistent funded harvest threshold".into());
                }
                first = s.report;
            }
            other => {
                lo = budget;
                below = other.map_or(Value::Null, |s| s.report);
            }
        }
        budget = if hi > available {
            available
        } else {
            lo + (hi - lo) / 2
        };
    }
    if hi > available {
        return Ok(Value::Null);
    }
    let boundary = if hi == 0 {
        Value::Null
    } else {
        obj([("budget_cents", Value::Int(lo)), ("plan", below)])
    };
    Ok(obj([
        ("payment_cents", Value::Int(hi)),
        ("plan", first),
        ("one_cent_below", boundary),
    ]))
}

impl Limits {
    pub(in crate::mills) fn complete(
        &self,
        (bids, quotes): (&[Bid], &[Quote]),
        physical: &AllocationReport,
        prices: &Prices,
        deadlines: Option<&[Deadline]>,
        closed: Value,
        mut settle: impl FnMut(&[i128]) -> Result<Settlement>,
    ) -> Result<Value> {
        let row = |status: &str, least, best, first, below, funded| {
            let mut fields = vec![
                ("closed", closed.clone()),
                ("status", Value::str(status)),
                ("minimum_collection", least),
                ("highest_pv", best),
                ("first_harvest", first),
                ("one_cent_below", below),
            ];
            if deadlines.is_some() {
                fields.push(("funded_harvest", funded));
            }
            obj(fields)
        };
        let unavailable = |status| {
            row(
                status,
                Value::Null,
                Value::Null,
                Value::Null,
                Value::Null,
                Value::Null,
            )
        };
        let cut = physical.total_cut().value().mantissa;
        if physical.total_allocated().value().mantissa != cut {
            return Ok(unavailable("physical_shortfall"));
        }
        let offers = self.offers(bids, quotes, physical)?;
        let mut principal = [0; 3];
        for (i, b) in self.buyers.iter().enumerate() {
            principal[i] = b.outstanding_principal();
        }
        let optimize = |budget, principal, deadlines: &[Deadline]| -> Result<_> {
            let mut search = Search {
                prices,
                limits: self,
                budget,
                principal,
                deadlines,
                invoices: [0; 3],
                tonnes: [0; 3],
                winners: None,
            };
            search.visit(&offers, cut)?;
            Ok(search.winners)
        };
        let search = |budget| optimize(budget, principal, &[]);
        let Some(winners) = search(principal.iter().sum())? else {
            return Ok(unavailable("buyer_limit"));
        };
        let mut score = |sale: Sale| -> Result<Scored> {
            let tonnes = &sale.tonnes[..bids.len()];
            let buyers = self.exposure(bids, quotes, tonnes, None)?;
            let (mut fields, outcome) = settle(tonnes)?;
            if !matches!(outcome, "harvest" | "hold" | "overlap") {
                return Err("complete sale lacks a guarded comparison".into());
            }
            fields.push(("additional_day0_cents", Value::Int(sale.extra)));
            fields.push(("buyers", buyers));
            Ok(Scored {
                sale,
                wins: outcome == "harvest",
                report: obj(fields),
            })
        };
        let least = score(winners.least)?;
        let best = score(winners.best)?;
        let status = if least.sale.extra == 0 {
            "feasible_now"
        } else {
            "needs_prior_collection"
        };
        // For a complete sale the forest, costs and requirements are fixed.
        // More total room only adds choices. The best discounted receipts
        // therefore cannot fall, even when a different debtor must pay.
        // Ask the paired scorer itself at each step, including the overlap.
        let (first, below) = if least.wins {
            (least.report.clone(), Value::Null)
        } else if !best.wins {
            (Value::Null, Value::Null)
        } else {
            let mut lo = least.sale.extra;
            let mut hi = best.sale.extra;
            let mut below = least.report.clone();
            let mut first = best.report.clone();
            while hi - lo > 1 {
                let mid = lo + (hi - lo) / 2;
                let trial = search(mid)?.ok_or("lost feasible complete sale")?;
                let scored = score(trial.best)?;
                if scored.wins {
                    if scored.sale.extra <= lo {
                        return Err("inconsistent harvest threshold".into());
                    }
                    hi = scored.sale.extra;
                    first = scored.report;
                } else {
                    lo = mid;
                    below = scored.report;
                }
            }
            (
                first,
                obj([("budget_cents", Value::Int(lo)), ("plan", below)]),
            )
        };
        let funded = if let (Some(carry), Some(bills)) = (&self.carry, deadlines)
            && best.wins
        {
            let mut eligible = [0; 3];
            for (i, b) in self.buyers.iter().enumerate() {
                eligible[i] = carry.eligible[&b.name];
            }
            funded_harvest(
                least.sale.extra,
                eligible.iter().sum(),
                bills,
                |budget| optimize(budget, eligible, bills),
                score,
            )?
        } else {
            Value::Null
        };
        Ok(row(status, least.report, best.report, first, below, funded))
    }
}
