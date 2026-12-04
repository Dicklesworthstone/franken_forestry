//! Fixed teaching guidance for `FFOREST-REF-210` (`NoClaimInDomain`) carrying
//! explicit range-edge context (`domain.<field>/lo=<lo>/hi=<hi>`, BD-050).
//! Plain `domain.<axis>` locators without `/lo=.../hi=...` keep the default
//! catalogue wording untouched.

use super::{Locator, REF_210, RefusalCode, RefusalError, invalid};

fn edge_token_ok(s: &str) -> bool {
    !s.is_empty()
        && !s.contains('/')
        && !s.contains("..")
        && !s.starts_with('.')
        && !s.ends_with('.')
        && !s.chars().any(|c| c.is_control() || c.is_whitespace())
}

pub(super) fn range_locator(field: &str, lo: &str, hi: &str) -> Result<String, RefusalError> {
    if field.is_empty()
        || field.contains('/')
        || field.contains("..")
        || field.starts_with('.')
        || field.ends_with('.')
        || field.chars().any(|c| c.is_control() || c.is_whitespace())
    {
        return Err(invalid("where", "invalid domain field in REF_210 locator"));
    }
    if !edge_token_ok(lo) || !edge_token_ok(hi) {
        return Err(invalid("where", "invalid domain range edge token"));
    }
    Ok(format!("domain.{field}/lo={lo}/hi={hi}"))
}

pub(super) fn teaching(
    code: RefusalCode,
    where_: &Locator,
) -> Result<Option<(String, String)>, RefusalError> {
    if code != REF_210 {
        return Ok(None);
    }
    let Some(rest) = where_.as_str().strip_prefix("domain.") else {
        return Ok(None);
    };
    let Some((field, tail)) = rest.split_once('/') else {
        return Ok(None);
    };
    let mut parts = tail.split('/');
    let lo = parts
        .next()
        .and_then(|p| p.strip_prefix("lo="))
        .filter(|s| edge_token_ok(s))
        .ok_or_else(|| invalid("where", "malformed domain range lo edge"))?;
    let hi = parts
        .next()
        .and_then(|p| p.strip_prefix("hi="))
        .filter(|s| edge_token_ok(s))
        .ok_or_else(|| invalid("where", "malformed domain range hi edge"))?;
    if parts.next().is_some() || field.is_empty() {
        return Err(invalid("where", "malformed domain range locator"));
    }
    Ok(Some((
        "NoClaimInDomain".to_string(),
        format!(
            "Claim lies outside the admitted domain.{field} range edge [{lo}, {hi}]. Supply a claim inside [{lo}, {hi}] or a registered card covering that edge."
        ),
    )))
}
