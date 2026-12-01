//! Exact rational counterparts for score oracles and admitted scalar projections.
use super::{MAX_ATOMS, ScoreError, add, div, level, mul, probability, sub};
use fforest_core::units::Ratio;

/// Exact CRPS over rational scalar locations and probabilities. No conversion to
/// binary64 occurs. Caller quantities must already share an admitted unit/basis.
/// Bounded Ratio exhaustion returns an error, never an approximate score.
pub fn crps_exact(atoms: &[(Ratio, Ratio)], y: Ratio) -> Result<Ratio, ScoreError> {
    let sorted = admit_atoms(atoms)?;
    crps_sorted(&sorted, y)
}

pub(super) fn admit_atoms(atoms: &[(Ratio, Ratio)]) -> Result<Vec<(Ratio, Ratio)>, ScoreError> {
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
    // Canonicalize repeated locations. Equivalent laws then compare equal even
    // when their original rosters split probability across duplicate atoms.
    let mut merged: Vec<(Ratio, Ratio)> = Vec::with_capacity(sorted.len());
    for (at, weight) in sorted {
        if let Some((_, mass)) = merged.last_mut().filter(|entry| entry.0 == at) {
            *mass = add(*mass, weight)?;
        } else {
            merged.push((at, weight));
        }
    }
    Ok(merged)
}

pub(super) fn crps_sorted(sorted: &[(Ratio, Ratio)], y: Ratio) -> Result<Ratio, ScoreError> {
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

/// Attained range of baseline loss minus candidate loss on the same outcome.
/// Positive values favor the candidate.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PairedLossBounds {
    pub min: Ratio,
    pub max: Ratio,
}

impl PairedLossBounds {
    /// Smallest symmetric bound on the frozen pair. Identical laws have span zero.
    pub fn span(self) -> Result<Ratio, ScoreError> {
        Ok(sub(Ratio::ZERO, self.min.min(Ratio::ZERO))?.max(self.max))
    }

    fn include(&mut self, value: Ratio) {
        self.min = self.min.min(value);
        self.max = self.max.max(value);
    }
}

/// Exact range of Brier(baseline, y) - Brier(candidate, y) over both outcomes.
pub fn brier_pair_bounds(
    baseline: Ratio,
    candidate: Ratio,
) -> Result<PairedLossBounds, ScoreError> {
    probability(baseline)?;
    probability(candidate)?;
    if baseline == candidate {
        return Ok(PairedLossBounds {
            min: Ratio::ZERO,
            max: Ratio::ZERO,
        });
    }
    let no = sub(
        super::brier(baseline, false)?,
        super::brier(candidate, false)?,
    )?;
    let yes = sub(
        super::brier(baseline, true)?,
        super::brier(candidate, true)?,
    )?;
    Ok(PairedLossBounds {
        min: no.min(yes),
        max: no.max(yes),
    })
}

/// Exact range of raw CRPS differences over a closed, frozen outcome domain.
/// Unlike a difference of separate score bounds, both losses use the same y.
/// Between consecutive atom locations the slope is 2 * (F_baseline - F_candidate).
/// Sorting costs O(n log n); the simultaneous CDF sweep then costs O(n).
pub fn crps_pair_bounds_exact(
    baseline: &[(Ratio, Ratio)],
    candidate: &[(Ratio, Ratio)],
    lo: Ratio,
    hi: Ratio,
) -> Result<PairedLossBounds, ScoreError> {
    if hi <= lo {
        return Err(ScoreError::ZeroWidth);
    }
    let baseline = admit_atoms(baseline)?;
    let candidate = admit_atoms(candidate)?;
    crps_pair_sorted_bounds(&baseline, &candidate, lo, hi)
}

pub(super) fn crps_pair_sorted_bounds(
    baseline: &[(Ratio, Ratio)],
    candidate: &[(Ratio, Ratio)],
    lo: Ratio,
    hi: Ratio,
) -> Result<PairedLossBounds, ScoreError> {
    if baseline == candidate {
        return Ok(PairedLossBounds {
            min: Ratio::ZERO,
            max: Ratio::ZERO,
        });
    }
    let mut at = lo;
    let mut delta = sub(crps_sorted(baseline, lo)?, crps_sorted(candidate, lo)?)?;
    let mut bounds = PairedLossBounds {
        min: delta,
        max: delta,
    };
    let mut b = CdfCursor::new(baseline);
    let mut c = CdfCursor::new(candidate);
    while at < hi {
        let next = b.advance(at, hi)?.min(c.advance(at, hi)?);
        let mass_difference = sub(b.mass, c.mass)?;
        if mass_difference != Ratio::ZERO {
            let change = mul(mass_difference, sub(next, at)?)?;
            delta = add(add(delta, change)?, change)?;
            bounds.include(delta);
        }
        at = next;
    }
    Ok(bounds)
}

struct CdfCursor<'a> {
    remaining: &'a [(Ratio, Ratio)],
    mass: Ratio,
}

impl<'a> CdfCursor<'a> {
    fn new(atoms: &'a [(Ratio, Ratio)]) -> Self {
        Self {
            remaining: atoms,
            mass: Ratio::ZERO,
        }
    }

    fn advance(&mut self, at: Ratio, hi: Ratio) -> Result<Ratio, ScoreError> {
        while let Some((&(location, weight), rest)) = self.remaining.split_first() {
            if location > at {
                return Ok(location.min(hi));
            }
            self.mass = add(self.mass, weight)?;
            self.remaining = rest;
        }
        Ok(hi)
    }
}
