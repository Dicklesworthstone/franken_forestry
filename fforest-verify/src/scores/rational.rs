//! Exact rational counterparts for score oracles and admitted scalar projections.
use super::{MAX_ATOMS, ScoreError, add, div, level, mul, probability, sub};
use fforest_core::units::Ratio;

/// Exact CRPS over rational scalar locations and probabilities. No conversion to
/// binary64 occurs. Caller quantities must already share an admitted unit/basis.
/// Bounded Ratio exhaustion returns an error, never an approximate score.
pub fn crps_exact(atoms: &[(Ratio, Ratio)], y: Ratio) -> Result<Ratio, ScoreError> {
    if atoms.len() > MAX_ATOMS {
        return Err(ScoreError::AtomLimit);
    }
    let mut sorted = atoms.to_vec();
    let mut sum = Ratio::ZERO;
    for &(_, weight) in &sorted {
        probability(weight)?;
        sum = add(sum, weight)?;
        if sum > Ratio::ONE {
            return Err(ScoreError::InvalidLaw("probabilities do not sum to one"));
        }
    }
    if sum != Ratio::ONE {
        return Err(ScoreError::InvalidLaw("probabilities do not sum to one"));
    }
    sorted.retain(|(_, weight)| *weight != Ratio::ZERO);
    sorted.sort_by_key(|&(at, _)| at);
    let first = sorted[0].0;
    let last = sorted[sorted.len() - 1].0;
    let mut score = if y < first {
        sub(first, y)?
    } else if y > last {
        sub(y, last)?
    } else {
        Ratio::ZERO
    };
    let mut cdf = Ratio::ZERO;
    for pair in sorted.windows(2) {
        cdf = add(cdf, pair[0].1)?;
        let tail = sub(Ratio::ONE, cdf)?;
        let lo = pair[0].0;
        let hi = pair[1].0;
        let cut = y.clamp(lo, hi);
        let left = mul(mul(cdf, cdf)?, sub(cut, lo)?)?;
        let right = mul(mul(tail, tail)?, sub(hi, cut)?)?;
        score = add(score, add(left, right)?)?;
    }
    Ok(score)
}

pub fn interval_score_exact(
    lo: Ratio,
    hi: Ratio,
    coverage: Ratio,
    y: Ratio,
) -> Result<Ratio, ScoreError> {
    level(coverage)?;
    if lo > hi {
        return Err(ScoreError::InvalidLaw("interval endpoints are inverted"));
    }
    let distance = if y < lo {
        sub(lo, y)?
    } else if y > hi {
        sub(y, hi)?
    } else {
        Ratio::ZERO
    };
    let width = sub(hi, lo)?;
    if distance == Ratio::ZERO {
        return Ok(width);
    }
    // Divide the actual miss first: 2/alpha alone may overflow even when its
    // product with a small miss, or a zero miss, is exactly representable.
    let penalty = mul(
        div(distance, sub(Ratio::ONE, coverage)?)?,
        Ratio::new(2, 1).expect("fixed ratio"),
    )?;
    add(width, penalty)
}
