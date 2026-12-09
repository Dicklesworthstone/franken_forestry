//! Fixed deterministic teaching guidance for §13.6 and §13.5 Landbase refusals
//! (`BD-121`, `BD-122`, `BD-123`, `BD-124`, `BD-140`):
//! `120` (`SubFuzzJoin`, exit 3), `130` (`LandbaseNotConserved`, exit 8),
//! `134` (`AreaClassMerge`, exit 3), `135` (`AmendmentBaseStale`, exit 6),
//! `136` (`TopologyUnknown`, exit 3), `138` (`TerrainSubgridMissing`, exit 3),
//! `252` (`StatutoryConfidentialityJoin`, exit 7), and `256` (`ModelPriorAsObservation`, exit 3).
//!
//! Plain catalogue locators without a `landbase.<code>/` prefix retain their default catalogue
//! wording untouched. Every structured locator is deterministically reversible on P-8 decode so
//! no unverified caller prose enters a `Refusal` envelope.

use super::{
    Locator, REF_120, REF_130, REF_134, REF_135, REF_136, REF_138, REF_252, REF_256, RefusalCode,
    RefusalError, invalid,
};
use crate::time::ForestTime;

const HINT_130: &str = "recompile the named tile; report the producer";
const HINT_134: &str = "keep both; reconcile by an explicit Assertion";
const HINT_136: &str = "supply owner cut records as ops in an FMT-LBAMEND-1 file, or accept the block";
const HINT_138: &str = "add an AddTerrainTile op for the sparse 10 m tile";
const HINT_252: &str = "null / aggregate to analog stand or county; drop `PLT_CN` join";
const HINT_256: &str =
    "supply an admitted owner cut record or harvest notification as the op's evidence";

fn hex64_ok(s: &str) -> bool {
    s.len() == 64 && s.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

fn fips5_ok(s: &str) -> bool {
    s.len() == 5 && s.bytes().all(|b| b.is_ascii_digit())
}

fn parse_i64_canon(s: &str) -> Result<i64, RefusalError> {
    let v: i64 = s
        .parse()
        .map_err(|_| invalid("where", "malformed landbase timestamp micros"))?;
    if v.to_string() != s {
        return Err(invalid("where", "noncanonical landbase timestamp micros"));
    }
    Ok(v)
}

fn parse_u32_canon(s: &str) -> Result<u32, RefusalError> {
    let v: u32 = s
        .parse()
        .map_err(|_| invalid("where", "malformed landbase u32 value"))?;
    if v.to_string() != s {
        return Err(invalid("where", "noncanonical landbase u32 value"));
    }
    Ok(v)
}

fn parse_tile_pair(seg: &str) -> Result<(i32, i32), RefusalError> {
    let (y, x) = seg
        .split_once(',')
        .ok_or_else(|| invalid("where", "expected <y>,<x> tile pair"))?;
    Ok((parse_i32_canon(y)?, parse_i32_canon(x)?))
}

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
        REF_120 => {
            let Some(tail) = w.strip_prefix("landbase.120/") else {
                return Ok(None);
            };
            let parts: Vec<&str> = tail.split('/').collect();
            match parts.as_slice() {
                [county_seg] => {
                    let fips = county_seg
                        .strip_prefix("county=")
                        .filter(|s| fips5_ok(s))
                        .ok_or_else(|| invalid("where", "expected county=<5digits>"))?;
                    Ok(Some((
                        format!("SubFuzzJoin: FuzzedPoint below coarse support (County {fips})"),
                        format!(
                            "Aggregate to the declared coarse support (County {fips}) or a coarser support."
                        ),
                    )))
                }
                [grid_seg, cell_seg] => {
                    let grid = grid_seg
                        .strip_prefix("grid=")
                        .filter(|s| token_ok(s))
                        .ok_or_else(|| invalid("where", "expected grid=<token>"))?;
                    let cell_s = cell_seg
                        .strip_prefix("cell=")
                        .ok_or_else(|| invalid("where", "expected cell=<u32>"))?;
                    let cell = parse_u32_canon(cell_s)?;
                    Ok(Some((
                        format!(
                            "SubFuzzJoin: FuzzedPoint below coarse support (grid {grid} cell {cell})"
                        ),
                        format!(
                            "Aggregate to the declared coarse support (grid {grid} cell {cell}) or a coarser support."
                        ),
                    )))
                }
                _ => Err(invalid("where", "malformed landbase.120 locator")),
            }
        }
        REF_135 => {
            let Some(tail) = w.strip_prefix("landbase.135/") else {
                return Ok(None);
            };
            if !hex64_ok(tail) {
                return Err(invalid("where", "malformed landbase.135 current id"));
            }
            Ok(Some((
                format!("AmendmentBaseStale: base is superseded; current id is {tail}"),
                format!("fforest landbase amend {tail} --ops {{ops}}"),
            )))
        }
        REF_136 => {
            let Some(tail) = w.strip_prefix("landbase.136/") else {
                return Ok(None);
            };
            let parts: Vec<&str> = tail.split('/').collect();
            let [lb_hex, unit, cause] = parts.as_slice() else {
                return Err(invalid("where", "malformed landbase.136 locator"));
            };
            if !hex64_ok(lb_hex) || !token_ok(unit) {
                return Err(invalid("where", "malformed landbase.136 id or unit"));
            }
            let what = match *cause {
                "terrain" => format!("TopologyUnknown: terrain evidence unknown for {unit}"),
                "terrain_indeterminate" => {
                    format!("TopologyUnknown: terrain indeterminate for {unit}")
                }
                "opened_at" => format!("TopologyUnknown: opened_at unknown for {unit}"),
                "topology" => format!("TopologyUnknown: topology unknown for {unit}"),
                "inferred_under_harvest_only" => format!(
                    "TopologyUnknown: inferred opening under a harvest-only edition for {unit}"
                ),
                other => {
                    let us_s = other
                        .strip_prefix("openings_since=")
                        .ok_or_else(|| invalid("where", "unknown landbase.136 cause"))?;
                    let us = parse_i64_canon(us_s)?;
                    let ts = ForestTime::from_micros(us).to_rfc3339();
                    format!("TopologyUnknown: openings since {ts} unknown for {unit}")
                }
            };
            Ok(Some((what, HINT_136.to_string())))
        }
        REF_138 => {
            let Some(tail) = w.strip_prefix("landbase.138/") else {
                return Ok(None);
            };
            let parts: Vec<&str> = tail.split('/').collect();
            let [lb_hex, unit, tiles_seg] = parts.as_slice() else {
                return Err(invalid("where", "malformed landbase.138 locator"));
            };
            if !hex64_ok(lb_hex) || !token_ok(unit) {
                return Err(invalid("where", "malformed landbase.138 id or unit"));
            }
            let raw_tiles = tiles_seg
                .strip_prefix("tiles=")
                .ok_or_else(|| invalid("where", "expected tiles=<list>"))?;
            let formatted_tiles = if raw_tiles == "none" {
                "none".to_string()
            } else {
                let mut formatted = Vec::new();
                for pair in raw_tiles.split(';') {
                    let (y, x) = parse_tile_pair(pair)?;
                    formatted.push(format!("TileId ({y}, {x})"));
                }
                formatted.join(", ")
            };
            Ok(Some((
                format!(
                    "TerrainSubgridMissing: sparse terrain tile missing for {unit}; {formatted_tiles}"
                ),
                HINT_138.to_string(),
            )))
        }
        REF_252 => {
            let Some(tail) = w.strip_prefix("landbase.252/") else {
                return Ok(None);
            };
            if !matches!(tail, "imagery" | "lidar" | "pixel" | "parcel" | "stand") {
                return Err(invalid("where", "malformed landbase.252 target kind"));
            }
            Ok(Some((
                format!(
                    "StatutoryConfidentialityJoin: FIA plot recovery join to {tail} prohibited (7 U.S.C. § 2276)"
                ),
                HINT_252.to_string(),
            )))
        }
        REF_256 => {
            let Some(tail) = w.strip_prefix("landbase.256/") else {
                return Ok(None);
            };
            let parts: Vec<&str> = tail.split('/').collect();
            let [unit, from_kind, to_kind, ev_hex] = parts.as_slice() else {
                return Err(invalid("where", "malformed landbase.256 locator"));
            };
            if !token_ok(unit)
                || !token_ok(from_kind)
                || !token_ok(to_kind)
                || !hex64_ok(ev_hex)
            {
                return Err(invalid("where", "malformed landbase.256 fields"));
            }
            Ok(Some((
                format!(
                    "ModelPriorAsObservation: opening on {unit} cannot reclassify {from_kind} to {to_kind} without admitted opening_owner or opening_harvest_notice evidence (evidence {ev_hex})"
                ),
                HINT_256.to_string(),
            )))
        }
        _ => Ok(None),
    }
}
