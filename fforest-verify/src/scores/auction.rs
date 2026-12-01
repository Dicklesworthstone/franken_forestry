use super::{
    FiniteLaw, ScoreBounds, ScoreDomain, ScoreError, ScoreOutcome, add, arithmetic, brier, finite,
    probability,
};
use fforest_core::units::Ratio;
use std::collections::BTreeSet;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum AuctionStatus {
    AwardPriced,
    AwardUnpriced,
    NoAward,
    Withdrawn,
}

/// Complete status roster frozen at registration, in declaration order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StatusSet(BTreeSet<AuctionStatus>);

impl StatusSet {
    pub fn new(statuses: impl IntoIterator<Item = AuctionStatus>) -> Result<Self, ScoreError> {
        let mut set = BTreeSet::new();
        for status in statuses {
            if !set.insert(status) {
                return Err(ScoreError::InvalidLaw("duplicate auction status"));
            }
        }
        if set.is_empty() {
            return Err(ScoreError::InvalidLaw("auction status set is empty"));
        }
        Ok(Self(set))
    }

    pub fn iter(&self) -> impl ExactSizeIterator<Item = AuctionStatus> + '_ {
        self.0.iter().copied()
    }
    pub fn contains(&self, status: AuctionStatus) -> bool {
        self.0.contains(&status)
    }
}

/// Immutable status probabilities. A missing, extra, repeated or out-of-order
/// category is an invalid law; probabilities must sum exactly to one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StatusLaw {
    statuses: StatusSet,
    probabilities: Vec<(AuctionStatus, Ratio)>,
}

impl StatusLaw {
    pub fn new(
        statuses: StatusSet,
        probabilities: Vec<(AuctionStatus, Ratio)>,
    ) -> Result<Self, ScoreError> {
        if probabilities.len() != statuses.0.len()
            || !statuses
                .iter()
                .eq(probabilities.iter().map(|(status, _)| *status))
        {
            return Err(ScoreError::InvalidLaw(
                "probabilities must match the frozen status order",
            ));
        }
        let mut total = Ratio::ZERO;
        for &(_, p) in &probabilities {
            probability(p)?;
            total = add(total, p)?;
        }
        if total != Ratio::ONE {
            return Err(ScoreError::InvalidLaw("probabilities do not sum to one"));
        }
        Ok(Self {
            statuses,
            probabilities,
        })
    }

    pub fn statuses(&self) -> &StatusSet {
        &self.statuses
    }
    pub fn probabilities(&self) -> &[(AuctionStatus, Ratio)] {
        &self.probabilities
    }

    pub fn brier(&self, outcome: AuctionStatus) -> Result<ScoreOutcome<Ratio>, ScoreError> {
        if !self.statuses.contains(outcome) {
            return Ok(ScoreOutcome::Void);
        }
        let mut score = Ratio::ZERO;
        for &(status, p) in &self.probabilities {
            score = add(score, brier(p, status == outcome)?)?;
        }
        Ok(ScoreOutcome::Scored(score))
    }

    pub fn score_bounds(&self) -> Result<(Ratio, Ratio), ScoreError> {
        let mut scores = self
            .statuses
            .iter()
            .map(|status| -> Result<Ratio, ScoreError> {
                match self.brier(status)? {
                    ScoreOutcome::Scored(value) => Ok(value),
                    _ => unreachable!("status selected from admitted set"),
                }
            });
        let first = scores.next().expect("nonempty admitted set")?;
        let mut bounds = (first, first);
        for score in scores {
            let score = score?;
            bounds.0 = bounds.0.min(score);
            bounds.1 = bounds.1.max(score);
        }
        Ok(bounds)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PriceNorm {
    UpsetRate,
    PublishedAppraisal,
}

/// Published price and the frozen, matching normalizer in the same price units.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PriceObservation {
    price: f64,
    normalizer: f64,
    norm: PriceNorm,
}

impl PriceObservation {
    pub fn new(price: f64, normalizer: f64, norm: PriceNorm) -> Result<Self, ScoreError> {
        finite(price)?;
        finite(normalizer)?;
        if normalizer <= 0.0 {
            return Err(ScoreError::InvalidObservation(
                "price normalizer must be positive",
            ));
        }
        arithmetic(price / normalizer)?;
        Ok(Self {
            price,
            normalizer,
            norm,
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum AuctionObservation {
    Published {
        status: AuctionStatus,
        price: Option<PriceObservation>,
    },
    NotObservable,
    Unpublished,
}

#[derive(Clone, Debug, PartialEq)]
pub struct AuctionForecast {
    status: StatusLaw,
    price: FiniteLaw,
    norm: PriceNorm,
    weight: Ratio,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AuctionScore {
    pub status: Ratio,
    /// Unweighted CRPS on price / normalizer, only when AwardPriced resolves.
    pub price: Option<f64>,
    pub price_weight: Ratio,
    pub total: f64,
}

impl AuctionForecast {
    /// `price` is the conditional predictive law of price / normalizer, given
    /// AwardPriced. No upset-price threshold is used to infer an award status.
    pub fn new(
        status: StatusLaw,
        price: FiniteLaw,
        norm: PriceNorm,
        weight: Ratio,
    ) -> Result<Self, ScoreError> {
        if weight < Ratio::ZERO {
            return Err(ScoreError::InvalidLaw("price weight must be nonnegative"));
        }
        Ok(Self {
            status,
            price,
            norm,
            weight,
        })
    }

    pub fn score(
        &self,
        observation: AuctionObservation,
    ) -> Result<ScoreOutcome<AuctionScore>, ScoreError> {
        let (status, observed_price) = match observation {
            AuctionObservation::NotObservable => return Ok(ScoreOutcome::Void),
            AuctionObservation::Unpublished => return Ok(ScoreOutcome::Missing),
            AuctionObservation::Published { status, price } => (status, price),
        };
        let status_score = match self.status.brier(status)? {
            ScoreOutcome::Void => return Ok(ScoreOutcome::Void),
            ScoreOutcome::Scored(value) => value,
            ScoreOutcome::Missing => unreachable!("published status cannot be missing"),
        };
        let price_score = if status == AuctionStatus::AwardPriced {
            let price = observed_price.ok_or(ScoreError::InvalidObservation(
                "AwardPriced requires a price",
            ))?;
            if price.norm != self.norm {
                return Err(ScoreError::NormalizerMismatch);
            }
            Some(self.price.crps(price.price / price.normalizer)?)
        } else {
            if observed_price.is_some() {
                return Err(ScoreError::InvalidObservation(
                    "only AwardPriced carries a price",
                ));
            }
            None
        };
        let total =
            arithmetic(status_score.as_f64() + self.weight.as_f64() * price_score.unwrap_or(0.0))?;
        Ok(ScoreOutcome::Scored(AuctionScore {
            status: status_score,
            price: price_score,
            price_weight: self.weight,
            total,
        }))
    }

    /// Best/worst scores for a missing result over all frozen statuses and, when
    /// needed, the complete conditional normalized-price outcome domain.
    pub fn score_bounds(
        &self,
        price_domain: Option<ScoreDomain>,
    ) -> Result<ScoreBounds, ScoreError> {
        let mut bounds: Option<ScoreBounds> = None;
        for status in self.status.statuses.iter() {
            let ScoreOutcome::Scored(status_score) = self.status.brier(status)? else {
                unreachable!()
            };
            let base = status_score.as_f64();
            let price = if status == AuctionStatus::AwardPriced && self.weight != Ratio::ZERO {
                self.price
                    .crps_bounds(price_domain.ok_or(ScoreError::UnsupportedForm)?)?
            } else {
                ScoreBounds { min: 0.0, max: 0.0 }
            };
            let score = ScoreBounds {
                min: arithmetic(base + self.weight.as_f64() * price.min)?,
                max: arithmetic(base + self.weight.as_f64() * price.max)?,
            };
            bounds = Some(match bounds {
                None => score,
                Some(previous) => ScoreBounds {
                    min: previous.min.min(score.min),
                    max: previous.max.max(score.max),
                },
            });
        }
        Ok(bounds.expect("nonempty admitted status set"))
    }
}
