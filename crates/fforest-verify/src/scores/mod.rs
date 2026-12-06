//! Proper scoring of driver-projected finite predictive laws (§10.6, BD-273).
//!
//! Probabilities are exact, checked [`Ratio`] values. Scalar observations and
//! forecast locations are already admitted, common-unit binary64 projections;
//! they are not physical-quantity DTOs. Scalar scores use only fixed-order basic
//! IEEE-754 arithmetic, with no probability tolerance, renormalization, clipping,
//! platform transcendental functions, I/O or random draws. Brier and rational
//! known-answer paths remain exact and return an error if storage is exhausted.
//!
//! Missing and unobservable outcomes are distinct from a zero loss. The frozen
//! support interval, including its offset, is required for range normalization;
//! a width by itself cannot establish the race's loss bound.

mod auction;
mod finite;
mod interval;
mod race;
mod rational;
mod rule;
mod unit;

pub use auction::{
    AuctionForecast, AuctionObservation, AuctionScore, AuctionStatus, PriceNorm, PriceObservation,
    StatusLaw, StatusSet,
};
pub use finite::{Atom, Coverage, FiniteLaw};
pub use interval::IntervalForecast;
pub use race::{MAX_RACE_SLOTS, RaceEstimand, RaceInput, RaceObservation, RaceRoster};
pub use rational::{
    PairedLossBounds, brier_pair_bounds, crps_exact, crps_pair_bounds_exact, interval_score_exact,
};
pub use rule::{LossSpan, ScoringRule, SlotWeights, Span};
pub use unit::{ForecastPair, ForecastRaceUnit, RaceResult, RaceScaling};

use fforest_core::{
    refusal::{REF_105, REF_110, REF_111, REF_210, REF_221, REF_231, REF_239, Refusal},
    units::Ratio,
};
use std::fmt;

/// Upper bound on one supplied empirical roster, before zero-weight atoms or
/// repeated locations are removed. Limits allocation and sorting work.
pub const MAX_ATOMS: usize = 1_000_000;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ScoreError {
    InvalidLaw(&'static str),
    InvalidObservation(&'static str),
    NonFinite,
    ArithmeticOverflow,
    AtomLimit,
    InvalidLevel,
    ZeroWidth,
    OutsideSupport,
    NormalizerMismatch,
    UnsupportedForm,
    RaceSlotLimit,
    RosterMismatch,
    LossSpanExceeded,
}

impl ScoreError {
    /// Convert this scoring error into a deterministic, catalogue-backed S0
    /// [`Refusal`] with its exact spine exit code (never exit 1).
    pub fn to_refusal(&self) -> Refusal {
        let (code, where_) = match self {
            Self::InvalidLaw(_) => (REF_239, "verify.score.invalid_law"),
            Self::InvalidObservation(_) => (REF_110, "verify.score.invalid_observation"),
            Self::NonFinite => (REF_111, "verify.score.non_finite"),
            Self::ArithmeticOverflow => (REF_111, "verify.score.arithmetic_overflow"),
            Self::AtomLimit => (REF_111, "verify.score.atom_limit"),
            Self::InvalidLevel => (REF_110, "verify.score.invalid_level"),
            Self::ZeroWidth => (REF_110, "verify.score.zero_width"),
            Self::OutsideSupport => (REF_210, "verify.score.outside_support"),
            Self::NormalizerMismatch => (REF_105, "verify.score.normalizer_mismatch"),
            Self::UnsupportedForm => (REF_110, "verify.score.unsupported_form"),
            Self::RaceSlotLimit => (REF_111, "verify.score.race_slot_limit"),
            Self::RosterMismatch => (REF_221, "verify.score.roster_mismatch"),
            Self::LossSpanExceeded => (REF_231, "verify.score.loss_span_exceeded"),
        };
        Refusal::at(code, where_).expect("owned verify score refusal")
    }
}

impl fmt::Display for ScoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidLaw(why) => write!(f, "invalid predictive law: {why}"),
            Self::InvalidObservation(why) => write!(f, "invalid outcome: {why}"),
            Self::NonFinite => f.write_str("scoring inputs must be finite"),
            Self::ArithmeticOverflow => f.write_str("score exceeds its bounded representation"),
            Self::AtomLimit => f.write_str("predictive law exceeds the atom limit"),
            Self::InvalidLevel => {
                f.write_str("coverage level must lie strictly between zero and one")
            }
            Self::ZeroWidth => f.write_str("registered support must have finite positive width"),
            Self::OutsideSupport => {
                f.write_str("outcome or predictive law lies outside registered support")
            }
            Self::NormalizerMismatch => {
                f.write_str("price normalizer differs from the frozen forecast rule")
            }
            Self::RaceSlotLimit => f.write_str("frozen race roster exceeds its slot limit"),
            Self::RosterMismatch => {
                f.write_str("race observations must cover each frozen forecast ID once")
            }
            Self::LossSpanExceeded => {
                f.write_str("paired loss exceeds the frozen span (FFOREST-REF-231)")
            }
            Self::UnsupportedForm => {
                f.write_str("this scoring form needs an explicitly bounded domain")
            }
        }
    }
}

impl std::error::Error for ScoreError {}

/// Only `Scored` is a numeric observation. Consumers must keep `Void` and
/// `Missing` on their frozen roster without treating either as score zero.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ScoreOutcome<T> {
    Scored(T),
    Void,
    Missing,
}

/// Complete support frozen before outcomes. Endpoints are inclusive.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ScoreDomain {
    lo: f64,
    hi: f64,
    width: f64,
}

impl ScoreDomain {
    pub fn new(lo: f64, hi: f64) -> Result<Self, ScoreError> {
        finite(lo)?;
        finite(hi)?;
        let width = hi - lo;
        if width <= 0.0 || !width.is_finite() {
            return Err(ScoreError::ZeroWidth);
        }
        Ok(Self { lo, hi, width })
    }

    pub const fn lo(self) -> f64 {
        self.lo
    }
    pub const fn hi(self) -> f64 {
        self.hi
    }
    pub const fn width(self) -> f64 {
        self.width
    }

    pub fn contains(self, value: f64) -> bool {
        value >= self.lo && value <= self.hi
    }
}

/// Attained minimum and maximum over a declared outcome domain. These are
/// scalar arithmetic results, not outward certified interval enclosures.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ScoreBounds {
    pub min: f64,
    pub max: f64,
}

/// Exact binary Brier score. Endpoints are legitimate forecasts, even when wrong.
pub fn brier(p: Ratio, occurred: bool) -> Result<Ratio, ScoreError> {
    probability(p)?;
    let difference = if occurred { sub(Ratio::ONE, p)? } else { p };
    mul(difference, difference)
}

/// Undefined at a perfect (zero-loss) baseline. All means must be finite and
/// nonnegative; means must have been formed on the same frozen roster upstream.
pub fn skill(mean_score: f64, mean_baseline: f64) -> Result<Option<f64>, ScoreError> {
    finite(mean_score)?;
    finite(mean_baseline)?;
    if mean_score < 0.0 || mean_baseline < 0.0 {
        return Err(ScoreError::InvalidObservation(
            "mean losses must be nonnegative",
        ));
    }
    if mean_baseline == 0.0 {
        return Ok(None);
    }
    Ok(Some(arithmetic(1.0 - mean_score / mean_baseline)?))
}

fn finite(value: f64) -> Result<f64, ScoreError> {
    if value.is_finite() {
        Ok(value)
    } else {
        Err(ScoreError::NonFinite)
    }
}

fn arithmetic(value: f64) -> Result<f64, ScoreError> {
    if value.is_finite() {
        Ok(value)
    } else {
        Err(ScoreError::ArithmeticOverflow)
    }
}

fn probability(p: Ratio) -> Result<(), ScoreError> {
    if p < Ratio::ZERO || p > Ratio::ONE {
        Err(ScoreError::InvalidLaw("probability must lie in [0,1]"))
    } else {
        Ok(())
    }
}

fn level(value: Ratio) -> Result<(), ScoreError> {
    if value > Ratio::ZERO && value < Ratio::ONE {
        Ok(())
    } else {
        Err(ScoreError::InvalidLevel)
    }
}

fn add(a: Ratio, b: Ratio) -> Result<Ratio, ScoreError> {
    a.checked_add(b).ok_or(ScoreError::ArithmeticOverflow)
}
fn sub(a: Ratio, b: Ratio) -> Result<Ratio, ScoreError> {
    a.checked_sub(b).ok_or(ScoreError::ArithmeticOverflow)
}
fn mul(a: Ratio, b: Ratio) -> Result<Ratio, ScoreError> {
    a.checked_mul(b).ok_or(ScoreError::ArithmeticOverflow)
}
fn div(a: Ratio, b: Ratio) -> Result<Ratio, ScoreError> {
    a.checked_div(b).ok_or(ScoreError::ArithmeticOverflow)
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod refusal_adapter_tests {
    use super::*;
    use fforest_core::refusal::row;

    #[test]
    fn every_score_error_variant_maps_to_owned_refusal() {
        let cases = [
            ScoreError::InvalidLaw("empty"),
            ScoreError::InvalidObservation("negative"),
            ScoreError::NonFinite,
            ScoreError::ArithmeticOverflow,
            ScoreError::AtomLimit,
            ScoreError::InvalidLevel,
            ScoreError::ZeroWidth,
            ScoreError::OutsideSupport,
            ScoreError::NormalizerMismatch,
            ScoreError::UnsupportedForm,
            ScoreError::RaceSlotLimit,
            ScoreError::RosterMismatch,
            ScoreError::LossSpanExceeded,
        ];
        for err in cases {
            let refusal = err.to_refusal();
            let entry = row(refusal.code()).expect("catalogue row exists");
            assert_eq!(refusal.exit(), entry.exit);
            assert_ne!(refusal.exit().0, 1);
            assert!(!refusal.code().is_retired());
        }
        assert_eq!(ScoreError::LossSpanExceeded.to_refusal().code(), REF_231);
        assert_eq!(ScoreError::InvalidLaw("x").to_refusal().code(), REF_239);
    }
}
