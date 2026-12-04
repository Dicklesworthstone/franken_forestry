//! Fixed teaching guidance for §7.5 claim-read refusals carrying concrete move
//! objects (BD-051): `104` (separating measurement), `211` (observing effort),
//! `213` (calibration lane and resolutions still needed), `215` (conflicting
//! claim IDs opening reconciliation), and `216` (coarser published aggregate).
//!
//! Plain catalogue locators without the `read.<code_num>/` prefix retain their
//! default catalogue wording untouched. Decoding recomputes `what` and
//! `fix_hint` deterministically from the validated locator.

use super::{
    Locator, REF_104, REF_211, REF_213, REF_215, REF_216, RefusalCode, RefusalError, invalid,
};

fn token_ok(s: &str) -> bool {
    !s.is_empty()
        && !s.contains('/')
        && !s.contains("..")
        && !s.starts_with('.')
        && !s.ends_with('.')
        && !s.chars().any(|c| c.is_control() || c.is_whitespace())
}

fn hex64_ok(s: &str) -> bool {
    s.len() == 64 && s.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

pub(super) fn non_identifiable_locator(measurement: &str) -> Result<String, RefusalError> {
    if !token_ok(measurement) {
        return Err(invalid("where", "invalid separating measurement token"));
    }
    Ok(format!("read.104/measure={measurement}"))
}

pub(super) fn not_observable_locator(effort: &str) -> Result<String, RefusalError> {
    if !token_ok(effort) {
        return Err(invalid("where", "invalid observing effort token"));
    }
    Ok(format!("read.211/effort={effort}"))
}

pub(super) fn calibration_required_locator(
    lane: &str,
    resolutions_needed: u32,
) -> Result<String, RefusalError> {
    if !token_ok(lane) {
        return Err(invalid("where", "invalid calibration lane token"));
    }
    Ok(format!("read.213/lane={lane}/needed={resolutions_needed}"))
}

pub(super) fn conflicted_sources_locator(
    claim_a_hex: &str,
    claim_b_hex: &str,
) -> Result<String, RefusalError> {
    if !hex64_ok(claim_a_hex) || !hex64_ok(claim_b_hex) {
        return Err(invalid("where", "invalid conflicting claim digest hex"));
    }
    Ok(format!("read.215/a={claim_a_hex}/b={claim_b_hex}"))
}

pub(super) fn redacted_input_locator(aggregate: &str) -> Result<String, RefusalError> {
    if !token_ok(aggregate) {
        return Err(invalid("where", "invalid aggregate level token"));
    }
    Ok(format!("read.216/aggregate={aggregate}"))
}

pub(super) fn teaching(
    code: RefusalCode,
    where_: &Locator,
) -> Result<Option<(String, String)>, RefusalError> {
    let w = where_.as_str();
    match code {
        REF_104 => {
            let Some(tail) = w.strip_prefix("read.104/") else {
                return Ok(None);
            };
            let measure = tail
                .strip_prefix("measure=")
                .filter(|s| token_ok(s))
                .ok_or_else(|| invalid("where", "malformed read.104 locator"))?;
            Ok(Some((
                "NonIdentifiable".to_string(),
                format!(
                    "Quantity is not identifiable from current evidence. Collect the separating measurement `{measure}` (e.g., check cruise or causal identification record) before relying on a numeric estimate."
                ),
            )))
        }
        REF_211 => {
            let Some(tail) = w.strip_prefix("read.211/") else {
                return Ok(None);
            };
            let effort = tail
                .strip_prefix("effort=")
                .filter(|s| token_ok(s))
                .ok_or_else(|| invalid("where", "malformed read.211 locator"))?;
            Ok(Some((
                "NotObservable".to_string(),
                format!(
                    "Claim is not observable at this resolution and a numeric value was demanded. Execute the observing effort `{effort}` (survey extent and detection sensitivity q) or render state without demanding a number."
                ),
            )))
        }
        REF_213 => {
            let Some(tail) = w.strip_prefix("read.213/") else {
                return Ok(None);
            };
            let mut parts = tail.split('/');
            let lane = parts
                .next()
                .and_then(|p| p.strip_prefix("lane="))
                .filter(|s| token_ok(s))
                .ok_or_else(|| invalid("where", "malformed read.213 lane"))?;
            let needed = parts
                .next()
                .and_then(|p| p.strip_prefix("needed="))
                .and_then(|s| s.parse::<u32>().ok())
                .ok_or_else(|| invalid("where", "malformed read.213 needed count"))?;
            if parts.next().is_some() {
                return Err(invalid("where", "trailing fields in read.213 locator"));
            }
            Ok(Some((
                "CalibrationRequired".to_string(),
                format!(
                    "Active WithinTolerance calibration is required on lane `{lane}` ({needed} prospective resolution(s) still needed) before this use is admissible."
                ),
            )))
        }
        REF_215 => {
            let Some(tail) = w.strip_prefix("read.215/") else {
                return Ok(None);
            };
            let mut parts = tail.split('/');
            let a = parts
                .next()
                .and_then(|p| p.strip_prefix("a="))
                .filter(|s| hex64_ok(s))
                .ok_or_else(|| invalid("where", "malformed read.215 claim a"))?;
            let b = parts
                .next()
                .and_then(|p| p.strip_prefix("b="))
                .filter(|s| hex64_ok(s))
                .ok_or_else(|| invalid("where", "malformed read.215 claim b"))?;
            if parts.next().is_some() {
                return Err(invalid("where", "trailing fields in read.215 locator"));
            }
            Ok(Some((
                "ConflictedSources".to_string(),
                format!(
                    "Conflicting claims ({a} vs {b}) exclude zero or exceed the registered common-target error region. Open a §24 reconciliation between {a} and {b} before acting on either figure."
                ),
            )))
        }
        REF_216 => {
            let Some(tail) = w.strip_prefix("read.216/") else {
                return Ok(None);
            };
            let agg = tail
                .strip_prefix("aggregate=")
                .filter(|s| token_ok(s))
                .ok_or_else(|| invalid("where", "malformed read.216 locator"))?;
            Ok(Some((
                "RedactedInput".to_string(),
                format!(
                    "Input is redacted or restricted at this granularity. Request a coarser published aggregate (`{agg}`) rather than exposing suppressed cells."
                ),
            )))
        }
        _ => Ok(None),
    }
}
