//! Fixed deterministic teaching guidance for §13.6 Landbase refusals (`BD-121`, `BD-122`):
//! `130` (`LandbaseNotConserved`, exit 8) and `134` (`AreaClassMerge`, exit 3).
//!
//! Plain catalogue locators without a `landbase.130/` or `landbase.134/` prefix retain their
//! default catalogue wording untouched. Every structured locator is deterministically reversible
//! on P-8 decode so no unverified caller prose enters a `Refusal` envelope.

use super::{Locator, REF_130, REF_134, RefusalCode, RefusalError, invalid};

const HINT_130: &str = "recompile the named tile; report the producer";
const HINT_134: &str = "keep both; reconcile by an explicit Assertion";

fn token_ok(s: &str) -> bool {
    !s.is_empty()
        && !s.contains('/')
        && !s.contains("..")
        && !s.starts_with('.')
        && !s.ends_with('.')
        && !s.chars().any(|c| c.is_control() || c.is_whitespace())
}

fn parse_i32_canon(s: &str) -> Result<i32, RefusalError> {
    let v: i32 = s
        .parse()
        .map_err(|_| invalid("where", "malformed landbase integer coordinate"))?;
    if v.to_string() != s {
        return Err(invalid("where", "noncanonical landbase integer coordinate"));
    }
    Ok(v)
}

fn parse_u16_canon(s: &str) -> Result<u16, RefusalError> {
    let v: u16 = s
        .parse()
        .map_err(|_| invalid("where", "malformed landbase cell index"))?;
    if v.to_string() != s {
        return Err(invalid("where", "noncanonical landbase cell index"));
    }
    Ok(v)
}

fn parse_u64_canon(s: &str) -> Result<u64, RefusalError> {
    let v: u64 = s
        .parse()
        .map_err(|_| invalid("where", "malformed landbase cm2 value"))?;
    if v.to_string() != s {
        return Err(invalid("where", "noncanonical landbase cm2 value"));
    }
    Ok(v)
}

fn parse_tile(seg: &str) -> Result<(i32, i32), RefusalError> {
    let body = seg
        .strip_prefix("tile=")
        .ok_or_else(|| invalid("where", "expected tile=<y>,<x>"))?;
    let (y, x) = body
        .split_once(',')
        .ok_or_else(|| invalid("where", "expected tile=<y>,<x>"))?;
    Ok((parse_i32_canon(y)?, parse_i32_canon(x)?))
}

fn parse_cell(seg: &str) -> Result<(u16, u16), RefusalError> {
    let body = seg
        .strip_prefix("cell=")
        .ok_or_else(|| invalid("where", "expected cell=<r>,<c>"))?;
    let (r, c) = body
        .split_once(',')
        .ok_or_else(|| invalid("where", "expected cell=<r>,<c>"))?;
    Ok((parse_u16_canon(r)?, parse_u16_canon(c)?))
}

fn parse_kv_u64(seg: &str, prefix: &str) -> Result<u64, RefusalError> {
    let body = seg
        .strip_prefix(prefix)
        .ok_or_else(|| invalid("where", "missing landbase numeric segment"))?;
    parse_u64_canon(body)
}

fn parse_producer(seg: &str) -> Result<&str, RefusalError> {
    let body = seg
        .strip_prefix("producer=")
        .ok_or_else(|| invalid("where", "expected producer=<token>"))?;
    if !token_ok(body) {
        return Err(invalid("where", "malformed landbase producer token"));
    }
    Ok(body)
}

pub(super) fn teaching(
    code: RefusalCode,
    where_: &Locator,
) -> Result<Option<(String, String)>, RefusalError> {
    let w = where_.as_str();
    match code {
        REF_130 => {
            let Some(tail) = w.strip_prefix("landbase.130/") else {
                return Ok(None);
            };
            let parts: Vec<&str> = tail.split('/').collect();
            match parts.as_slice() {
                ["framing", detail] if token_ok(detail) => Ok(Some((
                    format!("LandbaseNotConserved: framing defect ({detail})"),
                    HINT_130.to_string(),
                ))),
                ["encoding", table, detail] if token_ok(table) && token_ok(detail) => Ok(Some((
                    format!("LandbaseNotConserved: encoding defect in table {table} ({detail})"),
                    HINT_130.to_string(),
                ))),
                ["key_order", table, detail] if token_ok(table) && token_ok(detail) => Ok(Some((
                    format!("LandbaseNotConserved: key order defect in table {table} ({detail})"),
                    HINT_130.to_string(),
                ))),
                ["table_digest", table] if token_ok(table) => Ok(Some((
                    format!("LandbaseNotConserved: table digest mismatch in table {table}"),
                    HINT_130.to_string(),
                ))),
                ["manifest_digest"] => Ok(Some((
                    "LandbaseNotConserved: manifest digest mismatch".to_string(),
                    HINT_130.to_string(),
                ))),
                ["root"] => Ok(Some((
                    "LandbaseNotConserved: root digest mismatch".to_string(),
                    HINT_130.to_string(),
                ))),
                ["trailer", detail] if token_ok(detail) => Ok(Some((
                    format!("LandbaseNotConserved: amendment trailer mismatch ({detail})"),
                    HINT_130.to_string(),
                ))),
                ["C1", tile, cell, exp, fnd, prod] => {
                    let (ty, tx) = parse_tile(tile)?;
                    let (r, c) = parse_cell(cell)?;
                    let expected = parse_kv_u64(exp, "expected=")?;
                    let found = parse_kv_u64(fnd, "found=")?;
                    let producer = parse_producer(prod)?;
                    Ok(Some((
                        format!(
                            "LandbaseNotConserved: C1 cell area mismatch at tile ({ty}, {tx}) cell ({r}, {c}): expected {expected} cm2, found {found} cm2"
                        ),
                        format!("{HINT_130} ({producer})"),
                    )))
                }
                ["C2", tile, cell, exp, fnd, prod] => {
                    let (ty, tx) = parse_tile(tile)?;
                    let (r, c) = parse_cell(cell)?;
                    let expected = parse_kv_u64(exp, "expected=")?;
                    let found = parse_kv_u64(fnd, "found=")?;
                    let producer = parse_producer(prod)?;
                    Ok(Some((
                        format!(
                            "LandbaseNotConserved: C2 coverage mismatch at tile ({ty}, {tx}) cell ({r}, {c}): expected {expected} cm2, found {found} cm2"
                        ),
                        format!("{HINT_130} ({producer})"),
                    )))
                }
                ["C3", unit, exp, fnd, prod] => {
                    let u = unit
                        .strip_prefix("unit=")
                        .filter(|s| token_ok(s))
                        .ok_or_else(|| invalid("where", "expected unit=<token>"))?;
                    let expected = parse_kv_u64(exp, "expected=")?;
                    let found = parse_kv_u64(fnd, "found=")?;
                    let producer = parse_producer(prod)?;
                    Ok(Some((
                        format!(
                            "LandbaseNotConserved: C3 unit total mismatch for {u}: expected {expected} cm2, found {found} cm2"
                        ),
                        format!("{HINT_130} ({producer})"),
                    )))
                }
                ["C4", tile, exp, fnd, prod] => {
                    let (ty, tx) = parse_tile(tile)?;
                    let expected = parse_kv_u64(exp, "expected=")?;
                    let found = parse_kv_u64(fnd, "found=")?;
                    let producer = parse_producer(prod)?;
                    Ok(Some((
                        format!(
                            "LandbaseNotConserved: C4 tile sum mismatch at tile ({ty}, {tx}): expected {expected} cm2, found {found} cm2"
                        ),
                        format!("{HINT_130} ({producer})"),
                    )))
                }
                ["area_bound", unit, exp, fnd, prod] => {
                    let u = unit
                        .strip_prefix("unit=")
                        .filter(|s| token_ok(s))
                        .ok_or_else(|| invalid("where", "expected unit=<token>"))?;
                    let expected = parse_kv_u64(exp, "expected=")?;
                    let found = parse_kv_u64(fnd, "found=")?;
                    let producer = parse_producer(prod)?;
                    Ok(Some((
                        format!(
                            "LandbaseNotConserved: missing or wrong AreaGis bound for {u}: expected {expected} cm2, found {found} cm2"
                        ),
                        format!("{HINT_130} ({producer})"),
                    )))
                }
                _ => Err(invalid("where", "malformed landbase.130 locator")),
            }
        }
        REF_134 => {
            let Some(tail) = w.strip_prefix("landbase.134/") else {
                return Ok(None);
            };
            if !token_ok(tail) {
                return Err(invalid("where", "malformed landbase.134 locator"));
            }
            Ok(Some((
                format!("AreaClassMerge: {tail}"),
                HINT_134.to_string(),
            )))
        }
        _ => Ok(None),
    }
}
