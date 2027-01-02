use super::*;
use crate::canonical::{from_bytes, to_bytes};

fn date(year: i32, month: u8, day: u8) -> CivilDate {
    CivilDate::new(year, month, day).unwrap()
}
fn boundary(month: u8, day: u8) -> DayOfYear {
    DayOfYear::new(month, day).unwrap()
}
fn reporting(rule: PeriodRule) -> ReportingCalendar {
    ReportingCalendar::new(SourceId("ttpt".into()), rule).unwrap()
}
fn growth(month: u8, day: u8) -> GrowthCalendar {
    GrowthCalendar::new(boundary(month, day), RegionId("gulf-south".into())).unwrap()
}

#[test]
fn day_of_year_excludes_days_missing_from_any_year() {
    for (month, day) in [(0, 1), (13, 1), (2, 29), (2, 30), (4, 31), (1, 0), (12, 32)] {
        assert!(DayOfYear::new(month, day).is_err());
    }
    for year in [i32::MIN, -400, -1, 0, 1900, 2000, 2024, i32::MAX] {
        assert_eq!(boundary(2, 28).in_year(year), date(year, 2, 28));
        assert_eq!(boundary(12, 31).in_year(year), date(year, 12, 31));
    }
}

#[test]
fn publisher_phases_and_leap_years_have_known_ranges() {
    let ttpt = reporting(PeriodRule::Bimonthly);
    let ldaf = reporting(PeriodRule::Quarterly);
    for (d, start, end, days) in [
        (date(2024, 2, 29), date(2024, 1, 1), date(2024, 2, 29), 60),
        (date(1900, 2, 28), date(1900, 1, 1), date(1900, 2, 28), 59),
        (date(2000, 7, 4), date(2000, 7, 1), date(2000, 8, 31), 62),
        (
            date(2026, 12, 31),
            date(2026, 11, 1),
            date(2026, 12, 31),
            61,
        ),
    ] {
        let p = ttpt.period_of(d).unwrap();
        assert_eq!((p.start(), p.end(), p.days()), (start, end, days));
    }
    let leap = ldaf.period_of(date(2000, 2, 29)).unwrap();
    assert_eq!(
        (leap.start(), leap.end(), leap.days()),
        (date(2000, 1, 1), date(2000, 3, 31), 91)
    );
    let ordinary = ldaf.period_of(date(1900, 3, 31)).unwrap();
    assert_eq!(ordinary.days(), 90);
    assert_eq!(ldaf.period_of(date(2026, 12, 31)).unwrap().days(), 92);
}

#[test]
fn all_civil_days_1900_through_2200_partition_into_complete_periods() {
    let cases = [
        (PeriodRule::Monthly, 31),
        (PeriodRule::Bimonthly, 62),
        (PeriodRule::Quarterly, 92),
        (PeriodRule::Annual, 366),
    ];
    let start = date(1900, 1, 1).days_from_epoch();
    let end = date(2200, 12, 31).days_from_epoch();
    for (rule, maximum) in cases {
        let cal = reporting(rule);
        let mut previous: Option<ReportingPeriod> = None;
        for day in start..=end {
            let d = CivilDate::from_days_from_epoch(day).unwrap();
            let p = cal.period_of(d).unwrap();
            assert!(p.start() <= d && d <= p.end());
            assert!(p.days() <= maximum);
            assert_eq!(cal.period_of(p.start()).unwrap(), p);
            assert_eq!(cal.period_of(p.end()).unwrap(), p);
            if let Some(old) = previous.as_ref()
                && old != &p
            {
                assert_eq!(old.end().checked_add_days(1), Some(p.start()));
                assert_eq!(d, p.start());
            }
            previous = Some(p);
        }
    }
}

#[test]
fn custom_phases_wrap_and_preserve_a_declared_rotation() {
    let november = boundary(11, 1);
    let february = boundary(2, 1);
    let rule = PeriodRule::custom(vec![(november, february), (february, november)]).unwrap();
    let cal = reporting(rule.clone());
    let p = cal.period_of(date(2024, 1, 5)).unwrap();
    assert_eq!((p.start(), p.end()), (date(2023, 11, 1), date(2024, 1, 31)));
    let p = cal.period_of(date(2024, 2, 29)).unwrap();
    assert_eq!((p.start(), p.end()), (date(2024, 2, 1), date(2024, 10, 31)));
    let rotated =
        reporting(PeriodRule::custom(vec![(february, november), (november, february)]).unwrap());
    for day in date(2023, 1, 1).days_from_epoch()..=date(2025, 12, 31).days_from_epoch() {
        let d = CivilDate::from_days_from_epoch(day).unwrap();
        assert_eq!(cal.period_of(d).unwrap(), rotated.period_of(d).unwrap());
    }
    assert_eq!(
        from_bytes::<PeriodRule>(&to_bytes(&rule).unwrap()).unwrap(),
        rule
    );
}

#[test]
fn custom_validation_rejects_gaps_overlap_repeated_cycles_and_bypasses() {
    let a = boundary(1, 1);
    let b = boundary(4, 1);
    let c = boundary(7, 1);
    let d = boundary(10, 1);
    for pairs in [
        vec![],
        vec![(a, b)],
        vec![(a, b), (c, a)],
        vec![(a, a), (a, a)],
        vec![(a, c), (c, b), (b, d), (d, a)],
        vec![(a, b), (b, a), (a, b), (b, a)],
    ] {
        assert!(PeriodRule::custom(pairs.clone()).is_err());
        let bypass = PeriodRule::Custom(pairs);
        assert!(bypass.range_containing(date(2024, 2, 29)).is_err());
        assert!(to_bytes(&bypass).is_err());
    }
    let annual = reporting(PeriodRule::custom(vec![(b, b)]).unwrap());
    assert_eq!(
        annual.period_of(date(2024, 2, 29)).unwrap().start(),
        date(2023, 4, 1)
    );
    assert_eq!(
        annual.period_of(date(2024, 4, 1)).unwrap().end(),
        date(2025, 3, 31)
    );
}

#[test]
fn growth_ticks_follow_civil_years_and_stream_full_range() {
    let cal = growth(3, 1);
    assert_eq!(cal.growth_year_of(date(2024, 2, 29)).unwrap(), 2023);
    assert_eq!(cal.growth_year_of(date(2024, 3, 1)).unwrap(), 2024);
    let (a, b) = cal.growth_year_range(2023).unwrap();
    assert_eq!((a, b), (date(2023, 3, 1), date(2024, 2, 29)));
    assert_eq!(b.days_from_epoch() - a.days_from_epoch() + 1, 366);
    let ticks: Vec<_> = cal
        .growth_ticks(date(2023, 3, 1), date(2025, 3, 1))
        .unwrap()
        .collect();
    assert_eq!(
        ticks,
        vec![date(2023, 3, 1), date(2024, 3, 1), date(2025, 3, 1)]
    );
    assert_eq!(
        cal.growth_ticks(date(2024, 3, 2), date(2025, 2, 28))
            .unwrap()
            .next(),
        None
    );
    assert!(
        cal.growth_ticks(date(2025, 1, 1), date(2024, 1, 1))
            .is_err()
    );
    let mut enormous = cal
        .growth_ticks(date(i32::MIN, 1, 1), date(i32::MAX, 12, 31))
        .unwrap();
    assert_eq!(enormous.next(), Some(date(i32::MIN, 3, 1)));
    assert_eq!(enormous.next(), Some(date(i32::MIN + 1, 3, 1)));
    assert!(enormous.size_hint().0 > 1_000_000);
}

#[test]
fn extreme_year_boundaries_do_not_wrap_or_falsely_overflow() {
    for rule in [
        PeriodRule::Annual,
        PeriodRule::custom(vec![(boundary(1, 1), boundary(1, 1))]).unwrap(),
    ] {
        let cal = reporting(rule);
        for year in [i32::MIN, i32::MAX] {
            let p = cal.period_of(date(year, 12, 31)).unwrap();
            assert_eq!((p.start(), p.end()), (date(year, 1, 1), date(year, 12, 31)));
        }
    }
    assert_eq!(
        growth(1, 1).growth_year_range(i32::MAX).unwrap().1,
        date(i32::MAX, 12, 31)
    );
    assert!(growth(3, 1).growth_year_range(i32::MAX).is_err());
    assert!(growth(3, 1).growth_year_of(date(i32::MIN, 1, 1)).is_err());
    assert_eq!(
        growth(1, 1)
            .growth_ticks(date(i32::MAX, 2, 1), date(i32::MAX, 12, 31))
            .unwrap()
            .next(),
        None
    );
}

#[test]
fn aggregate_guard_accepts_unions_and_refuses_cross_calendar_boundaries() {
    let cal = reporting(PeriodRule::Bimonthly);
    let good = AggregatePeriod::Dates {
        start: date(2024, 1, 1),
        end: date(2024, 8, 31),
    };
    check_aggregate_boundary(CalendarRef::Reporting(&cal), &good).unwrap();
    let bad = AggregatePeriod::Dates {
        start: date(2024, 1, 1),
        end: date(2024, 3, 31),
    };
    let refusal = check_aggregate_boundary(CalendarRef::Reporting(&cal), &bad).unwrap_err();
    assert_eq!(refusal.code().0, 118);
    assert!(!refusal.retryable());
    assert!(refusal.fix_cmd().is_none());
    assert!(refusal.what().contains("ttpt"));
    assert!(refusal.fix_hint().contains("2024-04-30"));
    let bytes = to_bytes(&refusal).unwrap();
    assert_eq!(
        to_bytes(&from_bytes::<Refusal>(&bytes).unwrap()).unwrap(),
        bytes
    );
    let forged = String::from_utf8(bytes)
        .unwrap()
        .replace("nearest enclosing boundaries", "arbitrary boundaries");
    assert!(from_bytes::<Refusal>(forged.as_bytes()).is_err());
    let growth = growth(3, 1);
    let good = AggregatePeriod::Dates {
        start: date(2023, 3, 1),
        end: date(2025, 2, 28),
    };
    check_aggregate_boundary(CalendarRef::Growth(&growth), &good).unwrap();
    assert!(check_aggregate_boundary(CalendarRef::Growth(&growth), &bad).is_err());
    let wrong_kind = AggregatePeriod::Instants(
        TimeInterval::new(
            crate::time::ForestTime::EPOCH,
            crate::time::ForestTime::from_micros(1),
        )
        .unwrap(),
    );
    assert_eq!(
        check_aggregate_boundary(CalendarRef::Reporting(&cal), &wrong_kind)
            .unwrap_err()
            .code()
            .0,
        118
    );
}

#[test]
fn period_admission_requires_source_and_exact_phase() {
    let quarterly = reporting(PeriodRule::Quarterly);
    let p = quarterly.period_of(date(2024, 1, 5)).unwrap();
    assert!(reporting(PeriodRule::Bimonthly).period_range(&p).is_err());
    let other = ReportingCalendar::new(SourceId("ldaf".into()), PeriodRule::Quarterly).unwrap();
    assert!(other.period_range(&p).is_err());
    assert!(ReportingCalendar::new(SourceId(" ".into()), PeriodRule::Annual).is_err());
    assert!(GrowthCalendar::new(boundary(1, 1), RegionId("".into())).is_err());
}

#[test]
fn canonical_calendar_shapes_are_strict_and_round_trip() {
    assert_eq!(
        to_bytes(&boundary(3, 1)).unwrap(),
        br#"{"day":1,"month":3}"#
    );
    assert_eq!(to_bytes(&PeriodRule::Bimonthly).unwrap(), br#""Bimonthly""#);
    let custom = PeriodRule::custom(vec![
        (boundary(1, 1), boundary(7, 1)),
        (boundary(7, 1), boundary(1, 1)),
    ])
    .unwrap();
    assert_eq!(to_bytes(&custom).unwrap(), br#"{"Custom":[[{"day":1,"month":1},{"day":1,"month":7}],[{"day":1,"month":7},{"day":1,"month":1}]]}"#);
    for bytes in [
        br#"{"day":29,"month":2}"#.as_slice(),
        br#"{"day":1,"extra":0,"month":3}"#,
        br#"{"month":3}"#,
    ] {
        assert!(from_bytes::<DayOfYear>(bytes).is_err());
    }
    let cal = reporting(custom);
    assert_eq!(
        from_bytes::<ReportingCalendar>(&to_bytes(&cal).unwrap()).unwrap(),
        cal
    );
    let cal = growth(10, 1);
    assert_eq!(
        from_bytes::<GrowthCalendar>(&to_bytes(&cal).unwrap()).unwrap(),
        cal
    );
    for year in [i32::MIN, -1, 0, 2000, i32::MAX] {
        let d = date(year, 2, 28);
        assert_eq!(from_bytes::<CivilDate>(&to_bytes(&d).unwrap()).unwrap(), d);
    }
}

#[test]
fn phase_tables() {
    let first_days: [(PeriodRule, &[u8]); 4] = [
        (
            PeriodRule::Monthly,
            &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12],
        ),
        (PeriodRule::Bimonthly, &[1, 3, 5, 7, 9, 11]),
        (PeriodRule::Quarterly, &[1, 4, 7, 10]),
        (PeriodRule::Annual, &[1]),
    ];
    for (rule, months) in first_days {
        let calendar = reporting(rule);
        for year in 2024..=2027 {
            let mut day = date(year, 1, 1);
            for &month in months {
                let period = calendar.period_of(day).unwrap();
                assert_eq!(period.start(), date(year, month, 1));
                day = period.end().checked_add_days(1).unwrap();
            }
            assert_eq!(day, date(year + 1, 1, 1));
        }
    }
}

#[test]
fn golden_forms_roundtrip() {
    fn check<T: Canonical + PartialEq + std::fmt::Debug>(value: T, golden: &str) {
        assert_eq!(
            String::from_utf8(to_bytes(&value).unwrap()).unwrap(),
            golden
        );
        assert_eq!(from_bytes::<T>(golden.as_bytes()).unwrap(), value);
    }
    let halves = PeriodRule::custom(vec![
        (boundary(1, 1), boundary(7, 1)),
        (boundary(7, 1), boundary(1, 1)),
    ])
    .unwrap();
    check(
        ZoneRulesRef::new("2026f", "America/Chicago").unwrap(),
        include_str!("../../../tests/golden/calendar/zone_rules_ref.json"),
    );
    check(
        boundary(3, 1),
        include_str!("../../../tests/golden/calendar/day_of_year.json"),
    );
    check(
        PeriodRule::Monthly,
        include_str!("../../../tests/golden/calendar/period_rule_monthly.json"),
    );
    check(
        PeriodRule::Bimonthly,
        include_str!("../../../tests/golden/calendar/period_rule_bimonthly.json"),
    );
    check(
        PeriodRule::Quarterly,
        include_str!("../../../tests/golden/calendar/period_rule_quarterly.json"),
    );
    check(
        PeriodRule::Annual,
        include_str!("../../../tests/golden/calendar/period_rule_annual.json"),
    );
    check(
        halves,
        include_str!("../../../tests/golden/calendar/period_rule_custom.json"),
    );
}
