//! Typed G-TIME-1 context. Calendar teaching text is reconstructed from
//! validated canonical data, never accepted as caller-supplied prose.
use super::{Locator, REF_118, RefusalCode, RefusalError, invalid};
use crate::canonical::{self, Canonical, Value, obj, require_fields};
use crate::time::calendar::{CalendarContext, SiteBounds};
use crate::time::{AggregatePeriod, CalendarRef, GrowthCalendar, ReportingCalendar, SiteCalendar};

const PREFIX: &str = "temporal/calendar/";

pub(super) fn locator(
    calendar: CalendarRef<'_>,
    declared: &AggregatePeriod,
) -> Result<String, RefusalError> {
    let bounds = calendar.site_bounds(declared);
    let calendar = calendar.context(bounds.as_ref());
    if calendar.boundary_teaching(declared).is_none() {
        return Err(invalid(
            "where",
            "calendar context must establish a boundary mismatch",
        ));
    }
    let value = obj([
        ("calendar", calendar.to_value()),
        ("declared", declared.to_value()),
    ]);
    let bytes =
        canonical::to_bytes(&value).map_err(|_| invalid("where", "invalid calendar context"))?;
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut result = String::with_capacity(PREFIX.len() + bytes.len() * 2);
    result.push_str(PREFIX);
    for byte in bytes {
        result.push(char::from(HEX[usize::from(byte >> 4)]));
        result.push(char::from(HEX[usize::from(byte & 15)]));
    }
    Ok(result)
}

pub(super) fn teaching(
    code: RefusalCode,
    where_: &Locator,
) -> Result<Option<(String, String)>, RefusalError> {
    if code != REF_118 {
        return Ok(None);
    }
    let Some(hex) = where_.as_str().strip_prefix(PREFIX) else {
        return Ok(None);
    };
    if !hex.len().is_multiple_of(2) {
        return Err(invalid("where", "invalid calendar context hex"));
    }
    fn nibble(c: u8) -> Result<u8, RefusalError> {
        match c {
            b'0'..=b'9' => Ok(c - b'0'),
            b'a'..=b'f' => Ok(c - b'a' + 10),
            _ => Err(invalid("where", "calendar context uses lowercase hex")),
        }
    }
    let mut bytes = Vec::with_capacity(hex.len() / 2);
    for pair in hex.as_bytes().as_chunks::<2>().0 {
        bytes.push((nibble(pair[0])? << 4) | nibble(pair[1])?);
    }
    let value: Value = canonical::from_bytes(&bytes)
        .map_err(|_| invalid("where", "noncanonical calendar context"))?;
    require_fields(&value, &["calendar", "declared"])
        .map_err(|_| invalid("where", "invalid calendar context fields"))?;
    let declared = AggregatePeriod::from_value(value.get("declared").expect("checked field"))
        .map_err(|_| invalid("where", "invalid declared aggregate"))?;
    let cal = value.get("calendar").expect("checked field");
    let text = if let Some(at) = cal.get("Site") {
        require_fields(cal, &["Site"])
            .and_then(|_| require_fields(at, &["bounds", "site"]))
            .map_err(|_| invalid("where", "invalid site calendar context"))?;
        let (site, bounds) = (site(at)?, bounds(at)?);
        CalendarContext::Site(&site, bounds.as_ref()).boundary_teaching(&declared)
    } else if let Some(at) = cal.get("ReportingAtSite") {
        require_fields(cal, &["ReportingAtSite"])
            .and_then(|_| require_fields(at, &["bounds", "reporting", "site"]))
            .map_err(|_| invalid("where", "invalid site reporting context"))?;
        let calendar = ReportingCalendar::from_value(at.get("reporting").expect("checked field"))
            .map_err(|_| invalid("where", "invalid reporting calendar"))?;
        let (site, bounds) = (site(at)?, bounds(at)?);
        CalendarContext::ReportingAtSite(&calendar, &site, bounds.as_ref())
            .boundary_teaching(&declared)
    } else if cal.get("Reporting").is_some() {
        require_fields(cal, &["Reporting"])
            .map_err(|_| invalid("where", "invalid reporting calendar context"))?;
        let calendar = ReportingCalendar::from_value(cal.get("Reporting").expect("checked field"))
            .map_err(|_| invalid("where", "invalid reporting calendar"))?;
        CalendarContext::Reporting(&calendar).boundary_teaching(&declared)
    } else {
        require_fields(cal, &["Growth"])
            .map_err(|_| invalid("where", "invalid growth calendar context"))?;
        let calendar = GrowthCalendar::from_value(cal.get("Growth").expect("checked field"))
            .map_err(|_| invalid("where", "invalid growth calendar"))?;
        CalendarContext::Growth(&calendar).boundary_teaching(&declared)
    };
    text.map(Some)
        .ok_or_else(|| invalid("where", "calendar context does not establish a mismatch"))
}

fn site(at: &Value) -> Result<SiteCalendar, RefusalError> {
    SiteCalendar::from_value(at.get("site").expect("checked field"))
        .map_err(|_| invalid("where", "invalid site calendar"))
}

/// The recorded answer of the zone rules. It is null for an aggregate declared as civil dates.
fn bounds(at: &Value) -> Result<Option<SiteBounds>, RefusalError> {
    match at.get("bounds").expect("checked field") {
        Value::Null => Ok(None),
        value => SiteBounds::from_value(value)
            .map(Some)
            .map_err(|_| invalid("where", "invalid site bounds")),
    }
}
