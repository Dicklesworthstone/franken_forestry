//! Evidence-backed, inclusive time bounds (§8.5, BD-037).
//!
//! These are data supplied by a caller. Constructing or comparing them never
//! reads a clock. In particular, a publication lag cannot establish when a
//! record became available.

use super::{CivilDate, ForestTime, MICROS_PER_DAY, TimeError, ceil_to_micros, floor_to_micros};
use crate::canonical::{Canonical, Error, Value, obj, require_fields};
use crate::ids::Digest32;

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum TimeSource {
    HostClock,
    Witness,
    Publisher,
    Mirror,
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct TimeEvidence {
    pub source: TimeSource,
    pub receipt: Option<Digest32>,
}

/// Inclusive bounds: `lo <= true time <= hi`. Equal endpoints are permitted.
///
/// The public fields match the shared DTO. Use [`Self::new`] at construction
/// boundaries; its invariant is also checked by the canonical encoder and
/// decoder, so manually assembled inverted bounds cannot be persisted.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct TimeBounds {
    pub lo: ForestTime,
    pub hi: ForestTime,
    pub evidence: TimeEvidence,
}

pub type RecordTime = TimeBounds;

impl TimeBounds {
    pub fn new(lo: ForestTime, hi: ForestTime, evidence: TimeEvidence) -> Result<Self, TimeError> {
        if lo > hi {
            return Err(TimeError::InvertedInterval);
        }
        Ok(Self { lo, hi, evidence })
    }

    /// Conservatively widen nanosecond endpoints to whole microseconds.
    ///
    /// Reject the original inverted interval before rounding: otherwise two
    /// reversed sub-microsecond endpoints could appear to form valid bounds.
    pub fn from_nanos(lo_ns: i128, hi_ns: i128, evidence: TimeEvidence) -> Result<Self, TimeError> {
        if lo_ns > hi_ns {
            return Err(TimeError::InvertedInterval);
        }
        let lo = floor_to_micros(lo_ns).ok_or(TimeError::Overflow)?;
        let hi = ceil_to_micros(hi_ns).ok_or(TimeError::Overflow)?;
        Self::new(lo, hi, evidence)
    }

    /// Widen a known UTC date to its complete inclusive microsecond range.
    ///
    /// Local publication dates require the caller's pinned zone rules; this
    /// constructor does not guess a time zone or treat a day as a point time.
    pub fn from_utc_date(date: CivilDate, evidence: TimeEvidence) -> Result<Self, TimeError> {
        let lo = ForestTime::from_civil(date, 0).ok_or(TimeError::Overflow)?;
        let hi = ForestTime::from_civil(date, MICROS_PER_DAY - 1).ok_or(TimeError::Overflow)?;
        Self::new(lo, hi, evidence)
    }

    /// Uncertain or touching bounds do not establish strict precedence.
    /// This comparison does not order records from different ledger cells.
    pub fn strictly_precedes(&self, later: &Self) -> bool {
        self.hi < later.lo
    }
}

impl Canonical for TimeSource {
    fn to_value(&self) -> Value {
        Value::str(match self {
            Self::HostClock => "HostClock",
            Self::Witness => "Witness",
            Self::Publisher => "Publisher",
            Self::Mirror => "Mirror",
        })
    }

    fn from_value(value: &Value) -> Result<Self, Error> {
        match value.as_str() {
            Some("HostClock") => Ok(Self::HostClock),
            Some("Witness") => Ok(Self::Witness),
            Some("Publisher") => Ok(Self::Publisher),
            Some("Mirror") => Ok(Self::Mirror),
            _ => Err(Error::new(0, "invalid canonical TimeSource")),
        }
    }
}

impl Canonical for TimeEvidence {
    fn to_value(&self) -> Value {
        obj([
            ("source", self.source.to_value()),
            ("receipt", self.receipt.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, Error> {
        require_fields(value, &["source", "receipt"])?;
        Ok(Self {
            source: TimeSource::from_value(value.get("source").expect("validated field set"))?,
            receipt: Option::<Digest32>::from_value(
                value.get("receipt").expect("validated field set"),
            )?,
        })
    }
}

impl Canonical for TimeBounds {
    fn to_value(&self) -> Value {
        obj([
            ("lo", self.lo.to_value()),
            ("hi", self.hi.to_value()),
            ("evidence", self.evidence.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, Error> {
        require_fields(value, &["lo", "hi", "evidence"])?;
        let lo = ForestTime::from_value(value.get("lo").expect("validated field set"))?;
        let hi = ForestTime::from_value(value.get("hi").expect("validated field set"))?;
        let evidence =
            TimeEvidence::from_value(value.get("evidence").expect("validated field set"))?;
        Self::new(lo, hi, evidence).map_err(|e| Error::new(0, format!("invalid TimeBounds: {e}")))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::canonical::{from_bytes, to_bytes};

    fn evidence() -> TimeEvidence {
        TimeEvidence {
            source: TimeSource::Publisher,
            receipt: None,
        }
    }

    fn at(micros: i64) -> ForestTime {
        ForestTime::from_micros(micros)
    }

    #[test]
    fn bounds_accept_points_and_refuse_reversed_endpoints() {
        assert!(TimeBounds::new(at(5), at(5), evidence()).is_ok());
        assert_eq!(
            TimeBounds::new(at(6), at(5), evidence()),
            Err(TimeError::InvertedInterval)
        );
        assert_eq!(
            TimeBounds::from_nanos(2, 1, evidence()),
            Err(TimeError::InvertedInterval)
        );
    }

    #[test]
    fn nanoseconds_widen_outward_on_both_sides_of_epoch() {
        for (lo, hi, want_lo, want_hi) in [
            (1, 999, 0, 1),
            (-999, -1, -1, 0),
            (-1, 1, -1, 1),
            (-1000, 1000, -1, 1),
            (1, 1, 0, 1),
        ] {
            let bounds = TimeBounds::from_nanos(lo, hi, evidence()).unwrap();
            assert_eq!((bounds.lo, bounds.hi), (at(want_lo), at(want_hi)));
        }
        let min = i128::from(i64::MIN) * 1000;
        let max = i128::from(i64::MAX) * 1000;
        assert_eq!(
            TimeBounds::from_nanos(min, max, evidence()).unwrap(),
            TimeBounds::new(ForestTime::MIN, ForestTime::MAX, evidence()).unwrap()
        );
        for (lo, hi) in [(min - 1, 0), (0, max + 1), (i128::MIN, i128::MAX)] {
            assert_eq!(
                TimeBounds::from_nanos(lo, hi, evidence()),
                Err(TimeError::Overflow)
            );
        }
    }

    #[test]
    fn utc_date_covers_the_entire_day_including_leap_day() {
        for (year, month, day) in [(1969, 12, 31), (2000, 2, 29), (2027, 1, 1)] {
            let date = CivilDate::new(year, month, day).unwrap();
            let bounds = TimeBounds::from_utc_date(date, evidence()).unwrap();
            assert_eq!(bounds.lo.to_civil(), (date, 0));
            assert_eq!(bounds.hi.to_civil(), (date, MICROS_PER_DAY - 1));
            assert_eq!(
                bounds.hi.micros_since(bounds.lo),
                i128::from(MICROS_PER_DAY - 1)
            );
        }
        assert_eq!(
            TimeBounds::from_utc_date(ForestTime::MIN.to_civil().0, evidence()),
            Err(TimeError::Overflow)
        );
        assert_eq!(
            TimeBounds::from_utc_date(ForestTime::MAX.to_civil().0, evidence()),
            Err(TimeError::Overflow)
        );
    }

    #[test]
    fn touching_and_overlapping_bounds_do_not_establish_precedence() {
        let first = TimeBounds::new(at(1), at(3), evidence()).unwrap();
        for (lo, hi, precedes) in [(2, 4, false), (3, 4, false), (4, 5, true)] {
            let later = TimeBounds::new(at(lo), at(hi), evidence()).unwrap();
            assert_eq!(first.strictly_precedes(&later), precedes);
            assert!(!later.strictly_precedes(&first));
        }
    }

    #[test]
    fn time_bounds_p8_golden_and_all_evidence_sources_round_trip() {
        let bounds = TimeBounds::new(at(-1), at(2), evidence()).unwrap();
        let bytes = br#"{"evidence":{"receipt":null,"source":"Publisher"},"hi":2,"lo":-1}"#;
        assert_eq!(to_bytes(&bounds).unwrap(), bytes);
        assert_eq!(from_bytes::<TimeBounds>(bytes).unwrap(), bounds);
        for source in [
            TimeSource::HostClock,
            TimeSource::Witness,
            TimeSource::Publisher,
            TimeSource::Mirror,
        ] {
            for receipt in [None, Some(Digest32([0xa5; 32]))] {
                let supplied = TimeEvidence { source, receipt };
                let value = TimeBounds::new(ForestTime::MIN, ForestTime::MAX, supplied).unwrap();
                let wire = to_bytes(&value).unwrap();
                assert_eq!(from_bytes::<TimeBounds>(&wire).unwrap(), value);
            }
        }
    }

    #[test]
    fn malformed_bounds_and_evidence_cannot_enter_canonical_storage() {
        for wire in [
            r#"{"evidence":{"receipt":null,"source":"Publisher"},"hi":0,"lo":1}"#,
            r#"{"evidence":{"source":"Publisher"},"hi":1,"lo":0}"#,
            r#"{"evidence":{"receipt":null,"source":"publisher"},"hi":1,"lo":0}"#,
            r#"{"evidence":{"receipt":"ab","source":"Witness"},"hi":1,"lo":0}"#,
            r#"{"evidence":{"receipt":null,"source":"Mirror"},"hi":1,"lo":0,"extra":0}"#,
            r#"{"evidence":{"receipt":null,"source":"HostClock"},"hi":1,"lo":"0"}"#,
        ] {
            assert_eq!(
                from_bytes::<TimeBounds>(wire.as_bytes())
                    .unwrap_err()
                    .code(),
                218
            );
        }
        let invalid = TimeBounds {
            lo: at(1),
            hi: at(0),
            evidence: evidence(),
        };
        assert_eq!(to_bytes(&invalid).unwrap_err().code(), 218);
    }
}
