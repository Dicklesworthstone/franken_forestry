//! Settle each possible opening before computing its value distribution.
use super::*;
use crate::regime::compile::{InventoryDraw, PosteriorInventory};
use fforest_core::money::wide::WideInt;

// Use one integer unit per smallest positive binary64. This preserves even a
// subnormal weight without rounding a cash amount through floating point.
fn mass(weight: f64, work: &mut WorkBudget) -> Result<WideInt, DcfError> {
    if !(0.0..=1.0).contains(&weight) {
        return Err(invalid(218, "invalid conditional probability"));
    }
    let bits = weight.abs().to_bits();
    let exponent = (bits >> 52) as usize;
    let fraction = bits & ((1_u64 << 52) - 1);
    if exponent == 0 {
        return Ok(WideInt::from_u128(fraction.into()));
    }
    Ok(WideInt::from_u128(((1_u64 << 52) | fraction).into()).shl(exponent - 1, work)?)
}

fn conditional(
    draw: &InventoryDraw,
    one: &WideInt,
    tolerance: &WideInt,
    work: &mut WorkBudget,
) -> Result<Vec<WideInt>, DcfError> {
    let mut weights = Vec::with_capacity(draw.particles.len());
    let mut largest = 0;
    let mut residual = one.clone();
    for (index, p) in draw.particles.iter().enumerate() {
        let weight = mass(p.weight, work)?;
        residual = residual.sub(&weight, work)?;
        weights.push(weight);
        if p.weight > draw.particles[largest].weight {
            largest = index;
        }
    }
    if residual.abs().cmp(tolerance, work)?.is_gt() {
        return Err(invalid(218, "conditional probabilities must sum to one"));
    }
    // Give every draw exactly one unit of probability. Assign only the
    // normalization residual to the first largest atom, preserving support.
    weights[largest] = weights[largest].add(&residual, work)?;
    Ok(weights)
}

/// Nominal cents per acre for an assimilated Sim stand at supplied quotes.
/// The inverse CDF is over complete list totals after product settlement.
/// Each of the 64 realizations carries equal probability.
pub fn value_posterior(
    stock: &PosteriorInventory,
    prices: &[(ProductClass, u64)],
) -> Result<Value, DcfError> {
    if !matches!(stock.world, WorldKind::Sim { .. }) {
        return Err(invalid(146, "posterior valuation requires Sim"));
    }
    if stock.draws.len() != 64
        || stock
            .draws
            .windows(2)
            .any(|p| p[0].realization >= p[1].realization)
    {
        return Err(invalid(218, "expected 64 distinct ordered realizations"));
    }
    check_quotes(prices)?;
    let mut work = WorkBudget::new(DEFAULT_WORK_LIMIT)?;
    let one = mass(1.0, &mut work)?;
    let tolerance = mass(8.0 * f64::EPSILON, &mut work)?;
    let total = one.mul(&WideInt::from_u128(stock.draws.len() as u128), &mut work)?;
    let mut weighted = WideInt::from_u128(0);
    let mut atoms = Vec::with_capacity(stock.draws.len() * 8);
    for draw in &stock.draws {
        let weights = conditional(draw, &one, &tolerance, &mut work)?;
        for (particle, weight) in draw.particles.iter().zip(weights) {
            if weight.is_zero() {
                continue;
            }
            let volumes = per_acre(ProductVec(particle.stock.by_product_ft3_ac), &mut work)?;
            let (_, cents) = settle_opening(volumes, prices, &mut work)?;
            let term = weight.mul(&WideInt::from_i128(cents.into()), &mut work)?;
            weighted = weighted.add(&term, &mut work)?;
            atoms.push((cents, weight));
        }
    }
    let mean = WideFrac::new(weighted, total.clone(), &mut work)?
        .round(RoundingRule::HalfEven, &mut work)?;
    atoms.sort_unstable_by_key(|a| a.0);
    let mut cumulative = WideInt::from_u128(0);
    let mut iter = atoms.iter();
    let mut marks = [0; 3];
    let mut current = 0;
    for (mark, n) in marks.iter_mut().zip([1, 10, 19]) {
        let target = total.mul(&WideInt::from_u128(n), &mut work)?;
        while cumulative.cmp(&target, &mut work)?.is_lt() {
            let (cents, weight) = iter
                .next()
                .ok_or_else(|| invalid(218, "incomplete probability mass"))?;
            cumulative =
                cumulative.add(&weight.mul(&WideInt::from_u128(20), &mut work)?, &mut work)?;
            current = *cents;
        }
        *mark = current;
    }
    Ok(obj([
        ("unit", Value::str("USD cents/ac")),
        ("cents_per_ccf", quote_table(prices)),
        ("positive_mass_lists", Value::Int(atoms.len() as i128)),
        ("mean_cents", Value::Int(mean)),
        ("p05_cents", marks[0].to_value()),
        ("p50_cents", marks[1].to_value()),
        ("p95_cents", marks[2].to_value()),
    ]))
}
