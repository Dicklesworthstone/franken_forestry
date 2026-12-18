//! Fixed, additive receipts and costs only. A receipt changes the next
//! checkpoint. This encoding cannot represent contingent borrowing.
use super::*;
use crate::regime::rows::{Band, RowCheck, Selection, Solution, StandMenu};
use pooled::{Scale, overflow};

// The column values and dated withdrawals are independent of the fee.
// Own the sweep's limits so the pre-fee reports stay unchanged.
pub(super) struct UpgradeSearch<'a> {
    pub pairs: &'a [MappedPair<'a>],
    pub limits: &'a HarvestLimits,
    pub rules: &'a [separation::Rule],
    pub budget: PropertyFunding,
    pub choices: &'a [StandMenu],
    pub bands: Vec<Band>,
    pub nodes: u64,
}

impl UpgradeSearch<'_> {
    // Walk fees in increasing order. Column uses include the same shift
    // at every fee. A negative bound rules out this fee and all higher fees.
    pub(super) fn reduce_cash(
        &mut self,
        extra: u64,
        scale: Scale,
        work: &mut WorkBudget,
    ) -> Result<bool, DcfError> {
        let physical = self.limits.physical_rows(self.pairs[0].a.removals.len());
        let change = WideFrac::integer(scale.units(extra)?);
        for row in &mut self.bands[physical..] {
            row.maximum = row.maximum.sub(&change, work)?;
            if row.maximum.is_negative() {
                return Ok(false);
            }
        }
        Ok(true)
    }

    pub(super) fn select(&mut self, work: &mut WorkBudget) -> Result<Option<Solution>, DcfError> {
        let report = Selection::from_menus(self.choices, &self.bands, work)
            .map_err(harvest::search_error)?
            .solve(self.nodes, work)
            .map_err(harvest::search_error)?;
        self.nodes -= report.visited;
        if let Some(best) = &report.optimum {
            separation::verify(self.pairs, self.rules, &best.selected)?;
        }
        Ok(report.optimum)
    }

    pub(super) fn price(
        mut self,
        baseline: &WideFrac,
        high: &Solution,
        mut required: i128,
        work: &mut WorkBudget,
    ) -> Result<CapacityUpgrade, DcfError> {
        let years = self.pairs[0].a.removals.len();
        let physical = self.limits.physical_rows(years);
        for row in &mut self.bands[..years] {
            row.maximum = WideFrac::integer(self.limits.annual_capacity_ft3.into());
        }
        let scale = Scale::new(work)?;
        let mut winner = std::borrow::Cow::Borrowed(high);
        let mut fee = 0u64;
        let mut best = None;
        // Raising the fee only removes choices. The current winner stays
        // optimal until it runs out of cash. If value binds first no other
        // choice can do better. Otherwise try the first unaffordable cent,
        // including schedules that never won at any pre-fee capacity.
        const MAX_PRICES: usize = 256;
        for step in 1..=MAX_PRICES {
            let premium = winner
                .checked
                .value
                .sub(baseline, work)?
                .mul(&WideFrac::integer(100), work)?;
            if premium.cmp(&WideFrac::integer(fee.into()), work)?.is_lt() {
                break;
            }
            let available = self
                .budget
                .opening_cents
                .checked_sub(u64::try_from(required).map_err(|_| overflow())?)
                .filter(|n| *n >= fee)
                .ok_or_else(|| invalid(218, "upgrade winner is not funded"))?;
            let value_limit = premium.round(RoundingRule::Floor, work)?;
            let price = u64::try_from(value_limit.min(available.into())).map_err(|_| overflow())?;
            best = Some(CapacityUpgrade {
                max_upfront_cents: price,
                remaining_opening_cents: self.budget.opening_cents - price,
                required_cents: required,
                net_gain_cents: premium
                    .sub(&WideFrac::integer(price.into()), work)?
                    .round(RoundingRule::HalfEven, work)?,
                assignments: harvest::assignments(self.pairs, &winner.selected),
            });
            if value_limit <= i128::from(available)
                || required == i128::from(self.budget.floor_cents)
            {
                break;
            }
            let next = price.checked_add(1).ok_or_else(overflow)?;
            if !self.reduce_cash(next - fee, scale, work)? {
                break;
            }
            if step == MAX_PRICES {
                return Err(invalid(242, "too many capacity fee changes"));
            }
            let Some(next_winner) = self.select(work)? else {
                break;
            };
            fee = next;
            winner = std::borrow::Cow::Owned(next_winner);
            let reduced = PropertyFunding {
                opening_cents: self.budget.opening_cents - fee,
                ..self.budget
            };
            required = verify(
                self.pairs,
                &harvest::assignments(self.pairs, &winner.selected),
                reduced,
                &self.bands[physical..],
                &winner.checked,
                self.limits,
            )?
            .required_cents;
        }
        let quote =
            best.ok_or_else(|| invalid(218, "capacity upgrade lost a feasible baseline"))?;
        let paid = PropertyFunding {
            opening_cents: quote.remaining_opening_cents,
            ..self.budget
        };
        let replay = pooled::replay(self.pairs, &quote.assignments, paid)?;
        if replay.minimum_headroom_units < 0 || replay.required_cents != quote.required_cents {
            return Err(invalid(218, "upfront payment disagrees with cash replay"));
        }
        Ok(quote)
    }
}

fn withdrawals(
    path: &StandPath,
    pair: &MappedPair<'_>,
    times: &[ForestTime],
    scale: Scale,
) -> Result<Vec<i128>, DcfError> {
    let mut changes = vec![0i128; times.len()];
    for row in settlements(path, pair.terms, times)? {
        let i = times
            .binary_search(&row.at)
            .map_err(|_| invalid(218, "unknown settlement boundary"))?;
        let amount = scale.line(pair.area, row.cents)?;
        // Receipts at the final boundary only affect the closing balance.
        if let Some(delta) = changes.get_mut(i + usize::from(amount > 0)) {
            *delta = delta.checked_sub(amount).ok_or_else(overflow)?;
        }
    }
    let mut used = 0i128;
    for change in &mut changes {
        used = used.checked_add(*change).ok_or_else(overflow)?;
        *change = used;
    }
    Ok(changes)
}

/// Exactly one prescription must be chosen per stand. Subtracting the
/// minimum eligible withdrawal from each option and the cap preserves
/// every slack, including the case of a single required prescription.
pub(super) fn append(
    pairs: &[MappedPair<'_>],
    times: &[ForestTime],
    budget: PropertyFunding,
    choices: &mut [StandMenu],
    bands: &mut Vec<Band>,
    work: &mut WorkBudget,
) -> Result<Option<ForestTime>, DcfError> {
    if budget.opening_cents < budget.floor_cents {
        return Ok(Some(times[0]));
    }
    let scale = Scale::new(work)?;
    let mut caps = vec![scale.units(budget.opening_cents - budget.floor_cents)?; times.len()];
    let mut shifted = Vec::with_capacity(pairs.len());
    for (pair, menu) in pairs.iter().zip(choices.iter()) {
        let mut arms = menu
            .alternatives
            .iter()
            .map(|column| {
                let path = if column.id == pair.a.column {
                    pair.a
                } else {
                    pair.b
                };
                withdrawals(path, pair, times, scale)
            })
            .collect::<Result<Vec<_>, _>>()?;
        for (i, cap) in caps.iter_mut().enumerate() {
            let free = arms
                .iter()
                .map(|arm| arm[i])
                .min()
                .ok_or_else(|| invalid(110, "empty prescription menu"))?;
            *cap = cap.checked_sub(free).ok_or_else(overflow)?;
            for arm in &mut arms {
                arm[i] = arm[i].checked_sub(free).ok_or_else(overflow)?;
            }
        }
        shifted.push(arms);
    }
    // Only the final sum is decisive. Later stands may finance earlier ones.
    if let Some(i) = caps.iter().position(|&cap| cap < 0) {
        return Ok(Some(times[i]));
    }
    bands.extend(caps.into_iter().map(|n| Band {
        minimum: WideFrac::integer(0),
        maximum: WideFrac::integer(n),
    }));
    for (choice, arms) in choices.iter_mut().zip(shifted) {
        for (column, extra) in choice.alternatives.iter_mut().zip(arms) {
            column.uses.extend(extra.into_iter().map(WideFrac::integer));
        }
    }
    Ok(None)
}

/// Compare the matrix witness with an unshifted replay of the raw winner.
/// For physical checks, aggregate by date and product *before* converting
/// square centimetres to acres, independently of per-column row construction.
pub(super) fn verify(
    pairs: &[MappedPair<'_>],
    assignments: &[(StandId, RegimeId, Digest32)],
    budget: PropertyFunding,
    bands: &[Band],
    check: &RowCheck,
    limits: &HarvestLimits,
) -> Result<PooledCash, DcfError> {
    let cash = pooled::replay(pairs, assignments, budget)?;
    let years = cash.before_receipts.len();
    let n = limits.physical_rows(years);
    let mismatch = || invalid(218, "funded harvest disagrees with independent replay");
    if cash.minimum_headroom_units < 0
        || bands.len() != years
        || check.totals.len() != n + years
        || !check.violations.is_empty()
    {
        return Err(mismatch());
    }
    let mut work = WorkBudget::default();
    let floor = Scale::new(&mut work)?.units(budget.floor_cents)?;
    for ((band, total), balance) in bands
        .iter()
        .zip(&check.totals[n..])
        .zip(&cash.before_receipts)
    {
        let slack = balance.checked_sub(floor).ok_or_else(overflow)?;
        if total.add(&WideFrac::integer(slack), &mut work)? != band.maximum {
            return Err(mismatch());
        }
    }
    let (registry, scale) = gis_scale(&mut work)?;
    let mut by_product = vec![vec![WideFrac::integer(0); PRODUCTS.len()]; years];
    for (pair, choice) in pairs.iter().zip(assignments) {
        let path = if pair.a.column == choice.2 {
            pair.a
        } else {
            pair.b
        };
        let weight = gis_weight(&registry, pair.area)?;
        for (sums, removed) in by_product.iter_mut().zip(&path.removals) {
            for (sum, v) in sums.iter_mut().zip(removed.0) {
                if v != 0. {
                    let quantity = VolumeFt3Ac(v).exact(&mut work)?.mul(&weight, &mut work)?;
                    *sum = sum.add(&quantity, &mut work)?;
                }
            }
        }
    }
    for (i, products) in by_product.iter().enumerate() {
        let total = products
            .iter()
            .try_fold(WideFrac::integer(0), |sum, v| sum.add(v, &mut work))?
            .mul(&scale, &mut work)?;
        if total != check.totals[i]
            || total
                .cmp(
                    &WideFrac::integer(i128::from(limits.annual_capacity_ft3)),
                    &mut work,
                )?
                .is_gt()
        {
            return Err(mismatch());
        }
    }
    let mut products = limits.products.clone();
    products.sort_by_key(|p| (p.year, PRODUCTS.iter().position(|&k| k == p.product)));
    for (p, reported) in products
        .iter()
        .zip(&check.totals[years..years + products.len()])
    {
        let j = PRODUCTS
            .iter()
            .position(|&k| k == p.product)
            .ok_or_else(mismatch)?;
        let total = by_product[usize::from(p.year)][j].mul(&scale, &mut work)?;
        if &total != reported
            || total
                .cmp(&WideFrac::integer(i128::from(p.minimum_ft3)), &mut work)?
                .is_lt()
            || total
                .cmp(&WideFrac::integer(i128::from(p.maximum_ft3)), &mut work)?
                .is_gt()
        {
            return Err(mismatch());
        }
    }
    Ok(cash)
}
