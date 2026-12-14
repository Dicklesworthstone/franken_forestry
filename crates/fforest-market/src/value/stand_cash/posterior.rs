//! Settle each possible opening before computing its value distribution.
use super::*;
use crate::regime::compile::PosteriorInventory;
use fforest_core::money::wide::WideInt;

// Use one integer unit per smallest positive binary64. This preserves even a
// subnormal weight without rounding a cash amount through floating point.
pub(super) fn mass(weight: f64, work: &mut WorkBudget) -> Result<WideInt, DcfError> {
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

pub(super) fn conditional(
    probabilities: [f64; 8],
    one: &WideInt,
    tolerance: &WideInt,
    work: &mut WorkBudget,
) -> Result<Vec<WideInt>, DcfError> {
    let mut weights = Vec::with_capacity(probabilities.len());
    let mut largest = 0;
    let mut residual = one.clone();
    for (index, &p) in probabilities.iter().enumerate() {
        let weight = mass(p, work)?;
        residual = residual.sub(&weight, work)?;
        weights.push(weight);
        if p > probabilities[largest] {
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
    let mut atoms = Vec::with_capacity(stock.draws.len() * 8);
    for draw in &stock.draws {
        let weights = conditional(
            draw.particles.each_ref().map(|p| p.weight),
            &one,
            &tolerance,
            &mut work,
        )?;
        for (particle, weight) in draw.particles.iter().zip(weights) {
            if weight.is_zero() {
                continue;
            }
            let volumes = per_acre(ProductVec(particle.stock.by_product_ft3_ac), &mut work)?;
            let (_, cents) = settle_opening(volumes, prices, &mut work)?;
            atoms.push((i128::from(cents), weight));
        }
    }
    let (mean, marks) = distribution(&mut atoms, &total, &mut work)?;
    Ok(obj([
        ("unit", Value::str("USD cents/ac")),
        ("cents_per_ccf", quote_table(prices)),
        ("positive_mass_lists", Value::Int(atoms.len() as i128)),
        ("mean_cents", Value::Int(mean)),
        ("p05_cents", Value::Int(marks[0])),
        ("p50_cents", Value::Int(marks[1])),
        ("p95_cents", Value::Int(marks[2])),
    ]))
}

/// Signed cents and unnormalized mass. Percentiles are the first complete
/// outcomes at the inclusive 5%, 50% and 95% boundaries.
pub(super) fn distribution(
    atoms: &mut [(i128, WideInt)],
    total: &WideInt,
    work: &mut WorkBudget,
) -> Result<(i128, [i128; 3]), DcfError> {
    let mut weighted = WideInt::from_u128(0);
    for (cents, weight) in atoms.iter() {
        let term = weight.mul(&WideInt::from_i128(*cents), work)?;
        weighted = weighted.add(&term, work)?;
    }
    let mean = rounded(&weighted, total, work)?;
    atoms.sort_unstable_by_key(|a| a.0);
    let mut cumulative = WideInt::from_u128(0);
    let mut iter = atoms.iter();
    let mut marks = [0; 3];
    let mut current = 0;
    for (mark, n) in marks.iter_mut().zip([1, 10, 19]) {
        let target = total.mul(&WideInt::from_u128(n), work)?;
        while cumulative.cmp(&target, work)?.is_lt() {
            let (cents, weight) = iter
                .next()
                .ok_or_else(|| invalid(218, "incomplete probability mass"))?;
            cumulative = cumulative.add(&weight.mul(&WideInt::from_u128(20), work)?, work)?;
            current = *cents;
        }
        *mark = current;
    }
    Ok((mean, marks))
}

/// Half-even on a signed weighted sum over positive mass. All masses share
/// the binary64 subnormal unit. Reducing every fraction by GCD before a
/// one-time rounding can exhaust the budget on those thousand-bit factors.
/// Core division gives the exact signed quotient and remainder in one pass.
pub(super) fn rounded(n: &WideInt, d: &WideInt, work: &mut WorkBudget) -> Result<i128, DcfError> {
    if d.is_negative() || d.is_zero() {
        return Err(invalid(218, "expected positive probability mass"));
    }
    let (q, rem) = n.div_rem(d, work)?;
    let q = q.to_i128()?;
    let half = rem.abs().shl(1, work)?.cmp(d, work)?;
    if half.is_gt() || (half.is_eq() && q % 2 != 0) {
        q.checked_add(if n.is_negative() { -1 } else { 1 })
            .ok_or_else(|| invalid(242, "rounded posterior mean overflow"))
    } else {
        Ok(q)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unreduced_posterior_mass_matches_core_half_even() {
        let mut work = WorkBudget::default();
        for n in [
            i128::MIN,
            -11,
            -10,
            -9,
            -7,
            -5,
            -3,
            -1,
            0,
            1,
            3,
            5,
            7,
            9,
            10,
            11,
            i128::MAX,
        ] {
            for d in [1, 2, 3, 4, 7, 10] {
                let num = WideInt::from_i128(n);
                let den = WideInt::from_i128(d);
                let expected = WideFrac::new(num.clone(), den.clone(), &mut work)
                    .unwrap()
                    .round(RoundingRule::HalfEven, &mut work)
                    .unwrap();
                let scaled_num = num.shl(1074, &mut work).unwrap();
                let scaled_den = den.shl(1074, &mut work).unwrap();
                assert_eq!(
                    rounded(&scaled_num, &scaled_den, &mut work).unwrap(),
                    expected
                );
            }
        }
        let one = WideInt::from_i128(1);
        for d in [0, -1] {
            assert!(rounded(&one, &WideInt::from_i128(d), &mut work).is_err());
        }
    }
}
