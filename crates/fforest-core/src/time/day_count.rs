//! Exact day-count accrual on UTC timestamps and checked civil dates.
//!
//! Act/Act uses ISDA civil-year pieces. Thirty360 uses 30/360 Bond Basis:
//! D1 = 31 becomes 30; D2 = 31 becomes 30 only when adjusted D1 >= 30.
//! There is no February-end rule. Its inputs must be whole civil dates;
//! timestamp callers with sub-day endpoints receive an explicit error.
//!
//! Signed intervals are evaluated in chronological order and then negated.
//! In particular, applying Bond Basis directly to reversed endpoints would
//! break antisymmetry at month ends. Thirty360 is not generally additive
//! across arbitrary intermediate dates; the other conventions are.
//!
//! Act/Act evaluates at most two partial-year pieces plus a count of full
//! years, so work is constant even across the complete CivilDate range.

use super::{
    CivilDate, ForestTime, MICROS_PER_DAY, TimeError, YearBasis, YearFraction, is_leap_year,
};
use std::fmt;

/// Rate-accrual convention, re-exported from the money module (§8.4).
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub enum DayCount {
    #[default]
    Act365Fixed,
    Act360,
    Act366,
    ActAct,
    Thirty360,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DayCountError {
    /// Thirty360 is a whole-day convention. Choose explicit civil dates.
    SubDayNotSupported {
        convention: DayCount,
    },
    Time(TimeError),
}

impl fmt::Display for DayCountError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::SubDayNotSupported { convention } => write!(
                f,
                "{convention:?} requires whole civil dates; timestamp endpoints must be midnight"
            ),
            Self::Time(error) => error.fmt(f),
        }
    }
}

impl std::error::Error for DayCountError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Time(error) => Some(error),
            Self::SubDayNotSupported { .. } => None,
        }
    }
}

impl From<TimeError> for DayCountError {
    fn from(value: TimeError) -> Self {
        Self::Time(value)
    }
}

impl DayCount {
    /// Exact signed accrual, including microseconds for every Actual convention.
    pub fn year_fraction(
        self,
        start: ForestTime,
        end: ForestTime,
    ) -> Result<YearFraction, DayCountError> {
        self.accrue_parts(start.to_civil(), end.to_civil())
    }

    /// Exact accrual between midnights, over the complete i32-year date range.
    ///
    /// Using this method for Thirty360 makes any decision to discard a time of
    /// day explicit at the caller, rather than silently rounding a timestamp.
    pub fn year_fraction_dates(
        self,
        start: CivilDate,
        end: CivilDate,
    ) -> Result<YearFraction, DayCountError> {
        self.accrue_parts((start, 0), (end, 0))
    }

    fn accrue_parts(
        self,
        start: (CivilDate, u64),
        end: (CivilDate, u64),
    ) -> Result<YearFraction, DayCountError> {
        if self == Self::Thirty360 && (start.1 != 0 || end.1 != 0) {
            return Err(DayCountError::SubDayNotSupported { convention: self });
        }
        if start == end {
            return Ok(YearFraction::ZERO);
        }
        let (first, last, negative) = if start < end {
            (start, end, false)
        } else {
            (end, start, true)
        };
        let value = match self {
            Self::Act365Fixed => actual(first, last, YearBasis::D365)?,
            Self::Act360 => actual(first, last, YearBasis::D360)?,
            Self::Act366 => actual(first, last, YearBasis::D366)?,
            Self::ActAct => actual_actual(first, last)?,
            Self::Thirty360 => {
                let first_day = first.0.day().min(30);
                let last_day = if last.0.day() == 31 && first_day >= 30 {
                    30
                } else {
                    last.0.day()
                };
                let days = 360 * (i64::from(last.0.year()) - i64::from(first.0.year()))
                    + 30 * (i64::from(last.0.month()) - i64::from(first.0.month()))
                    + i64::from(last_day)
                    - i64::from(first_day);
                YearFraction::whole_days(days, YearBasis::D360)
            }
        };
        if negative {
            value.checked_neg().ok_or(TimeError::Overflow.into())
        } else {
            Ok(value)
        }
    }
}

fn actual(
    start: (CivilDate, u64),
    end: (CivilDate, u64),
    basis: YearBasis,
) -> Result<YearFraction, TimeError> {
    let whole_days = i128::from(end.0.days_from_epoch()) - i128::from(start.0.days_from_epoch());
    let micros = whole_days * i128::from(MICROS_PER_DAY) + i128::from(end.1) - i128::from(start.1);
    YearFraction::new_checked(micros, basis.days() * MICROS_PER_DAY)
}

fn actual_actual(
    start: (CivilDate, u64),
    end: (CivilDate, u64),
) -> Result<YearFraction, TimeError> {
    let basis = |year| {
        if is_leap_year(year) {
            YearBasis::D366
        } else {
            YearBasis::D365
        }
    };
    let first_year = start.0.year();
    let last_year = end.0.year();
    if first_year == last_year {
        return actual(start, end, basis(first_year));
    }
    // Ascending endpoints ensure first_year + 1 is still within i32.
    let next_year = first_year.checked_add(1).ok_or(TimeError::Overflow)?;
    let first_end = (CivilDate::new(next_year, 1, 1)?, 0);
    let last_start = (CivilDate::new(last_year, 1, 1)?, 0);
    let first_piece = actual(start, first_end, basis(first_year))?;
    let last_piece = actual(last_start, end, basis(last_year))?;
    let whole_years =
        YearFraction::new_checked(i128::from(last_year) - i128::from(first_year) - 1, 1)?;
    first_piece
        .checked_add(whole_years)
        .and_then(|sum| sum.checked_add(last_piece))
        .ok_or(TimeError::Overflow)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn date(year: i32, month: u8, day: u8) -> CivilDate {
        CivilDate::new(year, month, day).unwrap()
    }

    fn time(text: &str) -> ForestTime {
        text.parse().unwrap()
    }

    fn frac(num: i128, den: u64) -> YearFraction {
        YearFraction::new_checked(num, den).unwrap()
    }

    #[test]
    fn actual_conventions_keep_subday_microseconds() {
        for (method, basis) in [
            (DayCount::Act360, YearBasis::D360),
            (DayCount::Act365Fixed, YearBasis::D365),
            (DayCount::Act366, YearBasis::D366),
        ] {
            let start = time("2026-01-01T12:00:00.000000Z");
            let end = start.checked_add_micros(1).unwrap();
            assert_eq!(
                method.year_fraction(start, end),
                Ok(YearFraction::act(1, basis))
            );
            assert_eq!(
                method.year_fraction(end, start),
                Ok(YearFraction::act(-1, basis))
            );
            assert_eq!(method.year_fraction(start, start), Ok(YearFraction::ZERO));
        }
    }

    #[test]
    fn actual_actual_splits_at_civil_new_year() {
        let start = time("2019-12-31T23:59:59.999999Z");
        let end = time("2020-01-01T00:00:00.000001Z");
        let expected = YearFraction::act(1, YearBasis::D365)
            .checked_add(YearFraction::act(1, YearBasis::D366))
            .unwrap();
        assert_eq!(DayCount::ActAct.year_fraction(start, end), Ok(expected));
        assert_eq!(
            DayCount::ActAct.year_fraction_dates(date(2019, 7, 1), date(2020, 7, 1)),
            Ok(frac(184, 365).checked_add(frac(182, 366)).unwrap())
        );
    }

    #[test]
    fn civil_leap_years_are_not_fixed_day_years() {
        for year in [0, 1600, 1900, 1999, 2000, 2019, 2020, 2100] {
            let start = date(year, 1, 1);
            let end = date(year + 1, 1, 1);
            assert_eq!(
                DayCount::ActAct.year_fraction_dates(start, end),
                Ok(YearFraction::ONE)
            );
            let days = if is_leap_year(year) { 366 } else { 365 };
            assert_eq!(
                DayCount::Act365Fixed.year_fraction_dates(start, end),
                Ok(frac(days, 365))
            );
            assert_eq!(
                DayCount::Act366.year_fraction_dates(start, end),
                Ok(frac(days, 366))
            );
        }
        assert_eq!(
            DayCount::ActAct.year_fraction_dates(date(2000, 2, 28), date(2000, 3, 1)),
            Ok(frac(2, 366))
        );
        assert_eq!(
            DayCount::ActAct.year_fraction_dates(date(1900, 2, 28), date(1900, 3, 1)),
            Ok(frac(1, 365))
        );
    }

    #[test]
    fn thirty360_bond_basis_month_end_known_answers() {
        let cases = [
            ((2021, 1, 29), (2021, 1, 31), 2),
            ((2021, 1, 30), (2021, 1, 31), 0),
            ((2021, 1, 31), (2021, 2, 28), 28),
            ((2021, 2, 28), (2021, 3, 31), 33),
            ((2020, 1, 31), (2020, 2, 29), 29),
            ((2020, 2, 29), (2020, 3, 31), 32),
            ((2021, 4, 30), (2021, 5, 31), 30),
            ((2020, 12, 31), (2021, 1, 31), 30),
            ((2020, 1, 1), (2021, 1, 1), 360),
        ];
        for (a, b, days) in cases {
            let start = date(a.0, a.1, a.2);
            let end = date(b.0, b.1, b.2);
            assert_eq!(
                DayCount::Thirty360.year_fraction_dates(start, end),
                Ok(frac(days, 360)),
                "{start} -> {end}"
            );
            assert_eq!(
                DayCount::Thirty360.year_fraction_dates(end, start),
                Ok(frac(-days, 360)),
                "{end} -> {start}"
            );
        }
    }

    #[test]
    fn thirty360_never_discards_a_time_of_day() {
        let midnight = time("2026-01-01T00:00:00.000000Z");
        let subday = midnight.checked_add_micros(1).unwrap();
        let expected = Err(DayCountError::SubDayNotSupported {
            convention: DayCount::Thirty360,
        });
        assert_eq!(
            DayCount::Thirty360.year_fraction(midnight, subday),
            expected
        );
        assert_eq!(
            DayCount::Thirty360.year_fraction(subday, midnight),
            expected
        );
        assert_eq!(DayCount::Thirty360.year_fraction(subday, subday), expected);
        assert_eq!(
            DayCount::Thirty360.year_fraction(midnight, midnight),
            Ok(YearFraction::ZERO)
        );
    }

    #[test]
    fn bond_basis_is_not_falsely_assumed_additive() {
        let a = date(2021, 1, 29);
        let b = date(2021, 1, 30);
        let c = date(2021, 1, 31);
        let whole = DayCount::Thirty360.year_fraction_dates(a, c).unwrap();
        let pieces = DayCount::Thirty360
            .year_fraction_dates(a, b)
            .unwrap()
            .checked_add(DayCount::Thirty360.year_fraction_dates(b, c).unwrap())
            .unwrap();
        assert_eq!(whole, frac(2, 360));
        assert_eq!(pieces, frac(1, 360));
    }

    #[test]
    fn all_civil_years_need_only_two_partial_pieces() {
        let start = date(i32::MIN, 1, 1);
        let end = date(i32::MAX, 1, 1);
        assert_eq!(
            DayCount::ActAct.year_fraction_dates(start, end),
            Ok(frac(i128::from(u32::MAX), 1))
        );
        assert_eq!(
            DayCount::ActAct.year_fraction_dates(end, start),
            Ok(frac(-i128::from(u32::MAX), 1))
        );
        let min = ForestTime::MIN;
        let max = ForestTime::MAX;
        for method in [
            DayCount::Act365Fixed,
            DayCount::Act360,
            DayCount::Act366,
            DayCount::ActAct,
        ] {
            let value = method.year_fraction(min, max).unwrap();
            assert_eq!(
                value.checked_neg(),
                Some(method.year_fraction(max, min).unwrap())
            );
            assert!(value > YearFraction::ZERO);
        }
    }

    #[test]
    fn negative_year_and_year_zero_boundary() {
        assert_eq!(
            DayCount::ActAct.year_fraction_dates(date(-1, 12, 31), date(0, 1, 2)),
            Ok(frac(1, 365).checked_add(frac(1, 366)).unwrap())
        );
        assert_eq!(
            DayCount::Thirty360.year_fraction_dates(date(-1, 12, 31), date(0, 1, 31)),
            Ok(frac(30, 360))
        );
    }

    #[test]
    fn actual_methods_are_additive_and_all_methods_antisymmetric() {
        let mut state = 0x5eed_0039_u64;
        let mut random_time = || {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            ForestTime::from_micros(state as i64)
        };
        for _ in 0..10_000 {
            let a = random_time();
            let b = random_time();
            let c = random_time();
            for method in [
                DayCount::Act365Fixed,
                DayCount::Act360,
                DayCount::Act366,
                DayCount::ActAct,
            ] {
                let ab = method.year_fraction(a, b).unwrap();
                let bc = method.year_fraction(b, c).unwrap();
                assert_eq!(
                    ab.checked_add(bc),
                    Some(method.year_fraction(a, c).unwrap())
                );
                assert_eq!(ab.checked_neg(), Some(method.year_fraction(b, a).unwrap()));
                assert_eq!(super::super::L % ab.den(), 0);
            }
            let a = a.to_civil().0;
            let b = b.to_civil().0;
            let forward = DayCount::Thirty360.year_fraction_dates(a, b).unwrap();
            let reverse = DayCount::Thirty360.year_fraction_dates(b, a).unwrap();
            assert_eq!(forward.checked_neg(), Some(reverse));
        }
    }
}
