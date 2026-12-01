use super::{ScoreBounds, ScoreDomain, ScoreError, arithmetic, finite, level, sub};
use fforest_core::units::Ratio;

/// A forecast of exactly two quantiles. The interval score is proper for these
/// quantiles; constructing this value is not evidence of calibration.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct IntervalForecast {
    lo: f64,
    hi: f64,
    level: Ratio,
}

impl IntervalForecast {
    pub fn new(lo: f64, hi: f64, coverage: Ratio) -> Result<Self, ScoreError> {
        finite(lo)?;
        finite(hi)?;
        level(coverage)?;
        if lo > hi {
            return Err(ScoreError::InvalidLaw("interval endpoints are inverted"));
        }
        arithmetic(hi - lo)?;
        Ok(Self {
            lo,
            hi,
            level: coverage,
        })
    }

    pub const fn lo(self) -> f64 {
        self.lo
    }
    pub const fn hi(self) -> f64 {
        self.hi
    }
    pub const fn level(self) -> Ratio {
        self.level
    }

    pub fn score(self, y: f64) -> Result<f64, ScoreError> {
        finite(y)?;
        let alpha = sub(Ratio::ONE, self.level)?.as_f64();
        let distance = if y < self.lo {
            arithmetic(self.lo - y)?
        } else if y > self.hi {
            arithmetic(y - self.hi)?
        } else {
            0.0
        };
        arithmetic((self.hi - self.lo) + (2.0 / alpha) * distance)
    }

    pub fn covers(self, y: f64) -> Result<bool, ScoreError> {
        finite(y)?;
        Ok(y >= self.lo && y <= self.hi)
    }

    pub fn score_bounds(self, domain: ScoreDomain) -> Result<ScoreBounds, ScoreError> {
        let nearest = self.lo.clamp(domain.lo(), domain.hi());
        Ok(ScoreBounds {
            min: self.score(nearest)?,
            max: self.score(domain.lo())?.max(self.score(domain.hi())?),
        })
    }
}
