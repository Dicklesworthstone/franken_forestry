//! §10.3 ADR-FCST-02 strict and availability registration rules (`counts`, `RuleWording`,
//! `rule_wording`; INV-FCST-1, BD-278, B3D-WP-08-33, B3D-WP-08-38).
//!
//! Pure K4 kernel: bounds precedence always requires `earlier.hi < later.lo` (§8.5);
//! equal endpoints or overlapping bounds never count.

use super::record::RegistrationRule;
use fforest_core::time::{ForestTime, TimeBounds};
use fforest_core::units::Interval;
use std::fmt;

/// INV-FCST-1 counting rule (§10.8, ADR-FCST-02, BD-278):
///
/// - Under [`RegistrationRule::Availability`]: counts iff `recorded.hi < available.lo`.
/// - Under [`RegistrationRule::Strict`]: counts iff `recorded.hi < available.lo` AND
///   `recorded.hi < valid.lo` (where `valid` is the question's `target`, B3D-WP-08-33).
///
/// Equal endpoints and overlapping bounds never count. The scored vintage never moves
/// `available.lo` (which always stays the first-publication `published.lo`).
pub fn counts(
    rule: RegistrationRule,
    valid: Interval<ForestTime>,
    available: TimeBounds,
    recorded: TimeBounds,
) -> bool {
    if recorded.hi >= available.lo {
        return false;
    }
    match rule {
        RegistrationRule::Availability => true,
        RegistrationRule::Strict => recorded.hi < *valid.lo(),
    }
}

/// ADR-FCST-02 / B3D-WP-08-38 result wording class for rendered scores and receipts.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum RuleWording {
    Foresight,
    Projection,
    Nowcast,
}

impl RuleWording {
    /// Canonical lowercase label rendered in scores, receipts, and ledgers.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Foresight => "foresight",
            Self::Projection => "projection",
            Self::Nowcast => "nowcast",
        }
    }
}

impl fmt::Display for RuleWording {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Classify the wording for a registration under ADR-FCST-02 (B3D-WP-08-38):
/// - `Strict` -> [`RuleWording::Foresight`] (`"foresight"`);
/// - `Availability` with `valid.lo <= recorded.hi` -> [`RuleWording::Nowcast`] (`"nowcast"`);
/// - `Availability` with `valid.lo > recorded.hi` -> [`RuleWording::Projection`] (`"projection"`).
pub fn rule_wording(
    rule: RegistrationRule,
    valid: Interval<ForestTime>,
    recorded: TimeBounds,
) -> RuleWording {
    match rule {
        RegistrationRule::Strict => RuleWording::Foresight,
        RegistrationRule::Availability => {
            if *valid.lo() <= recorded.hi {
                RuleWording::Nowcast
            } else {
                RuleWording::Projection
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use fforest_core::data_contract::OutcomeVintageRule;
    use fforest_core::time::{MICROS_PER_DAY, TimeEvidence, TimeSource};

    fn bounds(lo: i64, hi: i64, source: TimeSource) -> TimeBounds {
        TimeBounds::new(
            ForestTime::from_micros(lo),
            ForestTime::from_micros(hi),
            TimeEvidence {
                source,
                receipt: None,
            },
        )
        .unwrap()
    }

    fn valid_span(lo: i64, hi: i64) -> Interval<ForestTime> {
        Interval::new(ForestTime::from_micros(lo), ForestTime::from_micros(hi)).unwrap()
    }

    #[test]
    fn equal_endpoint_never_counts() {
        let v = valid_span(1_000, 2_000);
        let avail = bounds(500, 600, TimeSource::Publisher);
        let rec = bounds(400, 500, TimeSource::Witness);
        assert!(!counts(RegistrationRule::Availability, v, avail, rec));
        assert!(!counts(RegistrationRule::Strict, v, avail, rec));

        let avail_later = bounds(5_000, 5_100, TimeSource::Publisher);
        let rec_at_valid = bounds(900, 1_000, TimeSource::Witness);
        assert!(counts(
            RegistrationRule::Availability,
            v,
            avail_later,
            rec_at_valid
        ));
        assert!(!counts(
            RegistrationRule::Strict,
            v,
            avail_later,
            rec_at_valid
        ));
    }

    #[test]
    fn overlap_never_counts() {
        let v = valid_span(10_000, 20_000);
        let avail = bounds(5_000, 6_000, TimeSource::Publisher);
        let rec = bounds(4_000, 5_500, TimeSource::Witness);
        assert!(!counts(RegistrationRule::Availability, v, avail, rec));
        assert!(!counts(RegistrationRule::Strict, v, avail, rec));
    }

    #[test]
    fn scored_vintage_moves_no_cutoff() {
        // Under FinalRevisionAtHorizon { lag_days: 90 }, a registration after first publication
        // (day 100) but before the 90-day revision (day 190) still fails INV-FCST-1 because
        // `available` remains the first publication's `published` bounds.
        let rule_vintage = OutcomeVintageRule::FinalRevisionAtHorizon { lag_days: 90 };
        let first_pub_lo = 100 * MICROS_PER_DAY as i64;
        let revision_lo = match rule_vintage {
            OutcomeVintageRule::FinalRevisionAtHorizon { lag_days } => {
                first_pub_lo + i64::from(lag_days) * MICROS_PER_DAY as i64
            }
            OutcomeVintageRule::FirstPublicationHashed => first_pub_lo,
        };
        let v = valid_span(0, 90 * MICROS_PER_DAY as i64);
        let first_avail = bounds(first_pub_lo, first_pub_lo + 1_000, TimeSource::Publisher);
        let rec_between = bounds(
            first_pub_lo + 10 * MICROS_PER_DAY as i64,
            first_pub_lo + 10 * MICROS_PER_DAY as i64,
            TimeSource::Witness,
        );
        assert!(rec_between.hi.as_micros() < revision_lo);
        assert!(!counts(
            RegistrationRule::Availability,
            v,
            first_avail,
            rec_between
        ));
    }

    #[test]
    fn wording_snapshot() {
        let v = valid_span(10_000, 20_000);
        let before = bounds(5_000, 6_000, TimeSource::Witness);
        let at = bounds(9_000, 10_000, TimeSource::Witness);
        let after = bounds(11_000, 12_000, TimeSource::Witness);

        let rendered = format!(
            "strict={}\navailability_before_valid={}\navailability_at_valid={}\navailability_after_valid={}\n",
            rule_wording(RegistrationRule::Strict, v, before),
            rule_wording(RegistrationRule::Availability, v, before),
            rule_wording(RegistrationRule::Availability, v, at),
            rule_wording(RegistrationRule::Availability, v, after),
        );
        let golden = include_str!("../../tests/golden/wording/registration_rules.txt");
        assert_eq!(rendered, golden);
    }

    #[test]
    fn wording_boundary_nowcast() {
        let v = valid_span(10_000, 20_000);
        let rec = bounds(9_000, 10_000, TimeSource::Witness);
        assert_eq!(
            rule_wording(RegistrationRule::Availability, v, rec),
            RuleWording::Nowcast
        );
        assert_eq!(
            rule_wording(RegistrationRule::Availability, v, rec).as_str(),
            "nowcast"
        );
    }
}
