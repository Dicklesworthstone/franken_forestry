//! Fixed teaching guidance for `FFOREST-REF-109` (`UnregisteredConversion`)
//! emitted by `units::logrule::render` when a log-rule edition's table is not
//! pinned under `OPEN-UNIT-1` (BD-036, §8.7).

use std::fmt::Write;

use super::{Locator, REF_109, RefusalCode, RefusalError, invalid};

const FAMILIES: [&str; 3] = [
    "doyle",
    "scribner-decimal-c",
    "international-quarter-inch",
];

fn family_ok(family: &str) -> bool {
    FAMILIES.contains(&family)
}

fn encode_token(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for byte in raw.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_') {
            out.push(char::from(byte));
        } else {
            write!(&mut out, "%{byte:02X}").expect("String write cannot fail");
        }
    }
    out
}

fn decode_token(encoded: &str) -> Result<String, RefusalError> {
    if encoded.is_empty() {
        return Err(invalid("where", "empty log-rule edition token"));
    }
    let bytes = encoded.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' {
            if i + 2 >= bytes.len() {
                return Err(invalid("where", "truncated percent escape in log-rule locator"));
            }
            let hex = std::str::from_utf8(&bytes[i + 1..i + 3])
                .map_err(|_| invalid("where", "non-ascii percent escape in log-rule locator"))?;
            let val = u8::from_str_radix(hex, 16)
                .map_err(|_| invalid("where", "invalid hex escape in log-rule locator"))?;
            out.push(val);
            i += 3;
        } else if bytes[i].is_ascii_alphanumeric() || matches!(bytes[i], b'-' | b'_') {
            out.push(bytes[i]);
            i += 1;
        } else {
            return Err(invalid("where", "invalid character in log-rule edition token"));
        }
    }
    String::from_utf8(out).map_err(|_| invalid("where", "non-UTF8 log-rule edition token"))
}

pub(super) fn locator(family: &str, edition: &str) -> Result<String, RefusalError> {
    if !family_ok(family) {
        return Err(invalid("where", "unknown log-rule family in REF_109 locator"));
    }
    if edition.is_empty() || edition.trim() != edition || edition.chars().any(char::is_control) {
        return Err(invalid("where", "invalid log-rule edition in REF_109 locator"));
    }
    Ok(format!("units.logrule.{family}.{}", encode_token(edition)))
}

pub(super) fn teaching(
    code: RefusalCode,
    where_: &Locator,
) -> Result<Option<(String, String)>, RefusalError> {
    if code != REF_109 {
        return Ok(None);
    }
    let Some(rest) = where_.as_str().strip_prefix("units.logrule.") else {
        return Ok(None);
    };
    let Some((family, encoded_edition)) = rest.split_once('.') else {
        return Err(invalid("where", "malformed log-rule refusal locator"));
    };
    if !family_ok(family) || encoded_edition.contains('.') {
        return Err(invalid("where", "malformed log-rule family or edition locator"));
    }
    let edition = decode_token(encoded_edition)?;
    Ok(Some((
        "UnregisteredConversion".to_string(),
        format!(
            "OPEN-UNIT-1 default governs for {family} edition {edition}: no log-rule table is pinned, so no renderer is enabled; board feet must enter as an imported claim with a declared rule."
        ),
    )))
}
