//! Bind the two forecasts, score rule, support and span before an update unit resolves.
use super::race::PairedDifference;
use super::rational::{admit_atoms, crps_pair_sorted_bounds, crps_sorted};
use super::{
    MAX_ATOMS, MAX_RACE_SLOTS, RaceInput, RaceRoster, ScoreError, brier, brier_pair_bounds, div,
    probability, sub,
};
use fforest_core::{ids::ForecastId, units::Ratio};
use std::collections::BTreeMap;

#[derive(Clone, Debug)]
pub struct ForecastPair<T> {
    pub id: ForecastId,
    pub weight: Ratio,
    pub baseline: T,
    pub candidate: T,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RaceScaling {
    /// A common bound of one for binary Brier or range-normalized CRPS.
    Unit,
    /// Freeze the tight bound for each pair, including an exact zero for ties.
    PerSlot,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RaceResult {
    Binary(bool),
    Scalar(Ratio),
    Missing,
    Void,
    Redacted,
}

type Atoms = Vec<(Ratio, Ratio)>;

enum Prediction {
    Binary(Ratio, Ratio),
    Scalar { baseline: Atoms, candidate: Atoms },
}

enum Rule {
    Brier,
    NormalizedCrps { lo: Ratio, hi: Ratio, width: Ratio },
}

/// A single frozen unit using one score rule. Settlement takes raw outcomes by
/// ID and derives both losses from the original pair on the very same outcome.
pub struct ForecastRaceUnit {
    roster: RaceRoster,
    forecasts: BTreeMap<ForecastId, Prediction>,
    rule: Rule,
}

impl ForecastRaceUnit {
    pub fn binary(
        rows: Vec<ForecastPair<Ratio>>,
        scaling: RaceScaling,
    ) -> Result<Self, ScoreError> {
        Self::admit(rows, Rule::Brier, scaling, |base, model| {
            probability(base)?;
            probability(model)?;
            let span = match scaling {
                RaceScaling::Unit => Ratio::ONE,
                RaceScaling::PerSlot => brier_pair_bounds(base, model)?.span()?,
            };
            Ok((Prediction::Binary(base, model), span))
        })
    }

    /// Probabilities and scalar coordinates are exact. All positive-mass
    /// atoms and each resolved outcome must lie in the frozen support.
    pub fn normalized_crps(
        rows: Vec<ForecastPair<Vec<(Ratio, Ratio)>>>,
        lo: Ratio,
        hi: Ratio,
        scaling: RaceScaling,
    ) -> Result<Self, ScoreError> {
        if hi <= lo {
            return Err(ScoreError::ZeroWidth);
        }
        let width = sub(hi, lo)?;
        let mut remaining = MAX_ATOMS;
        Self::admit(
            rows,
            Rule::NormalizedCrps { lo, hi, width },
            scaling,
            |base, model| {
                remaining = remaining
                    .checked_sub(base.len())
                    .and_then(|n| n.checked_sub(model.len()))
                    .ok_or(ScoreError::AtomLimit)?;
                let baseline = admit_atoms(&base)?;
                let candidate = admit_atoms(&model)?;
                for law in [&baseline, &candidate] {
                    if law[0].0 < lo || law[law.len() - 1].0 > hi {
                        return Err(ScoreError::OutsideSupport);
                    }
                }
                let span = match scaling {
                    RaceScaling::Unit => Ratio::ONE,
                    RaceScaling::PerSlot => div(
                        crps_pair_sorted_bounds(&baseline, &candidate, lo, hi)?.span()?,
                        width,
                    )?,
                };
                Ok((
                    Prediction::Scalar {
                        baseline,
                        candidate,
                    },
                    span,
                ))
            },
        )
    }

    fn admit<T>(
        rows: Vec<ForecastPair<T>>,
        rule: Rule,
        scaling: RaceScaling,
        mut pair: impl FnMut(T, T) -> Result<(Prediction, Ratio), ScoreError>,
    ) -> Result<Self, ScoreError> {
        if rows.len() > MAX_RACE_SLOTS {
            return Err(ScoreError::RaceSlotLimit);
        }
        let mut slots = Vec::with_capacity(rows.len());
        let mut forecasts = BTreeMap::new();
        for row in rows {
            let (prediction, span) = pair(row.baseline, row.candidate)?;
            if forecasts.insert(row.id, prediction).is_some() {
                return Err(ScoreError::InvalidLaw("duplicate forecast ID in race unit"));
            }
            slots.push((row.id, row.weight, span));
        }
        let roster = match scaling {
            RaceScaling::Unit => RaceRoster::with_common_span(
                Ratio::ONE,
                slots
                    .into_iter()
                    .map(|(id, weight, _)| (id, weight))
                    .collect(),
            )?,
            RaceScaling::PerSlot => RaceRoster::with_slot_spans(slots)?,
        };
        Ok(Self {
            roster,
            forecasts,
            rule,
        })
    }

    pub fn evaluate(&self, rows: Vec<(ForecastId, RaceResult)>) -> Result<RaceInput, ScoreError> {
        self.roster.evaluate_with(rows, |id, outcome| {
            let prediction = self.forecasts.get(&id).ok_or(ScoreError::RosterMismatch)?;
            let delta = match (&self.rule, prediction, outcome) {
                (_, _, RaceResult::Missing) => return Ok(PairedDifference::Missing),
                (_, _, RaceResult::Void) => return Ok(PairedDifference::Void),
                (_, _, RaceResult::Redacted) => return Ok(PairedDifference::Redacted),
                (Rule::Brier, Prediction::Binary(base, model), RaceResult::Binary(yes)) => {
                    if base == model {
                        Ratio::ZERO
                    } else {
                        sub(brier(*base, yes)?, brier(*model, yes)?)?
                    }
                }
                (
                    Rule::NormalizedCrps { lo, hi, width },
                    Prediction::Scalar {
                        baseline,
                        candidate,
                    },
                    RaceResult::Scalar(y),
                ) => {
                    if y < *lo || y > *hi {
                        return Err(ScoreError::OutsideSupport);
                    }
                    if baseline == candidate {
                        Ratio::ZERO
                    } else {
                        div(
                            sub(crps_sorted(baseline, y)?, crps_sorted(candidate, y)?)?,
                            *width,
                        )?
                    }
                }
                _ => {
                    return Err(ScoreError::InvalidObservation(
                        "outcome does not match the frozen scoring rule",
                    ));
                }
            };
            Ok(PairedDifference::Resolved(delta))
        })
    }
}
