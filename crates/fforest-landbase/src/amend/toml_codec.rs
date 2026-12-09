//! Strict §30.6 TOML subset codec for `FMT-LBAMEND-1` (`BD-140`, `B3D-WP-04-14`).
//!
//! Syntax outside the §30.6 subset (inline tables, multiline/literal strings, floats, unclosed
//! arrays/strings, malformed headers or `key = value` lines, control characters) refuses
//! `FFOREST-REF-527` (exit `8`). Semantic errors (unknown/missing/duplicate keys, unknown `kind`,
//! uppercase/malformed hex digests, malformed `UnitRef`, banned `T4` tier, unexpected `agent`)
//! refuse `FFOREST-REF-218` (exit `8`).

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::str::FromStr;

use fforest_core::data_contract::{IsolationBoundary, LicenceTier};
use fforest_core::ids::{
    Digest32, EdgeId, EvidenceRef, ExternalOpeningId, FootprintGranularity, FootprintRef,
    LandbaseId, ParcelId, Sha256, SmzId, SoilComponentId, SourceRef, StandId, TileId,
};
use fforest_core::refusal::{REF_218, REF_527, Refusal};
use fforest_core::time::ForestTime;
use fforest_core::units::{Known, UnknownWhy};

use crate::amend::{AmendOp, AmendmentBody, AmendmentFaceMap};
use crate::coverage::{AgentCode, FaceId, OpeningKind, OpeningRecord, UnitRef};
use crate::manifest::{SourceInput, Vintage};
use crate::terrain::{parse_toml_bool, parse_toml_string, strip_toml_comment};

fn ref527(detail: &str) -> Refusal {
    Refusal::at(REF_527, format!("landbase.lbamend.syntax.{detail}"))
        .expect("registered REF_527 with valid locator")
}

fn ref218(detail: &str) -> Refusal {
    Refusal::at(REF_218, format!("landbase.lbamend.semantic.{detail}"))
        .expect("registered REF_218 with valid locator")
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum TomlVal {
    Str(String),
    Int(i128),
    Bool(bool),
    Arr(Vec<TomlVal>),
}

fn parse_subset_int(raw: &str) -> Result<i128, Refusal> {
    if raw.is_empty() {
        return Err(ref527("empty_value"));
    }
    if raw.starts_with("0x")
        || raw.starts_with("0o")
        || raw.starts_with("0b")
        || raw.contains('.')
        || raw.contains('e')
        || raw.contains('E')
        || raw.contains('_')
        || raw.starts_with('+')
    {
        return Err(ref527("non_decimal_or_float_number"));
    }
    let digits = raw.strip_prefix('-').unwrap_or(raw);
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return Err(ref527("invalid_scalar"));
    }
    if digits.len() > 1 && digits.starts_with('0') {
        return Err(ref527("leading_zero_int"));
    }
    raw.parse::<i128>().map_err(|_| ref218("integer_overflow"))
}

fn split_array_items(inner: &str) -> Result<Vec<&str>, Refusal> {
    let mut items = Vec::new();
    let bytes = inner.as_bytes();
    let mut i = 0usize;
    let mut start = 0usize;
    let mut in_str = false;
    let mut esc = false;
    let mut depth = 0usize;
    while i < bytes.len() {
        let b = bytes[i];
        if in_str {
            if esc {
                esc = false;
            } else if b == b'\\' {
                esc = true;
            } else if b == b'"' {
                in_str = false;
            }
        } else {
            match b {
                b'"' => in_str = true,
                b'\'' => return Err(ref527("single_quoted_string")),
                b'{' | b'}' => return Err(ref527("inline_table")),
                b'[' => depth += 1,
                b']' => {
                    if depth == 0 {
                        return Err(ref527("unbalanced_bracket"));
                    }
                    depth -= 1;
                }
                b',' if depth == 0 => {
                    let part = inner[start..i].trim();
                    if part.is_empty() {
                        return Err(ref527("empty_array_item"));
                    }
                    items.push(part);
                    start = i + 1;
                }
                _ => {}
            }
        }
        i += 1;
    }
    if in_str || depth != 0 {
        return Err(ref527("unclosed_array_or_string"));
    }
    let tail = inner[start..].trim();
    if tail.is_empty() {
        // Allow trailing comma only when at least one item was already parsed? Reject trailing
        // commas strictly in canonical §30.6 subset unless array itself is completely empty.
        if !items.is_empty() {
            return Err(ref527("trailing_comma"));
        }
    } else {
        items.push(tail);
    }
    Ok(items)
}

fn parse_subset_val(raw: &str) -> Result<TomlVal, Refusal> {
    let s = raw.trim();
    if s.is_empty() {
        return Err(ref527("empty_value"));
    }
    if s.starts_with('{') {
        return Err(ref527("inline_table"));
    }
    if s.starts_with("\"\"\"") || s.starts_with("'''") {
        return Err(ref527("multiline_string"));
    }
    if s.starts_with('\'') {
        return Err(ref527("single_quoted_string"));
    }
    if s.starts_with('"') {
        let parsed = parse_toml_string(s).map_err(|_| ref527("invalid_string"))?;
        return Ok(TomlVal::Str(parsed));
    }
    if s == "true" || s == "false" {
        let b = parse_toml_bool(s).map_err(|_| ref527("invalid_bool"))?;
        return Ok(TomlVal::Bool(b));
    }
    if let Some(rest) = s.strip_prefix('[') {
        let Some(inner) = rest.strip_suffix(']') else {
            return Err(ref527("unclosed_array"));
        };
        let parts = split_array_items(inner)?;
        let mut out = Vec::with_capacity(parts.len());
        for p in parts {
            out.push(parse_subset_val(p)?);
        }
        return Ok(TomlVal::Arr(out));
    }
    Ok(TomlVal::Int(parse_subset_int(s)?))
}

fn valid_bare_key(k: &str) -> bool {
    !k.is_empty()
        && k.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}

fn parse_hex64_lower(s: &str, field: &str) -> Result<Digest32, Refusal> {
    if s.len() != 64 || !s.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')) {
        return Err(ref218(field));
    }
    Digest32::from_hex_full(s).map_err(|_| ref218(field))
}

fn parse_sha256_lower(s: &str, field: &str) -> Result<Sha256, Refusal> {
    let d = parse_hex64_lower(s, field)?;
    Ok(Sha256(d.0))
}

/// Format a [`UnitRef`] in canonical `<kind>:<id>` `FMT-LBAMEND-1` syntax (`B3D-WP-04-14`).
pub fn format_unit_ref(u: &UnitRef) -> String {
    match u {
        UnitRef::Stand(id) => format!("stand:{}", id.as_str()),
        UnitRef::Parcel(id) => format!("parcel:{}", id.as_str()),
        UnitRef::Smz(id) => format!("smz:{}", id.as_str()),
        UnitRef::Soil(id) => format!("soil:{}", id.as_str()),
        UnitRef::Road(id) => format!("road:{}", id.as_str()),
        UnitRef::ExternalOpening(id) => format!("external_opening:{}", id.as_str()),
    }
}

/// Parse a canonical `<kind>:<id>` [`UnitRef`] string (`B3D-WP-04-14`), refusing `FFOREST-REF-218`
/// on any unknown prefix or invalid typed identifier.
pub fn parse_unit_ref(s: &str) -> Result<UnitRef, Refusal> {
    let Some((prefix, id)) = s.split_once(':') else {
        return Err(ref218("unit_ref_missing_colon"));
    };
    match prefix {
        "stand" => StandId::new(id)
            .map(UnitRef::Stand)
            .map_err(|_| ref218("unit_ref_stand_id")),
        "parcel" => ParcelId::new(id)
            .map(UnitRef::Parcel)
            .map_err(|_| ref218("unit_ref_parcel_id")),
        "smz" => SmzId::new(id)
            .map(UnitRef::Smz)
            .map_err(|_| ref218("unit_ref_smz_id")),
        "soil" => SoilComponentId::new(id)
            .map(UnitRef::Soil)
            .map_err(|_| ref218("unit_ref_soil_id")),
        "road" => EdgeId::new(id)
            .map(UnitRef::Road)
            .map_err(|_| ref218("unit_ref_road_id")),
        "external_opening" => ExternalOpeningId::new(id)
            .map(UnitRef::ExternalOpening)
            .map_err(|_| ref218("unit_ref_external_opening_id")),
        _ => Err(ref218("unit_ref_unknown_kind")),
    }
}

fn format_opening_kind(k: &OpeningKind) -> (&'static str, Option<&str>) {
    match k {
        OpeningKind::VerifiedClearcut => ("verified_clearcut", None),
        OpeningKind::VerifiedPartialCut => ("verified_partial_cut", None),
        OpeningKind::VerifiedSalvage => ("verified_salvage", None),
        OpeningKind::NaturalDisturbance { agent } => ("natural_disturbance", Some(agent.0.as_str())),
        OpeningKind::LcmsFastLossInferred => ("lcms_fast_loss_inferred", None),
        OpeningKind::LandfireDisturbanceInferred => ("landfire_disturbance_inferred", None),
    }
}

fn parse_opening_kind(s: &str, agent: Option<String>) -> Result<OpeningKind, Refusal> {
    match s {
        "verified_clearcut" => {
            if agent.is_some() {
                return Err(ref218("unexpected_agent"));
            }
            Ok(OpeningKind::VerifiedClearcut)
        }
        "verified_partial_cut" => {
            if agent.is_some() {
                return Err(ref218("unexpected_agent"));
            }
            Ok(OpeningKind::VerifiedPartialCut)
        }
        "verified_salvage" => {
            if agent.is_some() {
                return Err(ref218("unexpected_agent"));
            }
            Ok(OpeningKind::VerifiedSalvage)
        }
        "natural_disturbance" => {
            let a = agent.ok_or_else(|| ref218("missing_agent"))?;
            if a.is_empty() || a.chars().any(char::is_control) {
                return Err(ref218("invalid_agent"));
            }
            Ok(OpeningKind::NaturalDisturbance {
                agent: AgentCode(a),
            })
        }
        "lcms_fast_loss_inferred" => {
            if agent.is_some() {
                return Err(ref218("unexpected_agent"));
            }
            Ok(OpeningKind::LcmsFastLossInferred)
        }
        "landfire_disturbance_inferred" => {
            if agent.is_some() {
                return Err(ref218("unexpected_agent"));
            }
            Ok(OpeningKind::LandfireDisturbanceInferred)
        }
        _ => Err(ref218("unknown_opening_kind")),
    }
}

fn take_str(map: &mut BTreeMap<String, TomlVal>, key: &str) -> Result<String, Refusal> {
    match map.remove(key) {
        Some(TomlVal::Str(s)) => Ok(s),
        Some(_) => Err(ref218("wrong_type_str")),
        None => Err(ref218("missing_key")),
    }
}

fn take_opt_str(map: &mut BTreeMap<String, TomlVal>, key: &str) -> Result<Option<String>, Refusal> {
    match map.remove(key) {
        Some(TomlVal::Str(s)) => Ok(Some(s)),
        Some(_) => Err(ref218("wrong_type_str")),
        None => Ok(None),
    }
}

fn take_u64(map: &mut BTreeMap<String, TomlVal>, key: &str) -> Result<u64, Refusal> {
    match map.remove(key) {
        Some(TomlVal::Int(n)) => u64::try_from(n).map_err(|_| ref218("int_out_of_u64")),
        Some(_) => Err(ref218("wrong_type_int")),
        None => Err(ref218("missing_key")),
    }
}

fn take_opt_u64(map: &mut BTreeMap<String, TomlVal>, key: &str) -> Result<Option<u64>, Refusal> {
    match map.remove(key) {
        Some(TomlVal::Int(n)) => u64::try_from(n)
            .map(Some)
            .map_err(|_| ref218("int_out_of_u64")),
        Some(_) => Err(ref218("wrong_type_int")),
        None => Ok(None),
    }
}

fn take_opt_bool(map: &mut BTreeMap<String, TomlVal>, key: &str) -> Result<Option<bool>, Refusal> {
    match map.remove(key) {
        Some(TomlVal::Bool(b)) => Ok(Some(b)),
        Some(_) => Err(ref218("wrong_type_bool")),
        None => Ok(None),
    }
}

fn take_arr(map: &mut BTreeMap<String, TomlVal>, key: &str) -> Result<Vec<TomlVal>, Refusal> {
    match map.remove(key) {
        Some(TomlVal::Arr(xs)) => Ok(xs),
        Some(_) => Err(ref218("wrong_type_array")),
        None => Err(ref218("missing_key")),
    }
}

fn ensure_empty(map: &BTreeMap<String, TomlVal>) -> Result<(), Refusal> {
    if map.is_empty() {
        Ok(())
    } else {
        Err(ref218("unknown_key"))
    }
}

fn decode_op(mut map: BTreeMap<String, TomlVal>) -> Result<AmendOp, Refusal> {
    let kind = take_str(&mut map, "kind")?;
    let op = match kind.as_str() {
        "split_stand" => {
            let stand_s = take_str(&mut map, "stand")?;
            let stand = StandId::new(&stand_s).map_err(|_| ref218("invalid_stand_id"))?;
            let by_s = take_str(&mut map, "by")?;
            let by = SourceRef(parse_hex64_lower(&by_s, "invalid_by_digest")?);
            ensure_empty(&map)?;
            AmendOp::SplitStand { stand, by }
        }
        "merge_stands" => {
            let xs = take_arr(&mut map, "stands")?;
            let mut stands = Vec::with_capacity(xs.len());
            for x in xs {
                let TomlVal::Str(s) = x else {
                    return Err(ref218("stands_elem_not_str"));
                };
                stands.push(StandId::new(&s).map_err(|_| ref218("invalid_stand_id"))?);
            }
            ensure_empty(&map)?;
            AmendOp::MergeStands(stands)
        }
        "add_opening" => {
            let unit = parse_unit_ref(&take_str(&mut map, "unit")?)?;
            let atoms = parse_hex64_lower(&take_str(&mut map, "footprint")?, "invalid_footprint")?;
            let faces = match take_opt_str(&mut map, "faces")? {
                Some(fs) => parse_hex64_lower(&fs, "invalid_faces")?,
                None => atoms,
            };
            let granularity = match take_opt_u64(&mut map, "area_slack_cm2")? {
                Some(area_slack_cm2) => FootprintGranularity::ConservativeEnvelope {
                    faces,
                    area_slack_cm2,
                },
                None => FootprintGranularity::ExactFaces { faces },
            };
            let opened_raw = take_str(&mut map, "opened_at")?;
            let opened_at = if opened_raw == "unknown" {
                Known::Unknown(UnknownWhy::Unrecorded)
            } else {
                let ts = ForestTime::from_str(&opened_raw)
                    .map_err(|_| ref218("invalid_opened_at"))?;
                Known::Is(ts)
            };
            let ok_str = take_str(&mut map, "opening_kind")?;
            let agent = take_opt_str(&mut map, "agent")?;
            let opening_kind = parse_opening_kind(&ok_str, agent)?;
            let ev_d = parse_hex64_lower(&take_str(&mut map, "evidence")?, "invalid_evidence")?;
            ensure_empty(&map)?;
            AmendOp::AddOpening(OpeningRecord {
                unit,
                footprint: FootprintRef {
                    landbase: LandbaseId(Digest32([0; 32])),
                    atoms,
                    granularity,
                },
                opened_at,
                kind: opening_kind,
                evidence: EvidenceRef { digest: ev_d },
            })
        }
        "reclassify_opening" => {
            let unit = parse_unit_ref(&take_str(&mut map, "unit")?)?;
            let ok_str = take_str(&mut map, "opening_kind")?;
            let agent = take_opt_str(&mut map, "agent")?;
            let opening_kind = parse_opening_kind(&ok_str, agent)?;
            let ev_d = parse_hex64_lower(&take_str(&mut map, "evidence")?, "invalid_evidence")?;
            ensure_empty(&map)?;
            AmendOp::ReclassifyOpening {
                unit,
                kind: opening_kind,
                evidence: EvidenceRef { digest: ev_d },
            }
        }
        "refine_face" => {
            let face = FaceId(take_u64(&mut map, "face")?);
            let by = SourceRef(parse_hex64_lower(&take_str(&mut map, "by")?, "invalid_by")?);
            let children = match map.remove("children") {
                None => Vec::new(),
                Some(TomlVal::Arr(xs)) => {
                    let mut out = Vec::with_capacity(xs.len());
                    for x in xs {
                        let TomlVal::Int(n) = x else {
                            return Err(ref218("child_face_not_int"));
                        };
                        let bits = u64::try_from(n).map_err(|_| ref218("child_face_u64"))?;
                        out.push(FaceId(bits));
                    }
                    out
                }
                Some(_) => return Err(ref218("children_not_array")),
            };
            ensure_empty(&map)?;
            AmendOp::RefineFace {
                face,
                by,
                map: AmendmentFaceMap {
                    parent: face,
                    children,
                },
            }
        }
        "add_terrain_tile" => {
            let xs = take_arr(&mut map, "tile")?;
            if xs.len() != 2 {
                return Err(ref218("tile_len"));
            }
            let (TomlVal::Int(y), TomlVal::Int(x)) = (&xs[0], &xs[1]) else {
                return Err(ref218("tile_not_int"));
            };
            let ty = i32::try_from(*y).map_err(|_| ref218("tile_y_i32"))?;
            let tx = i32::try_from(*x).map_err(|_| ref218("tile_x_i32"))?;
            ensure_empty(&map)?;
            AmendOp::AddTerrainTile(TileId { y: ty, x: tx })
        }
        "replace_source" => {
            let source = SourceRef(parse_hex64_lower(
                &take_str(&mut map, "source")?,
                "invalid_source",
            )?);
            let sha256 = parse_sha256_lower(&take_str(&mut map, "sha256")?, "invalid_sha256")?;
            let tier_s = take_str(&mut map, "tier")?;
            let tier = match tier_s.as_str() {
                "T1" => LicenceTier::T1PublicDomain,
                "T2" => {
                    let licence_id = take_opt_str(&mut map, "licence_id")?.unwrap_or_default();
                    let required_notice =
                        take_opt_str(&mut map, "required_notice")?.unwrap_or_default();
                    let change_note_required =
                        take_opt_bool(&mut map, "change_note_required")?.unwrap_or(false);
                    LicenceTier::T2OpenAttribution {
                        licence_id,
                        required_notice,
                        change_note_required,
                    }
                }
                "T3" => {
                    let b_str = take_opt_str(&mut map, "boundary")?;
                    let boundary = match b_str.as_deref() {
                        None | Some("OracleLaneTransferred") => {
                            IsolationBoundary::OracleLaneTransferred
                        }
                        Some("SubprocessOnly") => IsolationBoundary::SubprocessOnly,
                        Some("FactsOnlyNoRawExport") => IsolationBoundary::FactsOnlyNoRawExport,
                        Some(_) => return Err(ref218("invalid_isolation_boundary")),
                    };
                    let max_vb = take_opt_u64(&mut map, "max_verbatim_bytes")?.unwrap_or(0);
                    let max_verbatim_bytes =
                        usize::try_from(max_vb).map_err(|_| ref218("max_verbatim_bytes_usize"))?;
                    LicenceTier::T3IsolatedOrFactsOnly {
                        boundary,
                        max_verbatim_bytes,
                    }
                }
                "T4" => return Err(ref218("banned_licence_tier")),
                _ => return Err(ref218("unknown_licence_tier")),
            };
            let vy = take_u64(&mut map, "vintage_year")?;
            let year = u16::try_from(vy).map_err(|_| ref218("vintage_year_u16"))?;
            let edition = take_str(&mut map, "vintage_edition")?;
            if edition.is_empty() || edition.chars().any(char::is_control) {
                return Err(ref218("invalid_vintage_edition"));
            }
            ensure_empty(&map)?;
            AmendOp::ReplaceSource(SourceInput {
                source,
                sha256,
                tier,
                vintage: Vintage { year, edition },
            })
        }
        _ => return Err(ref218("unknown_op_kind")),
    };
    Ok(op)
}

/// Parse an `FMT-LBAMEND-1` §30.6 TOML subset document (`BD-140`, `B3D-WP-04-14`).
///
/// Refuses `FFOREST-REF-527` (exit `8`) for syntax outside the §30.6 subset and
/// `FFOREST-REF-218` (exit `8`) for any unknown kind, key, duplicate key, or invalid value.
pub fn parse_lbamend_toml(src: &str) -> Result<AmendmentBody, Refusal> {
    if src.bytes().any(|b| b == 0 || (b < 0x20 && b != b'\n' && b != b'\r' && b != b'\t')) {
        return Err(ref527("control_char"));
    }

    let mut top: BTreeMap<String, TomlVal> = BTreeMap::new();
    let mut ops_maps: Vec<BTreeMap<String, TomlVal>> = Vec::new();
    let mut in_op = false;

    for raw_line in src.lines() {
        let cleaned = strip_toml_comment(raw_line).map_err(|_| ref527("unclosed_string"))?;
        let line = cleaned.trim();
        if line.is_empty() {
            continue;
        }
        if line.starts_with('[') {
            if let Some(inner) = line.strip_prefix("[[").and_then(|s| s.strip_suffix("]]")) {
                let name = inner.trim();
                if name.contains('.') || !valid_bare_key(name) {
                    return Err(ref527("invalid_array_table_header"));
                }
                if name != "op" {
                    return Err(ref218("unknown_table_header"));
                }
                ops_maps.push(BTreeMap::new());
                in_op = true;
                continue;
            }
            if let Some(inner) = line.strip_prefix('[').and_then(|s| s.strip_suffix(']')) {
                let name = inner.trim();
                if !valid_bare_key(name) {
                    return Err(ref527("invalid_table_header"));
                }
                return Err(ref218("unknown_table_header"));
            }
            return Err(ref527("malformed_header"));
        }

        let Some((lhs, rhs)) = line.split_once('=') else {
            return Err(ref527("missing_equals"));
        };
        let key = lhs.trim();
        if key.contains('.') || key.starts_with('"') || key.starts_with('\'') {
            return Err(ref527("dotted_or_quoted_key"));
        }
        if !valid_bare_key(key) {
            return Err(ref527("invalid_key"));
        }
        let val = parse_subset_val(rhs)?;
        let target = if in_op {
            ops_maps.last_mut().expect("pushed on [[op]]")
        } else {
            &mut top
        };
        if target.insert(key.to_owned(), val).is_some() {
            return Err(ref218("duplicate_key"));
        }
    }

    let base_hex = take_str(&mut top, "base")?;
    let base = LandbaseId(parse_hex64_lower(&base_hex, "invalid_base")?);
    ensure_empty(&top)?;

    let mut ops = Vec::with_capacity(ops_maps.len());
    for om in ops_maps {
        ops.push(decode_op(om)?);
    }

    Ok(AmendmentBody { base, ops })
}

fn escape_toml_str(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for ch in s.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// Format an [`AmendmentBody`] as canonical `FMT-LBAMEND-1` §30.6 TOML (`BD-140`, `B3D-WP-04-14`).
///
/// Output round-trips byte-identically through [`parse_lbamend_toml`] followed by
/// [`format_lbamend_toml`] for every valid `T1`/`T2`/`T3` [`AmendOp`].
pub fn format_lbamend_toml(body: &AmendmentBody) -> String {
    let mut out = String::new();
    let _ = writeln!(out, "base = \"{}\"", body.base.0.to_hex());
    for op in &body.ops {
        out.push_str("\n[[op]]\n");
        match op {
            AmendOp::SplitStand { stand, by } => {
                out.push_str("kind = \"split_stand\"\n");
                let _ = writeln!(out, "stand = {}", escape_toml_str(stand.as_str()));
                let _ = writeln!(out, "by = \"{}\"", by.0.to_hex());
            }
            AmendOp::MergeStands(stands) => {
                out.push_str("kind = \"merge_stands\"\n");
                let items: Vec<String> = stands.iter().map(|s| escape_toml_str(s.as_str())).collect();
                let _ = writeln!(out, "stands = [{}]", items.join(", "));
            }
            AmendOp::AddOpening(rec) => {
                out.push_str("kind = \"add_opening\"\n");
                let _ = writeln!(out, "unit = {}", escape_toml_str(&format_unit_ref(&rec.unit)));
                let _ = writeln!(out, "footprint = \"{}\"", rec.footprint.atoms.to_hex());
                match rec.footprint.granularity {
                    FootprintGranularity::ExactFaces { faces } => {
                        if faces != rec.footprint.atoms {
                            let _ = writeln!(out, "faces = \"{}\"", faces.to_hex());
                        }
                    }
                    FootprintGranularity::ConservativeEnvelope {
                        faces,
                        area_slack_cm2,
                    } => {
                        if faces != rec.footprint.atoms {
                            let _ = writeln!(out, "faces = \"{}\"", faces.to_hex());
                        }
                        let _ = writeln!(out, "area_slack_cm2 = {area_slack_cm2}");
                    }
                }
                match rec.opened_at {
                    Known::Is(ts) => {
                        let _ = writeln!(out, "opened_at = {}", escape_toml_str(&ts.to_rfc3339()));
                    }
                    Known::Unknown(_) => {
                        out.push_str("opened_at = \"unknown\"\n");
                    }
                }
                let (ok, agent) = format_opening_kind(&rec.kind);
                let _ = writeln!(out, "opening_kind = \"{ok}\"");
                if let Some(a) = agent {
                    let _ = writeln!(out, "agent = {}", escape_toml_str(a));
                }
                let _ = writeln!(out, "evidence = \"{}\"", rec.evidence.digest.to_hex());
            }
            AmendOp::ReclassifyOpening {
                unit,
                kind,
                evidence,
            } => {
                out.push_str("kind = \"reclassify_opening\"\n");
                let _ = writeln!(out, "unit = {}", escape_toml_str(&format_unit_ref(unit)));
                let (ok, agent) = format_opening_kind(kind);
                let _ = writeln!(out, "opening_kind = \"{ok}\"");
                if let Some(a) = agent {
                    let _ = writeln!(out, "agent = {}", escape_toml_str(a));
                }
                let _ = writeln!(out, "evidence = \"{}\"", evidence.digest.to_hex());
            }
            AmendOp::RefineFace { face, by, map } => {
                out.push_str("kind = \"refine_face\"\n");
                let _ = writeln!(out, "face = {}", face.0);
                let _ = writeln!(out, "by = \"{}\"", by.0.to_hex());
                if !map.children.is_empty() {
                    let items: Vec<String> = map.children.iter().map(|c| c.0.to_string()).collect();
                    let _ = writeln!(out, "children = [{}]", items.join(", "));
                }
            }
            AmendOp::AddTerrainTile(tile) => {
                out.push_str("kind = \"add_terrain_tile\"\n");
                let _ = writeln!(out, "tile = [{}, {}]", tile.y, tile.x);
            }
            AmendOp::ReplaceSource(input) => {
                out.push_str("kind = \"replace_source\"\n");
                let _ = writeln!(out, "source = \"{}\"", input.source.0.to_hex());
                let _ = writeln!(out, "sha256 = \"{}\"", Digest32(input.sha256.0).to_hex());
                match &input.tier {
                    LicenceTier::T1PublicDomain => {
                        out.push_str("tier = \"T1\"\n");
                    }
                    LicenceTier::T2OpenAttribution {
                        licence_id,
                        required_notice,
                        change_note_required,
                    } => {
                        out.push_str("tier = \"T2\"\n");
                        if !licence_id.is_empty() {
                            let _ = writeln!(out, "licence_id = {}", escape_toml_str(licence_id));
                        }
                        if !required_notice.is_empty() {
                            let _ = writeln!(
                                out,
                                "required_notice = {}",
                                escape_toml_str(required_notice)
                            );
                        }
                        if *change_note_required {
                            out.push_str("change_note_required = true\n");
                        }
                    }
                    LicenceTier::T3IsolatedOrFactsOnly {
                        boundary,
                        max_verbatim_bytes,
                    } => {
                        out.push_str("tier = \"T3\"\n");
                        let bname = match boundary {
                            IsolationBoundary::OracleLaneTransferred => "OracleLaneTransferred",
                            IsolationBoundary::SubprocessOnly => "SubprocessOnly",
                            IsolationBoundary::FactsOnlyNoRawExport => "FactsOnlyNoRawExport",
                        };
                        if !matches!(boundary, IsolationBoundary::OracleLaneTransferred) {
                            let _ = writeln!(out, "boundary = \"{bname}\"");
                        }
                        if *max_verbatim_bytes != 0 {
                            let _ = writeln!(out, "max_verbatim_bytes = {max_verbatim_bytes}");
                        }
                    }
                    LicenceTier::T4Banned { .. } => {
                        out.push_str("tier = \"T4\"\n");
                    }
                }
                let _ = writeln!(out, "vintage_year = {}", input.vintage.year);
                let _ = writeln!(
                    out,
                    "vintage_edition = {}",
                    escape_toml_str(&input.vintage.edition)
                );
            }
        }
    }
    out
}
