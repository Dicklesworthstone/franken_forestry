//! Rank deliveries by payment date. Only the objective is discounted.
use super::{AllocationReport, Bid, Result, routes::Quote};
use crate::fixture::{Run, day};
use fforest_core::money::{
    Compounding, DatedCash, DayCount, DiscountBounds, RoundingRule,
    discount::discount,
    wide::{DEFAULT_WORK_LIMIT, WideFrac, WorkBudget},
};
use std::cmp::Ordering;

struct Unit {
    lower: i128,
    upper: i128,
    day: u16,
    amount: i128,
}

pub(super) struct Prices(Vec<Unit>);

impl Prices {
    pub(super) fn new(run: &Run, bids: &[Bid], quotes: &[Quote]) -> Result<Self> {
        let rate = &run.endpoint.rate;
        if rate.compounding != Compounding::Annual || rate.day_count != DayCount::Act365Fixed {
            return Err("mill comparison requires annual ACT/365 fixed".into());
        }
        let mut units = Vec::new();
        let mut work = WorkBudget::default();
        // Major units times 10^20. Even u32::MAX cents times 3200 tonnes
        // fits i128 with this scale. These bounds never become invoices.
        let scale = WideFrac::integer(100_000_000_000_000_000_000);
        for (bid, quote) in bids.iter().zip(quotes) {
            let paid = bid.paid.ok_or("missing collection date")?;
            // Preserve bid indices. Ineligible mills have no dated cash
            // and cannot appear in the candidate set below.
            let net = quote.eligible_price().unwrap_or(0);
            let pv = discount(
                &[DatedCash {
                    amount: run.market.money(net),
                    settlement_at: day(i64::from(paid)),
                }],
                rate,
                &run.market.bases,
                &run.market.currencies,
                Some(&run.endpoint.rounding),
                DEFAULT_WORK_LIMIT,
            )?;
            let (lo, hi) = match &pv.record.bounds {
                DiscountBounds::Exact(x) => (x, x),
                DiscountBounds::Outward { lo, hi } => (lo, hi),
            };
            let mut bound = |bytes: &[u8], rounding| {
                WideFrac::from_bytes(bytes, &mut work)?
                    .mul(&scale, &mut work)?
                    .round(rounding, &mut work)
            };
            // A receipt one year later is worth exactly 1/(1+r) as
            // much. Bring days 366..730 back one year with a common
            // denominator to prove ties even for fractional-year dates.
            let den = i128::from(rate.value.den());
            let num = i128::from(rate.value.num());
            units.push(Unit {
                lower: bound(lo, RoundingRule::Floor)?,
                upper: bound(hi, RoundingRule::Ceiling)?,
                day: if num == 0 { 0 } else { (paid - 1) % 365 },
                amount: net * if paid > 365 { den } else { den + num },
            });
        }
        Ok(Self(units))
    }

    // Compare portfolios before any per-tonne or aggregate cent rounding.
    // The caller visits the preferred nominal tie-breaker first.
    pub(super) fn beats(&self, trial: &[i128], best: &[i128]) -> Result<bool> {
        Ok(self.compare(trial, best)?.is_gt())
    }

    pub(super) fn compare(&self, trial: &[i128], best: &[i128]) -> Result<Ordering> {
        let (mut lo, mut hi) = (0, 0);
        for (i, u) in self.0.iter().enumerate() {
            let n = trial[i] - best[i];
            let (a, b) = if n < 0 {
                (u.upper, u.lower)
            } else {
                (u.lower, u.upper)
            };
            lo += n * a;
            hi += n * b;
        }
        if lo > 0 || hi < 0 {
            return Ok(lo.cmp(&0));
        }
        if lo == hi {
            return Ok(Ordering::Equal);
        }
        for u in &self.0 {
            let delta: i128 = self
                .0
                .iter()
                .enumerate()
                .filter(|(_, v)| v.day == u.day)
                .map(|(i, v)| (trial[i] - best[i]) * v.amount)
                .sum();
            if delta != 0 {
                return Err("discount bounds do not resolve the mill allocation".into());
            }
        }
        Ok(Ordering::Equal)
    }

    // Without a shared buyer limit every tonne consumes one shift unit,
    // so take the largest discounted value first up to each outlet cap.
    pub(super) fn allocate(
        &self,
        bids: &[Bid],
        quotes: &[Quote],
        physical: &AllocationReport,
    ) -> Result<Vec<i128>> {
        let mut order: Vec<_> = (0..bids.len())
            .filter(|&i| quotes[i].eligible_price().is_some())
            .collect();
        order.sort_by_key(|&i| std::cmp::Reverse(quotes[i].net));
        let single = |i: usize| {
            let mut n = [0; 5];
            n[i] = 1;
            n
        };
        for i in 1..order.len() {
            let mut j = i;
            while j > 0 && self.beats(&single(order[j]), &single(order[j - 1]))? {
                order.swap(j, j - 1);
                j -= 1;
            }
        }
        let mut supply = physical.total_allocated().value().mantissa;
        let mut selected = vec![0; bids.len()];
        for i in order {
            let row = physical
                .headrooms()
                .iter()
                .find(|r| r.node == bids[i].node)
                .ok_or("missing physical outlet")?;
            selected[i] = supply.min(row.rounded_headroom.value().mantissa);
            supply -= selected[i];
        }
        if supply != 0 {
            return Err("dated allocation lost feasible tonnes".into());
        }
        Ok(selected)
    }
}
