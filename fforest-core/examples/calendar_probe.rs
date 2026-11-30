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
