use super::{
    MAX_ATOMS, ScoreBounds, ScoreDomain, ScoreError, add, arithmetic, div, finite, level, mul,
    probability, sub,
};
use fforest_core::units::Ratio;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Atom {
    pub at: f64,
    pub probability: Ratio,
}

/// A checked empirical predictive law. Atoms are sorted, equal locations are
/// merged, and probabilities sum to exactly one. There is no implicit numerical
/// tolerance or repair of a nearly normalized law.
#[derive(Clone, Debug, PartialEq)]
pub struct FiniteLaw {
    atoms: Vec<Atom>,
    cumulative: Vec<Ratio>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Coverage {
    pub at_50: bool,
    pub at_80: bool,
    pub at_95: bool,
}

impl FiniteLaw {
    pub fn discrete(mut atoms: Vec<Atom>) -> Result<Self, ScoreError> {
        if atoms.len() > MAX_ATOMS {
            return Err(ScoreError::AtomLimit);
        }
        let mut total = Ratio::ZERO;
        for atom in &mut atoms {
            finite(atom.at)?;
            probability(atom.probability)?;
            total = add(total, atom.probability)?;
            if total > Ratio::ONE {
                return Err(ScoreError::InvalidLaw("probabilities do not sum to one"));
            }
            if atom.at == 0.0 {
                atom.at = 0.0;
            }
        }
        if total != Ratio::ONE {
            return Err(ScoreError::InvalidLaw("probabilities do not sum to one"));
        }
        atoms.retain(|atom| atom.probability != Ratio::ZERO);
        atoms.sort_by(|a, b| a.at.total_cmp(&b.at));
        let mut merged: Vec<Atom> = Vec::with_capacity(atoms.len());
        for atom in atoms {
            if let Some(previous) = merged.last_mut().filter(|previous| previous.at == atom.at) {
                previous.probability = add(previous.probability, atom.probability)?;
            } else {
                merged.push(atom);
            }
        }
        let mut cdf = Ratio::ZERO;
        let mut cumulative = Vec::with_capacity(merged.len());
        for atom in &merged {
            cdf = add(cdf, atom.probability)?;
            cumulative.push(cdf);
        }
        Ok(Self {
            atoms: merged,
            cumulative,
        })
    }

    /// Explicit empirical point mass. This does not admit a bare projection or
    /// provide the frozen deterministic premise required by forecast registration.
    pub fn dirac(at: f64) -> Result<Self, ScoreError> {
        Self::discrete(vec![Atom {
            at,
            probability: Ratio::ONE,
        }])
    }

    pub fn ensemble(members: &[f64]) -> Result<Self, ScoreError> {
        if members.is_empty() {
            return Err(ScoreError::InvalidLaw("ensemble is empty"));
        }
        if members.len() > MAX_ATOMS {
            return Err(ScoreError::AtomLimit);
        }
        let probability = Ratio::from_parts(1, members.len() as u64)
            .map_err(|_| ScoreError::ArithmeticOverflow)?;
        Self::discrete(members.iter().map(|&at| Atom { at, probability }).collect())
    }

    pub fn bernoulli(p: Ratio) -> Result<Self, ScoreError> {
        probability(p)?;
        Self::discrete(vec![
            Atom {
                at: 0.0,
                probability: sub(Ratio::ONE, p)?,
            },
            Atom {
                at: 1.0,
                probability: p,
            },
        ])
    }

    pub fn atoms(&self) -> &[Atom] {
        &self.atoms
    }

    /// Integral of (F(x) - 1{x >= y})². Integrating constant-CDF segments avoids
    /// subtracting two large near-equal expectations and requires O(n) work after
    /// one O(n log n) admission sort. Every summand is nonnegative.
    pub fn crps(&self, y: f64) -> Result<f64, ScoreError> {
        finite(y)?;
        let first = self.atoms[0].at;
        let last = self.atoms[self.atoms.len() - 1].at;
        let mut score = if y < first {
            arithmetic(first - y)?
        } else if y > last {
            arithmetic(y - last)?
        } else {
            0.0
        };
        for (i, pair) in self.atoms.windows(2).enumerate() {
            let lo = pair[0].at;
            let hi = pair[1].at;
            let below = self.cumulative[i].as_f64();
            // Subtract in Ratio space so a very small tail is not lost to 1-p.
            let above = sub(Ratio::ONE, self.cumulative[i])?.as_f64();
            let cut = y.clamp(lo, hi);
            let left = arithmetic(cut - lo)?;
            let right = arithmetic(hi - cut)?;
            let segment = arithmetic(below * below * left + above * above * right)?;
            score = arithmetic(score + segment)?;
        }
        Ok(score)
    }

    /// Both forecast support and realized y must be within the frozen domain;
    /// rejecting a breach preserves the claimed range bound instead of clipping.
    pub fn crps_normalized(&self, y: f64, domain: ScoreDomain) -> Result<f64, ScoreError> {
        finite(y)?;
        self.check_domain(domain)?;
        if !domain.contains(y) {
            return Err(ScoreError::OutsideSupport);
        }
        arithmetic(self.crps(y)? / domain.width())
    }

    fn check_domain(&self, domain: ScoreDomain) -> Result<(), ScoreError> {
        if !domain.contains(self.atoms[0].at)
            || !domain.contains(self.atoms[self.atoms.len() - 1].at)
        {
            Err(ScoreError::OutsideSupport)
        } else {
            Ok(())
        }
    }

    /// CRPS is convex in y: a median attains its minimum, and an endpoint
    /// attains the maximum on a closed outcome interval. No sampled grid is used.
    pub fn crps_bounds(&self, domain: ScoreDomain) -> Result<ScoreBounds, ScoreError> {
        let median = self
            .quantile(Ratio::new(1, 2).expect("fixed ratio"))?
            .clamp(domain.lo(), domain.hi());
        Ok(ScoreBounds {
            min: self.crps(median)?,
            max: self.crps(domain.lo())?.max(self.crps(domain.hi())?),
        })
    }

    pub fn normalized_bounds(&self, domain: ScoreDomain) -> Result<ScoreBounds, ScoreError> {
        self.check_domain(domain)?;
        let bounds = self.crps_bounds(domain)?;
        Ok(ScoreBounds {
            min: arithmetic(bounds.min / domain.width())?,
            max: arithmetic(bounds.max / domain.width())?,
        })
    }

    /// Exact randomized PIT, F(y-) + v (F(y)-F(y-)). The caller supplies its
    /// independently keyed draw. This method generates no randomness.
    pub fn pit(&self, y: f64, v: Ratio) -> Result<Ratio, ScoreError> {
        finite(y)?;
        probability(v)?;
        let index = self.atoms.partition_point(|atom| atom.at < y);
        let left = if index == 0 {
            Ratio::ZERO
        } else {
            self.cumulative[index - 1]
        };
        let mass = self
            .atoms
            .get(index)
            .filter(|atom| atom.at == y)
            .map_or(Ratio::ZERO, |atom| atom.probability);
        add(left, mul(v, mass)?)
    }

    /// Lower inverse CDF; probabilities zero and one return the extreme atoms.
    pub fn quantile(&self, p: Ratio) -> Result<f64, ScoreError> {
        probability(p)?;
        let index = self.cumulative.partition_point(|cdf| *cdf < p);
        Ok(self.atoms[index].at)
    }

    pub fn covers(&self, y: f64, coverage: Ratio) -> Result<bool, ScoreError> {
        finite(y)?;
        level(coverage)?;
        let tail = div(
            sub(Ratio::ONE, coverage)?,
            Ratio::new(2, 1).expect("fixed ratio"),
        )?;
        let lo = self.quantile(tail)?;
        let hi = self.quantile(sub(Ratio::ONE, tail)?)?;
        Ok(y >= lo && y <= hi)
    }

    pub fn coverage(&self, y: f64) -> Result<Coverage, ScoreError> {
        Ok(Coverage {
            at_50: self.covers(y, Ratio::new(1, 2).expect("fixed ratio"))?,
            at_80: self.covers(y, Ratio::new(4, 5).expect("fixed ratio"))?,
            at_95: self.covers(y, Ratio::new(19, 20).expect("fixed ratio"))?,
        })
    }
}
