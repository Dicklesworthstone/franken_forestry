//! FMT-ASK-1 (`registries/upstream_asks.toml`, §34.4, BD-454; B3D-WP-14-33, -34, -40, -46, -62):
//! upstream-ask register decoder and §34.4 table expansion check, hosted inside `xtask check-registries`.
//! Std only (layer T, no forestry crate imports); shared with BD-451's `twin_of` check.

use std::collections::{BTreeMap, BTreeSet};

use super::{Doc, RegError, missing};
use crate::toml::{self, Table, Value};

pub const REGISTRY: &str = "registries/upstream_asks.toml";
/// FFOREST-REF-218 DigestMismatch (decode refusal for semantically invalid FMT-ASK-1 rows, B3D-WP-14-40).
pub const DECODE_REFUSAL: u16 = 218;
/// FFOREST-REF-539 CardRowMalformed (`twin_of` check, BD-451, B3D-WP-14-62).
pub const CARD_ROW_MALFORMED: u16 = 539;

const ALLOWED_REPOS: [&str; 7] = ["FSIM", "FSCI", "FSQL", "FMCP", "ASUP", "FA", "SUITE"];
const ALLOWED_NEEDED: [&str; 6] = ["M0", "M1", "M2", "M3", "M4", "none"];
const ALLOWED_KEYS: [&str; 10] = [
    "id",
    "target",
    "request",
    "anchor",
    "fallback",
    "needed",
    "status",
    "patch_sha256",
    "sent",
    "landed_rev",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AskStatus {
    Drafted,
    Sent,
    Landed,
    Declined,
}

impl AskStatus {
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "Drafted" => Some(Self::Drafted),
            "Sent" => Some(Self::Sent),
            "Landed" => Some(Self::Landed),
            "Declined" => Some(Self::Declined),
            _ => None,
        }
    }

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Drafted => "Drafted",
            Self::Sent => "Sent",
            Self::Landed => "Landed",
            Self::Declined => "Declined",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AskRow {
    pub id: String,
    pub target: String,
    pub request: String,
    pub anchor: String,
    pub fallback: String,
    pub needed: String,
    pub status: AskStatus,
    pub patch_sha256: Option<String>,
    pub sent: Option<String>,
    pub landed_rev: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExpectedAsk {
    pub id: String,
    pub source_range: String,
    pub target: String,
    pub request: String,
    pub anchor: String,
    pub fallback: String,
    pub needed: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AskCheckOutcome {
    pub expected: usize,
    pub present: usize,
    pub omitted: usize,
    pub extra: usize,
    pub findings: Vec<RegError>,
}

fn decode_err(id: &str, field: &str, detail: impl Into<String>) -> RegError {
    RegError {
        code: Some(DECODE_REFUSAL),
        message: format!(
            "FFOREST-REF-218 DigestMismatch: {REGISTRY}: ask `{id}` field `{field}`: {}",
            detail.into()
        ),
    }
}

fn subset_err(v: toml::SubsetViolation) -> RegError {
    RegError {
        code: Some(toml::REFUSAL_CODE),
        message: v.to_string(),
    }
}

fn is_lower_hex(s: &str, len: usize) -> bool {
    s.len() == len
        && s.bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

fn is_valid_id(id: &str) -> bool {
    let Some(rest) = id.strip_prefix("UA-") else {
        return false;
    };
    let Some((repo, num)) = rest.split_once('-') else {
        return false;
    };
    ALLOWED_REPOS.contains(&repo)
        && !num.is_empty()
        && !num.starts_with('0')
        && num.bytes().all(|b| b.is_ascii_digit())
}

fn is_rfc3339_utc(s: &str) -> bool {
    // Minimal strict check for `YYYY-MM-DDTHH:MM:SSZ` (with optional fractional seconds).
    let Some(core) = s.strip_suffix('Z') else {
        return false;
    };
    let Some((date, time_full)) = core.split_once('T') else {
        return false;
    };
    let (time, frac) = match time_full.split_once('.') {
        Some((t, f)) => (t, Some(f)),
        None => (time_full, None),
    };
    if let Some(f) = frac
        && (f.is_empty() || !f.bytes().all(|b| b.is_ascii_digit()))
    {
        return false;
    }
    let d: Vec<&str> = date.split('-').collect();
    let t: Vec<&str> = time.split(':').collect();
    if d.len() != 3 || t.len() != 3 {
        return false;
    }
    if d[0].len() != 4 || d[1].len() != 2 || d[2].len() != 2 {
        return false;
    }
    if t[0].len() != 2 || t[1].len() != 2 || t[2].len() != 2 {
        return false;
    }
    let Ok(month) = d[1].parse::<u8>() else {
        return false;
    };
    let Ok(day) = d[2].parse::<u8>() else {
        return false;
    };
    let Ok(hour) = t[0].parse::<u8>() else {
        return false;
    };
    let Ok(min) = t[1].parse::<u8>() else {
        return false;
    };
    let Ok(sec) = t[2].parse::<u8>() else {
        return false;
    };
    d[0].bytes().all(|b| b.is_ascii_digit())
        && (1..=12).contains(&month)
        && (1..=31).contains(&day)
        && hour <= 23
        && min <= 59
        && sec <= 59
}

fn str_field<'a>(t: &'a Table, id: &str, field: &str, errs: &mut Vec<RegError>) -> &'a str {
    match t.get(field) {
        Some(Value::Str(s)) if !s.trim().is_empty() => s.as_str(),
        Some(Value::Str(_)) => {
            errs.push(decode_err(id, field, "must not be empty"));
            ""
        }
        Some(_) => {
            errs.push(decode_err(id, field, "must be a string"));
            ""
        }
        None => {
            errs.push(decode_err(id, field, "missing required field"));
            ""
        }
    }
}

fn opt_str_field(
    t: &Table,
    id: &str,
    field: &str,
    errs: &mut Vec<RegError>,
) -> Option<String> {
    match t.get(field) {
        None => None,
        Some(Value::Str(s)) => Some(s.clone()),
        Some(_) => {
            errs.push(decode_err(id, field, "must be a string when present"));
            None
        }
    }
}

/// Decode `registries/upstream_asks.toml` (FMT-ASK-1), enforcing §30.6 TOML subset (527) and B3D-WP-14-40 field rules
/// (218). Shared with BD-451's `twin_of` check (B3D-WP-14-62).
pub fn decode_asks(file: &str, bytes: &[u8]) -> Result<Vec<AskRow>, Vec<RegError>> {
    let doc = toml::parse(file, bytes).map_err(|v| vec![subset_err(v)])?;
    let mut errs = Vec::new();
    for (k, _) in &doc.root.entries {
        if k != "ask" {
            errs.push(decode_err("<root>", k, "unknown top-level key (expected `[[ask]]`)"));
        }
    }
    let tables: Vec<&Table> = match doc.root.get("ask") {
        Some(Value::Array(items)) => {
            let mut out = Vec::with_capacity(items.len());
            for item in items {
                match item {
                    Value::Table(t) => out.push(t),
                    _ => {
                        errs.push(decode_err(
                            "<root>",
                            "ask",
                            "`[[ask]]` entry must be a table",
                        ));
                    }
                }
            }
            out
        }
        _ => {
            errs.push(decode_err(
                "<root>",
                "ask",
                "missing `[[ask]]` array of tables",
            ));
            return Err(errs);
        }
    };
    let mut rows = Vec::with_capacity(tables.len());
    let mut seen = BTreeSet::new();
    for (idx, t) in tables.iter().enumerate() {
        let raw_id = match t.get("id") {
            Some(Value::Str(s)) => s.clone(),
            _ => format!("<row #{}>", idx + 1),
        };
        for (k, _) in &t.entries {
            if !ALLOWED_KEYS.contains(&k.as_str()) {
                errs.push(decode_err(&raw_id, k, "unknown FMT-ASK-1 key"));
            }
        }
        let id = str_field(t, &raw_id, "id", &mut errs).to_owned();
        if !id.is_empty() {
            if !is_valid_id(&id) {
                errs.push(decode_err(
                    &id,
                    "id",
                    "must match UA-<REPO>-<n> with REPO in FSIM|FSCI|FSQL|FMCP|ASUP|FA|SUITE and n >= 1",
                ));
            }
            if !seen.insert(id.clone()) {
                errs.push(decode_err(&id, "id", "duplicate ask id"));
            }
        }
        let target = str_field(t, &raw_id, "target", &mut errs).to_owned();
        let request = str_field(t, &raw_id, "request", &mut errs).to_owned();
        let anchor = str_field(t, &raw_id, "anchor", &mut errs).to_owned();
        let fallback = str_field(t, &raw_id, "fallback", &mut errs).to_owned();
        let needed = str_field(t, &raw_id, "needed", &mut errs).to_owned();
        if !needed.is_empty() && !ALLOWED_NEEDED.contains(&needed.as_str()) {
            errs.push(decode_err(
                &raw_id,
                "needed",
                format!("`{needed}` is not one of M0..M4 or none"),
            ));
        }
        let status_raw = str_field(t, &raw_id, "status", &mut errs);
        let status = match AskStatus::parse(status_raw) {
            Some(s) => s,
            None => {
                if !status_raw.is_empty() {
                    errs.push(decode_err(
                        &raw_id,
                        "status",
                        format!("`{status_raw}` is not one of Drafted, Sent, Landed, Declined"),
                    ));
                }
                AskStatus::Drafted
            }
        };
        let patch_sha256 = opt_str_field(t, &raw_id, "patch_sha256", &mut errs);
        if let Some(ref sha) = patch_sha256
            && !is_lower_hex(sha, 64)
        {
            errs.push(decode_err(
                &raw_id,
                "patch_sha256",
                "must be exactly 64 lowercase hex characters",
            ));
        }
        let sent = opt_str_field(t, &raw_id, "sent", &mut errs);
        match (&status, &sent) {
            (AskStatus::Sent | AskStatus::Landed | AskStatus::Declined, None) => {
                errs.push(decode_err(
                    &raw_id,
                    "sent",
                    format!("required when status is {}", status.as_str()),
                ));
            }
            (_, Some(ts)) if !is_rfc3339_utc(ts) => {
                errs.push(decode_err(
                    &raw_id,
                    "sent",
                    format!("`{ts}` is not a valid RFC 3339 UTC timestamp ending in Z"),
                ));
            }
            _ => {}
        }
        let landed_rev = opt_str_field(t, &raw_id, "landed_rev", &mut errs);
        match (&status, &landed_rev) {
            (AskStatus::Landed, None) => {
                errs.push(decode_err(
                    &raw_id,
                    "landed_rev",
                    "required when status is Landed",
                ));
            }
            (AskStatus::Landed, Some(rev))
                if !(is_lower_hex(rev, 40) || is_lower_hex(rev, 64)) =>
            {
                errs.push(decode_err(
                    &raw_id,
                    "landed_rev",
                    "must be a full 40- or 64-character lowercase hex GitObjectId",
                ));
            }
            (AskStatus::Drafted | AskStatus::Sent | AskStatus::Declined, Some(_)) => {
                errs.push(decode_err(
                    &raw_id,
                    "landed_rev",
                    format!("present only when status is Landed, not {}", status.as_str()),
                ));
            }
            _ => {}
        }
        rows.push(AskRow {
            id,
            target,
            request,
            anchor,
            fallback,
            needed,
            status,
            patch_sha256,
            sent,
            landed_rev,
        });
    }
    if errs.is_empty() {
        Ok(rows)
    } else {
        Err(errs)
    }
}

// ------------------------------------------------------------------------------------------------ §34.4 expansion

/// Expand a single ask id or range token (`UA-FSIM-1…7` or `UA-FSIM-1..7`) into individual ask ids in ascending order.
pub fn expand_id_range(token: &str) -> Result<Vec<String>, String> {
    let trimmed = token.trim();
    let split = trimmed
        .split_once('…')
        .or_else(|| trimmed.split_once(".."));
    match split {
        None => Ok(vec![trimmed.to_owned()]),
        Some((lo, hi)) => {
            let dash = lo
                .rfind('-')
                .ok_or_else(|| format!("malformed ask range `{trimmed}`"))?;
            let prefix = &lo[..=dash];
            let a: u32 = lo[dash + 1..]
                .parse()
                .map_err(|_| format!("malformed range start in `{trimmed}`"))?;
            let b: u32 = hi
                .trim()
                .parse()
                .map_err(|_| format!("malformed range end in `{trimmed}`"))?;
            if a == 0 || b < a {
                return Err(format!("invalid range bounds in `{trimmed}`"));
            }
            Ok((a..=b).map(|k| format!("{prefix}{k}")).collect())
        }
    }
}

/// Strip surrounding backticks only when the entire cell is one backtick-delimited token (e.g. `` `qmc.rs:22,31` ``).
fn clean_cell(s: &str) -> String {
    let t = s.trim();
    if t.len() >= 2
        && t.starts_with('`')
        && t.ends_with('`')
        && !t[1..t.len() - 1].contains('`')
    {
        t[1..t.len() - 1].to_owned()
    } else {
        t.to_owned()
    }
}

/// Split on `;` at parenthesis depth 0.
fn split_semicolons(s: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut depth = 0usize;
    let mut start = 0usize;
    for (idx, ch) in s.char_indices() {
        match ch {
            '(' => depth += 1,
            ')' => depth = depth.saturating_sub(1),
            ';' if depth == 0 => {
                out.push(s[start..idx].trim().to_owned());
                start = idx + 1;
            }
            _ => {}
        }
    }
    let tail = s[start..].trim();
    if !tail.is_empty() {
        out.push(tail.to_owned());
    }
    out
}

/// Split a range cell's `What` column per B3D-WP-14-33.
fn expand_requests(ids: &[String], what: &str, needed_cell: &str) -> Vec<String> {
    if ids.len() == 1 {
        return vec![what.trim().to_owned()];
    }
    // Named pack list: `packs P1, P2, P3a, P3b, P3c, P5a, P5b in that order (§32.4)`
    if let Some(rest) = what.trim().strip_prefix("packs ")
        && let Some((list, suffix)) = rest.split_once(" in that order ")
    {
        let items: Vec<&str> = list.split(',').map(str::trim).collect();
        if items.len() == ids.len() {
            return items
                .into_iter()
                .map(|p| format!("pack {p} {suffix}"))
                .collect();
        }
    }
    // Schema asks range: `schema asks S-1…S-4 in that order (§32.6)`
    if let Some(rest) = what.trim().strip_prefix("schema asks ")
        && let Some((range, suffix)) = rest.split_once(" in that order ")
        && let Some((lo, hi)) = range.split_once('…')
        && let Some((p, start_s)) = lo.rsplit_once('-')
        && let Some((_, end_s)) = hi.rsplit_once('-')
        && let (Ok(a), Ok(b)) = (start_s.parse::<u32>(), end_s.parse::<u32>())
        && (b.saturating_sub(a) + 1) as usize == ids.len()
    {
        return (a..=b)
            .map(|k| format!("schema ask {p}-{k} {suffix}"))
            .collect();
    }
    // Semicolon-separated positional items (UA-FA-1…5, UA-FA-6…8).
    let mut items = split_semicolons(what);
    if items.len() == ids.len() {
        // B3D-WP-14-33: UA-FA-7's request is suffixed "(after UA-FA-6)" when Needed mentions "UA-FA-7 after".
        if needed_cell.contains("UA-FA-7 after") {
            for (id, req) in ids.iter().zip(items.iter_mut()) {
                if id == "UA-FA-7" && !req.ends_with("(after UA-FA-6)") {
                    req.push_str(" (after UA-FA-6)");
                }
            }
        }
        return items;
    }
    vec![what.trim().to_owned(); ids.len()]
}

/// Split a range cell's `Why (anchor)` column per B3D-WP-14-33 and B3D-WP-14-46.
fn expand_anchors(ids: &[String], anchor: &str) -> Vec<String> {
    // B3D-WP-14-46: UA-FA-1…5 anchor cell is shared and copied whole; single-item cells copy to every id.
    vec![clean_cell(anchor); ids.len()]
}

/// Split a range cell's `Forestry until it lands` column per B3D-WP-14-33 and B3D-WP-14-46.
fn expand_fallbacks(ids: &[String], fallback: &str, what: &str) -> Vec<String> {
    if ids.len() == 1 {
        return vec![fallback.trim().to_owned()];
    }
    let parts = split_semicolons(fallback);
    if parts.len() == ids.len() {
        return parts;
    }
    // Labelled items (B3D-WP-14-46): e.g. `labelled twin (§32.5); P5a: ...; P5b: ...`
    let has_labels = parts.iter().any(|p| p.contains(": "));
    if has_labels {
        let mut shared = Vec::new();
        let mut labelled: BTreeMap<String, String> = BTreeMap::new();
        for p in parts {
            if let Some((label, body)) = p.split_once(": ") {
                labelled.insert(label.trim().to_owned(), body.trim().to_owned());
            } else {
                shared.push(p);
            }
        }
        // Map pack labels (P1..P5b) from `what` onto `ids`.
        let pack_labels: Vec<String> = what
            .trim()
            .strip_prefix("packs ")
            .and_then(|r| r.split_once(" in that order"))
            .map(|(list, _)| list.split(',').map(|s| s.trim().to_owned()).collect())
            .unwrap_or_default();
        return ids
            .iter()
            .enumerate()
            .map(|(i, id)| {
                let mut pieces = shared.clone();
                if id == "UA-FSIM-5" {
                    pieces.push("M2 remainder (§32.4 P3c M1–M2)".to_owned());
                }
                if let Some(lbl) = pack_labels.get(i)
                    && let Some(extra) = labelled.get(lbl)
                {
                    pieces.push(extra.clone());
                }
                pieces.join("; ")
            })
            .collect();
    }
    vec![fallback.trim().to_owned(); ids.len()]
}

/// Split a range cell's `Needed` column per B3D-WP-14-33.
fn expand_needed(ids: &[String], needed: &str) -> Vec<String> {
    let t = needed.trim();
    if ids.len() == 1 {
        if let Some((first, _)) = t.split_once('–')
            && ALLOWED_NEEDED.contains(&first.trim())
        {
            return vec![first.trim().to_owned()];
        }
        return vec![t.to_owned()];
    }
    // B3D-WP-14-33 decided per-pack and per-schema-ask schedules.
    if ids.first().map(String::as_str) == Some("UA-FSIM-1") && ids.len() == 7 {
        return ["M1", "M1", "M1", "M2", "M1", "M2", "M3"]
            .into_iter()
            .map(str::to_owned)
            .collect();
    }
    if ids.first().map(String::as_str) == Some("UA-FSIM-8") && ids.len() == 4 {
        return ["M1", "M1", "M2", "M2"]
            .into_iter()
            .map(str::to_owned)
            .collect();
    }
    let base = t
        .split([';', ' '])
        .next()
        .unwrap_or(t)
        .trim()
        .to_owned();
    vec![base; ids.len()]
}

/// Parse and expand the §34.4 table from `parts` into the ordered list of expected FMT-ASK-1 rows.
pub fn expected_from_parts(parts: &[Doc]) -> Result<Vec<ExpectedAsk>, RegError> {
    const HEADER: &str = "| Ask | To | What | Why (anchor) | Forestry until it lands | Needed |";
    let mut table_lines = Vec::new();
    let mut found = false;
    for doc in parts {
        let mut lines = doc.text.lines();
        while let Some(line) = lines.next() {
            if line.trim() == HEADER {
                found = true;
                // Skip separator row `|---|---|---|---|---|---|`.
                let _ = lines.next();
                for row_line in lines.by_ref() {
                    let t = row_line.trim();
                    if !t.starts_with('|') {
                        break;
                    }
                    table_lines.push(t.to_owned());
                }
                break;
            }
        }
        if found {
            break;
        }
    }
    if !found {
        return Err(missing("§34.4 upstream-ask table not found in plan parts"));
    }
    let mut out = Vec::new();
    for line in table_lines {
        let cells: Vec<&str> = line
            .trim_matches('|')
            .split('|')
            .map(str::trim)
            .collect();
        if cells.len() != 6 {
            continue;
        }
        let range = cells[0];
        let target = cells[1];
        let what = cells[2];
        let anchor = cells[3];
        let fallback = cells[4];
        let needed = cells[5];
        let ids = expand_id_range(range).map_err(missing)?;
        let reqs = expand_requests(&ids, what, needed);
        let anchors = expand_anchors(&ids, anchor);
        let fallbacks = expand_fallbacks(&ids, fallback, what);
        let neededs = expand_needed(&ids, needed);
        for i in 0..ids.len() {
            out.push(ExpectedAsk {
                id: ids[i].clone(),
                source_range: range.to_owned(),
                target: target.to_owned(),
                request: reqs[i].clone(),
                anchor: anchors[i].clone(),
                fallback: fallbacks[i].clone(),
                needed: neededs[i].clone(),
            });
        }
    }
    Ok(out)
}

/// Compare `registries/upstream_asks.toml` bytes against the §34.4 table in `parts`.
pub fn check_asks(parts: &[Doc], file: &str, bytes: &[u8]) -> AskCheckOutcome {
    let expected = match expected_from_parts(parts) {
        Ok(e) => e,
        Err(e) => {
            return AskCheckOutcome {
                findings: vec![e],
                ..AskCheckOutcome::default()
            };
        }
    };
    let rows = match decode_asks(file, bytes) {
        Ok(r) => r,
        Err(errs) => {
            return AskCheckOutcome {
                expected: expected.len(),
                findings: errs,
                ..AskCheckOutcome::default()
            };
        }
    };
    let exp_map: BTreeMap<&str, &ExpectedAsk> =
        expected.iter().map(|e| (e.id.as_str(), e)).collect();
    let got_map: BTreeMap<&str, &AskRow> = rows.iter().map(|r| (r.id.as_str(), r)).collect();

    let mut findings = Vec::new();
    let mut omitted = 0usize;
    let mut extra = 0usize;

    for e in &expected {
        match got_map.get(e.id.as_str()) {
            None => {
                omitted += 1;
                findings.push(missing(format!(
                    "{file}: omitted ask `{}` from §34.4 row `{}`",
                    e.id, e.source_range
                )));
            }
            Some(r) => {
                for (field, got, want) in [
                    ("target", r.target.as_str(), e.target.as_str()),
                    ("request", r.request.as_str(), e.request.as_str()),
                    ("anchor", r.anchor.as_str(), e.anchor.as_str()),
                    ("fallback", r.fallback.as_str(), e.fallback.as_str()),
                    ("needed", r.needed.as_str(), e.needed.as_str()),
                ] {
                    if got != want {
                        findings.push(missing(format!(
                            "{file}: ask `{}` field `{field}` differs from §34.4 (`{}`): got `{got}`, expected `{want}`",
                            e.id, e.source_range
                        )));
                    }
                }
            }
        }
    }
    for r in &rows {
        if !exp_map.contains_key(r.id.as_str()) {
            extra += 1;
            findings.push(missing(format!(
                "{file}: extra ask `{}` has no row in §34.4",
                r.id
            )));
        }
    }
    AskCheckOutcome {
        expected: expected.len(),
        present: rows.len(),
        omitted,
        extra,
        findings,
    }
}

/// BD-451 / B3D-WP-14-62: verify every `twin_of <ask id>` row in `corpus/twins/*/manifest.tsv`
/// names a registered FMT-ASK-1 row of `registries/upstream_asks.toml`, refusing FFOREST-REF-539
/// (exit 8) with `(twin pack, manifest path, line, field twin_of)` otherwise.
pub fn check_twin_of(asks_bytes: &[u8], twin_manifests: &[Doc]) -> Vec<RegError> {
    if twin_manifests.is_empty() {
        return Vec::new();
    }
    let Ok(rows) = decode_asks(REGISTRY, asks_bytes) else {
        return Vec::new();
    };
    let valid_ids: BTreeSet<&str> = rows.iter().map(|r| r.id.as_str()).collect();
    let mut findings = Vec::new();
    for doc in twin_manifests {
        let dir_pack = doc
            .file
            .strip_prefix("corpus/twins/")
            .and_then(|rest| rest.split('/').next())
            .unwrap_or(&doc.file);
        let mut pack_id = dir_pack.to_owned();
        for line in doc.text.lines() {
            let trimmed = line.strip_suffix('\r').unwrap_or(line);
            if let Some(rest) = trimmed.strip_prefix("pack_id\t")
                && !rest.is_empty()
            {
                pack_id = rest.to_owned();
                break;
            }
        }
        let mut prev: Option<String> = None;
        for (idx, raw_line) in doc.text.lines().enumerate() {
            let line = raw_line.strip_suffix('\r').unwrap_or(raw_line);
            let cols: Vec<&str> = line.split('\t').collect();
            if cols.first().copied() != Some("twin_of") {
                continue;
            }
            let line_no = idx + 1;
            if cols.len() != 2 || cols[1].trim().is_empty() {
                findings.push(RegError {
                    code: Some(CARD_ROW_MALFORMED),
                    message: format!(
                        "({pack_id}, {}, {line_no}, twin_of): malformed twin_of row",
                        doc.file
                    ),
                });
                continue;
            }
            let ask_id = cols[1];
            if !valid_ids.contains(ask_id) {
                findings.push(RegError {
                    code: Some(CARD_ROW_MALFORMED),
                    message: format!(
                        "({pack_id}, {}, {line_no}, twin_of): `{ask_id}` names no FMT-ASK-1 row in {REGISTRY}",
                        doc.file
                    ),
                });
            }
            if let Some(ref p) = prev
                && p.as_str() >= ask_id
            {
                findings.push(RegError {
                    code: Some(CARD_ROW_MALFORMED),
                    message: format!(
                        "({pack_id}, {}, {line_no}, twin_of): `{ask_id}` is unsorted or duplicate after `{p}`",
                        doc.file
                    ),
                });
            }
            prev = Some(ask_id.to_owned());
        }
    }
    findings
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::registries::{REFUSAL_CODE, load_parts};
    use crate::testkit::splitmix;
    use std::fs;
    use std::path::PathBuf;

    fn repo() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
    }

    fn real_parts() -> Vec<Doc> {
        load_parts(&repo()).expect("plan parts")
    }

    fn real_register() -> String {
        fs::read_to_string(repo().join(REGISTRY)).expect("upstream_asks.toml")
    }

    #[test]
    fn asks_table_expands_to_34_ids() {
        let exp = expected_from_parts(&real_parts()).expect("parse §34.4");
        assert_eq!(exp.len(), 34);
        let ids: Vec<&str> = exp.iter().map(|e| e.id.as_str()).collect();
        let want: Vec<String> = (1..=13)
            .map(|n| format!("UA-FSIM-{n}"))
            .chain((1..=3).map(|n| format!("UA-FSCI-{n}")))
            .chain(["UA-FSQL-1".to_owned(), "UA-FMCP-1".to_owned()])
            .chain((1..=4).map(|n| format!("UA-ASUP-{n}")))
            .chain((1..=10).map(|n| format!("UA-FA-{n}")))
            .chain((1..=2).map(|n| format!("UA-SUITE-{n}")))
            .collect();
        let want_refs: Vec<&str> = want.iter().map(String::as_str).collect();
        assert_eq!(ids, want_refs);
    }

    #[test]
    fn asks_real_register_clean() {
        let text = real_register();
        let o = check_asks(&real_parts(), REGISTRY, text.as_bytes());
        assert!(o.findings.is_empty(), "{:#?}", o.findings);
        assert_eq!((o.expected, o.present, o.omitted, o.extra), (34, 34, 0, 0));
    }

    #[test]
    fn asks_all_drafted_initially() {
        let rows = decode_asks(REGISTRY, real_register().as_bytes()).expect("decodes");
        assert_eq!(rows.len(), 34);
        for r in &rows {
            assert_eq!(r.status, AskStatus::Drafted, "{}", r.id);
            assert!(r.patch_sha256.is_none(), "{}", r.id);
            assert!(r.sent.is_none(), "{}", r.id);
            assert!(r.landed_rev.is_none(), "{}", r.id);
        }
    }

    #[test]
    fn asks_missing_fsim10_refused_528() {
        let text = real_register();
        let start = text.find("[[ask]]\nid = \"UA-FSIM-10\"").expect("UA-FSIM-10");
        let end = text[start + 7..].find("[[ask]]").expect("next") + start + 7;
        let mut edited = String::new();
        edited.push_str(&text[..start]);
        edited.push_str(&text[end..]);
        let o = check_asks(&real_parts(), REGISTRY, edited.as_bytes());
        assert_eq!(o.omitted, 1);
        assert_eq!(o.extra, 0);
        assert!(
            o.findings
                .iter()
                .any(|f| f.code == Some(REFUSAL_CODE) && f.message.contains("UA-FSIM-10") && f.message.contains("UA-FSIM-8…11")),
            "{:#?}",
            o.findings
        );
    }

    #[test]
    fn asks_extra_id_refused_528() {
        let mut edited = real_register();
        edited.push_str(
            "\n[[ask]]\nid = \"UA-FSIM-14\"\ntarget = \"frankensim\"\nrequest = \"extra\"\nanchor = \"§34.4\"\nfallback = \"none\"\nneeded = \"M4\"\nstatus = \"Drafted\"\n",
        );
        let o = check_asks(&real_parts(), REGISTRY, edited.as_bytes());
        assert_eq!(o.extra, 1);
        assert!(
            o.findings
                .iter()
                .any(|f| f.code == Some(REFUSAL_CODE) && f.message.contains("UA-FSIM-14")),
            "{:#?}",
            o.findings
        );
    }

    #[test]
    fn asks_duplicate_id_refused_218() {
        let mut edited = real_register();
        edited.push_str(
            "\n[[ask]]\nid = \"UA-FSCI-2\"\ntarget = \"frankenscipy\"\nrequest = \"dup\"\nanchor = \"§34.4\"\nfallback = \"none\"\nneeded = \"none\"\nstatus = \"Drafted\"\n",
        );
        let errs = decode_asks(REGISTRY, edited.as_bytes()).expect_err("duplicate");
        assert!(
            errs.iter().any(|e| e.code == Some(DECODE_REFUSAL)
                && e.message.contains("UA-FSCI-2")
                && e.message.contains("`id`")),
            "{errs:#?}"
        );
    }

    #[test]
    fn asks_bad_status_refused_218() {
        let edited = real_register().replacen("status = \"Drafted\"", "status = \"Pending\"", 1);
        let errs = decode_asks(REGISTRY, edited.as_bytes()).expect_err("bad status");
        assert!(
            errs.iter().any(|e| e.code == Some(DECODE_REFUSAL)
                && e.message.contains("UA-FSIM-1")
                && e.message.contains("`status`")),
            "{errs:#?}"
        );
    }

    #[test]
    fn asks_bad_needed_refused_218() {
        let edited = real_register().replacen("needed = \"M1\"", "needed = \"M5\"", 1);
        let errs = decode_asks(REGISTRY, edited.as_bytes()).expect_err("bad needed");
        assert!(
            errs.iter().any(|e| e.code == Some(DECODE_REFUSAL)
                && e.message.contains("UA-FSIM-1")
                && e.message.contains("`needed`")),
            "{errs:#?}"
        );
    }

    #[test]
    fn asks_sent_requires_time_218() {
        let bad = real_register().replacen("status = \"Drafted\"", "status = \"Sent\"", 1);
        let errs = decode_asks(REGISTRY, bad.as_bytes()).expect_err("missing sent");
        assert!(
            errs.iter()
                .any(|e| e.code == Some(DECODE_REFUSAL) && e.message.contains("`sent`")),
            "{errs:#?}"
        );
        let ok = real_register().replacen(
            "status = \"Drafted\"",
            "status = \"Sent\"\nsent = \"2027-03-01T00:00:00Z\"",
            1,
        );
        assert!(decode_asks(REGISTRY, ok.as_bytes()).is_ok());
    }

    #[test]
    fn asks_landed_requires_full_rev_218() {
        let bad = real_register().replacen(
            "status = \"Drafted\"",
            "status = \"Landed\"\nsent = \"2027-03-01T00:00:00Z\"\nlanded_rev = \"0123456789\"",
            1,
        );
        let errs = decode_asks(REGISTRY, bad.as_bytes()).expect_err("short rev");
        assert!(
            errs.iter()
                .any(|e| e.code == Some(DECODE_REFUSAL) && e.message.contains("`landed_rev`")),
            "{errs:#?}"
        );
        let ok = real_register().replacen(
            "status = \"Drafted\"",
            "status = \"Landed\"\nsent = \"2027-03-01T00:00:00Z\"\nlanded_rev = \"0123456789abcdef0123456789abcdef01234567\"",
            1,
        );
        assert!(decode_asks(REGISTRY, ok.as_bytes()).is_ok());
    }

    #[test]
    fn asks_patch_sha256_shape_218() {
        for bad_hex in ["a".repeat(63), "A".repeat(64)] {
            let bad = real_register().replacen(
                "status = \"Drafted\"",
                &format!("status = \"Drafted\"\npatch_sha256 = \"{bad_hex}\""),
                1,
            );
            let errs = decode_asks(REGISTRY, bad.as_bytes()).expect_err("bad patch_sha256");
            assert!(
                errs.iter()
                    .any(|e| e.code == Some(DECODE_REFUSAL) && e.message.contains("`patch_sha256`")),
                "{errs:#?}"
            );
        }
        let ok = real_register().replacen(
            "status = \"Drafted\"",
            &format!("status = \"Drafted\"\npatch_sha256 = \"{}\"", "a".repeat(64)),
            1,
        );
        assert!(decode_asks(REGISTRY, ok.as_bytes()).is_ok());
    }

    #[test]
    fn asks_inline_table_refused_527() {
        let mut edited = real_register();
        edited.push_str("\nmeta = { k = \"v\" }\n");
        let errs = decode_asks(REGISTRY, edited.as_bytes()).expect_err("inline table");
        assert!(errs.iter().any(|e| e.code == Some(toml::REFUSAL_CODE)), "{errs:#?}");
    }

    #[test]
    fn asks_cells_match_plan() {
        let edited = real_register().replace(
            "fallback = \"separate ingest (ADR-SUB-03)\"",
            "fallback = \"drifted fallback\"",
        );
        let o = check_asks(&real_parts(), REGISTRY, edited.as_bytes());
        assert!(
            o.findings.iter().any(|f| f.code == Some(REFUSAL_CODE)
                && f.message.contains("UA-FSQL-1")
                && f.message.contains("`fallback`")),
            "{:#?}",
            o.findings
        );
    }

    #[test]
    fn asks_cell_mismatch_fails() {
        let edited = real_register().replace("anchor = \"qmc.rs:22,31\"", "anchor = \"qmc.rs:99\"");
        let o = check_asks(&real_parts(), REGISTRY, edited.as_bytes());
        assert!(
            o.findings.iter().any(|f| f.code == Some(REFUSAL_CODE)
                && f.message.contains("UA-FSIM-13")
                && f.message.contains("`anchor`")),
            "{:#?}",
            o.findings
        );
    }

    #[test]
    fn asks_split_rule_needed_values() {
        let rows = decode_asks(REGISTRY, real_register().as_bytes()).expect("decodes");
        let by: BTreeMap<&str, &AskRow> = rows.iter().map(|r| (r.id.as_str(), r)).collect();
        let fsim_1_7: Vec<&str> = (1..=7)
            .map(|n| by[format!("UA-FSIM-{n}").as_str()].needed.as_str())
            .collect();
        assert_eq!(fsim_1_7, ["M1", "M1", "M1", "M2", "M1", "M2", "M3"]);
        let fsim_8_11: Vec<&str> = (8..=11)
            .map(|n| by[format!("UA-FSIM-{n}").as_str()].needed.as_str())
            .collect();
        assert_eq!(fsim_8_11, ["M1", "M1", "M2", "M2"]);
        for n in 6..=8 {
            assert_eq!(by[format!("UA-FA-{n}").as_str()].needed, "M4");
        }
        assert!(by["UA-FA-7"].request.ends_with("(after UA-FA-6)"));
    }

    #[test]
    fn asks_split_rule_positional() {
        let rows = decode_asks(REGISTRY, real_register().as_bytes()).expect("decodes");
        let by: BTreeMap<&str, &AskRow> = rows.iter().map(|r| (r.id.as_str(), r)).collect();
        assert!(by["UA-FSIM-1"].request.contains("P1"));
        assert!(by["UA-FSIM-8"].request.contains("S-1"));
        assert_eq!(
            by["UA-FA-1"].request,
            "units (short ton, tonne, MBF, m³, cord, CCF, acre, ha, tCO2e)"
        );
        assert_eq!(by["UA-FA-1"].fallback, "money legs + memo (ADR-ACCT-04)");
        assert_eq!(by["UA-FA-5"].request, "close-run cap >16");
        assert_eq!(by["UA-FA-5"].fallback, "two close runs");
        for n in 8..=11 {
            assert_eq!(by[format!("UA-FSIM-{n}").as_str()].anchor, "§32.6 FACT column");
        }
    }

    #[test]
    fn asks_decided_cells_written() {
        let rows = decode_asks(REGISTRY, real_register().as_bytes()).expect("decodes");
        let by: BTreeMap<&str, &AskRow> = rows.iter().map(|r| (r.id.as_str(), r)).collect();
        for n in 1..=4 {
            assert_eq!(
                by[format!("UA-FSIM-{n}").as_str()].fallback,
                "labelled twin (§32.5)"
            );
        }
        assert_eq!(
            by["UA-FSIM-5"].fallback,
            "labelled twin (§32.5); M2 remainder (§32.4 P3c M1–M2)"
        );
        assert_eq!(
            by["UA-FSIM-6"].fallback,
            "labelled twin (§32.5); handbook-fitted surfaces on the landed EMC"
        );
        assert_eq!(
            by["UA-FSIM-7"].fallback,
            "labelled twin (§32.5); no char contrast"
        );
        for n in 1..=5 {
            assert_eq!(
                by[format!("UA-FA-{n}").as_str()].anchor,
                "P3C §25.1; E077, E080, E081"
            );
        }
    }

    #[test]
    fn asks_expansion_roundtrip() {
        let mut state = 0x0045_4454u64;
        for _ in 0..200 {
            let a = 1 + (splitmix(&mut state) % 50) as u32;
            let b = a + (splitmix(&mut state) % (51 - a as u64)) as u32;
            let token = if a == b {
                format!("UA-FSIM-{a}")
            } else {
                format!("UA-FSIM-{a}…{b}")
            };
            let ids = expand_id_range(&token).expect("valid range");
            assert_eq!(ids.len(), (b - a + 1) as usize);
            let drop_idx = (splitmix(&mut state) as usize) % ids.len();
            let dropped = &ids[drop_idx];
            let without: BTreeSet<&str> = ids
                .iter()
                .enumerate()
                .filter(|(i, _)| *i != drop_idx)
                .map(|(_, s)| s.as_str())
                .collect();
            let omitted: Vec<&str> = ids
                .iter()
                .filter(|id| !without.contains(id.as_str()))
                .map(String::as_str)
                .collect();
            assert_eq!(omitted, vec![dropped.as_str()]);
            let extra_id = format!("UA-FSIM-{}", b + 1);
            let mut with_extra: BTreeSet<String> = ids.iter().cloned().collect();
            with_extra.insert(extra_id.clone());
            let orig: BTreeSet<String> = ids.into_iter().collect();
            let extras: Vec<&str> = with_extra
                .difference(&orig)
                .map(String::as_str)
                .collect();
            assert_eq!(extras, vec![extra_id.as_str()]);
        }
    }

    #[test]
    fn twin_of_names_fmt_ask_1_row_and_unknown_refuses_539() {
        let reg = real_register();
        let good = Doc {
            file: "corpus/twins/pine-loblolly-fpl-gtr282-twin/manifest.tsv".to_owned(),
            text: "frankensim.matdb-manifest.v3\npack_id\tpine-loblolly-fpl-gtr282-twin\ntwin_of\tUA-FSIM-1\ntwin_of\tUA-FSIM-2\ntwin_of\tUA-FSIM-3\n".to_owned(),
        };
        assert!(check_twin_of(reg.as_bytes(), &[good]).is_empty());

        let bad = Doc {
            file: "corpus/twins/pine-loblolly-fpl-gtr282-twin/manifest.tsv".to_owned(),
            text: "frankensim.matdb-manifest.v3\npack_id\tpine-loblolly-fpl-gtr282-twin\ntwin_of\tUA-FSIM-999\n".to_owned(),
        };
        let errs = check_twin_of(reg.as_bytes(), &[bad]);
        assert_eq!(errs.len(), 1);
        assert_eq!(errs[0].code, Some(CARD_ROW_MALFORMED));
        assert_eq!(errs[0].exit(), 8);
        let msg = errs[0].to_string();
        assert!(msg.contains("pine-loblolly-fpl-gtr282-twin"), "{msg}");
        assert!(msg.contains("corpus/twins/pine-loblolly-fpl-gtr282-twin/manifest.tsv"), "{msg}");
        assert!(msg.contains(", 3, twin_of"), "{msg}");
    }
}
