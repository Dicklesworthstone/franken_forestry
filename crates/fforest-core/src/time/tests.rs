use super::*;

fn at(micros: i64) -> ForestTime {
    ForestTime::from_micros(micros)
}
fn date(year: i32, month: u8, day: u8) -> CivilDate {
    CivilDate::new(year, month, day).unwrap()
}
fn fraction(num: i128, den: u64) -> YearFraction {
    YearFraction::new_checked(num, den).unwrap()
}

#[derive(Clone, Copy)]
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn basis(&mut self) -> YearBasis {
        [YearBasis::D360, YearBasis::D365, YearBasis::D366][(self.next() % 3) as usize]
    }
}

#[test]
fn max_limit_kat() {
    assert_eq!(ForestTime::MAX.as_micros(), i64::MAX);
    assert_eq!(
        ForestTime::MAX.to_rfc3339(),
        "294247-01-10T04:00:54.775807Z"
    );
    assert_eq!(ForestTime::MAX.checked_add_micros(1), None);
    assert_eq!("294247-01-10T04:00:54.775807Z".parse(), Ok(ForestTime::MAX));
    assert_eq!(
        "294247-01-10T04:00:54.775808Z".parse::<ForestTime>(),
        Err(TimeError::Overflow)
    );
}

#[test]
fn min_limit_kat() {
    // §8.5 originally said December 22; its negative-year golden was one day
    // late. Direct Gregorian leap-day counting independently gives December 21.
    assert_eq!(ForestTime::MIN.as_micros(), i64::MIN);
    assert_eq!(
        ForestTime::MIN.to_rfc3339(),
        "-290308-12-21T19:59:05.224192Z"
    );
    assert_eq!(ForestTime::MIN.checked_sub_micros(1), None);
    assert_eq!(
        "-290308-12-21T19:59:05.224192Z".parse(),
        Ok(ForestTime::MIN)
    );
    assert_eq!(
        "-290308-12-21T19:59:05.224191Z".parse::<ForestTime>(),
        Err(TimeError::Overflow)
    );
}

#[test]
fn epoch_and_day_length() {
    assert_eq!(
        ForestTime::EPOCH.to_rfc3339(),
        "1970-01-01T00:00:00.000000Z"
    );
    assert_eq!(
        ForestTime::EPOCH.checked_add_days(1),
        Some(at(MICROS_PER_DAY as i64))
    );
    assert_eq!(at(-1).to_rfc3339(), "1969-12-31T23:59:59.999999Z");
    let last: ForestTime = "2016-12-31T23:59:59.999999Z".parse().unwrap();
    assert_eq!(
        last.checked_add_micros(1).unwrap().to_rfc3339(),
        "2017-01-01T00:00:00.000000Z"
    );
    assert!("2016-12-31T23:59:60.000000Z".parse::<ForestTime>().is_err());
    assert!(ForestTime::from_civil(date(1970, 1, 1), MICROS_PER_DAY).is_none());
}

#[test]
fn add_days_widens_before_multiplication() {
    let days = 213_503_982;
    let expected = i128::from(i64::MIN) + i128::from(days) * i128::from(MICROS_PER_DAY);
    assert!(i128::from(days) * i128::from(MICROS_PER_DAY) > i128::from(i64::MAX));
    assert_eq!(
        ForestTime::MIN.checked_add_days(days),
        Some(at(expected.try_into().unwrap()))
    );
    assert!(ForestTime::MIN.checked_add_days(days + 1).is_none());
    assert!(ForestTime::MAX.checked_add_days(i64::MAX).is_none());
    assert!(ForestTime::MIN.checked_add_days(i64::MIN).is_none());
}

#[test]
fn mixed_daycount_kat_17617() {
    let total = YearFraction::act(1, YearBasis::D360)
        .checked_add(YearFraction::act(2, YearBasis::D365))
        .unwrap()
        .checked_add(YearFraction::act(1, YearBasis::D366))
        .unwrap();
    assert_eq!((total.num(), total.den()), (17_617, L));
}

#[test]
fn u32_denominator_fixtures() {
    let values: Vec<u64> = include_str!("../../tests/fixtures/time/denominators.txt")
        .lines()
        .map(|s| s.parse().unwrap())
        .collect();
    assert_eq!(values, [86_400_000, MICROS_PER_DAY]);
    assert!(u32::try_from(values[0]).is_ok());
    assert!(u32::try_from(values[1]).is_err());
    assert_eq!(
        format!("{:.10}", values[0] as f64 / f64::from(u32::MAX)),
        "0.0201165676"
    );
    assert_eq!(
        format!("{:.7}", values[1] as f64 / f64::from(u32::MAX)),
        "20.1165676"
    );
}

#[test]
fn every_denominator_divides_l() {
    let mut rng = Rng(0x5eed_0031);
    for _ in 0..10_000 {
        let mut total = YearFraction::ZERO;
        let length = rng.next() % 64 + 1;
        for _ in 0..length {
            let span = rng.next() as i64;
            let basis = rng.basis();
            let piece = if rng.next() & 1 == 0 {
                YearFraction::act(span, basis)
            } else {
                YearFraction::whole_days(span, basis)
            };
            total = total.checked_add(piece).unwrap();
            assert_eq!(L % total.den(), 0);
            assert_eq!(
                gcd(
                    (total.num().unsigned_abs() % u128::from(total.den())) as u64,
                    total.den()
                ),
                1
            );
            if total.num() == 0 {
                assert_eq!(total.den(), 1);
            }
        }
    }
}

#[test]
fn new_checked_rejects_outside_l() {
    for den in [0, 7, 29, 1_u64 << 63, u64::MAX] {
        assert_eq!(
            YearFraction::new_checked(1, den),
            Err(TimeError::DenominatorOutsideL { den })
        );
    }
    assert_eq!(fraction(1, 360).den(), 360);
    assert_eq!(fraction(7, 7), YearFraction::ONE);
    assert_eq!(fraction(0, u64::MAX), YearFraction::ZERO);
    assert_eq!(fraction(i128::MIN, 2).num(), i128::MIN / 2);
    assert_eq!(fraction(2, 4), fraction(1, 2));
}

#[test]
fn exact_fraction_arithmetic_handles_cancellation_and_only_final_overflow() {
    assert_eq!(
        fraction(i128::MAX, 2).checked_add(fraction(1, 2)),
        Some(fraction(1_i128 << 126, 1))
    );
    assert_eq!(
        fraction(i128::MIN, 1).checked_sub(fraction(i128::MIN, 1)),
        Some(YearFraction::ZERO)
    );
    assert_eq!(
        fraction(i128::MIN, 3).checked_add(fraction(i128::MAX, 3)),
        Some(fraction(-1, 3))
    );
    assert_eq!(
        fraction(i128::MAX, 1).checked_add(fraction(i128::MIN, 1)),
        Some(fraction(-1, 1))
    );
    assert_eq!(fraction(i128::MAX, 1).checked_add(YearFraction::ONE), None);
    assert_eq!(fraction(i128::MIN, 1).checked_sub(YearFraction::ONE), None);
    assert_eq!(fraction(i128::MIN, 1).checked_neg(), None);
    assert_eq!(
        fraction(i128::MIN, 2).checked_neg(),
        Some(fraction(1_i128 << 126, 1))
    );
    assert_eq!(YearFraction::ZERO.checked_neg(), Some(YearFraction::ZERO));
    let large = fraction(i128::MAX, 1);
    assert_eq!(large.checked_add(fraction(0, L)), Some(large));
}

#[test]
fn fraction_order_uses_exact_wide_products() {
    assert!(
        fraction(i128::MAX, L)
            > fraction(i128::MAX, L)
                .checked_sub(YearFraction::ONE)
                .unwrap()
    );
    assert!(fraction(i128::MIN, 1) < fraction(i128::MIN, 3));
    assert!(fraction(i128::MAX, 3) < fraction(i128::MAX, 2));
    assert!(fraction(i128::MIN, 3) > fraction(i128::MIN, 2));
    assert!(fraction(-1, L) < YearFraction::ZERO);
    assert!(YearFraction::ZERO < fraction(1, L));
    assert_eq!(fraction(2, 4).cmp(&fraction(1, 2)), Ordering::Equal);
}

#[test]
fn fractions_match_independent_python_oracle() {
    // Generated by Python's arbitrary-precision fractions.Fraction, with the
    // fixed seed recorded in the fixture header; no Python dependency at test time.
    for (line_number, line) in include_str!("../../tests/fixtures/time/fraction_oracle.tsv")
        .lines()
        .enumerate()
    {
        if line.starts_with('#') {
            continue;
        }
        let columns: Vec<&str> = line.split('\t').collect();
        assert_eq!(columns.len(), 7, "line {}", line_number + 1);
        let a = fraction(columns[0].parse().unwrap(), columns[1].parse().unwrap());
        let b = fraction(columns[2].parse().unwrap(), columns[3].parse().unwrap());
        let render = |value: Option<YearFraction>| {
            value.map_or_else(|| "overflow".to_owned(), |v| v.to_string())
        };
        assert_eq!(
            render(a.checked_add(b)),
            columns[4],
            "sum line {}",
            line_number + 1
        );
        assert_eq!(
            render(a.checked_sub(b)),
            columns[5],
            "difference line {}",
            line_number + 1
        );
        let order = match a.cmp(&b) {
            Ordering::Less => "-1",
            Ordering::Equal => "0",
            Ordering::Greater => "1",
        };
        assert_eq!(order, columns[6], "order line {}", line_number + 1);
    }
}

#[test]
fn sub_micro_rounding() {
    use SubMicroSide::*;
    for side in [Registration, Witness] {
        assert_eq!(ForestTime::from_nanos_rounded(1_500, side), Some(at(2)));
        assert_eq!(ForestTime::from_nanos_rounded(-1_500, side), Some(at(-1)));
    }
    for side in [Availability, ValidStart] {
        assert_eq!(ForestTime::from_nanos_rounded(1_500, side), Some(at(1)));
        assert_eq!(ForestTime::from_nanos_rounded(-1_500, side), Some(at(-2)));
    }
    for side in [Registration, Witness, Availability, ValidStart] {
        for value in [i64::MIN, -2, -1, 0, 1, 2, i64::MAX] {
            assert_eq!(
                ForestTime::from_nanos_rounded(i128::from(value) * 1_000, side),
                Some(at(value))
            );
        }
    }
    let min = i128::from(i64::MIN) * 1_000;
    let max = i128::from(i64::MAX) * 1_000;
    assert_eq!(floor_to_micros(min - 1), None);
    assert_eq!(ceil_to_micros(min - 1), Some(ForestTime::MIN));
    assert_eq!(floor_to_micros(max + 1), Some(ForestTime::MAX));
    assert_eq!(ceil_to_micros(max + 1), None);
    assert_eq!(floor_to_micros(i128::MIN), None);
    assert_eq!(ceil_to_micros(i128::MAX), None);
}

#[test]
fn interval_rejects_empty_and_inverted() {
    assert_eq!(
        TimeInterval::new(at(1), at(1)),
        Err(TimeError::EmptyInterval)
    );
    assert_eq!(
        TimeInterval::new(at(2), at(1)),
        Err(TimeError::InvertedInterval)
    );
    let interval = TimeInterval::new(at(1), at(3)).unwrap();
    assert!(!interval.contains(at(0)));
    assert!(interval.contains(at(1)));
    assert!(interval.contains(at(2)));
    assert!(!interval.contains(at(3)));
    assert!(!interval.overlaps(&TimeInterval::new(at(3), at(4)).unwrap()));
    assert!(interval.overlaps(&TimeInterval::new(at(2), at(4)).unwrap()));
    assert_eq!(interval.duration_micros(), Some(2));
    let all = TimeInterval::new(ForestTime::MIN, ForestTime::MAX).unwrap();
    assert_eq!(all.duration_micros(), None);
    assert_eq!(all.duration_micros_exact(), i128::from(u64::MAX));
}

#[test]
fn civil_date_validation() {
    for year in [2024, 2000, 0, -400, 1600] {
        assert!(CivilDate::new(year, 2, 29).is_ok());
    }
    for (year, month, day) in [
        (1900, 2, 29),
        (2023, 2, 29),
        (2100, 2, 29),
        (-100, 2, 29),
        (2024, 0, 1),
        (2024, 13, 1),
        (2024, 1, 0),
        (2024, 4, 31),
        (2024, 6, 31),
    ] {
        assert_eq!(
            CivilDate::new(year, month, day),
            Err(TimeError::InvalidDate { year, month, day })
        );
    }
    assert_eq!(date(1970, 1, 1).days_from_epoch(), 0);
    assert_eq!(date(1900, 1, 1).days_from_epoch(), -25_567);
    assert_eq!(date(2000, 1, 1).days_from_epoch(), 10_957);
    assert_eq!(date(1, 1, 1).days_from_epoch(), -719_162);
    assert_eq!(date(0, 1, 1).days_from_epoch(), -719_528);
}

#[test]
fn civil_roundtrip_every_day_1900_2200() {
    let mut expected_day = -25_567;
    for year in 1900..=2200 {
        for month in 1..=12 {
            for day in 1..=days_in_month(year, month).unwrap() {
                let civil = date(year, month, day);
                assert_eq!(civil.days_from_epoch(), expected_day);
                assert_eq!(CivilDate::from_days_from_epoch(expected_day), Ok(civil));
                let time = ForestTime::from_civil(civil, MICROS_PER_DAY - 1).unwrap();
                assert_eq!(time.to_civil(), (civil, MICROS_PER_DAY - 1));
                expected_day += 1;
            }
        }
    }
    assert_eq!(date(1970, 1, 1).days_from_epoch().rem_euclid(7), 0); // epoch was Thursday
}

#[test]
fn civil_date_extreme_years_and_out_of_range_days() {
    for year in [
        i32::MIN,
        i32::MIN + 1,
        -400,
        -1,
        0,
        1,
        400,
        i32::MAX - 1,
        i32::MAX,
    ] {
        for month in 1..=12 {
            for day in [1, days_in_month(year, month).unwrap()] {
                let civil = date(year, month, day);
                assert_eq!(
                    CivilDate::from_days_from_epoch(civil.days_from_epoch()),
                    Ok(civil)
                );
            }
        }
    }
    assert_eq!(
        CivilDate::from_days_from_epoch(i64::MIN),
        Err(TimeError::Overflow)
    );
    assert_eq!(
        CivilDate::from_days_from_epoch(i64::MAX),
        Err(TimeError::Overflow)
    );
    assert_eq!(date(i32::MIN, 1, 1).checked_add_days(-1), None);
    assert_eq!(date(i32::MAX, 12, 31).checked_add_days(1), None);
    assert_eq!(
        date(2000, 2, 28).checked_add_days(1),
        Some(date(2000, 2, 29))
    );
    assert_eq!(
        date(1900, 2, 28).checked_add_days(1),
        Some(date(1900, 3, 1))
    );
}

#[test]
fn canonical_utc_text_roundtrips_and_rejects_aliases() {
    for text in [
        "0000-02-29T00:00:00.000000Z",
        "-0001-12-31T23:59:59.000001Z",
        "0001-01-01T00:00:00.000000Z",
        "10000-01-01T00:00:00.000000Z",
    ] {
        assert_eq!(text.parse::<ForestTime>().unwrap().to_rfc3339(), text);
    }
    for text in [
        "",
        "1970-01-01",
        "1970-01-01T00:00:00Z",
        "1970-01-01T00:00:00.0000000Z",
        "1970-01-01T24:00:00.000000Z",
        "1970-01-01T00:60:00.000000Z",
        "1970-01-01T00:00:60.000000Z",
        "1970-01-01T00:00:00.000000+00:00",
        "01970-01-01T00:00:00.000000Z",
        "+1970-01-01T00:00:00.000000Z",
        "1970-1-01T00:00:00.000000Z",
        "1970-01-01T00:00:00.00000é",
        "-0000-01-01T00:00:00.000000Z",
        "1970-01-01T+0:00:00.000000Z",
        "1970-01-01T00:00:00.000000Z\n",
    ] {
        assert!(text.parse::<ForestTime>().is_err(), "accepted {text:?}");
    }
}

#[test]
fn period_id_ranges() {
    for month in [0, 13, u8::MAX] {
        assert_eq!(PeriodId::month(2026, month), Err(TimeError::InvalidPeriod));
    }
    for quarter in [0, 5, u8::MAX] {
        assert_eq!(
            PeriodId::quarter(2026, quarter),
            Err(TimeError::InvalidPeriod)
        );
    }
    for month in 1..=12 {
        assert!(PeriodId::month(2026, month).unwrap().is_month());
    }
    for quarter in 1..=4 {
        assert!(!PeriodId::quarter(2026, quarter).unwrap().is_month());
    }
    assert!(!PeriodId::year(2026).is_month());
    assert_eq!(PeriodId::year(2026).validate(), Ok(()));
    let invalid = PeriodId {
        year: 2026,
        kind: PeriodKind::Month(0),
    };
    assert_eq!(invalid.validate(), Err(TimeError::InvalidPeriod));
    assert!(!invalid.is_month());
    assert!(PeriodId::month(2026, 12).unwrap() < PeriodId::quarter(2026, 1).unwrap());
    assert!(PeriodId::quarter(2026, 4).unwrap() < PeriodId::year(2026));
}

#[test]
fn day_offset_and_season_mask() {
    assert_eq!(DayOffset::new(86_399).unwrap().seconds(), 86_399);
    assert_eq!(
        DayOffset::new(86_400),
        Err(TimeError::DayOffsetOutOfRange { secs: 86_400 })
    );
    assert_eq!(SeasonMask::ALL_YEAR.0, 0x0fff);
    assert!(SeasonMask::ALL_YEAR.is_valid());
    for month in 1..=12 {
        assert!(SeasonMask::ALL_YEAR.contains_month(month));
    }
    assert!(SeasonMask(1).contains_month(1));
    assert!(!SeasonMask(1).contains_month(2));
    assert!(!SeasonMask(0x1000).is_valid());
    assert!(!SeasonMask::ALL_YEAR.contains_month(0));
    assert!(!SeasonMask::ALL_YEAR.contains_month(13));
    assert!(!SeasonMask::ALL_YEAR.contains_month(u8::MAX));
}

#[test]
fn days_and_day_offset_construct() {
    assert_eq!(Days(0).0, 0);
    assert_eq!(Days(u32::MAX).0, u32::MAX);
    assert_eq!(DayOffset::new(0).unwrap().seconds(), 0);
    assert!(DayOffset::new(86_399).is_ok());
    assert!(DayOffset::new(86_400).is_err());
}

#[test]
fn numerator_bound_7() {
    let span = ForestTime::MAX.micros_since(ForestTime::MIN);
    assert_eq!(span, i128::from(u64::MAX));
    assert_eq!(span * 4_453, 82_143_351_360_228_633_341_595);
    assert!(u128::from(L) * 133 <= u128::from(u64::MAX));
    assert!(u128::from(L) * 134 > u128::from(u64::MAX));
    let full = YearFraction::between(ForestTime::MIN, ForestTime::MAX, YearBasis::D360);
    assert_eq!(full, fraction(span, 360 * MICROS_PER_DAY));
}

#[test]
fn canonical_integer_goldens() {
    let times = [
        ForestTime::MIN,
        at(-1),
        ForestTime::EPOCH,
        at(1),
        ForestTime::MAX,
    ];
    let encoded = times
        .iter()
        .map(|t| format!("{}\n", t.to_canonical_micros()))
        .collect::<String>();
    assert_eq!(
        encoded,
        include_str!("../../tests/golden/time/forest_time.txt")
    );
    for (text, expected) in encoded.lines().zip(times) {
        assert_eq!(ForestTime::from_canonical_micros(text), Ok(expected));
    }
    let fractions = [
        YearFraction::ZERO,
        fraction(17_617, L),
        YearFraction::act(-1, YearBasis::D360),
    ];
    let encoded = fractions
        .iter()
        .map(|f| format!("{f}\n"))
        .collect::<String>();
    assert_eq!(
        encoded,
        include_str!("../../tests/golden/time/year_fraction.txt")
    );
    for (text, expected) in encoded.lines().zip(fractions) {
        assert_eq!(text.parse(), Ok(expected));
    }
    for text in ["+1", "01", "-0", " 1", "1\n", "9223372036854775808"] {
        assert!(ForestTime::from_canonical_micros(text).is_err());
    }
    for text in [
        "0/2", "2/4", "+1/2", "01/2", "-0/1", "1/+2", "1/02", "1/0", "1/2/3",
    ] {
        assert!(text.parse::<YearFraction>().is_err(), "accepted {text:?}");
    }
}

#[test]
fn no_f64_in_public_signatures() {
    let source = include_str!("../time.rs");
    for line in source
        .lines()
        .filter(|line| line.trim_start().starts_with("pub ") && line.contains("f64"))
    {
        assert!(
            line.contains("to_f64_lossy"),
            "unexpected public floating-point signature: {line}"
        );
    }
    let order = source
        .split("impl Ord for YearFraction {")
        .nth(1)
        .unwrap()
        .split("impl PartialOrd")
        .next()
        .unwrap();
    assert!(!order.contains("f64"));
    let timestamp = source
        .split("pub struct ForestTime")
        .nth(1)
        .unwrap()
        .split("pub enum SubMicroSide")
        .next()
        .unwrap();
    assert!(!timestamp.contains("f64"));
}

mod forest_time_props {
    use super::*;

    const EDGES: [i64; 7] = [i64::MIN, i64::MIN + 1, -1, 0, 1, i64::MAX - 1, i64::MAX];

    #[test]
    fn order_is_integer_order() {
        let mut rng = Rng(0x5eed_0031);
        for i in 0..10_000 {
            let a = if i < EDGES.len() {
                EDGES[i]
            } else {
                rng.next() as i64
            };
            let b = rng.next() as i64;
            let c = rng.next() as i64;
            assert_eq!(at(a).cmp(&at(b)), a.cmp(&b));
            assert_eq!(at(a).cmp(&at(b)), at(b).cmp(&at(a)).reverse());
            if at(a) <= at(b) && at(b) <= at(c) {
                assert!(at(a) <= at(c));
            }
        }
    }

    #[test]
    fn add_sub_exact() {
        let mut rng = Rng(0x5eed_0031);
        for _ in 0..10_000 {
            let t = at(rng.next() as i64);
            let delta = rng.next() as i64;
            if let Some(result) = t.checked_add_micros(delta) {
                assert_eq!(result.checked_sub_micros(delta), Some(t));
                assert_eq!(result.checked_since(t), Some(delta));
            }
        }
    }

    #[test]
    fn overflow_is_none_never_wrap() {
        let mut rng = Rng(0x5eed_0031);
        let check = |a: i64, b: i64| {
            let sum = i128::from(a) + i128::from(b);
            assert_eq!(at(a).checked_add_micros(b), i64::try_from(sum).ok().map(at));
            let difference = i128::from(a) - i128::from(b);
            assert_eq!(
                at(a).checked_sub_micros(b),
                i64::try_from(difference).ok().map(at)
            );
        };
        for a in EDGES {
            for b in EDGES {
                check(a, b);
            }
        }
        for _ in 0..10_000 {
            check(rng.next() as i64, rng.next() as i64);
        }
    }

    #[test]
    fn civil_and_text_roundtrip_full_i64_range() {
        let mut rng = Rng(0x5eed_0031);
        for micros in EDGES
            .into_iter()
            .chain((0..10_000).map(|_| rng.next() as i64))
        {
            let original = at(micros);
            let (civil, within_day) = original.to_civil();
            assert!(within_day < MICROS_PER_DAY);
            assert_eq!(ForestTime::from_civil(civil, within_day), Some(original));
            assert_eq!(original.to_rfc3339().parse(), Ok(original));
        }
    }

    #[test]
    fn yearfraction_sum_associative_commutative() {
        let mut rng = Rng(0x5eed_0031);
        for _ in 0..10_000 {
            let a = YearFraction::act(rng.next() as i64, rng.basis());
            let b = YearFraction::act(rng.next() as i64, rng.basis());
            let c = YearFraction::act(rng.next() as i64, rng.basis());
            assert_eq!(a.checked_add(b), b.checked_add(a));
            assert_eq!(
                a.checked_add(b).unwrap().checked_add(c),
                a.checked_add(b.checked_add(c).unwrap())
            );
            assert_eq!(a.checked_add(b).unwrap().checked_sub(b), Some(a));
        }
    }

    #[test]
    fn split_interval_additive() {
        let mut rng = Rng(0x5eed_0031);
        for _ in 0..10_000 {
            let mut values = [rng.next() as i64, rng.next() as i64, rng.next() as i64];
            values.sort();
            let [a, b, c] = values.map(at);
            for basis in [YearBasis::D360, YearBasis::D365, YearBasis::D366] {
                assert_eq!(
                    YearFraction::between(a, b, basis)
                        .checked_add(YearFraction::between(b, c, basis)),
                    Some(YearFraction::between(a, c, basis))
                );
            }
        }
    }
}

#[test]
fn min_date_matches_independent_gregorian_day_count() {
    fn before_year(year: i64) -> i64 {
        let y = year - 1;
        365 * y + y.div_euclid(4) - y.div_euclid(100) + y.div_euclid(400)
    }
    // -290308 is a leap year: 335 days precede December.
    let days = before_year(-290_308) - before_year(1970) + 335 + 20;
    assert_eq!(days, -106_751_992);
    assert_eq!(days, i64::MIN.div_euclid(MICROS_PER_DAY as i64));
    let remainder = 19 * 3_600_000_000 + 59 * 60_000_000 + 5_224_192;
    assert_eq!(
        i128::from(days) * i128::from(MICROS_PER_DAY) + remainder,
        i128::from(i64::MIN)
    );
}
