//! Real public-API checks for BD-031 (`fforest-core::time`): ForestTime, YearFraction,
//! TimeInterval, CivilDate, PeriodId/PeriodKind, and canonical encoding goldens.
//! No filesystem reads or wall-clock calls occur in the time kernels themselves.
#![forbid(unsafe_code)]

use fforest_core::canonical::{self, Canonical, Value, obj};
use fforest_core::sha256::sha256;
use fforest_core::time::{
    CivilDate, ForestTime, L, MICROS_PER_DAY, PeriodId, SubMicroSide, TimeError, TimeInterval,
    YearBasis, YearFraction,
};

const ALL_STEPS: [&str; 15] = [
    "max_kat",
    "max_plus_one_errors",
    "min_kat",
    "mixed_daycount_17617",
    "u32_fit_ms",
    "u32_fit_us",
    "rounding_registration_up",
    "rounding_availability_down",
    "interval_empty_rejected",
    "interval_inverted_rejected",
    "civil_invalid_1900_02_29",
    "civil_valid_2000_02_29",
    "period_month_13_rejected",
    "golden_forest_time",
    "golden_year_fraction",
];

fn run_step(step: &str) -> bool {
    let (input, expected, observed, exit_code): (Vec<u8>, String, String, u8) = match step {
        "max_kat" => (
            ForestTime::MAX.to_canonical_micros().into_bytes(),
            "294247-01-10T04:00:54.775807Z".to_owned(),
            ForestTime::MAX.to_rfc3339(),
            0,
        ),
        "max_plus_one_errors" => {
            let res = ForestTime::MAX.checked_add_micros(1);
            (
                b"ForestTime::MAX + 1us".to_vec(),
                "None".to_owned(),
                format!("{res:?}"),
                0,
            )
        }
        "min_kat" => (
            ForestTime::MIN.to_canonical_micros().into_bytes(),
            "-290308-12-21T19:59:05.224192Z".to_owned(),
            ForestTime::MIN.to_rfc3339(),
            0,
        ),
        "mixed_daycount_17617" => {
            let total = YearFraction::act(1, YearBasis::D360)
                .checked_add(YearFraction::act(2, YearBasis::D365))
                .and_then(|s| s.checked_add(YearFraction::act(1, YearBasis::D366)))
                .expect("exact sum");
            let divides_l = L.is_multiple_of(total.den());
            (
                b"1/360+2/365+1/366 us".to_vec(),
                format!("17617/{L}:divides_L=true"),
                format!("{}/{}:divides_L={divides_l}", total.num(), total.den()),
                0,
            )
        }
        "u32_fit_ms" => {
            let ms_per_day: u64 = 86_400_000;
            let fits = u32::try_from(ms_per_day).is_ok();
            (
                ms_per_day.to_string().into_bytes(),
                "true".to_owned(),
                fits.to_string(),
                0,
            )
        }
        "u32_fit_us" => {
            let fits = u32::try_from(MICROS_PER_DAY).is_ok();
            (
                MICROS_PER_DAY.to_string().into_bytes(),
                "false".to_owned(),
                fits.to_string(),
                0,
            )
        }
        "rounding_registration_up" => {
            let pos = ForestTime::from_nanos_rounded(1_001, SubMicroSide::Registration)
                .map(ForestTime::as_micros);
            let neg = ForestTime::from_nanos_rounded(-1_001, SubMicroSide::Registration)
                .map(ForestTime::as_micros);
            let wit = ForestTime::from_nanos_rounded(1_001, SubMicroSide::Witness)
                .map(ForestTime::as_micros);
            (
                b"1001ns,-1001ns Registration/Witness".to_vec(),
                "Some(2),Some(-1),Some(2)".to_owned(),
                format!("{pos:?},{neg:?},{wit:?}"),
                0,
            )
        }
        "rounding_availability_down" => {
            let pos = ForestTime::from_nanos_rounded(1_999, SubMicroSide::Availability)
                .map(ForestTime::as_micros);
            let neg = ForestTime::from_nanos_rounded(-1_001, SubMicroSide::Availability)
                .map(ForestTime::as_micros);
            let vs = ForestTime::from_nanos_rounded(1_999, SubMicroSide::ValidStart)
                .map(ForestTime::as_micros);
            (
                b"1999ns,-1001ns Availability/ValidStart".to_vec(),
                "Some(1),Some(-2),Some(1)".to_owned(),
                format!("{pos:?},{neg:?},{vs:?}"),
                0,
            )
        }
        "interval_empty_rejected" => {
            let t = ForestTime::from_micros(42);
            let err = TimeInterval::new(t, t).err();
            (
                b"[42, 42)".to_vec(),
                format!("{:?}", Some(TimeError::EmptyInterval)),
                format!("{err:?}"),
                0,
            )
        }
        "interval_inverted_rejected" => {
            let err = TimeInterval::new(ForestTime::from_micros(50), ForestTime::from_micros(42))
                .err();
            (
                b"[50, 42)".to_vec(),
                format!("{:?}", Some(TimeError::InvertedInterval)),
                format!("{err:?}"),
                0,
            )
        }
        "civil_invalid_1900_02_29" => {
            let err = CivilDate::new(1900, 2, 29).err();
            (
                b"1900-02-29".to_vec(),
                format!(
                    "{:?}",
                    Some(TimeError::InvalidDate {
                        year: 1900,
                        month: 2,
                        day: 29,
                    })
                ),
                format!("{err:?}"),
                0,
            )
        }
        "civil_valid_2000_02_29" => {
            let d = CivilDate::new(2000, 2, 29).ok();
            let ok = d.map(|c| (c.year(), c.month(), c.day()));
            (
                b"2000-02-29".to_vec(),
                "Some((2000, 2, 29))".to_owned(),
                format!("{ok:?}"),
                0,
            )
        }
        "period_month_13_rejected" => {
            let err = PeriodId::month(2026, 13).err();
            (
                b"2026-M13".to_vec(),
                format!("{:?}", Some(TimeError::InvalidPeriod)),
                format!("{err:?}"),
                0,
            )
        }
        "golden_forest_time" => {
            let golden = include_str!("../tests/golden/time/forest_time.txt");
            let times = [
                ForestTime::MIN,
                ForestTime::from_micros(-1),
                ForestTime::EPOCH,
                ForestTime::from_micros(1),
                ForestTime::MAX,
            ];
            let encoded: String = times
                .iter()
                .map(|t| format!("{}\n", t.to_canonical_micros()))
                .collect();
            let rt_ok = encoded
                .lines()
                .zip(times)
                .all(|(line, t)| ForestTime::from_canonical_micros(line) == Ok(t));
            (
                golden.as_bytes().to_vec(),
                "match=true,roundtrip=true".to_owned(),
                format!("match={},roundtrip={rt_ok}", encoded == golden),
                0,
            )
        }
        "golden_year_fraction" => {
            let golden = include_str!("../tests/golden/time/year_fraction.txt");
            let fracs = [
                YearFraction::ZERO,
                YearFraction::new_checked(17_617, L).expect("17617/L"),
                YearFraction::act(-1, YearBasis::D360),
            ];
            let encoded: String = fracs.iter().map(|f| format!("{f}\n")).collect();
            let rt_ok = encoded
                .lines()
                .zip(fracs)
                .all(|(line, f)| line.parse::<YearFraction>() == Ok(f));
            (
                golden.as_bytes().to_vec(),
                "match=true,roundtrip=true".to_owned(),
                format!("match={},roundtrip={rt_ok}", encoded == golden),
                0,
            )
        }
        other => {
            eprintln!("unknown BD-031 time_probe step: {other}");
            std::process::exit(2);
        }
    };
    let pass = expected == observed;
    let bound = canonical::encode(&obj([
        ("step", Value::str(step)),
        ("fixture", canonical::hex_bytes(&input)),
    ]))
    .expect("canonical encode");
    let line = obj([
        ("ts", ForestTime::EPOCH.to_value()),
        ("bead", Value::str("BD-031")),
        ("step", Value::str(step)),
        ("input_sha256", sha256(&bound).to_value()),
        ("expected", Value::str(expected)),
        ("observed", Value::str(observed)),
        ("verdict", Value::str(if pass { "pass" } else { "fail" })),
        ("exit_code", exit_code.to_value()),
    ]);
    println!(
        "{}",
        String::from_utf8(canonical::encode(&line).expect("encode line")).expect("utf8")
    );
    pass
}

fn main() {
    use std::io::Read;
    let mut input = String::new();
    std::io::stdin()
        .read_to_string(&mut input)
        .expect("read step request from stdin");
    let trimmed = input.trim();
    let steps: Vec<&str> = if trimmed.is_empty() || trimmed == "all" || trimmed == "--all" {
        ALL_STEPS.to_vec()
    } else {
        trimmed.lines().map(str::trim).filter(|s| !s.is_empty()).collect()
    };
    let mut all_ok = true;
    for step in steps {
        if !run_step(step) {
            all_ok = false;
        }
    }
    if !all_ok {
        std::process::exit(8);
    }
}
