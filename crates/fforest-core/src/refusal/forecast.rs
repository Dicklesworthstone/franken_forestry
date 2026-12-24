//! Fixed deterministic teaching guidance for WP-08 forecast-registry refusals
//! (BD-277, BD-279, BD-281): `221` (unrostered/ambiguous study naming `fforest forecast lanes`),
//! `224` (`--baseline persistence|seasonal|reference:<id>`), `239` (`register a distribution`),
//! and `270` (`resolve on bound snapshot_sha256; log revision separately`).
//!
//! Plain catalogue locators without a `forecast.<code_num>/` prefix retain their
//! default catalogue wording untouched.

use super::{
    Locator, REF_110, REF_221, REF_224, REF_226, REF_228, REF_239, REF_270, RefusalCode,
    RefusalError, invalid,
};

fn token_ok(s: &str) -> bool {
    !s.is_empty()
        && !s.contains('/')
        && !s.contains("..")
        && !s.starts_with('.')
        && !s.ends_with('.')
        && !s.chars().any(|c| c.is_control() || c.is_whitespace())
}

fn decimal_token_ok(s: &str) -> bool {
    if s == "na" {
        return true;
    }
    let mut parts = s.split('.');
    let Some(int_part) = parts.next() else {
        return false;
    };
    if int_part.is_empty() || !int_part.bytes().all(|b| b.is_ascii_digit()) {
        return false;
    }
    match parts.next() {
        None => true,
        Some(frac) => {
            parts.next().is_none()
                && !frac.is_empty()
                && frac.bytes().all(|b| b.is_ascii_digit())
        }
    }
}

fn proj_date_token_ok(s: &str) -> bool {
    if s == "unknown" {
        return true;
    }
    let b = s.as_bytes();
    b.len() == 10
        && b[4] == b'-'
        && b[7] == b'-'
        && b[0..4].iter().all(u8::is_ascii_digit)
        && b[5..7].iter().all(u8::is_ascii_digit)
        && b[8..10].iter().all(u8::is_ascii_digit)
}

pub(super) fn teaching(
    code: RefusalCode,
    where_: &Locator,
) -> Result<Option<(String, String)>, RefusalError> {
    let w = where_.as_str();
    match code {
        REF_110 => {
            if let Some(hex) = w.strip_prefix("forecast.fia_due.110/roster=") {
                if hex.len() != 64 || !hex.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)) {
                    return Err(invalid("where", "malformed forecast.fia_due.110 roster digest"));
                }
                return Ok(Some((
                    "SlotOutsideFrozenRoster: supplied FIA slot digest is not in the frozen roster".to_string(),
                    format!("Supply only slot digests present in frozen roster snapshot {hex}."),
                )));
            }
            let Some(tail) = w.strip_prefix("forecast.investigate.110/") else {
                return Ok(None);
            };
            let parts: Vec<&str> = tail.split('/').collect();
            if parts.len() != 2 || !token_ok(parts[0]) || !token_ok(parts[1]) {
                return Err(invalid("where", "malformed forecast.investigate.110 locator"));
            }
            let (state, action) = (parts[0], parts[1]);
            Ok(Some((
                format!("Illegal investigation transition `{action}` from state {state}"),
                format!(
                    "Current investigation state is {state}; follow Armed -> Alarmed -> Open -> Closed -> Rearmed."
                ),
            )))
        }
        REF_221 => {
            let Some(tail) = w.strip_prefix("forecast.221/") else {
                return Ok(None);
            };
            if tail == "unrostered" {
                return Ok(Some((
                    "UnregisteredForecast".to_string(),
                    "Question is in no open study; inspect open lanes with `fforest forecast lanes`."
                        .to_string(),
                )));
            }
            if let Some(days) = tail.strip_prefix("lead=") {
                let parsed: u32 = days
                    .parse()
                    .map_err(|_| invalid("where", "malformed forecast.221 lead days"))?;
                if parsed.to_string() != days {
                    return Err(invalid("where", "noncanonical forecast.221 lead days"));
                }
                return Ok(Some((
                    "UnregisteredForecast".to_string(),
                    format!(
                        "No open study with horizon {parsed}d lists this question; inspect open lanes with `fforest forecast lanes`."
                    ),
                )));
            }
            if let Some(pairs) = tail.strip_prefix("ambiguous/") {
                if !token_ok(pairs) {
                    return Err(invalid("where", "malformed forecast.221 ambiguous study list"));
                }
                return Ok(Some((
                    "UnregisteredForecast".to_string(),
                    format!(
                        "Multiple open studies list this question ({pairs}); pass --lead <days> or inspect `fforest forecast lanes`."
                    ),
                )));
            }
            Err(invalid("where", "malformed forecast.221 locator"))
        }
        REF_224 => {
            let Some(tail) = w.strip_prefix("forecast.224/") else {
                return Ok(None);
            };
            if !token_ok(tail) {
                return Err(invalid("where", "malformed forecast.224 locator"));
            }
            Ok(Some((
                "BaselineMissing".to_string(),
                "Supply a pairable same-transaction baseline on the same info_set (--baseline persistence|seasonal|reference:<id>)."
                    .to_string(),
            )))
        }
        REF_226 => {
            let Some(tail) = w.strip_prefix("forecast.226/") else {
                return Ok(None);
            };
            let parts: Vec<&str> = tail.split('/').collect();
            if parts.len() != 4 {
                return Err(invalid("where", "malformed forecast.226 locator"));
            }
            let Some(raw_n_s) = parts[0].strip_prefix("n=") else {
                return Err(invalid("where", "malformed forecast.226 n segment"));
            };
            let raw_n: u32 = raw_n_s
                .parse()
                .map_err(|_| invalid("where", "invalid forecast.226 n"))?;
            if raw_n.to_string() != raw_n_s {
                return Err(invalid("where", "noncanonical forecast.226 n"));
            }
            let Some(n_req_s) = parts[1].strip_prefix("n_req=") else {
                return Err(invalid("where", "malformed forecast.226 n_req segment"));
            };
            if n_req_s != "none" {
                let n_req: u32 = n_req_s
                    .parse()
                    .map_err(|_| invalid("where", "invalid forecast.226 n_req"))?;
                if n_req.to_string() != n_req_s {
                    return Err(invalid("where", "noncanonical forecast.226 n_req"));
                }
            }
            let Some(n_eff_s) = parts[2].strip_prefix("n_eff=") else {
                return Err(invalid("where", "malformed forecast.226 n_eff segment"));
            };
            if !decimal_token_ok(n_eff_s) {
                return Err(invalid("where", "invalid forecast.226 n_eff"));
            }
            let Some(proj_s) = parts[3].strip_prefix("proj=") else {
                return Err(invalid("where", "malformed forecast.226 proj segment"));
            };
            if !proj_date_token_ok(proj_s) {
                return Err(invalid("where", "invalid forecast.226 proj"));
            }
            Ok(Some((
                format!("raw n={raw_n} < n_req={n_req_s}; n_eff={n_eff_s} (diagnostic)"),
                format!("projected {proj_s}"),
            )))
        }
        REF_228 => {
            let Some(ids) = w.strip_prefix("forecast.228/nl12/") else {
                return Ok(None);
            };
            if !token_ok(ids) {
                return Err(invalid("where", "malformed forecast.228/nl12 locator"));
            }
            Ok(Some((
                format!("HindcastAsProspective (NL-12): [{ids}]"),
                format!(
                    "NL-12: hindcast forecasts [{ids}] yield HindcastOnly, never prospective calibration or WithinTolerance"
                ),
            )))
        }
        REF_239 => {
            let Some(tail) = w.strip_prefix("forecast.239/") else {
                return Ok(None);
            };
            if !token_ok(tail) {
                return Err(invalid("where", "malformed forecast.239 locator"));
            }
            Ok(Some((
                "MissingPredictiveLaw: bare estimate or invalid degenerate distribution"
                    .to_string(),
                "Register a valid predictive distribution (register a distribution admitted for the declared scoring rule)."
                    .to_string(),
            )))
        }
        REF_270 => {
            let Some(tail) = w.strip_prefix("forecast.270/") else {
                return Ok(None);
            };
            if !token_ok(tail) {
                return Err(invalid("where", "malformed forecast.270 locator"));
            }
            Ok(Some((
                "VintageRevisionConflict (exit 6): retroactive source revision conflicts with bound OutcomeVintageRule"
                    .to_string(),
                "resolve on bound snapshot_sha256; log revision separately".to_string(),
            )))
        }
        _ => Ok(None),
    }
}
