//! §10.6 `ScoringRule` wire types and P-8 canonical codecs (`LossSpan`, `SlotWeights`,
//! `Span`, `ScoringRule`, plus `Canonical` impls for `AuctionStatus`, `StatusSet`, `PriceNorm`;
//! BD-273/BD-277).
//!
//! Pure K4 kernel: zero bare `f64` parameters in public functions (INV-UNIT-1), zero serde,
//! zero I/O, zero clocks.

use super::{AuctionStatus, PriceNorm, ScoreDomain, ScoreError, StatusSet, level};
use fforest_core::canonical::{self, Canonical, Error as CanonicalError, Value, obj, require_fields, variant};
use fforest_core::units::{Interval, Ratio};

/// Positive finite loss span bound frozen before outcomes (§10.6).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LossSpan(f64);

impl LossSpan {
    /// Construct a `LossSpan` from a strictly positive exact [`Ratio`].
    pub fn from_ratio(value: Ratio) -> Result<Self, ScoreError> {
        if value <= Ratio::ZERO {
            return Err(ScoreError::InvalidLaw("LossSpan must be strictly positive"));
        }
        let v = value.as_f64();
        if !v.is_finite() || v <= 0.0 {
            return Err(ScoreError::NonFinite);
        }
        Ok(Self(v))
    }

    /// Construct a `LossSpan` from the width of a checked [`ScoreDomain`].
    pub fn from_domain(domain: ScoreDomain) -> Self {
        Self(domain.width())
    }

    /// Construct a `LossSpan` from a checked [`Interval<f64>`] whose width is finite and positive.
    pub fn from_interval(interval: Interval<f64>) -> Result<Self, ScoreError> {
        let domain = ScoreDomain::new(*interval.lo(), *interval.hi())?;
        Ok(Self::from_domain(domain))
    }

    /// Positive finite width value.
    pub const fn value(self) -> f64 {
        self.0
    }
}

impl Canonical for LossSpan {
    fn to_value(&self) -> Value {
        self.0.to_value()
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        let v = f64::from_value(value)?;
        if !v.is_finite() || v <= 0.0 {
            return Err(CanonicalError::new(
                0,
                "LossSpan must be a finite positive binary64 number",
            ));
        }
        Ok(Self(v))
    }
}

/// Slot weighting rule for an update unit (§10.6).
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum SlotWeights {
    Equal,
    Volume,
}

impl Canonical for SlotWeights {
    fn to_value(&self) -> Value {
        Value::str(match self {
            Self::Equal => "Equal",
            Self::Volume => "Volume",
        })
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        match value.as_str() {
            Some("Equal") => Ok(Self::Equal),
            Some("Volume") => Ok(Self::Volume),
            _ => Err(CanonicalError::new(0, "unknown SlotWeights variant")),
        }
    }
}

/// Loss-span scaling policy frozen with a [`ScoringRule`] (§10.6).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Span {
    Constant(LossSpan),
    PerSlot,
}

impl Canonical for Span {
    fn to_value(&self) -> Value {
        match self {
            Self::Constant(span) => variant("Constant", span.to_value()),
            Self::PerSlot => Value::str("PerSlot"),
        }
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        if value.as_str() == Some("PerSlot") {
            return Ok(Self::PerSlot);
        }
        let fields = value
            .as_object()
            .filter(|f| f.len() == 1)
            .ok_or_else(|| CanonicalError::new(0, "invalid Span"))?;
        match fields[0].0.as_str() {
            "Constant" => Ok(Self::Constant(LossSpan::from_value(&fields[0].1)?)),
            _ => Err(CanonicalError::new(0, "unknown Span variant")),
        }
    }
}

impl Canonical for AuctionStatus {
    fn to_value(&self) -> Value {
        Value::str(match self {
            Self::AwardPriced => "AwardPriced",
            Self::AwardUnpriced => "AwardUnpriced",
            Self::NoAward => "NoAward",
            Self::Withdrawn => "Withdrawn",
        })
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        match value.as_str() {
            Some("AwardPriced") => Ok(Self::AwardPriced),
            Some("AwardUnpriced") => Ok(Self::AwardUnpriced),
            Some("NoAward") => Ok(Self::NoAward),
            Some("Withdrawn") => Ok(Self::Withdrawn),
            _ => Err(CanonicalError::new(0, "unknown AuctionStatus variant")),
        }
    }
}

impl Canonical for StatusSet {
    fn to_value(&self) -> Value {
        Value::Array(self.iter().map(|s| s.to_value()).collect())
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        let arr = value
            .as_array()
            .ok_or_else(|| CanonicalError::new(0, "StatusSet must be an array"))?;
        let mut statuses = Vec::with_capacity(arr.len());
        let mut prev: Option<AuctionStatus> = None;
        for item in arr {
            let status = AuctionStatus::from_value(item)?;
            if let Some(p) = prev
                && status <= p
            {
                return Err(CanonicalError::new(
                    0,
                    "StatusSet entries must be strictly ascending and unique",
                ));
            }
            prev = Some(status);
            statuses.push(status);
        }
        StatusSet::new(statuses).map_err(|e| CanonicalError::new(0, e.to_string()))
    }
}

impl Canonical for PriceNorm {
    fn to_value(&self) -> Value {
        Value::str(match self {
            Self::UpsetRate => "UpsetRate",
            Self::PublishedAppraisal => "PublishedAppraisal",
        })
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        match value.as_str() {
            Some("UpsetRate") => Ok(Self::UpsetRate),
            Some("PublishedAppraisal") => Ok(Self::PublishedAppraisal),
            _ => Err(CanonicalError::new(0, "unknown PriceNorm variant")),
        }
    }
}

/// Proper scoring rule frozen into every `ForecastRecord` and `StudyRecord` (§10.6).
#[derive(Clone, Debug, PartialEq)]
pub enum ScoringRule {
    Crps {
        span: Span,
        weights: SlotWeights,
    },
    Interval {
        level: Ratio,
    },
    Brier {
        span: Span,
        weights: SlotWeights,
    },
    LogDiagnostic,
    AuctionOutcome {
        statuses: StatusSet,
        norm: PriceNorm,
        w: Ratio,
        span: Span,
        weights: SlotWeights,
    },
}

impl ScoringRule {
    /// Validate rule invariants (`Interval.level` in `(0, 1)`, `AuctionOutcome.w >= 0`).
    pub fn validate(&self) -> Result<(), ScoreError> {
        match self {
            Self::Crps { .. } | Self::Brier { .. } | Self::LogDiagnostic => Ok(()),
            Self::Interval { level: cov } => level(*cov),
            Self::AuctionOutcome { w, .. } => {
                if *w < Ratio::ZERO {
                    Err(ScoreError::InvalidLaw("auction price weight must be nonnegative"))
                } else {
                    Ok(())
                }
            }
        }
    }

    /// True if this rule uses [`Span::PerSlot`].
    pub const fn uses_per_slot_span(&self) -> bool {
        matches!(
            self,
            Self::Crps {
                span: Span::PerSlot,
                ..
            } | Self::Brier {
                span: Span::PerSlot,
                ..
            } | Self::AuctionOutcome {
                span: Span::PerSlot,
                ..
            }
        )
    }

    /// Canonical P-8 byte representation of this scoring rule.
    pub fn p8_bytes(&self) -> Result<Vec<u8>, CanonicalError> {
        self.validate()
            .map_err(|e| CanonicalError::new(0, e.to_string()))?;
        canonical::encode(&self.to_value())
    }
}

impl Canonical for ScoringRule {
    fn to_value(&self) -> Value {
        match self {
            Self::Crps { span, weights } => variant(
                "Crps",
                obj([("span", span.to_value()), ("weights", weights.to_value())]),
            ),
            Self::Interval { level } => variant("Interval", obj([("level", level.to_value())])),
            Self::Brier { span, weights } => variant(
                "Brier",
                obj([("span", span.to_value()), ("weights", weights.to_value())]),
            ),
            Self::LogDiagnostic => Value::str("LogDiagnostic"),
            Self::AuctionOutcome {
                statuses,
                norm,
                w,
                span,
                weights,
            } => variant(
                "AuctionOutcome",
                obj([
                    ("norm", norm.to_value()),
                    ("span", span.to_value()),
                    ("statuses", statuses.to_value()),
                    ("w", w.to_value()),
                    ("weights", weights.to_value()),
                ]),
            ),
        }
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        if value.as_str() == Some("LogDiagnostic") {
            return Ok(Self::LogDiagnostic);
        }
        let fields = value
            .as_object()
            .filter(|f| f.len() == 1)
            .ok_or_else(|| CanonicalError::new(0, "invalid ScoringRule"))?;
        let (tag, payload) = &fields[0];
        let rule = match tag.as_str() {
            "Crps" => {
                require_fields(payload, &["span", "weights"])?;
                Self::Crps {
                    span: Span::from_value(payload.get("span").expect("checked"))?,
                    weights: SlotWeights::from_value(payload.get("weights").expect("checked"))?,
                }
            }
            "Interval" => {
                require_fields(payload, &["level"])?;
                Self::Interval {
                    level: Ratio::from_value(payload.get("level").expect("checked"))?,
                }
            }
            "Brier" => {
                require_fields(payload, &["span", "weights"])?;
                Self::Brier {
                    span: Span::from_value(payload.get("span").expect("checked"))?,
                    weights: SlotWeights::from_value(payload.get("weights").expect("checked"))?,
                }
            }
            "AuctionOutcome" => {
                require_fields(payload, &["norm", "span", "statuses", "w", "weights"])?;
                Self::AuctionOutcome {
                    statuses: StatusSet::from_value(payload.get("statuses").expect("checked"))?,
                    norm: PriceNorm::from_value(payload.get("norm").expect("checked"))?,
                    w: Ratio::from_value(payload.get("w").expect("checked"))?,
                    span: Span::from_value(payload.get("span").expect("checked"))?,
                    weights: SlotWeights::from_value(payload.get("weights").expect("checked"))?,
                }
            }
            _ => return Err(CanonicalError::new(0, "unknown ScoringRule variant")),
        };
        rule.validate()
            .map_err(|e| CanonicalError::new(0, e.to_string()))?;
        Ok(rule)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use fforest_core::canonical::{from_bytes, to_bytes};

    #[test]
    fn scoring_rule_section_10_6_goldens() {
        let interval = ScoringRule::Interval {
            level: Ratio::new(4, 5).unwrap(),
        };
        assert_eq!(to_bytes(&interval).unwrap(), br#"{"Interval":{"level":"4/5"}}"#);
        assert_eq!(
            from_bytes::<ScoringRule>(br#"{"Interval":{"level":"4/5"}}"#).unwrap(),
            interval
        );

        assert_eq!(
            to_bytes(&ScoringRule::LogDiagnostic).unwrap(),
            br#""LogDiagnostic""#
        );

        let crps = ScoringRule::Crps {
            span: Span::Constant(LossSpan::from_ratio(Ratio::ONE).unwrap()),
            weights: SlotWeights::Equal,
        };
        assert_eq!(
            to_bytes(&crps).unwrap(),
            br#"{"Crps":{"span":{"Constant":1},"weights":"Equal"}}"#
        );

        let auction = ScoringRule::AuctionOutcome {
            statuses: StatusSet::new([
                AuctionStatus::AwardPriced,
                AuctionStatus::AwardUnpriced,
                AuctionStatus::NoAward,
            ])
            .unwrap(),
            norm: PriceNorm::UpsetRate,
            w: Ratio::ONE,
            span: Span::PerSlot,
            weights: SlotWeights::Volume,
        };
        let bytes = to_bytes(&auction).unwrap();
        assert_eq!(from_bytes::<ScoringRule>(&bytes).unwrap(), auction);
    }
}
