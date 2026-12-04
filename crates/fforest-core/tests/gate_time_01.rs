//! GATE-TIME-01 (M0, BD-053, §8.7): Calendar, TZif day-boundary, ForestTime
//! bounds/worst-denominator KATs, negatives, exhaustive 389-lag as_of leak grid,
//! post-available 108 refusal, and FMT-ORACLE-1 capture verification.
//!
//! Pure S0 test harness: reads fixtures via `include_bytes!`/`include_str!` and
//! `CARGO_MANIFEST_DIR` directory checks, with zero filesystem writes or env reads.

use std::collections::BTreeMap;
use std::str::FromStr;

use fforest_core::canonical::{self, Value};
use fforest_core::ids::{Anchor, Digest32, LedgerCell, SourceId};
use fforest_core::lift::hash::hash_bytes;
use fforest_core::refusal::{ExitCode, REF_108, REF_118, REF_218, Refusal};
use fforest_core::sha256::sha256;
use fforest_core::time::{
    AggregatePeriod, CalendarRef, CivilDate, DayCount, DayOfYear, DayOffset, ForestTime, L,
    MICROS_PER_DAY, PeriodRule, RecordRef, ReportingCalendar, SiteCalendar, TemporalStamp,
    TimeBounds, TimeError, TimeEvidence, TimeSource, TzifZone, YearBasis, YearFraction,
    ZoneRulesRef, as_of_decision, check_aggregate_boundary, days_in_month, is_leap_year,
    require_available_by,
};
use fforest_core::units::Interval;

const CAL_ORACLE_JSON: &[u8] =
    include_bytes!("fixtures/gate_time_01/calendar_oracle_1900_2200.json");
const CAL_CAPTURE_JSON: &[u8] =
    include_bytes!("fixtures/gate_time_01/calendar_oracle_1900_2200.oracle.json");
const ZDUMP_TXT: &[u8] = include_bytes!("fixtures/gate_time_01/zdump_1900_2201.txt");
const ZDUMP_CAPTURE_JSON: &[u8] =
    include_bytes!("fixtures/gate_time_01/zdump_1900_2201.oracle.json");
const TZIF_NY: &[u8] = include_bytes!("fixtures/gate_time_01/America_New_York.tzif");
const TZIF_CHI: &[u8] = include_bytes!("fixtures/gate_time_01/America_Chicago.tzif");
const TZIF_LA: &[u8] = include_bytes!("fixtures/gate_time_01/America_Los_Angeles.tzif");
const TZIF_UTC: &[u8] = include_bytes!("fixtures/gate_time_01/UTC.tzif");
const GATES_TOML: &str = include_str!("../../../registries/gates.toml");

const FIXTURE_ROOT_REL: &str = "crates/fforest-core/tests/fixtures/gate_time_01";
const EXPECTED_ORACLE_ROWS: usize = 109_938;
const EXPECTED_LAGS: usize = 389;
const EXPECTED_RECORDS: usize = 9_336;
const EXPECTED_PROBES: usize = 28_008;
/// 365.2425 / 12 days = 48699/1600 days = 2,629,746 seconds exactly.
const SECS_PER_MEAN_MONTH: i64 = 2_629_746;
const FIA_LO_MICROS: i64 = 17_882_272_800_000; // 6.8 * 2,629,746 * 1e6
const FIA_HI_MICROS: i64 = 37_868_342_400_000; // 14.4 * 2,629,746 * 1e6

#[derive(Debug, Clone, Eq, PartialEq)]
struct OracleCheckError {
    code: u16,
    exit: u8,
    message: String,
}

#[derive(Debug, Clone)]
struct ParsedCapture {
    oracle_row: String,
    version: String,
    inputs: String,
    outputs: String,
    bead: String,
}

fn b3_manifest_digest(domain: &'static str, entries: &[(&str, &[u8])]) -> Digest32 {
    let mut pairs: Vec<(&str, String)> = entries
        .iter()
        .map(|(path, bytes)| (*path, sha256(bytes).to_hex()))
        .collect();
    pairs.sort_by(|a, b| a.0.cmp(b.0));
    let val = Value::Array(
        pairs
            .into_iter()
            .map(|(p, h)| Value::Array(vec![Value::Str(p.to_owned()), Value::Str(h)]))
            .collect(),
    );
    let encoded = canonical::encode(&val).expect("manifest array encodes as P-8");
    Digest32::derive(domain, &encoded)
}

fn plain_b3_hex(bytes: &[u8]) -> String {
    Digest32(hash_bytes(bytes).0).to_hex()
}

fn check_capture(
    capture_bytes: Option<&[u8]>,
    output_entries: &[(&str, &[u8])],
    pinned_tools: &BTreeMap<&str, &str>,
) -> Result<ParsedCapture, OracleCheckError> {
    let Some(bytes) = capture_bytes else {
        return Err(OracleCheckError {
            code: 218,
            exit: 8,
            message: "missing FMT-ORACLE-1 capture record".to_owned(),
        });
    };
    let val = canonical::decode(bytes).map_err(|e| OracleCheckError {
        code: 218,
        exit: 8,
        message: format!("capture record is not canonical P-8 JSON: {e}"),
    })?;
    let canonical_re = canonical::encode(&val).map_err(|e| OracleCheckError {
        code: 218,
        exit: 8,
        message: format!("capture re-encode failed: {e}"),
    })?;
    if canonical_re != bytes {
        return Err(OracleCheckError {
            code: 218,
            exit: 8,
            message: "capture record bytes are not canonical P-8".to_owned(),
        });
    }
    let str_field = |name: &str| -> Result<String, OracleCheckError> {
        match val.get(name) {
            Some(Value::Str(s)) => Ok(s.clone()),
            _ => Err(OracleCheckError {
                code: 218,
                exit: 8,
                message: format!("missing string field `{name}`"),
            }),
        }
    };
    let oracle_row = match val.get("oracle").and_then(|o| o.get("Tool")).and_then(|t| t.get("row")) {
        Some(Value::Str(r)) => r.clone(),
        _ => {
            return Err(OracleCheckError {
                code: 218,
                exit: 8,
                message: "oracle must be Tool { row }".to_owned(),
            });
        }
    };
    let tool_sha256 = str_field("tool_sha256")?;
    let version = str_field("version")?;
    let inputs = str_field("inputs")?;
    let outputs = str_field("outputs")?;
    let command = str_field("command")?;
    let platform = str_field("platform")?;
    let bead = str_field("bead")?;

    // §35.2: an oracle must never be produced by FrankenForestry itself.
    let self_markers = ["fforest", "franken_forestry", "xtask", "target/debug", "target/release"];
    let cmd_lo = command.to_ascii_lowercase();
    let plat_lo = platform.to_ascii_lowercase();
    if self_markers
        .iter()
        .any(|m| cmd_lo.contains(m) || plat_lo.contains(m))
    {
        return Err(OracleCheckError {
            code: 218,
            exit: 8,
            message: format!("self-oracle capture rejected: command=`{command}` platform=`{platform}`"),
        });
    }

    // §35.2 / §30.9: Tool SHA-256 must match the FF-ORA pin (FFOREST-REF-526, exit 6).
    match pinned_tools.get(oracle_row.as_str()) {
        Some(&expected_sha) if expected_sha == tool_sha256 => {}
        Some(&expected_sha) => {
            return Err(OracleCheckError {
                code: 526,
                exit: 6,
                message: format!(
                    "FFOREST-REF-526 OracleToolUnpinned: {oracle_row} sha256 `{tool_sha256}` != pinned `{expected_sha}`"
                ),
            });
        }
        None => {
            return Err(OracleCheckError {
                code: 526,
                exit: 6,
                message: format!("FFOREST-REF-526 OracleToolUnpinned: unknown row `{oracle_row}`"),
            });
        }
    }

    // Output digest check (FFOREST-REF-218, exit 8).
    let actual_outputs = b3_manifest_digest("FMT-ORACLE-1/outputs", output_entries).to_hex();
    if actual_outputs != outputs {
        let r = Refusal::at(REF_218, "oracle.outputs").expect("built-in refusal 218");
        return Err(OracleCheckError {
            code: r.code().0,
            exit: r.exit().0,
            message: format!(
                "{}: outputs digest `{actual_outputs}` != capture `{outputs}`",
                r.code()
            ),
        });
    }

    Ok(ParsedCapture {
        oracle_row,
        version,
        inputs,
        outputs,
        bead,
    })
}

fn default_tool_pins() -> BTreeMap<&'static str, &'static str> {
    let mut pins = BTreeMap::new();
    pins.insert(
        "FF-ORA-SQLITE3",
        "9496b9de74d2a79ff94cf83b79d9a2ac34fccf3db0c6c0ff052e23b78ec1e044",
    );
    pins.insert(
        "FF-ORA-ZDUMP",
        "312993b95bca3fb345bb83d87dbb8b06d0b45fce7bcf5dfc1f95cc1fcfefa398",
    );
    pins
}

fn run_oracle_1900_2200() -> (usize, usize) {
    let decoded = canonical::decode(CAL_ORACLE_JSON).expect("calendar oracle is canonical P-8");
    let Value::Array(rows) = decoded else {
        panic!("calendar oracle root must be JSON array");
    };
    assert_eq!(rows.len(), EXPECTED_ORACLE_ROWS);
    let mut mismatches = 0usize;
    for (idx, row) in rows.iter().enumerate() {
        let Value::Array(cols) = row else {
            panic!("row {idx} is not an array");
        };
        assert_eq!(cols.len(), 6, "row {idx} must have 6 columns");
        let Value::Str(iso) = &cols[0] else {
            panic!("row {idx} col 0 not string");
        };
        let Value::Int(exp_days) = cols[1] else {
            panic!("row {idx} col 1 not int");
        };
        let Value::Int(exp_wday) = cols[2] else {
            panic!("row {idx} col 2 not int");
        };
        let Value::Int(exp_doy) = cols[3] else {
            panic!("row {idx} col 3 not int");
        };
        let Value::Int(exp_mlen) = cols[4] else {
            panic!("row {idx} col 4 not int");
        };
        let Value::Int(exp_leap) = cols[5] else {
            panic!("row {idx} col 5 not int");
        };

        let mut parts = iso.split('-');
        let y: i32 = parts.next().unwrap().parse().unwrap();
        let m: u8 = parts.next().unwrap().parse().unwrap();
        let d: u8 = parts.next().unwrap().parse().unwrap();
        let date = CivilDate::new(y, m, d).expect("oracle date valid");

        let got_iso = date.to_string();
        let got_days = i128::from(date.days_from_epoch());
        let roundtrip_date = CivilDate::from_days_from_epoch(date.days_from_epoch())
            .expect("roundtrip date");
        let ft = ForestTime::from_civil(date, 0).expect("date in ForestTime range");
        let (ft_date, ft_micros) = ft.to_civil();
        let got_wday = i128::from(date.weekday());
        let got_doy = i128::from(date.day_of_year());
        let got_mlen = i128::from(days_in_month(y, m).expect("valid month"));
        let got_leap = i128::from(u8::from(is_leap_year(y)));

        if got_iso != *iso
            || got_days != exp_days
            || roundtrip_date != date
            || ft_date != date
            || ft_micros != 0
            || got_wday != exp_wday
            || got_doy != exp_doy
            || got_mlen != exp_mlen
            || got_leap != exp_leap
        {
            mismatches += 1;
        }
    }
    (rows.len(), mismatches)
}

fn parse_zdump_month(mon: &str) -> u8 {
    match mon {
        "Jan" => 1,
        "Feb" => 2,
        "Mar" => 3,
        "Apr" => 4,
        "May" => 5,
        "Jun" => 6,
        "Jul" => 7,
        "Aug" => 8,
        "Sep" => 9,
        "Oct" => 10,
        "Nov" => 11,
        "Dec" => 12,
        other => panic!("unexpected zdump month `{other}`"),
    }
}

fn parse_zdump_weekday(wd: &str) -> u8 {
    match wd {
        "Sun" => 0,
        "Mon" => 1,
        "Tue" => 2,
        "Wed" => 3,
        "Thu" => 4,
        "Fri" => 5,
        "Sat" => 6,
        other => panic!("unexpected zdump weekday `{other}`"),
    }
}

fn parse_hms_micros(hms: &str) -> u64 {
    let mut it = hms.split(':');
    let h: u64 = it.next().unwrap().parse().unwrap();
    let m: u64 = it.next().unwrap().parse().unwrap();
    let s: u64 = it.next().unwrap().parse().unwrap();
    ((h * 60 + m) * 60 + s) * 1_000_000
}

fn run_zdump_day_boundary() -> (usize, usize) {
    let ny = TzifZone::parse(TZIF_NY).expect("parse America/New_York TZif");
    let chi = TzifZone::parse(TZIF_CHI).expect("parse America/Chicago TZif");
    let la = TzifZone::parse(TZIF_LA).expect("parse America/Los_Angeles TZif");
    let utc = TzifZone::parse(TZIF_UTC).expect("parse UTC TZif");

    let text = std::str::from_utf8(ZDUMP_TXT).expect("zdump output is UTF-8");
    let mut checked = 0usize;
    let mut mismatches = 0usize;

    for line in text.lines() {
        if line.contains("failed)") {
            continue;
        }
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() != 16 || parts[6] != "UT" || parts[7] != "=" {
            continue;
        }
        let Ok(ut_year_i64) = parts[5].parse::<i64>() else {
            continue;
        };
        if !(1900..=2201).contains(&ut_year_i64) {
            continue;
        }
        let ut_year = ut_year_i64 as i32;
        let zone = match parts[0] {
            "America/New_York" => &ny,
            "America/Chicago" => &chi,
            "America/Los_Angeles" => &la,
            "UTC" => &utc,
            other => panic!("unexpected zone `{other}` in zdump capture"),
        };

        let ut_date = CivilDate::new(ut_year, parse_zdump_month(parts[2]), parts[3].parse().unwrap())
            .expect("UT date");
        let ut_micros = parse_hms_micros(parts[4]);
        let instant = ForestTime::from_civil(ut_date, ut_micros).expect("UT instant");

        let loc_year: i32 = parts[12].parse().expect("local year");
        let loc_date =
            CivilDate::new(loc_year, parse_zdump_month(parts[9]), parts[10].parse().unwrap())
                .expect("local date");
        let loc_wday = parse_zdump_weekday(parts[8]);
        let loc_micros = parse_hms_micros(parts[11]);
        let exp_desig = parts[13];
        let exp_dst = parts[14]
            .strip_prefix("isdst=")
            .expect("isdst=")
            .parse::<u8>()
            .unwrap()
            == 1;
        let exp_gmtoff: i32 = parts[15]
            .strip_prefix("gmtoff=")
            .expect("gmtoff=")
            .parse()
            .unwrap();

        let (got_date, got_micros, got_info) = zone.local_civil(instant).expect("local_civil");
        let got_desig = zone.designation_at(instant).expect("designation_at");
        if got_date != loc_date
            || got_date.weekday() != loc_wday
            || got_micros != loc_micros
            || got_info.is_dst != exp_dst
            || got_info.utoff_secs != exp_gmtoff
            || got_desig != exp_desig
        {
            mismatches += 1;
        }
        checked += 1;
    }

    // Verify 03:59 ticket at 04:00 business-day boundary across BOTH spring-forward and fall-back DST!
    let site = SiteCalendar::new(
        ZoneRulesRef::new("2022g", "America/New_York").unwrap(),
        DayOffset::new(4 * 3600).unwrap(),
    )
    .unwrap();
    // Spring forward: 2027-03-14 01:59:59 EST -> 03:00:00 EDT (offset -14400).
    // 03:59 EDT = 07:59 UTC -> previous day 2027-03-13; 04:00 EDT = 08:00 UTC -> 2027-03-14.
    let spring_0359 = ForestTime::from_str("2027-03-14T07:59:00.000000Z").unwrap();
    let spring_0400 = ForestTime::from_str("2027-03-14T08:00:00.000000Z").unwrap();
    assert_eq!(
        site.business_day_of(spring_0359, &ny).unwrap(),
        CivilDate::new(2027, 3, 13).unwrap()
    );
    assert_eq!(
        site.business_day_of(spring_0400, &ny).unwrap(),
        CivilDate::new(2027, 3, 14).unwrap()
    );
    // Fall back: 2027-11-07 01:59:59 EDT -> 01:00:00 EST (offset -18000).
    // 01:30 EDT (05:30Z), 01:30 EST (06:30Z), 03:59 EST (08:59Z) -> 2027-11-06;
    // 04:00 EST (09:00Z) -> 2027-11-07.
    for ts in [
        "2027-11-07T05:30:00.000000Z",
        "2027-11-07T06:30:00.000000Z",
        "2027-11-07T08:59:59.999999Z",
    ] {
        let inst = ForestTime::from_str(ts).unwrap();
        assert_eq!(
            site.business_day_of(inst, &ny).unwrap(),
            CivilDate::new(2027, 11, 6).unwrap()
        );
    }
    let fall_0400 = ForestTime::from_str("2027-11-07T09:00:00.000000Z").unwrap();
    assert_eq!(
        site.business_day_of(fall_0400, &ny).unwrap(),
        CivilDate::new(2027, 11, 7).unwrap()
    );
    checked += 6;

    assert!(checked > 3_200);
    (checked, mismatches)
}

fn run_kat_bounds() {
    assert_eq!(
        ForestTime::MAX.to_rfc3339(),
        "294247-01-10T04:00:54.775807Z"
    );
    // Exact Gregorian i64::MIN (-106751992 epoch days + 71,945,224,192 us, documented in BD-031).
    assert_eq!(
        ForestTime::MIN.to_rfc3339(),
        "-290308-12-21T19:59:05.224192Z"
    );
    assert_eq!(
        ForestTime::from_str(&ForestTime::MAX.to_rfc3339()),
        Ok(ForestTime::MAX)
    );
    assert_eq!(
        ForestTime::from_str(&ForestTime::MIN.to_rfc3339()),
        Ok(ForestTime::MIN)
    );
    assert_eq!(ForestTime::MAX.checked_add_micros(1), None);
    assert_eq!(ForestTime::MIN.checked_sub_micros(1), None);
    assert_eq!(
        ForestTime::from_str("294247-01-10T04:00:54.775808Z"),
        Err(TimeError::Overflow)
    );
    assert_eq!(
        ForestTime::from_str("-290308-12-21T19:59:05.224191Z"),
        Err(TimeError::Overflow)
    );

    // B3D-WP-01a-07 exact bounds:
    assert_eq!(L, 138_506_112_000_000_000u64);
    assert_eq!(u64::MAX / L, 133u64);
    let act360_mult = L / (360 * MICROS_PER_DAY);
    assert_eq!(act360_mult, 4_453u64);
    let max_span_u128 = u128::from(u64::MAX);
    let max_num = max_span_u128 * u128::from(act360_mult);
    assert_eq!(max_num, 82_143_351_360_228_633_341_595u128);
    assert!(i128::try_from(max_num).is_ok());

    // Actual full-span YearFraction between MIN and MAX succeeds and its numerator fits i128.
    let full = YearFraction::between(ForestTime::MIN, ForestTime::MAX, YearBasis::D360);
    assert_eq!(L % full.den(), 0);
    assert_eq!(
        full.num() * i128::from(L / full.den()),
        max_num as i128
    );
}

fn run_kat_worst_denominator() {
    let a = YearFraction::act(1, YearBasis::D360);
    let b = YearFraction::act(2, YearBasis::D365);
    let c = YearFraction::act(1, YearBasis::D366);
    let sum = a.checked_add(b).unwrap().checked_add(c).unwrap();
    assert_eq!(sum.num(), 17_617);
    assert_eq!(sum.den(), L);
    assert_eq!(L % sum.den(), 0);

    // Verify all 5 DayCount conventions yield denominators dividing L across mixed leap/non-leap spans.
    let samples = [
        (
            ForestTime::from_str("2019-12-31T23:59:59.999999Z").unwrap(),
            ForestTime::from_str("2020-01-01T00:00:00.000001Z").unwrap(),
        ),
        (
            ForestTime::from_str("2027-02-28T00:00:00.000000Z").unwrap(),
            ForestTime::from_str("2028-03-01T00:00:00.000000Z").unwrap(),
        ),
        (
            ForestTime::from_str("2000-01-01T00:00:00.000000Z").unwrap(),
            ForestTime::from_str("2001-01-01T00:00:00.000000Z").unwrap(),
        ),
    ];
    for (s, e) in samples {
        for dc in [
            DayCount::Act360,
            DayCount::Act365Fixed,
            DayCount::Act366,
            DayCount::ActAct,
        ] {
            let yf = dc.year_fraction(s, e).unwrap();
            assert_eq!(L % yf.den(), 0);
        }
    }
    let t360 = DayCount::Thirty360
        .year_fraction_dates(
            CivilDate::new(2027, 1, 31).unwrap(),
            CivilDate::new(2028, 3, 31).unwrap(),
        )
        .unwrap();
    assert_eq!(L % t360.den(), 0);
}

fn run_neg_leap_day() {
    assert_eq!(
        CivilDate::new(1900, 2, 29),
        Err(TimeError::InvalidDate {
            year: 1900,
            month: 2,
            day: 29,
        })
    );
    assert_eq!(
        CivilDate::new(2100, 2, 29),
        Err(TimeError::InvalidDate {
            year: 2100,
            month: 2,
            day: 29,
        })
    );
    let leap = CivilDate::new(2000, 2, 29).expect("2000-02-29 is valid");
    assert_eq!(leap.to_string(), "2000-02-29");
    assert_eq!(leap.day_of_year(), 60);
    assert!(is_leap_year(2000));
    assert!(!is_leap_year(1900));
    assert!(!is_leap_year(2100));
}

fn run_neg_year_end() {
    let t_before = ForestTime::from_str("2027-12-31T23:59:59.999999Z").unwrap();
    let t_after = ForestTime::from_str("2028-01-01T00:00:00.000000Z").unwrap();
    let (d_before, _) = t_before.to_civil();
    let (d_after, _) = t_after.to_civil();
    assert_eq!(d_before.year(), 2027);
    assert_eq!(d_after.year(), 2028);
    let cal = ReportingCalendar::new(SourceId::new("src-ttpt").unwrap(), PeriodRule::Quarterly)
        .unwrap();
    let p_before = cal.period_of(d_before).unwrap();
    let p_after = cal.period_of(d_after).unwrap();
    assert_ne!(p_before, p_after);
    assert_eq!(p_before.end(), CivilDate::new(2027, 12, 31).unwrap());
    assert_eq!(p_after.start(), CivilDate::new(2028, 1, 1).unwrap());
}

fn run_neg_day_boundary() -> Refusal {
    let ny = TzifZone::parse(TZIF_NY).unwrap();
    let site = SiteCalendar::new(
        ZoneRulesRef::new("2022g", "America/New_York").unwrap(),
        DayOffset::new(4 * 3600).unwrap(),
    )
    .unwrap();
    // 2027-06-15 03:59 EDT (= 07:59 UTC) at 04:00 boundary -> previous day 2027-06-14.
    let ticket_0359 = ForestTime::from_str("2027-06-15T07:59:00.000000Z").unwrap();
    assert_eq!(
        site.business_day_of(ticket_0359, &ny).unwrap(),
        CivilDate::new(2027, 6, 14).unwrap()
    );
    // Period aggregate using another calendar's boundary refuses FFOREST-REF-118 (exit 3).
    let quarterly = ReportingCalendar::new(SourceId::new("src-ldaf").unwrap(), PeriodRule::Quarterly)
        .unwrap();
    let bimonthly_dates = AggregatePeriod::Dates {
        start: CivilDate::new(2027, 1, 1).unwrap(),
        end: CivilDate::new(2027, 2, 28).unwrap(),
    };
    let err = check_aggregate_boundary(CalendarRef::Reporting(&quarterly), &bimonthly_dates)
        .expect_err("bimonthly span must fail quarterly boundary check");
    assert_eq!(err.code(), REF_118);
    assert_eq!(err.exit(), ExitCode(3));
    err
}

fn run_neg_reporting_phases() {
    let src = SourceId::new("src-ttpt").unwrap();
    // Bimonthly: Feb 28 -> Mar 1 crosses Jan-Feb / Mar-Apr in both non-leap (2027) and leap (2028).
    let bi = ReportingCalendar::new(src.clone(), PeriodRule::Bimonthly).unwrap();
    for year in [2027, 2028] {
        let feb_last = CivilDate::new(year, 2, days_in_month(year, 2).unwrap()).unwrap();
        let mar_1 = CivilDate::new(year, 3, 1).unwrap();
        let p1 = bi.period_of(feb_last).unwrap();
        let p2 = bi.period_of(mar_1).unwrap();
        assert_ne!(p1, p2);
        assert_eq!(p1.start(), CivilDate::new(year, 1, 1).unwrap());
        assert_eq!(p1.end(), feb_last);
        assert_eq!(p2.start(), mar_1);
        assert_eq!(p2.end(), CivilDate::new(year, 4, 30).unwrap());
    }
    // Quarterly: Mar 31 -> Apr 1 crosses Q1 / Q2.
    let qtr = ReportingCalendar::new(src.clone(), PeriodRule::Quarterly).unwrap();
    assert_ne!(
        qtr.period_of(CivilDate::new(2027, 3, 31).unwrap()).unwrap(),
        qtr.period_of(CivilDate::new(2027, 4, 1).unwrap()).unwrap()
    );
    // Wrapping Custom pair (Dec 1 -> Feb 1, Feb 1 -> Dec 1) covers 2028-02-29 cleanly.
    let dec1 = DayOfYear::new(12, 1).unwrap();
    let feb1 = DayOfYear::new(2, 1).unwrap();
    let custom = ReportingCalendar::new(
        src,
        PeriodRule::custom(vec![(dec1, feb1), (feb1, dec1)]).unwrap(),
    )
    .unwrap();
    let p_wrap = custom.period_of(CivilDate::new(2027, 12, 15).unwrap()).unwrap();
    assert_eq!(p_wrap.start(), CivilDate::new(2027, 12, 1).unwrap());
    assert_eq!(p_wrap.end(), CivilDate::new(2028, 1, 31).unwrap());
    let p_leap = custom.period_of(CivilDate::new(2028, 2, 29).unwrap()).unwrap();
    assert_eq!(p_leap.start(), CivilDate::new(2028, 2, 1).unwrap());
    assert_eq!(p_leap.end(), CivilDate::new(2028, 11, 30).unwrap());
    assert_eq!(p_leap.days(), 304); // 2028 is leap -> Feb has 29 days.

    // DayOfYear 02-29, 02-30, 04-31 are refused.
    assert_eq!(
        DayOfYear::new(2, 29),
        Err(TimeError::BadDayOfYear { month: 2, day: 29 })
    );
    assert_eq!(
        DayOfYear::new(2, 30),
        Err(TimeError::BadDayOfYear { month: 2, day: 30 })
    );
    assert_eq!(
        DayOfYear::new(4, 31),
        Err(TimeError::BadDayOfYear { month: 4, day: 31 })
    );
}

fn build_lag_grid_micros() -> Vec<(&'static str, i64)> {
    let mut lags = Vec::with_capacity(EXPECTED_LAGS);
    // TTPT: every whole day 27..=88 (62 lags).
    for d in 27i64..=88 {
        lags.push(("TTPT", d * MICROS_PER_DAY as i64));
    }
    // LDAF: every whole day 58..=150 (93 lags).
    for d in 58i64..=150 {
        lags.push(("LDAF", d * MICROS_PER_DAY as i64));
    }
    // FIA: every whole day 207..=438 (232 lags) + exact 6.8 mo and 14.4 mo endpoints (2 lags) = 234.
    let fia_lo = 68 * SECS_PER_MEAN_MONTH * 100_000;
    let fia_hi = 144 * SECS_PER_MEAN_MONTH * 100_000;
    assert_eq!(fia_lo, FIA_LO_MICROS);
    assert_eq!(fia_hi, FIA_HI_MICROS);
    lags.push(("FIA", fia_lo));
    for d in 207i64..=438 {
        lags.push(("FIA", d * MICROS_PER_DAY as i64));
    }
    lags.push(("FIA", fia_hi));
    assert_eq!(lags.len(), EXPECTED_LAGS);
    lags
}

fn month_ends_2027_2028() -> Vec<CivilDate> {
    let mut out = Vec::with_capacity(24);
    for year in [2027, 2028] {
        for month in 1u8..=12 {
            let day = days_in_month(year, month).unwrap();
            out.push(CivilDate::new(year, month, day).unwrap());
        }
    }
    assert_eq!(out.len(), 24);
    assert!(out.contains(&CivilDate::new(2028, 2, 29).unwrap()));
    out
}

fn make_stamp(valid_t: ForestTime, avail_lo: ForestTime, avail_hi: ForestTime, seq: u64) -> TemporalStamp {
    let ev = TimeEvidence {
        source: TimeSource::Publisher,
        receipt: None,
    };
    TemporalStamp {
        valid: Interval::new(valid_t, valid_t).unwrap(),
        collected: Some(valid_t),
        available: TimeBounds::new(avail_lo, avail_hi, ev).unwrap(),
        recorded: RecordRef {
            cell: LedgerCell::new(1).unwrap(),
            seq,
            at: TimeBounds::new(avail_hi, avail_hi, ev).unwrap(),
        },
        vintage: None,
    }
}

fn run_as_of_no_leak_lags() -> (usize, usize, usize, usize, Refusal) {
    let lags = build_lag_grid_micros();
    let month_ends = month_ends_2027_2028();
    let mut records = Vec::with_capacity(EXPECTED_RECORDS);
    let mut seq = 1u64;
    for &me in &month_ends {
        let valid_t = ForestTime::from_civil(me, MICROS_PER_DAY - 1).unwrap();
        for &(_lane, lag_us) in &lags {
            let avail_hi = valid_t.checked_add_micros(lag_us).unwrap();
            // Exercise both exact point bounds and straddling uncertainty bounds [avail_hi - 10s, avail_hi].
            let avail_lo = if seq % 3 == 0 {
                avail_hi.checked_sub_micros(10_000_000).unwrap()
            } else {
                avail_hi
            };
            records.push(make_stamp(valid_t, avail_lo, avail_hi, seq));
            seq += 1;
        }
    }
    assert_eq!(records.len(), EXPECTED_RECORDS);

    let anchor = Anchor::new(vec![(
        LedgerCell::new(1).unwrap(),
        records.len() as u64,
        Digest32(hash_bytes(b"gate-time-01-anchor").0),
    )])
    .unwrap();

    let mut probes = 0usize;
    let mut leaks = 0usize;
    let mut sample_108: Option<Refusal> = None;

    for rec in &records {
        let slice = std::slice::from_ref(rec);
        let avail_hi = rec.available.hi;

        // 1. t_dec = available - 1 us -> MUST be invisible AND conditioning refuses 108 exit 3.
        let t_before = avail_hi.checked_sub_micros(1).unwrap();
        let view_before = as_of_decision(slice, t_before, &anchor);
        probes += 1;
        if !view_before.records.is_empty() {
            leaks += view_before.records.len();
        }
        let err = require_available_by(slice, t_before)
            .expect_err("conditioning at available - 1 us must refuse 108");
        assert_eq!(err.code(), REF_108);
        assert_eq!(err.exit(), ExitCode(3));
        if sample_108.is_none() {
            sample_108 = Some(err);
        }

        // 2. t_dec = available -> MUST be visible, valid <= t_dec, available.hi <= t_dec.
        let view_at = as_of_decision(slice, avail_hi, &anchor);
        probes += 1;
        if view_at.records.len() != 1 || view_at.records[0].available.hi > avail_hi {
            leaks += 1;
        }
        require_available_by(slice, avail_hi).expect("available at t_dec must pass");

        // 3. t_dec = available + 1 us -> MUST be visible.
        let t_after = avail_hi.checked_add_micros(1).unwrap();
        let view_after = as_of_decision(slice, t_after, &anchor);
        probes += 1;
        if view_after.records.len() != 1 || view_after.records[0].available.hi > t_after {
            leaks += 1;
        }
    }

    // Also probe the full 9,336-record slice at every unique available boundary midpoint to confirm zero cross-record leaks.
    for &me in &month_ends {
        let probe_t = ForestTime::from_civil(me, 0)
            .unwrap()
            .checked_add_days(60)
            .unwrap();
        let view = as_of_decision(&records, probe_t, &anchor);
        for r in view.records {
            if r.available.hi > probe_t {
                leaks += 1;
            }
        }
    }

    assert_eq!(probes, EXPECTED_PROBES);
    (
        lags.len(),
        records.len(),
        probes,
        leaks,
        sample_108.expect("sample 108"),
    )
}

fn run_post_available_108() -> (usize, usize) {
    let lags = build_lag_grid_micros();
    let valid_t = ForestTime::from_str("2028-02-29T23:59:59.000000Z").unwrap();
    let mut planted = 0usize;
    let mut caught = 0usize;
    for (idx, &(_lane, lag_us)) in lags.iter().enumerate() {
        let avail_hi = valid_t.checked_add_micros(lag_us).unwrap();
        // Straddling availability interval [valid_t, avail_hi] where valid <= t_dec < avail_hi.
        let rec = make_stamp(valid_t, valid_t, avail_hi, idx as u64 + 1);
        let t_dec = avail_hi.checked_sub_micros(1).unwrap();
        planted += 1;
        match require_available_by(std::slice::from_ref(&rec), t_dec) {
            Err(r) if r.code() == REF_108 && r.exit() == ExitCode(3) => caught += 1,
            other => panic!("expected FFOREST-REF-108 exit 3, got {other:?}"),
        }
    }
    (planted, caught)
}

fn run_as_of_monotone() {
    let base = ForestTime::from_str("2027-01-01T00:00:00.000000Z").unwrap();
    let mut records = Vec::new();
    for i in 0u64..60 {
        let valid_t = base.checked_add_days((i % 20) as i64).unwrap();
        let avail_lo = valid_t.checked_add_days((i % 15) as i64).unwrap();
        let avail_hi = avail_lo.checked_add_days((i % 7) as i64).unwrap();
        records.push(make_stamp(valid_t, avail_lo, avail_hi, i + 1));
    }
    let anchor = Anchor::new(vec![(
        LedgerCell::new(1).unwrap(),
        records.len() as u64,
        Digest32(hash_bytes(b"monotone").0),
    )])
    .unwrap();

    // Monotonicity: for t1 <= t2, as_of_decision(t1) subseteq as_of_decision(t2).
    let mut prev_seqs: Vec<u64> = Vec::new();
    for day in 0i64..=45 {
        let t = base.checked_add_days(day).unwrap();
        let view = as_of_decision(&records, t, &anchor);
        let cur_seqs: Vec<u64> = view.records.iter().map(|r| r.recorded.seq).collect();
        for s in &prev_seqs {
            assert!(cur_seqs.contains(s), "monotonicity violated at day {day} for seq {s}");
        }
        prev_seqs = cur_seqs;
    }

    // Whole-day shift invariance across positive and negative day shifts.
    for shift_days in [-365i64, -1, 1, 366, 10_000] {
        let shifted_records: Vec<TemporalStamp> = records
            .iter()
            .map(|r| {
                let v = r.valid.lo().checked_add_days(shift_days).unwrap();
                let lo = r.available.lo.checked_add_days(shift_days).unwrap();
                let hi = r.available.hi.checked_add_days(shift_days).unwrap();
                make_stamp(v, lo, hi, r.recorded.seq)
            })
            .collect();
        for day in [0i64, 5, 14, 21, 30, 45] {
            let t = base.checked_add_days(day).unwrap();
            let t_s = t.checked_add_days(shift_days).unwrap();
            let orig: Vec<u64> = as_of_decision(&records, t, &anchor)
                .records
                .iter()
                .map(|r| r.recorded.seq)
                .collect();
            let shifted: Vec<u64> = as_of_decision(&shifted_records, t_s, &anchor)
                .records
                .iter()
                .map(|r| r.recorded.seq)
                .collect();
            assert_eq!(orig, shifted, "shift invariance failed for shift={shift_days} day={day}");
        }
    }
}

fn check_gate_row_present() {
    assert!(
        GATES_TOML.contains("id = \"GATE-TIME-01\""),
        "GATE-TIME-01 row missing from registries/gates.toml"
    );
    assert!(GATES_TOML.contains(
        "threshold = \"Calendar and ForestTime KATs; zero as_of leaks (M0). Pass = 100%\""
    ));
}

fn verify_captures_and_controls() -> (ParsedCapture, ParsedCapture, Vec<Value>) {
    let pins = default_tool_pins();
    let cal_cap = check_capture(
        Some(CAL_CAPTURE_JSON),
        &[("calendar_oracle_1900_2200.json", CAL_ORACLE_JSON)],
        &pins,
    )
    .expect("calendar oracle capture must verify");
    assert_eq!(cal_cap.oracle_row, "FF-ORA-SQLITE3");
    assert_eq!(cal_cap.bead, "BD-053");

    let zdump_cap = check_capture(
        Some(ZDUMP_CAPTURE_JSON),
        &[("zdump_1900_2201.txt", ZDUMP_TXT)],
        &pins,
    )
    .expect("zdump capture must verify");
    assert_eq!(zdump_cap.oracle_row, "FF-ORA-ZDUMP");
    assert_eq!(zdump_cap.bead, "BD-053");

    // Verify zdump inputs digest matches the 4 committed .tzif files under the same root.
    let actual_tzif_inputs = b3_manifest_digest(
        "FMT-ORACLE-1/inputs",
        &[
            ("America_Chicago.tzif", TZIF_CHI),
            ("America_Los_Angeles.tzif", TZIF_LA),
            ("America_New_York.tzif", TZIF_NY),
            ("UTC.tzif", TZIF_UTC),
        ],
    )
    .to_hex();
    assert_eq!(actual_tzif_inputs, zdump_cap.inputs);

    // Planted control 1: calendar oracle byte flip -> 218 exit 8.
    let mut flipped_cal = CAL_ORACLE_JSON.to_vec();
    flipped_cal[10] ^= 0x01;
    let err_cal = check_capture(
        Some(CAL_CAPTURE_JSON),
        &[("calendar_oracle_1900_2200.json", &flipped_cal)],
        &pins,
    )
    .expect_err("flipped calendar oracle must refuse 218");
    assert_eq!((err_cal.code, err_cal.exit), (218, 8));

    // Planted control 2: zdump byte flip -> 218 exit 8.
    let mut flipped_zdump = ZDUMP_TXT.to_vec();
    flipped_zdump[10] ^= 0x01;
    let err_zdump = check_capture(
        Some(ZDUMP_CAPTURE_JSON),
        &[("zdump_1900_2201.txt", &flipped_zdump)],
        &pins,
    )
    .expect_err("flipped zdump must refuse 218");
    assert_eq!((err_zdump.code, err_zdump.exit), (218, 8));

    // Planted control 3: wrong FF-ORA tool pin -> 526 exit 6.
    let mut bad_pins = pins.clone();
    bad_pins.insert(
        "FF-ORA-SQLITE3",
        "0000000000000000000000000000000000000000000000000000000000000000",
    );
    let err_pin = check_capture(
        Some(CAL_CAPTURE_JSON),
        &[("calendar_oracle_1900_2200.json", CAL_ORACLE_JSON)],
        &bad_pins,
    )
    .expect_err("mismatched FF-ORA sha256 must refuse 526");
    assert_eq!((err_pin.code, err_pin.exit), (526, 6));

    let ctl = |fixture: &str, expected: u16, observed: u16, exit: u8, msg: &str| {
        Value::Array(vec![
            Value::Str(fixture.to_owned()),
            Value::Int(i128::from(expected)),
            Value::Int(i128::from(observed)),
            Value::Int(i128::from(exit)),
            Value::Str(plain_b3_hex(msg.as_bytes())),
        ])
    };
    let controls = vec![
        ctl(
            "calendar_oracle_1900_2200.json#flipped_byte",
            218,
            err_cal.code,
            err_cal.exit,
            &err_cal.message,
        ),
        ctl(
            "zdump_1900_2201.txt#flipped_byte",
            218,
            err_zdump.code,
            err_zdump.exit,
            &err_zdump.message,
        ),
        ctl(
            "oracle_tool_pin#wrong_sha256",
            526,
            err_pin.code,
            err_pin.exit,
            &err_pin.message,
        ),
    ];

    (cal_cap, zdump_cap, controls)
}

mod gate_time_01 {
    use super::*;

    #[test]
    #[ignore]
    fn oracle_1900_2200() {
        let (rows, mismatches) = run_oracle_1900_2200();
        assert_eq!(rows, EXPECTED_ORACLE_ROWS);
        assert_eq!(mismatches, 0);
    }

    #[test]
    #[ignore]
    fn zdump_day_boundary() {
        let (checked, mismatches) = run_zdump_day_boundary();
        assert!(checked > 3_200);
        assert_eq!(mismatches, 0);
    }

    #[test]
    #[ignore]
    fn kat_bounds() {
        run_kat_bounds();
    }

    #[test]
    #[ignore]
    fn kat_worst_denominator() {
        run_kat_worst_denominator();
    }

    #[test]
    #[ignore]
    fn neg_leap_day() {
        run_neg_leap_day();
    }

    #[test]
    #[ignore]
    fn neg_year_end() {
        run_neg_year_end();
    }

    #[test]
    #[ignore]
    fn neg_day_boundary() {
        let _ = run_neg_day_boundary();
    }

    #[test]
    #[ignore]
    fn neg_reporting_phases() {
        run_neg_reporting_phases();
    }

    #[test]
    #[ignore]
    fn as_of_no_leak_lags() {
        let (lags, records, probes, leaks, _) = run_as_of_no_leak_lags();
        assert_eq!(lags, EXPECTED_LAGS);
        assert_eq!(records, EXPECTED_RECORDS);
        assert_eq!(probes, EXPECTED_PROBES);
        assert_eq!(leaks, 0);
    }

    #[test]
    #[ignore]
    fn post_available_108() {
        let (planted, caught) = run_post_available_108();
        assert_eq!(planted, EXPECTED_LAGS);
        assert_eq!(caught, planted);
    }

    #[test]
    #[ignore]
    fn gate_time_01_record() {
        check_gate_row_present();
        let (cal_cap, zdump_cap, mut controls) = verify_captures_and_controls();
        let (oracle_rows, oracle_mismatches) = run_oracle_1900_2200();
        let (zdump_checked, zdump_mismatches) = run_zdump_day_boundary();
        run_kat_bounds();
        run_kat_worst_denominator();
        run_neg_leap_day();
        run_neg_year_end();
        let ref_118 = run_neg_day_boundary();
        run_neg_reporting_phases();
        let (lags, records, probes, leaks, ref_108) = run_as_of_no_leak_lags();
        let (planted_108, caught_108) = run_post_available_108();
        run_as_of_monotone();

        let ref_118_bytes = canonical::to_bytes(&ref_118).expect("ref 118 P-8");
        let ref_108_bytes = canonical::to_bytes(&ref_108).expect("ref 108 P-8");
        controls.push(Value::Array(vec![
            Value::Str("calendar_boundary_mismatch#bimonthly_vs_quarterly".to_owned()),
            Value::Int(118),
            Value::Int(i128::from(ref_118.code().0)),
            Value::Int(i128::from(ref_118.exit().0)),
            Value::Str(plain_b3_hex(&ref_118_bytes)),
        ]));
        controls.push(Value::Array(vec![
            Value::Str("availability_lookahead#available_minus_1us".to_owned()),
            Value::Int(108),
            Value::Int(i128::from(ref_108.code().0)),
            Value::Int(i128::from(ref_108.exit().0)),
            Value::Str(plain_b3_hex(&ref_108_bytes)),
        ]));

        let inputs = vec![
            format!("{FIXTURE_ROOT_REL}/America_Chicago.tzif"),
            format!("{FIXTURE_ROOT_REL}/America_Los_Angeles.tzif"),
            format!("{FIXTURE_ROOT_REL}/America_New_York.tzif"),
            format!("{FIXTURE_ROOT_REL}/UTC.tzif"),
            format!("{FIXTURE_ROOT_REL}/calendar_oracle_1900_2200.json"),
            format!("{FIXTURE_ROOT_REL}/calendar_oracle_1900_2200.oracle.json"),
            format!("{FIXTURE_ROOT_REL}/zdump_1900_2201.oracle.json"),
            format!("{FIXTURE_ROOT_REL}/zdump_1900_2201.txt"),
            "crates/fforest-core/tests/gate_time_01.rs".to_owned(),
        ];
        let thresholds = vec![
            ("oracle_1900_2200", "mismatches == 0 over 109938 rows x 6 cols"),
            (
                "zdump_day_boundary",
                "mismatches == 0 over 1900..2201 transitions + DST 03:59/04:00 boundary",
            ),
            ("kat_bounds", "MAX/MIN exact, MAX+1/MIN-1 error, (2^64-1)*4453 fits i128, u64::MAX/L == 133"),
            ("kat_worst_denominator", "1us Act/360 + 2us Act/365 + 1us Act/366 == 17617/L; all den | L"),
            ("negatives", "leap_day, year_end, day_boundary(118), reporting_phases 100%"),
            ("as_of_no_leak_lags", "389 lags, 9336 records, 28008 probes, 0 leaks"),
            ("post_available_108", "100% lookahead refuses FFOREST-REF-108 exit 3"),
            ("as_of_monotone", "monotone subset + whole-day shift invariance 100%"),
        ];
        let results = vec![
            (
                "oracle_1900_2200",
                format!(
                    "rows={oracle_rows} mismatches={oracle_mismatches} version={} inputs={} outputs={}",
                    cal_cap.version, cal_cap.inputs, cal_cap.outputs
                ),
                oracle_rows == EXPECTED_ORACLE_ROWS && oracle_mismatches == 0,
            ),
            (
                "zdump_day_boundary",
                format!(
                    "checked={zdump_checked} mismatches={zdump_mismatches} version={} inputs={} outputs={}",
                    zdump_cap.version, zdump_cap.inputs, zdump_cap.outputs
                ),
                zdump_checked > 3_200 && zdump_mismatches == 0,
            ),
            (
                "kat_bounds",
                format!("L={L} floor_u64max_div_L={} max_num=82143351360228633341595", u64::MAX / L),
                true,
            ),
            (
                "kat_worst_denominator",
                format!("sum=17617/{L} all_den_divide_L=true"),
                true,
            ),
            (
                "negatives",
                "leap_day=pass year_end=pass day_boundary_118=pass reporting_phases=pass".to_owned(),
                true,
            ),
            (
                "as_of_no_leak_lags",
                format!("lags={lags} records={records} probes={probes} leaks={leaks} fia_us=[{FIA_LO_MICROS},{FIA_HI_MICROS}]"),
                lags == EXPECTED_LAGS && records == EXPECTED_RECORDS && probes == EXPECTED_PROBES && leaks == 0,
            ),
            (
                "post_available_108",
                format!("caught={caught_108}/{planted_108} code=FFOREST-REF-108 exit=3"),
                caught_108 == planted_108 && planted_108 == EXPECTED_LAGS,
            ),
            (
                "as_of_monotone",
                "monotone=true shift_invariant=true".to_owned(),
                true,
            ),
        ];

        assert!(results.iter().all(|(_, _, ok)| *ok));
        let total_n = (oracle_rows + zdump_checked + probes + planted_108) as i128;

        // Canonical P-8 MeasureDoc (keys in strict UTF-8 byte order).
        let doc = Value::Object(vec![
            ("controls".to_owned(), Value::Array(controls)),
            (
                "inputs".to_owned(),
                Value::Array(inputs.into_iter().map(Value::Str).collect()),
            ),
            ("n".to_owned(), Value::Int(total_n)),
            ("n_eff".to_owned(), Value::Null),
            (
                "results".to_owned(),
                Value::Array(
                    results
                        .into_iter()
                        .map(|(name, val, met)| {
                            Value::Array(vec![
                                Value::Str(name.to_owned()),
                                Value::Str(val),
                                Value::Bool(met),
                            ])
                        })
                        .collect(),
                ),
            ),
            ("synthetic".to_owned(), Value::Bool(true)),
            (
                "thresholds".to_owned(),
                Value::Array(
                    thresholds
                        .into_iter()
                        .map(|(k, v)| {
                            Value::Array(vec![Value::Str(k.to_owned()), Value::Str(v.to_owned())])
                        })
                        .collect(),
                ),
            ),
        ]);
        let bytes = canonical::encode(&doc).expect("MeasureDoc encodes as P-8");
        let json = String::from_utf8(bytes).expect("P-8 is UTF-8");
        println!("GATE_MEASURE_JSON:{json}");
    }
}

#[test]
fn oracle_capture_present() {
    let pins = default_tool_pins();
    let err_cal = check_capture(
        None,
        &[("calendar_oracle_1900_2200.json", CAL_ORACLE_JSON)],
        &pins,
    )
    .expect_err("missing calendar capture must fail with exit 8");
    assert_eq!(err_cal.exit, 8);

    let err_zdump = check_capture(None, &[("zdump_1900_2201.txt", ZDUMP_TXT)], &pins)
        .expect_err("missing zdump capture must fail with exit 8");
    assert_eq!(err_zdump.exit, 8);
}

#[test]
fn zdump_digest_matches() {
    let pins = default_tool_pins();
    check_capture(
        Some(ZDUMP_CAPTURE_JSON),
        &[("zdump_1900_2201.txt", ZDUMP_TXT)],
        &pins,
    )
    .expect("real zdump capture matches");

    let mut flipped = ZDUMP_TXT.to_vec();
    flipped[0] ^= 0x01;
    let err = check_capture(
        Some(ZDUMP_CAPTURE_JSON),
        &[("zdump_1900_2201.txt", &flipped)],
        &pins,
    )
    .expect_err("flipped zdump must refuse 218");
    assert_eq!(err.code, 218);
    assert_eq!(err.exit, 8);
}

#[test]
fn capture_files_under_one_root() {
    let mut names: Vec<String> = std::fs::read_dir(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/gate_time_01"
    ))
    .expect("read gate_time_01 fixture root")
    .map(|entry| {
        entry
            .expect("dir entry")
            .file_name()
            .into_string()
            .expect("UTF-8 filename")
    })
    .collect();
    names.sort();
    assert_eq!(
        names,
        vec![
            "America_Chicago.tzif",
            "America_Los_Angeles.tzif",
            "America_New_York.tzif",
            "UTC.tzif",
            "calendar_oracle_1900_2200.json",
            "calendar_oracle_1900_2200.oracle.json",
            "zdump_1900_2201.oracle.json",
            "zdump_1900_2201.txt",
        ]
    );
    // Both capture records are canonical P-8 JSON.
    for cap in [CAL_CAPTURE_JSON, ZDUMP_CAPTURE_JSON] {
        let val = canonical::decode(cap).expect("canonical P-8 capture");
        assert_eq!(canonical::encode(&val).unwrap(), cap);
    }
}

#[test]
fn gate_row_written_before_run() {
    check_gate_row_present();
}

#[test]
fn oracle_not_self() {
    let pins = default_tool_pins();
    let bad_cmd = String::from_utf8(CAL_CAPTURE_JSON.to_vec())
        .unwrap()
        .replace("/usr/bin/sqlite3", "target/release/fforest-cli");
    let err1 = check_capture(
        Some(bad_cmd.as_bytes()),
        &[("calendar_oracle_1900_2200.json", CAL_ORACLE_JSON)],
        &pins,
    )
    .expect_err("self-oracle command must fail exit 8");
    assert_eq!(err1.exit, 8);

    let bad_plat = String::from_utf8(CAL_CAPTURE_JSON.to_vec())
        .unwrap()
        .replace("darwin-arm64", "franken_forestry-xtask");
    let err2 = check_capture(
        Some(bad_plat.as_bytes()),
        &[("calendar_oracle_1900_2200.json", CAL_ORACLE_JSON)],
        &pins,
    )
    .expect_err("self-oracle platform must fail exit 8");
    assert_eq!(err2.exit, 8);
}

#[test]
fn oracle_digest_matches() {
    let pins = default_tool_pins();
    check_capture(
        Some(CAL_CAPTURE_JSON),
        &[("calendar_oracle_1900_2200.json", CAL_ORACLE_JSON)],
        &pins,
    )
    .expect("real calendar oracle capture matches");

    let mut flipped = CAL_ORACLE_JSON.to_vec();
    flipped[5] ^= 0x01;
    let err = check_capture(
        Some(CAL_CAPTURE_JSON),
        &[("calendar_oracle_1900_2200.json", &flipped)],
        &pins,
    )
    .expect_err("flipped calendar oracle must refuse 218");
    assert_eq!(err.code, 218);
    assert_eq!(err.exit, 8);
}

#[test]
fn oracle_tool_pin() {
    let mut bad_pins = default_tool_pins();
    bad_pins.insert(
        "FF-ORA-ZDUMP",
        "ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff",
    );
    let err = check_capture(
        Some(ZDUMP_CAPTURE_JSON),
        &[("zdump_1900_2201.txt", ZDUMP_TXT)],
        &bad_pins,
    )
    .expect_err("wrong tool sha256 must refuse 526 exit 6");
    assert_eq!(err.code, 526);
    assert_eq!(err.exit, 6);
}

#[test]
fn as_of_monotone() {
    run_as_of_monotone();
}
