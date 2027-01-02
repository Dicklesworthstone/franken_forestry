use super::*;
use crate::assurance::{OracleCaptureRecord, oracle_outputs_digest};
use crate::canonical::{from_bytes, to_bytes};
use crate::ids::SourceId;
use crate::refusal::Refusal;
use crate::sha256::sha256;
use crate::time::{AggregatePeriod, CalendarRef, DayOffset, PeriodRule, check_aggregate_boundary};
use std::str::FromStr;

const RELEASE: &str = "2026f";
const CHICAGO: &[u8] =
    include_bytes!("../../../../tests/fixtures/calendar/tzdata/2026f/America/Chicago.tzif");
const UTC: &[u8] = include_bytes!("../../../../tests/fixtures/calendar/tzdata/2026f/UTC.tzif");
const CAPTURE: &[u8] =
    include_bytes!("../../../../tests/fixtures/calendar/tzdata/2026f/capture.oracle.json");

fn rules(zone: &str) -> ZoneRules {
    let bytes = if zone == "UTC" { UTC } else { CHICAGO };
    ZoneRules::from_tzif(ZoneRulesRef::new(RELEASE, zone).unwrap(), bytes).unwrap()
}
fn chicago() -> ZoneRules {
    rules("America/Chicago")
}
fn site(rules: &ZoneRules, boundary: u32) -> SiteCalendar {
    SiteCalendar::new(rules.rules_ref().clone(), DayOffset::new(boundary).unwrap()).unwrap()
}
fn at(text: &str) -> ForestTime {
    ForestTime::from_str(text).unwrap()
}
fn date(year: i32, month: u8, day: u8) -> CivilDate {
    CivilDate::new(year, month, day).unwrap()
}
fn range(start: &str, end: &str) -> TimeInterval {
    TimeInterval::new(at(start), at(end)).unwrap()
}
fn instants(start: &str, end: &str) -> AggregatePeriod {
    AggregatePeriod::Instants(range(start, end))
}
fn ttpt() -> ReportingCalendar {
    ReportingCalendar::new(SourceId("ttpt".into()), PeriodRule::Bimonthly).unwrap()
}
/// The refusal of `declared`, after a round trip through its canonical bytes.
fn refusal(calendar: CalendarRef<'_>, declared: &AggregatePeriod) -> Refusal {
    let refusal = check_aggregate_boundary(calendar, declared).unwrap_err();
    assert_eq!((refusal.code().0, refusal.exit().0), (118, 3));
    assert!(!refusal.retryable() && refusal.fix_cmd().is_none());
    assert!(!refusal.fix_hint().is_empty());
    let bytes = to_bytes(&refusal).unwrap();
    assert_eq!(
        to_bytes(&from_bytes::<Refusal>(&bytes).unwrap()).unwrap(),
        bytes
    );
    refusal
}

#[test]
fn tzif_loads_pinned_release() {
    let capture = OracleCaptureRecord::from_p8(CAPTURE).unwrap();
    assert!(capture.has_valid_tool_sha_shape());
    assert_eq!(capture.version, format!("zic (tzcode) {RELEASE}"));
    let files = [("America/Chicago.tzif", CHICAGO), ("UTC.tzif", UTC)];
    let digests = files.map(|(name, bytes)| (name, sha256(bytes)));
    assert_eq!(oracle_outputs_digest(&digests).unwrap(), capture.outputs);

    let rules = chicago();
    assert_eq!(rules.rules_ref().tzdata_release, RELEASE);
    for (text, offset) in [
        ("2026-01-15T12:00:00.000000Z", -21_600),
        ("2026-07-15T12:00:00.000000Z", -18_000),
    ] {
        assert_eq!(rules.zone().info_at(at(text)).unwrap().utoff_secs, offset);
    }

    // Another zone, or the same zone from another release, is refused by name.
    let calendar = site(&rules, 0);
    let older = ZoneRules::from_tzif(
        ZoneRulesRef::new("2025b", "America/Chicago").unwrap(),
        CHICAGO,
    )
    .unwrap();
    for other in [self::rules("UTC"), older] {
        assert_eq!(
            calendar.site_day(&other, ForestTime::EPOCH),
            Err(TimeError::ZoneRulesMismatch)
        );
        assert_eq!(
            calendar.day_interval(&other, date(2026, 1, 1)),
            Err(TimeError::ZoneRulesMismatch)
        );
    }
}

#[test]
fn day_boundary_0359_previous_day() {
    let (rules, utc) = (chicago(), rules("UTC"));
    let days = |rules: &ZoneRules, texts: [&str; 3]| {
        texts.map(|t| site(rules, 14_400).site_day(rules, at(t)).unwrap())
    };
    let expected = [date(2026, 7, 14), date(2026, 7, 14), date(2026, 7, 15)];
    // 03:59, 03:59:59.999999 and 04:00 local time.
    assert_eq!(
        days(
            &rules,
            [
                "2026-07-15T08:59:00.000000Z",
                "2026-07-15T08:59:59.999999Z",
                "2026-07-15T09:00:00.000000Z",
            ]
        ),
        expected
    );
    assert_eq!(
        days(
            &utc,
            [
                "2026-07-15T03:59:00.000000Z",
                "2026-07-15T03:59:59.999999Z",
                "2026-07-15T04:00:00.000000Z",
            ]
        ),
        expected
    );
}

#[test]
fn day_interval_on_dst_days() {
    let rules = chicago();
    for (boundary, day, expected) in [
        (
            14_400,
            date(2026, 3, 7),
            range("2026-03-07T10:00:00.000000Z", "2026-03-08T09:00:00.000000Z"),
        ),
        (
            14_400,
            date(2026, 10, 31),
            range("2026-10-31T09:00:00.000000Z", "2026-11-01T10:00:00.000000Z"),
        ),
        (
            0,
            date(2026, 3, 8),
            range("2026-03-08T06:00:00.000000Z", "2026-03-09T05:00:00.000000Z"),
        ),
        // 02:30 does not exist on 8 March: that day starts when the clocks jump.
        (
            9_000,
            date(2026, 3, 8),
            range("2026-03-08T08:00:00.000000Z", "2026-03-09T07:30:00.000000Z"),
        ),
    ] {
        let got = site(&rules, boundary).day_interval(&rules, day).unwrap();
        assert_eq!(got, expected, "{day} at {boundary}");
    }
    let hours = |day| {
        let day = site(&rules, 14_400).day_interval(&rules, day).unwrap();
        day.duration_micros().unwrap() / 3_600_000_000
    };
    assert_eq!(
        [date(2026, 3, 7), date(2026, 3, 8), date(2026, 10, 31)].map(hours),
        [23, 24, 25]
    );
}

#[test]
fn site_days_follow_one_another() {
    let rules = chicago();
    // 01:30 falls in the repeated hour and 02:30 in the skipped one.
    for boundary in [0, 5_400, 9_000, 14_400, 86_399] {
        let calendar = site(&rules, boundary);
        for year in [2026, 2100] {
            let mut previous: Option<TimeInterval> = None;
            let mut day = date(year, 1, 1);
            while day.year() == year {
                let span = calendar.day_interval(&rules, day).unwrap();
                assert!(previous.is_none_or(|p| p.end() == span.start()), "{day}");
                let last = ForestTime::from_micros(span.end().as_micros() - 1);
                for t in [span.start(), last] {
                    assert_eq!(calendar.site_day(&rules, t), Ok(day), "{t} at {boundary}");
                }
                previous = Some(span);
                day = day.checked_add_days(1).unwrap();
            }
        }
    }
    // The day that began at the first 01:30 keeps the second 01:15.
    let calendar = site(&rules, 5_400);
    for (text, day) in [
        ("2026-11-01T06:15:00.000000Z", date(2026, 10, 31)),
        ("2026-11-01T06:30:00.000000Z", date(2026, 11, 1)),
        ("2026-11-01T07:15:00.000000Z", date(2026, 11, 1)),
    ] {
        assert_eq!(calendar.site_day(&rules, at(text)), Ok(day), "{text}");
    }
}

#[test]
fn site_day_is_monotone_and_shifts_with_its_boundary() {
    let rules = chicago();
    let midnight = site(&rules, 0);
    let (lo, hi) = (
        at("1900-01-01T00:00:00.000000Z").as_micros(),
        at("2200-01-01T00:00:00.000000Z").as_micros(),
    );
    let mut state = 0x5EED_0038u64;
    let mut next = || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state
    };
    let mut shifted = 0;
    for _ in 0..10_000 {
        let boundary = (next() % 86_400) as u32;
        let calendar = site(&rules, boundary);
        let t = ForestTime::from_micros(lo + (next() % (hi - lo) as u64) as i64);
        let later = t
            .checked_add_micros((next() % 200_000_000_000) as i64)
            .unwrap();
        let day = calendar.site_day(&rules, t).unwrap();
        assert!(
            day <= calendar.site_day(&rules, later).unwrap(),
            "{t} {later}"
        );

        let earlier = t
            .checked_sub_micros(i64::from(boundary) * 1_000_000)
            .unwrap();
        let offset = |t| rules.zone().info_at(t).unwrap().utoff_secs;
        if offset(t) == offset(earlier) {
            shifted += 1;
            assert_eq!(
                midnight.site_day(&rules, earlier),
                Ok(day),
                "{t} {boundary}"
            );
        }
    }
    assert!(shifted > 9_000, "{shifted}");
}

#[test]
fn g_time_1_raises_118_for_site_days() {
    let rules = chicago();
    let calendar = site(&rules, 14_400);
    let at_site = CalendarRef::Site(&calendar, &rules);
    // July from 04:00 to 04:00 local time, then the same month between UTC midnights.
    let good = instants("2026-07-01T09:00:00.000000Z", "2026-08-01T09:00:00.000000Z");
    check_aggregate_boundary(at_site, &good).unwrap();
    let bad = instants("2026-07-01T00:00:00.000000Z", "2026-08-01T00:00:00.000000Z");
    let refused = refusal(at_site, &bad);
    assert!(refused.what().contains("America/Chicago"));
    assert!(
        refused
            .fix_hint()
            .contains("[2026-06-30T09:00:00.000000Z, 2026-08-01T09:00:00.000000Z)")
    );

    // Civil dates are site days already; only an inverted range is wrong.
    let dates = |start, end| AggregatePeriod::Dates { start, end };
    let (first, last) = (date(2026, 7, 1), date(2026, 7, 9));
    check_aggregate_boundary(at_site, &dates(first, last)).unwrap();
    refusal(at_site, &dates(last, first));

    // Rules of another zone cannot vouch for this site, even for an aligned aggregate.
    let utc = self::rules("UTC");
    let refused = refusal(CalendarRef::Site(&calendar, &utc), &good);
    assert!(refused.what().contains("rules of UTC (tzdata 2026f)"));

    // A day that ends after the last representable instant has no boundary to round to.
    let edge = AggregatePeriod::Instants(
        TimeInterval::new(
            ForestTime::from_micros(i64::MAX - 1),
            ForestTime::from_micros(i64::MAX),
        )
        .unwrap(),
    );
    assert!(refusal(at_site, &edge).what().contains("cannot resolve"));
}

#[test]
fn reporting_at_site_instants() {
    let rules = chicago();
    let (calendar, source) = (site(&rules, 14_400), ttpt());
    let at_site = CalendarRef::ReportingAtSite(&source, &calendar, &rules);
    for (start, end) in [
        ("2026-07-01T09:00:00.000000Z", "2026-09-01T09:00:00.000000Z"),
        // January to April crosses a clock change.
        ("2026-01-01T10:00:00.000000Z", "2026-05-01T09:00:00.000000Z"),
    ] {
        check_aggregate_boundary(at_site, &instants(start, end)).unwrap();
    }
    let refused = refusal(
        at_site,
        &instants("2026-07-01T00:00:00.000000Z", "2026-09-01T00:00:00.000000Z"),
    );
    assert!(refused.what().contains("ttpt"));
    assert!(
        refused
            .fix_hint()
            .contains("[2026-05-01T09:00:00.000000Z, 2026-09-01T09:00:00.000000Z)")
    );
    // Whole site days that are not whole periods.
    refusal(
        at_site,
        &instants("2026-07-01T09:00:00.000000Z", "2026-08-01T09:00:00.000000Z"),
    );
    let dates = |start, end| AggregatePeriod::Dates { start, end };
    check_aggregate_boundary(at_site, &dates(date(2026, 7, 1), date(2026, 8, 31))).unwrap();
    refusal(at_site, &dates(date(2026, 6, 1), date(2026, 7, 31)));
}

#[test]
fn recorded_bounds_must_fit_the_aggregate() {
    let zone = ZoneRulesRef::new(RELEASE, "America/Chicago").unwrap();
    let month = range("2026-07-01T00:00:00.000000Z", "2026-08-01T00:00:00.000000Z");
    let teaches = |bounds: SiteBounds| {
        let bytes = to_bytes(&bounds).unwrap();
        assert_eq!(from_bytes::<SiteBounds>(&bytes).unwrap(), bounds);
        bounds.teaching("site days", &zone, month).is_some()
    };
    let wider = range("2026-06-30T09:00:00.000000Z", "2026-08-01T09:00:00.000000Z");
    assert!(teaches(SiteBounds::Enclosing(wider)));
    assert!(teaches(SiteBounds::Unresolved));
    assert!(teaches(SiteBounds::OtherRules(
        ZoneRulesRef::new("2025b", "America/Chicago").unwrap()
    )));
    // Aligned, narrower and matching-rules answers prove no mismatch.
    assert!(!teaches(SiteBounds::Enclosing(month)));
    assert!(!teaches(SiteBounds::Enclosing(range(
        "2026-07-01T09:00:00.000000Z",
        "2026-08-01T09:00:00.000000Z"
    ))));
    assert!(!teaches(SiteBounds::OtherRules(zone.clone())));
}
