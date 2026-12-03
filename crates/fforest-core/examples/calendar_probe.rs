//! Civil reporting/growth calendar API demonstration. One JSON request on stdin.
use fforest_core::canonical::{self, Canonical, Error, Value, obj, require_fields};
use fforest_core::refusal::{REF_110, Refusal};
use fforest_core::time::{
    AggregatePeriod, CalendarRef, CivilDate, GrowthCalendar, ReportingCalendar,
    check_aggregate_boundary,
};
use std::io::{self, Read, Write};

fn field<T: Canonical>(value: &Value, key: &str) -> Result<T, Refusal> {
    T::from_value(
        value
            .get(key)
            .ok_or_else(|| Error::new(0, "missing request field"))?,
    )
    .map_err(Refusal::from)
}
fn request(bytes: &[u8]) -> Result<Value, Refusal> {
    let input = canonical::decode(bytes)?;
    let op: String = field(&input, "op")?;
    match op.as_str() {
        "reporting" => {
            require_fields(&input, &["op", "calendar", "date"])?;
            let calendar: ReportingCalendar = field(&input, "calendar")?;
            let date: CivilDate = field(&input, "date")?;
            let period = calendar
                .period_of(date)
                .map_err(|e| Error::new(0, e.to_string()))?;
            Ok(obj([
                ("period", period.to_value()),
                ("days", period.days().to_value()),
            ]))
        }
        "growth" => {
            require_fields(&input, &["op", "calendar", "from", "to"])?;
            let calendar: GrowthCalendar = field(&input, "calendar")?;
            let ticks: Vec<_> = calendar
                .growth_ticks(field(&input, "from")?, field(&input, "to")?)
                .map_err(|e| Error::new(0, e.to_string()))?
                .take(1025)
                .collect();
            if ticks.len() > 1024 {
                return Err(Refusal::at(REF_110, "calendar_probe.tick_limit").expect("usage row"));
            }
            Ok(obj([("ticks", ticks.to_value())]))
        }
        "boundary" => {
            require_fields(&input, &["op", "calendar", "declared"])?;
            let declared: AggregatePeriod = field(&input, "declared")?;
            let calendar = input.get("calendar").expect("checked request field");
            if calendar.get("Reporting").is_some() {
                require_fields(calendar, &["Reporting"])?;
                let calendar: ReportingCalendar = field(calendar, "Reporting")?;
                check_aggregate_boundary(CalendarRef::Reporting(&calendar), &declared)?;
            } else {
                require_fields(calendar, &["Growth"])?;
                let calendar: GrowthCalendar = field(calendar, "Growth")?;
                check_aggregate_boundary(CalendarRef::Growth(&calendar), &declared)?;
            }
            Ok(obj([("aligned", true.to_value())]))
        }
        _ => Err(Refusal::at(REF_110, "calendar_probe.op").expect("usage row")),
    }
}

fn main() {
    let mut bytes = Vec::new();
    if io::stdin().take(65_537).read_to_end(&mut bytes).is_err() {
        std::process::exit(5);
    }
    if bytes.iter().all(|b| b.is_ascii_whitespace()) {
        std::process::exit(if run_batch() { 0 } else { 8 });
    }
    let result = if bytes.len() > 65_536 {
        Err(Refusal::from(Error::new(0, "probe input exceeds 64 KiB")))
    } else {
        request(&bytes)
    };
    let (value, exit) = match result {
        Ok(value) => (value, 0),
        Err(refusal) => (refusal.to_value(), refusal.exit().0),
    };
    let bytes = canonical::encode(&value).expect("checked probe output");
    if io::stdout()
        .lock()
        .write_all(&bytes)
        .and_then(|_| io::stdout().write_all(b"\n"))
        .is_err()
    {
        std::process::exit(5);
    }
    std::process::exit(i32::from(exit));
}

fn run_batch() -> bool {
    use fforest_core::sha256::sha256;
    let cases: &[(&str, &str, u8, &str)] = &[
        (
            "ttpt_leap",
            r#"{"calendar":{"periods":"Bimonthly","source":"ttpt"},"date":{"day":29,"month":2,"year":2024},"op":"reporting"}"#,
            0,
            r#"{"days":60,"period":{"end":{"day":29,"month":2,"year":2024},"source":"ttpt","start":{"day":1,"month":1,"year":2024}}}"#,
        ),
        (
            "ldaf_century",
            r#"{"calendar":{"periods":"Quarterly","source":"ldaf"},"date":{"day":28,"month":2,"year":1900},"op":"reporting"}"#,
            0,
            r#"{"days":90,"period":{"end":{"day":31,"month":3,"year":1900},"source":"ldaf","start":{"day":1,"month":1,"year":1900}}}"#,
        ),
        (
            "growth_ticks",
            r#"{"calendar":{"region":"fixture-gulf-south","year_boundary":{"day":1,"month":3}},"from":{"day":28,"month":2,"year":2023},"op":"growth","to":{"day":1,"month":3,"year":2025}}"#,
            0,
            r#"{"ticks":[{"day":1,"month":3,"year":2023},{"day":1,"month":3,"year":2024},{"day":1,"month":3,"year":2025}]}"#,
        ),
        (
            "whole_period_union",
            r#"{"calendar":{"Reporting":{"periods":"Bimonthly","source":"ttpt"}},"declared":{"Dates":{"end":{"day":30,"month":4,"year":2024},"start":{"day":1,"month":1,"year":2024}}},"op":"boundary"}"#,
            0,
            r#"{"aligned":true}"#,
        ),
        (
            "foreign_boundary",
            r#"{"calendar":{"Reporting":{"periods":"Quarterly","source":"ldaf"}},"declared":{"Dates":{"end":{"day":29,"month":2,"year":2024},"start":{"day":1,"month":1,"year":2024}}},"op":"boundary"}"#,
            3,
            "FFOREST-REF-118",
        ),
        (
            "partial_growth_year",
            r#"{"calendar":{"Growth":{"region":"fixture-gulf-south","year_boundary":{"day":1,"month":3}}},"declared":{"Dates":{"end":{"day":27,"month":2,"year":2025},"start":{"day":1,"month":3,"year":2024}}},"op":"boundary"}"#,
            3,
            "FFOREST-REF-118",
        ),
        (
            "invalid_leap_boundary",
            r#"{"calendar":{"region":"fixture-gulf-south","year_boundary":{"day":29,"month":2}},"from":{"day":1,"month":1,"year":2023},"op":"growth","to":{"day":1,"month":1,"year":2025}}"#,
            8,
            "FFOREST-REF-218",
        ),
        (
            "bounded_output",
            r#"{"calendar":{"region":"fixture-gulf-south","year_boundary":{"day":1,"month":3}},"from":{"day":1,"month":1,"year":-10000},"op":"growth","to":{"day":1,"month":1,"year":10000}}"#,
            2,
            "FFOREST-REF-110",
        ),
    ];
    let mut all_ok = true;
    for (step, raw, want_exit, want) in cases {
        let (val, exit) = match request(raw.as_bytes()) {
            Ok(v) => (v, 0_u8),
            Err(r) => (r.to_value(), r.exit().0),
        };
        let enc = canonical::encode(&val).expect("encode result");
        let obs = if want.starts_with("FFOREST-REF-") {
            val.get("code")
                .and_then(|v| String::from_value(v).ok())
                .unwrap_or_default()
        } else {
            String::from_utf8_lossy(&enc).into_owned()
        };
        let ok = obs == *want && exit == *want_exit;
        all_ok &= ok;
        let line = canonical::encode(&obj([
            ("bead", Value::str("BD-038")),
            ("exit_code", Value::Int(i128::from(exit))),
            ("expected", Value::str(*want)),
            ("input_sha256", Value::str(sha256(raw.as_bytes()).to_string())),
            ("observed", Value::str(obs)),
            ("step", Value::str(*step)),
            ("verdict", Value::str(if ok { "pass" } else { "fail" })),
        ]))
        .expect("encode ndjson");
        println!("{}", core::str::from_utf8(&line).unwrap());
    }
    all_ok
}
