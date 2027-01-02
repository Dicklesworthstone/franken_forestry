//! Exact time and bounded-denominator accrual primitives (BD-031, §8.5).
//!
//! `ForestTime` is an integer count of microseconds. Every day has exactly
//! 86,400 seconds; leap seconds and local time zones are intentionally absent.
//! Persist timestamps as [`ForestTime::as_micros`], not as the human-readable
//! expanded-year UTC text returned by [`ForestTime::to_rfc3339`].
//!
//! `YearFraction` keeps its denominator within the divisors of [`L`]. All
//! arithmetic, ordering and canonical encodings are exact. Intermediate
//! products use a fixed three-limb magnitude so cancellation does not cause a
//! false overflow; a checked operation fails only when the reduced numerator
//! cannot fit `i128`. No operation reads a clock, filesystem or environment.
//!
//! The minimum timestamp is Gregorian epoch day -106751992 plus
//! 71,945,224,192 microseconds: `-290308-12-21T19:59:05.224192Z`.
//! The original §8.5 December 22 minimum was one day late; the independent
//! leap-day-count regression preserves the integer epoch and Gregorian rules.
//!
//! Arithmetic errors are structural [`TimeError`] values mapped by the calling
//! boundary. The temporal query guard emits the registered availability refusal.

use std::cmp::Ordering;
use std::fmt;
use std::num::NonZeroU64;
use std::str::FromStr;

#[path = "time/day_count.rs"]
mod day_count;
pub use day_count::{DayCount, DayCountError};

#[path = "time/calendar.rs"]
pub mod calendar;
pub use calendar::{
    AggregatePeriod, CalendarRef, DayOfYear, GrowthCalendar, GrowthTicks, PeriodRule,
    ReportingCalendar, ReportingPeriod, SiteCalendar, ZoneRules, ZoneRulesRef,
    check_aggregate_boundary,
};

#[path = "time/evidence.rs"]
mod evidence;
pub use evidence::{RecordTime, TimeBounds, TimeEvidence, TimeSource};

#[path = "time/temporal.rs"]
pub mod temporal;
pub use temporal::{
    AsOf, RecordRef, Stamped, TemporalStamp, VintageRef, as_of_decision, as_published, for_period,
    require_available_by,
};

#[path = "time/tzif.rs"]
pub mod tzif;
pub use tzif::{LocalInstant, TzifZone, ZoneInstantInfo};

/// Every UTC civil day has this many microseconds (no leap seconds).
pub const MICROS_PER_DAY: u64 = 86_400_000_000;
/// `lcm(360, 365, 366) * MICROS_PER_DAY`, the maximum day-count denominator.
pub const L: u64 = 138_506_112_000_000_000;

/// Invalid dates, intervals, canonical encodings or unrepresentable results.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TimeError {
    EmptyInterval,
    InvertedInterval,
    InvalidDate { year: i32, month: u8, day: u8 },
    InvalidPeriod,
    BadDayOfYear { month: u8, day: u8 },
    CustomPeriodsDoNotTile,
    InvalidCalendar,
    InvalidTzif,
    ZoneRulesMismatch,
    CalendarBoundaryMismatch,
    DayOffsetOutOfRange { secs: u32 },
    DenominatorOutsideL { den: u64 },
    InvalidTimestamp,
    NonCanonicalInteger,
    NonCanonicalFraction,
    Overflow,
}

impl fmt::Display for TimeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyInterval => f.write_str("time interval must be nonempty"),
            Self::InvertedInterval => f.write_str("interval start exceeds its end"),
            Self::InvalidDate { year, month, day } => {
                write!(f, "invalid Gregorian date {year}-{month:02}-{day:02}")
            }
            Self::InvalidPeriod => f.write_str("month must be 1..=12 and quarter 1..=4"),
            Self::BadDayOfYear { month, day } => {
                write!(
                    f,
                    "calendar boundary {month:02}-{day:02} must exist in every year"
                )
            }
            Self::CustomPeriodsDoNotTile => {
                f.write_str("custom periods must tile the civil year exactly once")
            }
            Self::InvalidCalendar => f.write_str("calendar source or region identity is invalid"),
            Self::InvalidTzif => f.write_str("invalid RFC 8536 TZif v2/v3 time-zone data"),
            Self::ZoneRulesMismatch => {
                f.write_str("zone rules differ from the release and zone the site calendar names")
            }
            Self::CalendarBoundaryMismatch => {
                f.write_str("period belongs to another source or calendar boundary")
            }
            Self::DayOffsetOutOfRange { secs } => {
                write!(f, "day offset {secs} must be less than 86400 seconds")
            }
            Self::DenominatorOutsideL { den } => {
                write!(
                    f,
                    "reduced denominator {den} is not a positive divisor of {L}"
                )
            }
            Self::InvalidTimestamp => f.write_str("invalid canonical UTC microsecond timestamp"),
            Self::NonCanonicalInteger => f.write_str("timestamp is not a canonical i64 integer"),
            Self::NonCanonicalFraction => {
                f.write_str("year fraction is not a canonical reduced num/den")
            }
            Self::Overflow => f.write_str("time value is outside its representable range"),
        }
    }
}

impl std::error::Error for TimeError {}

/// Microseconds since 1970-01-01T00:00:00 UTC, with checked arithmetic.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct ForestTime(i64);

impl ForestTime {
    pub const MIN: Self = Self(i64::MIN);
    pub const MAX: Self = Self(i64::MAX);
    pub const EPOCH: Self = Self(0);

    pub const fn from_micros(micros: i64) -> Self {
        Self(micros)
    }

    pub const fn as_micros(self) -> i64 {
        self.0
    }

    pub fn checked_add_micros(self, delta: i64) -> Option<Self> {
        self.0.checked_add(delta).map(Self)
    }

    pub fn checked_sub_micros(self, delta: i64) -> Option<Self> {
        self.0.checked_sub(delta).map(Self)
    }

    pub fn checked_since(self, earlier: Self) -> Option<i64> {
        self.0.checked_sub(earlier.0)
    }

    /// Full-range difference, including `MAX - MIN = u64::MAX` microseconds.
    pub fn micros_since(self, earlier: Self) -> i128 {
        i128::from(self.0) - i128::from(earlier.0)
    }

    pub fn checked_add_days(self, days: i64) -> Option<Self> {
        // Widen before multiplying: an individually large duration may cancel
        // a negative timestamp and still have a representable final result.
        let micros = i128::from(self.0) + i128::from(days) * i128::from(MICROS_PER_DAY);
        i64::try_from(micros).ok().map(Self)
    }

    pub fn from_civil(date: CivilDate, micros_of_day: u64) -> Option<Self> {
        if micros_of_day >= MICROS_PER_DAY {
            return None;
        }
        let micros = i128::from(date.days_from_epoch()) * i128::from(MICROS_PER_DAY)
            + i128::from(micros_of_day);
        i64::try_from(micros).ok().map(Self)
    }

    /// Exact for every `i64` timestamp, including before the epoch.
    pub fn to_civil(self) -> (CivilDate, u64) {
        let days = self.0.div_euclid(MICROS_PER_DAY as i64);
        let micros_of_day = self.0.rem_euclid(MICROS_PER_DAY as i64) as u64;
        let (year, month, day) = civil_from_days(days);
        // i64 microseconds span years -290308..=294247, strictly within i32.
        let date = CivilDate {
            year: year as i32,
            month,
            day,
        };
        (date, micros_of_day)
    }

    /// Canonical expanded-year UTC text with exactly six fractional digits.
    ///
    /// Years use astronomical numbering: `0000` is 1 BCE and `-0001` is
    /// 2 BCE. Expanded years are supported even though RFC 3339 proper only
    /// permits four-digit years. Only this exact text is accepted by `parse`.
    pub fn to_rfc3339(self) -> String {
        let (date, micros) = self.to_civil();
        let hour = micros / 3_600_000_000;
        let minute = micros / 60_000_000 % 60;
        let second = micros / 1_000_000 % 60;
        let fractional = micros % 1_000_000;
        format!("{date}T{hour:02}:{minute:02}:{second:02}.{fractional:06}Z")
    }

    pub fn to_canonical_micros(self) -> String {
        self.0.to_string()
    }

    pub fn from_canonical_micros(text: &str) -> Result<Self, TimeError> {
        let micros = text
            .parse::<i64>()
            .map_err(|_| TimeError::NonCanonicalInteger)?;
        if micros.to_string() != text {
            return Err(TimeError::NonCanonicalInteger);
        }
        Ok(Self(micros))
    }

    /// Conservative rounding at a sub-microsecond input boundary.
    pub fn from_nanos_rounded(nanos: i128, side: SubMicroSide) -> Option<Self> {
        match side {
            SubMicroSide::Registration | SubMicroSide::Witness => ceil_to_micros(nanos),
            SubMicroSide::Availability | SubMicroSide::ValidStart => floor_to_micros(nanos),
        }
    }
}

impl fmt::Display for ForestTime {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.to_rfc3339())
    }
}

impl FromStr for ForestTime {
    type Err = TimeError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        if !text.is_ascii() {
            return Err(TimeError::InvalidTimestamp);
        }
        let (date, clock) = text.split_once('T').ok_or(TimeError::InvalidTimestamp)?;
        let mut parts = date.rsplitn(3, '-');
        let day = parts.next().ok_or(TimeError::InvalidTimestamp)?;
        let month = parts.next().ok_or(TimeError::InvalidTimestamp)?;
        let year = parts.next().ok_or(TimeError::InvalidTimestamp)?;
        if month.len() != 2 || day.len() != 2 || year.is_empty() {
            return Err(TimeError::InvalidTimestamp);
        }
        let date = CivilDate::new(
            year.parse().map_err(|_| TimeError::InvalidTimestamp)?,
            month.parse().map_err(|_| TimeError::InvalidTimestamp)?,
            day.parse().map_err(|_| TimeError::InvalidTimestamp)?,
        )?;
        let b = clock.as_bytes();
        if b.len() != 16 || b[2] != b':' || b[5] != b':' || b[8] != b'.' || b[15] != b'Z' {
            return Err(TimeError::InvalidTimestamp);
        }
        let parse = |slice: &str| -> Result<u64, TimeError> {
            if !slice.bytes().all(|c| c.is_ascii_digit()) {
                return Err(TimeError::InvalidTimestamp);
            }
            slice.parse().map_err(|_| TimeError::InvalidTimestamp)
        };
        let hour = parse(&clock[..2])?;
        let minute = parse(&clock[3..5])?;
        let second = parse(&clock[6..8])?;
        let fractional = parse(&clock[9..15])?;
        if hour >= 24 || minute >= 60 || second >= 60 {
            return Err(TimeError::InvalidTimestamp);
        }
        let micros = ((hour * 60 + minute) * 60 + second) * 1_000_000 + fractional;
        let value = Self::from_civil(date, micros).ok_or(TimeError::Overflow)?;
        // Refuse extra zeros, signs on components, -0000, and other aliases.
        if value.to_rfc3339() != text {
            return Err(TimeError::InvalidTimestamp);
        }
        Ok(value)
    }
}

/// Which side of a conservative temporal boundary a fine timestamp represents.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SubMicroSide {
    Registration,
    Witness,
    Availability,
    ValidStart,
}

/// Floor toward negative infinity, including for pre-epoch timestamps.
pub fn floor_to_micros(nanos: i128) -> Option<ForestTime> {
    i64::try_from(nanos.div_euclid(1_000)).ok().map(ForestTime)
}

/// Ceiling toward positive infinity, including for pre-epoch timestamps.
pub fn ceil_to_micros(nanos: i128) -> Option<ForestTime> {
    let floor = nanos.div_euclid(1_000);
    let ceil = floor + i128::from(nanos.rem_euclid(1_000) != 0);
    i64::try_from(ceil).ok().map(ForestTime)
}

/// A checked proleptic Gregorian date, including astronomical year zero.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct CivilDate {
    year: i32,
    month: u8,
    day: u8,
}

impl CivilDate {
    pub fn new(year: i32, month: u8, day: u8) -> Result<Self, TimeError> {
        if days_in_month(year, month).is_none_or(|last| day == 0 || day > last) {
            return Err(TimeError::InvalidDate { year, month, day });
        }
        Ok(Self { year, month, day })
    }

    pub const fn year(self) -> i32 {
        self.year
    }
    pub const fn month(self) -> u8 {
        self.month
    }
    pub const fn day(self) -> u8 {
        self.day
    }

    pub fn days_from_epoch(self) -> i64 {
        let year = i64::from(self.year) - i64::from(self.month <= 2);
        let era = year.div_euclid(400);
        let year_of_era = year - era * 400;
        let month = i64::from(self.month) + if self.month > 2 { -3 } else { 9 };
        let day_of_year = (153 * month + 2) / 5 + i64::from(self.day) - 1;
        let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
        era * 146_097 + day_of_era - 719_468
    }

    /// Inverse of [`Self::days_from_epoch`] over every representable `i32` year.
    /// Other `i64` day offsets return `Overflow` rather than narrowing the year.
    pub fn from_days_from_epoch(days: i64) -> Result<Self, TimeError> {
        let (year, month, day) = civil_from_days(days);
        let year = i32::try_from(year).map_err(|_| TimeError::Overflow)?;
        Ok(Self { year, month, day })
    }

    pub fn checked_add_days(self, days: i64) -> Option<Self> {
        let days = self.days_from_epoch().checked_add(days)?;
        Self::from_days_from_epoch(days).ok()
    }

    /// Day of week: `0` = Sunday through `6` = Saturday (proleptic Gregorian).
    pub fn weekday(self) -> u8 {
        (self.days_from_epoch() + 4).rem_euclid(7) as u8
    }

    /// 1-based ordinal day of the Gregorian year (`1..=365`, or `1..=366` in leap years).
    pub const fn day_of_year(self) -> u16 {
        const BEFORE_MONTH: [u16; 12] = [0, 31, 59, 90, 120, 151, 181, 212, 243, 273, 304, 334];
        let leap_adj = if self.month > 2 && is_leap_year(self.year) {
            1
        } else {
            0
        };
        BEFORE_MONTH[(self.month - 1) as usize] + leap_adj + self.day as u16
    }
}

impl fmt::Display for CivilDate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.year < 0 {
            write!(
                f,
                "-{:04}-{:02}-{:02}",
                self.year.unsigned_abs(),
                self.month,
                self.day
            )
        } else {
            write!(f, "{:04}-{:02}-{:02}", self.year, self.month, self.day)
        }
    }
}

pub const fn is_leap_year(year: i32) -> bool {
    year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
}

pub const fn days_in_month(year: i32, month: u8) -> Option<u8> {
    match month {
        2 => Some(if is_leap_year(year) { 29 } else { 28 }),
        4 | 6 | 9 | 11 => Some(30),
        1 | 3 | 5 | 7 | 8 | 10 | 12 => Some(31),
        _ => None,
    }
}

// March-based Gregorian cycles; Euclidean division is essential before year 0.
// Widen the day count before adding the epoch offset, so every i64 input is safe.
fn civil_from_days(days: i64) -> (i128, u8, u8) {
    let shifted = i128::from(days) + 719_468;
    let era = shifted.div_euclid(146_097);
    let day_of_era = shifted - era * 146_097;
    let year_of_era =
        (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let year = year_of_era + era * 400;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_piece = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_piece + 2) / 5 + 1;
    let month = month_piece + if month_piece < 10 { 3 } else { -9 };
    (year + i128::from(month <= 2), month as u8, day as u8)
}

/// A nonempty, half-open time interval `[start, end)`.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct TimeInterval {
    start: ForestTime,
    end: ForestTime,
}

impl TimeInterval {
    pub fn new(start: ForestTime, end: ForestTime) -> Result<Self, TimeError> {
        match start.cmp(&end) {
            Ordering::Equal => Err(TimeError::EmptyInterval),
            Ordering::Greater => Err(TimeError::InvertedInterval),
            Ordering::Less => Ok(Self { start, end }),
        }
    }

    pub const fn start(self) -> ForestTime {
        self.start
    }
    pub const fn end(self) -> ForestTime {
        self.end
    }

    pub fn contains(self, time: ForestTime) -> bool {
        self.start <= time && time < self.end
    }

    pub fn overlaps(&self, other: &Self) -> bool {
        self.start < other.end && other.start < self.end
    }

    pub fn duration_micros(self) -> Option<i64> {
        self.end.checked_since(self.start)
    }

    pub fn duration_micros_exact(self) -> i128 {
        self.end.micros_since(self.start)
    }
}

/// Actual-day denominators supported by the bounded year-fraction lattice.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum YearBasis {
    D360,
    D365,
    D366,
}

impl YearBasis {
    pub const fn days(self) -> u64 {
        match self {
            Self::D360 => 360,
            Self::D365 => 365,
            Self::D366 => 366,
        }
    }
}

/// Exact day-count years in lowest terms, with positive denominator dividing L.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct YearFraction {
    num: i128,
    den: NonZeroU64,
}

impl YearFraction {
    pub const ZERO: Self = Self {
        num: 0,
        den: NonZeroU64::MIN,
    };
    pub const ONE: Self = Self {
        num: 1,
        den: NonZeroU64::MIN,
    };

    pub fn new_checked(num: i128, den: u64) -> Result<Self, TimeError> {
        if den == 0 {
            return Err(TimeError::DenominatorOutsideL { den });
        }
        let common = gcd((num.unsigned_abs() % u128::from(den)) as u64, den);
        let den = den / common;
        if !L.is_multiple_of(den) {
            return Err(TimeError::DenominatorOutsideL { den });
        }
        // den/common is positive, including when num is zero (then den = 1).
        let den = NonZeroU64::new(den).ok_or(TimeError::DenominatorOutsideL { den })?;
        Ok(Self {
            num: num / i128::from(common),
            den,
        })
    }

    pub const fn num(self) -> i128 {
        self.num
    }
    pub const fn den(self) -> u64 {
        self.den.get()
    }

    pub fn act(span_micros: i64, basis: YearBasis) -> Self {
        Self::from_bounded_parts(i128::from(span_micros), basis.days() * MICROS_PER_DAY)
    }

    /// Actual-day fraction for the full timestamp range, without narrowing its span.
    pub fn between(start: ForestTime, end: ForestTime, basis: YearBasis) -> Self {
        Self::from_bounded_parts(end.micros_since(start), basis.days() * MICROS_PER_DAY)
    }

    pub fn whole_days(days: i64, basis: YearBasis) -> Self {
        Self::from_bounded_parts(i128::from(days), basis.days())
    }

    fn from_bounded_parts(num: i128, den: u64) -> Self {
        // Internal callers pass a positive divisor of L. Preserve that fact
        // without a fallible conversion or a panic in these total constructors.
        let common = gcd((num.unsigned_abs() % u128::from(den)) as u64, den);
        let den = match NonZeroU64::new(den / common) {
            Some(den) => den,
            None => unreachable!("positive denominator divided by its gcd is nonzero"),
        };
        Self {
            num: num / i128::from(common),
            den,
        }
    }

    pub fn checked_add(self, other: Self) -> Option<Self> {
        self.combine(other, false)
    }

    pub fn checked_sub(self, other: Self) -> Option<Self> {
        self.combine(other, true)
    }

    pub fn checked_neg(self) -> Option<Self> {
        self.num
            .checked_neg()
            .map(|num| Self { num, den: self.den })
    }

    fn combine(self, other: Self, subtract: bool) -> Option<Self> {
        let common = gcd(self.den(), other.den());
        let denominator = (self.den() / common) * other.den();
        // The LCM divides L, so neither it nor its scale factors overflow u64.
        let left = Wide::mul(self.num.unsigned_abs(), other.den() / common);
        let right = Wide::mul(other.num.unsigned_abs(), self.den() / common);
        let left_negative = self.num < 0;
        let right_negative = (other.num < 0) ^ subtract;
        let (magnitude, negative) = if left_negative == right_negative {
            (left.add(right), left_negative)
        } else {
            match left.cmp(&right) {
                Ordering::Less => (right.sub(left), right_negative),
                Ordering::Equal => return Some(Self::ZERO),
                Ordering::Greater => (left.sub(right), left_negative),
            }
        };
        let (_, remainder) = magnitude.div_rem(denominator);
        let divisor = gcd(remainder, denominator);
        let (reduced, _) = magnitude.div_rem(divisor);
        let num = reduced.to_i128(negative)?;
        let den = NonZeroU64::new(denominator / divisor)?;
        Some(Self { num, den })
    }

    /// Display-only approximation; never use this for stamps, ordering or digests.
    pub fn to_f64_lossy(self) -> f64 {
        self.num as f64 / self.den() as f64
    }
}

impl fmt::Display for YearFraction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}/{}", self.num, self.den)
    }
}

impl FromStr for YearFraction {
    type Err = TimeError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let (num, den) = text
            .split_once('/')
            .ok_or(TimeError::NonCanonicalFraction)?;
        let value = Self::new_checked(
            num.parse().map_err(|_| TimeError::NonCanonicalFraction)?,
            den.parse().map_err(|_| TimeError::NonCanonicalFraction)?,
        )?;
        if value.to_string() != text {
            return Err(TimeError::NonCanonicalFraction);
        }
        Ok(value)
    }
}

impl Ord for YearFraction {
    fn cmp(&self, other: &Self) -> Ordering {
        match (self.num < 0, other.num < 0) {
            (true, false) => Ordering::Less,
            (false, true) => Ordering::Greater,
            (negative, _) => {
                let left = Wide::mul(self.num.unsigned_abs(), other.den());
                let right = Wide::mul(other.num.unsigned_abs(), self.den());
                let order = left.cmp(&right);
                if negative { order.reverse() } else { order }
            }
        }
    }
}

impl PartialOrd for YearFraction {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

fn gcd(mut left: u64, mut right: u64) -> u64 {
    while right != 0 {
        (left, right) = (right, left % right);
    }
    left
}

// Unsigned 192-bit intermediate, little-endian. A product is at most
// 2^127 * L (< 2^184), and a sum of two such products is < 2^185.
// These bounds leave headroom in all three limbs. Nothing is persisted here.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Wide([u64; 3]);

impl Wide {
    fn mul(value: u128, factor: u64) -> Self {
        let low = u128::from(value as u64) * u128::from(factor);
        let high = (value >> 64) * u128::from(factor) + (low >> 64);
        Self([low as u64, high as u64, (high >> 64) as u64])
    }

    fn add(self, other: Self) -> Self {
        let mut result = [0; 3];
        let mut carry = 0_u128;
        for (i, limb) in result.iter_mut().enumerate() {
            let sum = u128::from(self.0[i]) + u128::from(other.0[i]) + carry;
            *limb = sum as u64;
            carry = sum >> 64;
        }
        Self(result)
    }

    fn sub(self, other: Self) -> Self {
        let mut result = [0; 3];
        let mut borrow = false;
        for (i, limb) in result.iter_mut().enumerate() {
            let (difference, first) = self.0[i].overflowing_sub(other.0[i]);
            let (difference, second) = difference.overflowing_sub(u64::from(borrow));
            *limb = difference;
            borrow = first || second;
        }
        Self(result)
    }

    fn div_rem(self, divisor: u64) -> (Self, u64) {
        let mut quotient = [0; 3];
        let mut remainder = 0_u128;
        for i in (0..3).rev() {
            let dividend = (remainder << 64) | u128::from(self.0[i]);
            quotient[i] = (dividend / u128::from(divisor)) as u64;
            remainder = dividend % u128::from(divisor);
        }
        (Self(quotient), remainder as u64)
    }

    fn to_i128(self, negative: bool) -> Option<i128> {
        if self.0[2] != 0 {
            return None;
        }
        let magnitude = (u128::from(self.0[1]) << 64) | u128::from(self.0[0]);
        if negative && magnitude == 1_u128 << 127 {
            Some(i128::MIN)
        } else {
            let value = i128::try_from(magnitude).ok()?;
            Some(if negative { -value } else { value })
        }
    }
}

impl Ord for Wide {
    fn cmp(&self, other: &Self) -> Ordering {
        self.0.iter().rev().cmp(other.0.iter().rev())
    }
}

impl PartialOrd for Wide {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// A whole-day duration, never a year-length assumption.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct Days(pub u32);

/// Seconds after local midnight; the calendar resolves this offset's time zone.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct DayOffset(u32);

impl DayOffset {
    pub fn new(secs: u32) -> Result<Self, TimeError> {
        if secs >= 86_400 {
            return Err(TimeError::DayOffsetOutOfRange { secs });
        }
        Ok(Self(secs))
    }

    pub const fn seconds(self) -> u32 {
        self.0
    }
}

/// Bit `k` denotes month `k + 1`; validity excludes bits outside the 12 months.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct SeasonMask(pub u16);

impl SeasonMask {
    pub const ALL_YEAR: Self = Self(0x0fff);

    pub const fn is_valid(self) -> bool {
        self.0 & !Self::ALL_YEAR.0 == 0
    }

    pub const fn contains_month(self, month: u8) -> bool {
        month >= 1 && month <= 12 && self.0 & (1 << (month - 1)) != 0
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum PeriodKind {
    Month(u8),
    Quarter(u8),
    Year,
}

impl PeriodKind {
    pub const fn is_valid(self) -> bool {
        match self {
            Self::Month(month) => month >= 1 && month <= 12,
            Self::Quarter(quarter) => quarter >= 1 && quarter <= 4,
            Self::Year => true,
        }
    }
}

/// Accounting period. Raw DTO fields must be checked with [`Self::validate`].
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct PeriodId {
    pub year: u16,
    pub kind: PeriodKind,
}

impl PeriodId {
    pub fn month(year: u16, month: u8) -> Result<Self, TimeError> {
        let value = Self {
            year,
            kind: PeriodKind::Month(month),
        };
        value.validate()?;
        Ok(value)
    }

    pub fn quarter(year: u16, quarter: u8) -> Result<Self, TimeError> {
        let value = Self {
            year,
            kind: PeriodKind::Quarter(quarter),
        };
        value.validate()?;
        Ok(value)
    }

    pub const fn year(year: u16) -> Self {
        Self {
            year,
            kind: PeriodKind::Year,
        }
    }

    pub const fn is_month(self) -> bool {
        matches!(self.kind, PeriodKind::Month(1..=12))
    }

    pub fn validate(self) -> Result<(), TimeError> {
        if self.kind.is_valid() {
            Ok(())
        } else {
            Err(TimeError::InvalidPeriod)
        }
    }
}

#[cfg(test)]
#[path = "time/tests.rs"]
mod tests;
