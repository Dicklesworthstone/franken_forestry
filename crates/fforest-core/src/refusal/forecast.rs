//! Fixed deterministic teaching guidance for WP-08 forecast-registry refusals
//! (BD-277, BD-279, BD-281): `221` (unrostered/ambiguous study naming `fforest forecast lanes`),
//! `224` (`--baseline persistence|seasonal|reference:<id>`), `239` (`register a distribution`),
//! and `270` (`resolve on bound snapshot_sha256; log revision separately`).
//!
//! Plain catalogue locators without a `forecast.<code_num>/` prefix retain their
//! default catalogue wording untouched.

use super::{
    Locator, REF_221, REF_224, REF_239, REF_270, RefusalCode, RefusalError, invalid,
};

fn token_ok(s: &str) -> bool {
    !s.is_empty()
        && !s.contains('/')
        && !s.contains("..")
        && !s.starts_with('.')
        && !s.ends_with('.')
        && !s.chars().any(|c| c.is_control() || c.is_whitespace())
}

pub(super) fn teaching(
    code: RefusalCode,
    where_: &Locator,
) -> Result<Option<(String, String)>, RefusalError> {
    let w = where_.as_str();
    match code {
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
