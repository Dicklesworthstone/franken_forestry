//! Fixed teaching guidance for INV-CLAIM-5 (`FFOREST-REF-244`, BD-050).
//! No caller-supplied prose enters a refusal; decoding recomputes `what` and
//! `fix_hint` deterministically from the validated locator naming both
//! `RealizationSpaceId` digests and the first misaligned realization index `r`.

use super::{Locator, REF_244, RefusalCode, RefusalError, invalid};
use crate::ids::RealizationSpaceId;

const PREFIX: &str = "ensemble/";

fn is_hex64(s: &str) -> bool {
    s.len() == 64 && s.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

pub(super) fn locator(
    space_a: RealizationSpaceId,
    space_b: RealizationSpaceId,
    first_misaligned_r: u64,
) -> String {
    format!(
        "{PREFIX}space_a={}/space_b={}/r={first_misaligned_r}",
        space_a.0.to_hex(),
        space_b.0.to_hex()
    )
}

fn parse_locator<'a>(where_: &'a Locator) -> Result<Option<(&'a str, &'a str, u64)>, RefusalError> {
    let Some(tail) = where_.as_str().strip_prefix(PREFIX) else {
        return Ok(None);
    };
    let mut parts = tail.split('/');
    let a = parts
        .next()
        .and_then(|p| p.strip_prefix("space_a="))
        .filter(|h| is_hex64(h))
        .ok_or_else(|| invalid("where", "malformed ensemble space_a digest"))?;
    let b = parts
        .next()
        .and_then(|p| p.strip_prefix("space_b="))
        .filter(|h| is_hex64(h))
        .ok_or_else(|| invalid("where", "malformed ensemble space_b digest"))?;
    let r = parts
        .next()
        .and_then(|p| p.strip_prefix("r="))
        .and_then(|v| v.parse::<u64>().ok())
        .ok_or_else(|| invalid("where", "malformed ensemble index r"))?;
    if parts.next().is_some() {
        return Err(invalid("where", "trailing fields in ensemble locator"));
    }
    Ok(Some((a, b, r)))
}

pub(super) fn teaching(
    code: RefusalCode,
    where_: &Locator,
) -> Result<Option<(String, String)>, RefusalError> {
    if code != REF_244 {
        return Ok(None);
    }
    let Some((space_a, space_b, r)) = parse_locator(where_)? else {
        return Ok(None);
    };
    let what = "EnsembleSpaceMismatch: ensemble inputs on different RealizationSpaceIds or misaligned r"
        .to_string();
    let fix_hint = if space_a != space_b {
        format!(
            "Ensembles belong to different realization spaces ({space_a} vs {space_b}; first misaligned r={r}). Re-run or align both ensembles onto one shared RealizationSpaceId and aligned index r before joining."
        )
    } else {
        format!(
            "Ensemble inputs on RealizationSpaceId {space_a} (vs {space_b}) have misaligned realization indices (first misaligned r={r}). Align draws by matching index r on the shared RealizationSpaceId before joining."
        )
    };
    Ok(Some((what, fix_hint)))
}
