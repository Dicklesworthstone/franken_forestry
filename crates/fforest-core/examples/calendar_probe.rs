//! BD-038 calendar probe: runs its ten steps and prints one JSON line each. Exit 0 when every step
//! passes, 8 when one fails.
use fforest_core::assurance::OracleCaptureRecord;
use fforest_core::canonical::{self, Value, obj};
use fforest_core::ids::{RegionId, SourceId};
use fforest_core::sha256::sha256;
use fforest_core::time::{
    AggregatePeriod, CalendarRef, CivilDate, DayOfYear, DayOffset, ForestTime, GrowthCalendar,
    PeriodRule, ReportingCalendar, SiteCalendar, TimeInterval, ZoneRules, ZoneRulesRef,
    check_aggregate_boundary,
};

const RELEASE: &str = "2026f";
const CHICAGO: &[u8] =
    include_bytes!("../tests/fixtures/calendar/tzdata/2026f/America/Chicago.tzif");
const CAPTURE: &[u8] =
    include_bytes!("../tests/fixtures/calendar/tzdata/2026f/capture.oracle.json");
const CUSTOM: &[u8] = include_bytes!("../tests/golden/calendar/period_rule_custom.json");

type Outcome = Result<(String, u8), Box<dyn std::error::Error>>;
/// Step name, the input whose digest is reported, the expected text and exit, and the run.
type Step = (
    &'static str,
    &'static [u8],
    &'static str,
    u8,
    fn() -> Outcome,
);

const STEPS: [Step; 10] = [
    ("tzdata_release_named", CAPTURE, RELEASE, 0, || {
        let capture = OracleCaptureRecord::from_p8(CAPTURE)?;
        let release = capture.version.rsplit(' ').next().unwrap_or_default();
        Ok((release.to_owned(), 0))
    }),
    (
        "posix_footer_2100",
        CHICAGO,
        "-21600 -18000 -18000 -21600",
        0,
        || {
            let rules = chicago()?;
            let mut offsets = Vec::new();
            for text in [
                "2100-03-14T07:59:59.000000Z",
                "2100-03-14T08:00:00.000000Z",
                "2100-11-07T06:59:59.000000Z",
                "2100-11-07T07:00:00.000000Z",
            ] {
                let info = rules.zone().info_at(text.parse()?)?;
                offsets.push(info.utoff_secs.to_string());
            }
            Ok((offsets.join(" "), 0))
        },
    ),
    (
        "ticket_0359_previous_day",
        CHICAGO,
        "2026-07-14 2026-07-15",
        0,
        || {
            let rules = chicago()?;
            let site = site(&rules)?;
            // 03:59 and 04:00 local time at a site whose day starts at 04:00.
            let late = site.site_day(&rules, "2026-07-15T08:59:00.000000Z".parse()?)?;
            let early = site.site_day(&rules, "2026-07-15T09:00:00.000000Z".parse()?)?;
            Ok((format!("{late} {early}"), 0))
        },
    ),
    (
        "ttpt_jul_aug",
        b"ttpt Bimonthly 2026-07-01 2026-08-31",
        "2026-07-01..2026-08-31 2026-07-01..2026-08-31",
        0,
        || periods("ttpt", PeriodRule::Bimonthly, [(2026, 7, 1), (2026, 8, 31)]),
    ),
    (
        "ldaf_q1",
        b"ldaf Quarterly 2026-01-01 2026-03-31",
        "2026-01-01..2026-03-31 2026-01-01..2026-03-31",
        0,
        || periods("ldaf", PeriodRule::Quarterly, [(2026, 1, 1), (2026, 3, 31)]),
    ),
    (
        "custom_wrap_tiles",
        b"custom [11-01, 02-01) [02-01, 11-01) 2026-12-15 2027-02-01",
        "2026-11-01..2027-01-31 2027-02-01..2027-10-31",
        0,
        || {
            let (nov, feb) = (DayOfYear::new(11, 1)?, DayOfYear::new(2, 1)?);
            let rule = PeriodRule::custom(vec![(nov, feb), (feb, nov)])?;
            periods("custom", rule, [(2026, 12, 15), (2027, 2, 1)])
        },
    ),
    (
        "day_of_year_0229_refused",
        b"02-29",
        "calendar boundary 02-29 must exist in every year",
        0,
        || {
            Ok(match DayOfYear::new(2, 29) {
                Ok(_) => ("accepted".to_owned(), 0),
                Err(error) => (error.to_string(), 0),
            })
        },
    ),
    (
        "growth_leap_year_366",
        b"growth 03-01 2023",
        "2023-03-01..2024-02-29 366",
        0,
        || {
            let region = RegionId("fixture-gulf-south".to_owned());
            let calendar = GrowthCalendar::new(DayOfYear::new(3, 1)?, region)?;
            let (first, last) = calendar.growth_year_range(2023)?;
            let days = last.days_from_epoch() - first.days_from_epoch() + 1;
            Ok((format!("{first}..{last} {days}"), 0))
        },
    ),
    (
        "boundary_mismatch_118",
        CHICAGO,
        "FFOREST-REF-118 fix_cmd null",
        3,
        || {
            let rules = chicago()?;
            let site = site(&rules)?;
            // July between UTC midnights, at a site whose days start at 04:00 local time.
            let july = TimeInterval::new(
                "2026-07-01T00:00:00.000000Z".parse::<ForestTime>()?,
                "2026-08-01T00:00:00.000000Z".parse::<ForestTime>()?,
            )?;
            let calendar = CalendarRef::Site(&site, &rules);
            Ok(
                match check_aggregate_boundary(calendar, &AggregatePeriod::Instants(july)) {
                    Ok(()) => ("accepted".to_owned(), 0),
                    Err(refusal) => {
                        let fix = refusal.fix_cmd().map_or("null", |_| "given");
                        (
                            format!("{} fix_cmd {fix}", refusal.code()),
                            refusal.exit().0,
                        )
                    }
                },
            )
        },
    ),
    (
        "golden_period_rule_custom",
        CUSTOM,
        r#"{"Custom":[[{"day":1,"month":1},{"day":1,"month":7}],[{"day":1,"month":7},{"day":1,"month":1}]]}"#,
        0,
        || {
            let rule = canonical::from_bytes::<PeriodRule>(CUSTOM)?;
            Ok((String::from_utf8(canonical::to_bytes(&rule)?)?, 0))
        },
    ),
];

fn chicago() -> Result<ZoneRules, Box<dyn std::error::Error>> {
    let named = ZoneRulesRef::new(RELEASE, "America/Chicago")?;
    Ok(ZoneRules::from_tzif(named, CHICAGO)?)
}

fn site(rules: &ZoneRules) -> Result<SiteCalendar, Box<dyn std::error::Error>> {
    let boundary = DayOffset::new(14_400)?;
    Ok(SiteCalendar::new(rules.rules_ref().clone(), boundary)?)
}

fn periods(source: &str, rule: PeriodRule, dates: [(i32, u8, u8); 2]) -> Outcome {
    let calendar = ReportingCalendar::new(SourceId(source.to_owned()), rule)?;
    let mut ranges = Vec::new();
    for (year, month, day) in dates {
        let period = calendar.period_of(CivilDate::new(year, month, day)?)?;
        ranges.push(format!("{}..{}", period.start(), period.end()));
    }
    Ok((ranges.join(" "), 0))
}

fn main() {
    let mut failed = false;
    for (step, input, expected, expected_exit, run) in STEPS {
        let (observed, exit) = run().unwrap_or_else(|error| (format!("error: {error}"), 8));
        let pass = observed == expected && exit == expected_exit;
        failed |= !pass;
        let line = canonical::encode(&obj([
            ("bead", Value::str("BD-038")),
            ("exit_code", Value::Int(i128::from(exit))),
            ("expected", Value::str(expected)),
            ("input_sha256", Value::str(sha256(input).to_string())),
            ("observed", Value::str(observed)),
            ("step", Value::str(step)),
            ("verdict", Value::str(if pass { "pass" } else { "fail" })),
        ]))
        .expect("encode one probe line");
        println!(
            "{}",
            String::from_utf8(line).expect("canonical JSON is UTF-8")
        );
    }
    std::process::exit(if failed { 8 } else { 0 });
}
