//! Fixed, additive receipts and costs only. A receipt changes the next
//! checkpoint. This encoding cannot represent contingent borrowing.
use super::*;
use crate::regime::rows::{Band, RowCheck, StandChoice};
use pooled::{Scale, overflow};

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
/// lesser withdrawal from both options and the cap preserves every slack,
/// even when both options have already produced a surplus.
pub(super) fn append(
    pairs: &[MappedPair<'_>],
    times: &[ForestTime],
    budget: PropertyFunding,
    choices: &mut [StandChoice],
    bands: &mut Vec<Band>,
    work: &mut WorkBudget,
) -> Result<Option<ForestTime>, DcfError> {
    if budget.opening_cents < budget.floor_cents {
        return Ok(Some(times[0]));
    }
    let scale = Scale::new(work)?;
    let mut caps = vec![scale.units(budget.opening_cents - budget.floor_cents)?; times.len()];
    let mut shifted = Vec::with_capacity(pairs.len());
    for pair in pairs {
        let mut a = withdrawals(pair.a, pair, times, scale)?;
        let mut b = withdrawals(pair.b, pair, times, scale)?;
        for ((left, right), cap) in a.iter_mut().zip(&mut b).zip(&mut caps) {
            let free = (*left).min(*right);
            *cap = cap.checked_sub(free).ok_or_else(overflow)?;
            *left = left.checked_sub(free).ok_or_else(overflow)?;
            *right = right.checked_sub(free).ok_or_else(overflow)?;
        }
        shifted.push([a, b]);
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
    let n = years + limits.products.len();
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
    for (p, reported) in products.iter().zip(&check.totals[years..n]) {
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
