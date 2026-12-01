//! Pure §10.6 race input calculation on the full, frozen update-unit roster.
use super::{ScoreError, add, div, mul, sub};
use fforest_core::{ids::ForecastId, units::Ratio};

/// Maximum number of forecast slots in one frozen update unit.
pub const MAX_RACE_SLOTS: usize = 1_000_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RaceObservation {
    Resolved {
        baseline_loss: Ratio,
        candidate_loss: Ratio,
    },
    Missing,
    Void,
    Redacted,
}

pub(super) enum PairedDifference {
    Resolved(Ratio),
    Missing,
    Void,
    Redacted,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RaceEstimand {
    WeightedRawScore,
    WeightedSlotNormalized,
}

/// Pre-outcome inputs for one update unit. Weights need only be positive:
/// use one for each slot for equal weighting, or freeze the volume weights.
#[derive(Clone, Debug)]
pub struct RaceRoster {
    slots: Vec<(ForecastId, Ratio, Ratio)>,
    estimand: RaceEstimand,
    weight: Ratio,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RaceInput {
    pub estimand: RaceEstimand,
    pub slots: usize,
    pub resolved: usize,
    pub missing: usize,
    pub void: usize,
    pub redacted: usize,
    /// Weighted mean of baseline minus candidate loss; missing slots use -span.
    pub d_mean: Ratio,
    /// One bounded observation per update unit, suitable for a one-sided race.
    pub x: Ratio,
}

impl RaceRoster {
    pub fn with_common_span(
        span: Ratio,
        slots: Vec<(ForecastId, Ratio)>,
    ) -> Result<Self, ScoreError> {
        if span <= Ratio::ZERO {
            return Err(ScoreError::InvalidLaw(
                "a common loss span must be positive",
            ));
        }
        if slots.len() > MAX_RACE_SLOTS {
            return Err(ScoreError::RaceSlotLimit);
        }
        Self::freeze(
            slots.into_iter().map(|(id, w)| (id, w, span)).collect(),
            RaceEstimand::WeightedRawScore,
        )
    }

    /// Rows are (forecast ID, weight, precomputed paired loss span). A
    /// zero-span slot is legitimate for identical baseline and candidate losses.
    pub fn with_slot_spans(slots: Vec<(ForecastId, Ratio, Ratio)>) -> Result<Self, ScoreError> {
        Self::freeze(slots, RaceEstimand::WeightedSlotNormalized)
    }

    fn freeze(
        mut slots: Vec<(ForecastId, Ratio, Ratio)>,
        estimand: RaceEstimand,
    ) -> Result<Self, ScoreError> {
        if slots.is_empty() {
            return Err(ScoreError::InvalidLaw("empty race roster"));
        }
        if slots.len() > MAX_RACE_SLOTS {
            return Err(ScoreError::RaceSlotLimit);
        }
        slots.sort_unstable_by_key(|slot| slot.0);
        if slots.windows(2).any(|pair| pair[0].0 == pair[1].0) {
            return Err(ScoreError::InvalidLaw(
                "duplicate forecast ID in race roster",
            ));
        }
        let mut weight = Ratio::ZERO;
        for &(_, w, span) in &slots {
            if w <= Ratio::ZERO || span < Ratio::ZERO {
                return Err(ScoreError::InvalidLaw(
                    "race slots require positive weight and nonnegative span",
                ));
            }
            weight = add(weight, w)?;
        }
        Ok(Self {
            slots,
            estimand,
            weight,
        })
    }

    /// Require one explicit state per registered ID. Sorting by ID also makes
    /// bounded-arithmetic evaluation independent of the incoming row order.
    pub fn evaluate(
        &self,
        rows: Vec<(ForecastId, RaceObservation)>,
    ) -> Result<RaceInput, ScoreError> {
        self.evaluate_with(rows, |_, observation| {
            Ok(match observation {
                RaceObservation::Resolved {
                    baseline_loss,
                    candidate_loss,
                } => {
                    if baseline_loss < Ratio::ZERO || candidate_loss < Ratio::ZERO {
                        return Err(ScoreError::InvalidObservation(
                            "race losses must be nonnegative",
                        ));
                    }
                    PairedDifference::Resolved(sub(baseline_loss, candidate_loss)?)
                }
                RaceObservation::Missing => PairedDifference::Missing,
                RaceObservation::Void => PairedDifference::Void,
                RaceObservation::Redacted => PairedDifference::Redacted,
            })
        })
    }

    pub(super) fn evaluate_with<T>(
        &self,
        mut rows: Vec<(ForecastId, T)>,
        mut difference: impl FnMut(ForecastId, T) -> Result<PairedDifference, ScoreError>,
    ) -> Result<RaceInput, ScoreError> {
        if rows.len() != self.slots.len() {
            return Err(ScoreError::RosterMismatch);
        }
        rows.sort_unstable_by_key(|row| row.0);
        let mut result = RaceInput {
            estimand: self.estimand,
            slots: rows.len(),
            resolved: 0,
            missing: 0,
            void: 0,
            redacted: 0,
            d_mean: Ratio::ZERO,
            x: Ratio::ZERO,
        };
        let mut raw_sum = Ratio::ZERO;
        let mut normalized_sum = Ratio::ZERO;
        for (&(expected, weight, span), (id, observation)) in self.slots.iter().zip(rows) {
            if id != expected {
                return Err(ScoreError::RosterMismatch);
            }
            let lower = sub(Ratio::ZERO, span)?;
            let (delta, normalized) = match difference(id, observation)? {
                PairedDifference::Resolved(delta) => {
                    if delta < lower || delta > span {
                        return Err(ScoreError::LossSpanExceeded);
                    }
                    result.resolved += 1;
                    (
                        delta,
                        if span == Ratio::ZERO {
                            Ratio::ZERO
                        } else {
                            div(delta, span)?
                        },
                    )
                }
                other => {
                    match other {
                        PairedDifference::Missing => result.missing += 1,
                        PairedDifference::Void => result.void += 1,
                        PairedDifference::Redacted => result.redacted += 1,
                        PairedDifference::Resolved(_) => unreachable!(),
                    }
                    (lower, Ratio::new(-1, 1).expect("fixed ratio"))
                }
            };
            raw_sum = add(raw_sum, mul(weight, delta)?)?;
            normalized_sum = add(normalized_sum, mul(weight, normalized)?)?;
        }
        result.d_mean = div(raw_sum, self.weight)?;
        result.x = unit_midpoint(div(normalized_sum, self.weight)?)?;
        Ok(result)
    }
}

// Map a reduced mean in [-1, 1] to (1 + mean) / 2 without forcing the
// intermediate 1 + mean into Ratio. Since gcd(n,d) = 1, only 2 can cancel.
fn unit_midpoint(mean: Ratio) -> Result<Ratio, ScoreError> {
    let numerator = i128::from(mean.den()) + i128::from(mean.num());
    let denominator = u128::from(mean.den()) * 2;
    let cancel = if numerator % 2 == 0 { 2_u8 } else { 1 };
    let num = i64::try_from(numerator / i128::from(cancel))
        .map_err(|_| ScoreError::ArithmeticOverflow)?;
    let den = u64::try_from(denominator / u128::from(cancel))
        .map_err(|_| ScoreError::ArithmeticOverflow)?;
    Ratio::from_parts(num, den).map_err(|_| ScoreError::ArithmeticOverflow)
}

#[cfg(test)]
mod tests {
    use super::*;
    use fforest_core::ids::Digest32;

    fn id(i: u8) -> ForecastId {
        ForecastId(Digest32([i; 32]))
    }
    fn r(n: i64, d: i64) -> Ratio {
        Ratio::new(n, d).unwrap()
    }
    fn resolved(b: Ratio, c: Ratio) -> RaceObservation {
        RaceObservation::Resolved {
            baseline_loss: b,
            candidate_loss: c,
        }
    }

    #[test]
    fn plan_common_span_known_answer_keeps_overdue_slot() {
        let roster =
            RaceRoster::with_common_span(Ratio::ONE, (0..4).map(|i| (id(i), Ratio::ONE)).collect())
                .unwrap();
        let rows = vec![
            (id(3), RaceObservation::Missing),
            (id(1), resolved(r(1, 10), Ratio::ZERO)),
            (id(0), resolved(r(1, 5), Ratio::ZERO)),
            (id(2), resolved(Ratio::ZERO, r(1, 10))),
        ];
        let input = roster.evaluate(rows).unwrap();
        assert_eq!(input.d_mean, r(-1, 5));
        assert_eq!(input.x, r(2, 5));
        assert_eq!((input.resolved, input.missing, input.slots), (3, 1, 4));
        assert_eq!(input.estimand, RaceEstimand::WeightedRawScore);
    }

    #[test]
    fn representable_midpoint_survives_an_unrepresentable_one_plus_mean() {
        let m = (1_i64 << 62) + 1;
        let roster = RaceRoster::with_common_span(Ratio::ONE, vec![(id(0), Ratio::ONE)]).unwrap();
        let input = roster
            .evaluate(vec![(id(0), resolved(r(m - 2, m), Ratio::ZERO))])
            .unwrap();
        assert_eq!(input.x, r(m - 1, m));
    }

    #[test]
    fn volume_weights_and_distinct_spans_can_reverse_raw_direction() {
        let roster = RaceRoster::with_slot_spans(vec![
            (id(1), r(2, 1), Ratio::ONE),
            (id(2), Ratio::ONE, r(100, 1)),
        ])
        .unwrap();
        let input = roster
            .evaluate(vec![
                (id(1), resolved(Ratio::ONE, Ratio::ZERO)),
                (id(2), resolved(Ratio::ZERO, r(5, 1))),
            ])
            .unwrap();
        assert_eq!(input.estimand, RaceEstimand::WeightedSlotNormalized);
        assert_eq!(input.d_mean, r(-1, 1));
        assert_eq!(input.x, r(33, 40));
    }

    #[test]
    fn zero_span_is_neutral_only_for_a_resolved_tie() {
        let roster =
            RaceRoster::with_slot_spans((0..4).map(|i| (id(i), Ratio::ONE, Ratio::ZERO)).collect())
                .unwrap();
        let input = roster
            .evaluate(vec![
                (id(0), resolved(r(9, 1), r(9, 1))),
                (id(1), RaceObservation::Void),
                (id(2), RaceObservation::Missing),
                (id(3), RaceObservation::Redacted),
            ])
            .unwrap();
        assert_eq!((input.void, input.missing, input.redacted), (1, 1, 1));
        assert_eq!(input.d_mean, Ratio::ZERO);
        assert_eq!(input.x, r(1, 8));
    }

    #[test]
    fn missing_rows_duplicate_ids_span_breaches_and_bad_weights_refuse() {
        let roster = RaceRoster::with_common_span(
            Ratio::ONE,
            vec![(id(0), Ratio::ONE), (id(1), Ratio::ONE)],
        )
        .unwrap();
        let row = (id(0), RaceObservation::Missing);
        for bad in [
            vec![row],
            vec![row, row],
            vec![row, (id(2), RaceObservation::Void)],
        ] {
            assert_eq!(roster.evaluate(bad), Err(ScoreError::RosterMismatch));
        }
        assert_eq!(
            roster.evaluate(vec![row, (id(1), resolved(Ratio::ZERO, r(2, 1)))]),
            Err(ScoreError::LossSpanExceeded)
        );
        assert!(RaceRoster::with_slot_spans(vec![(id(0), Ratio::ZERO, Ratio::ONE)]).is_err());
        assert!(RaceRoster::with_slot_spans(vec![(id(0), Ratio::ONE, r(-1, 1))]).is_err());
        assert!(RaceRoster::with_common_span(Ratio::ZERO, vec![(id(0), Ratio::ONE)]).is_err());
        assert!(RaceRoster::with_common_span(Ratio::ONE, vec![(id(0), Ratio::ONE); 2]).is_err());
    }
}
