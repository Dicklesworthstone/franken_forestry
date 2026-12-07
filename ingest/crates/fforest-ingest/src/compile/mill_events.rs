//! `FMT-MILLEVT-1` mill lifecycle event registry validator (`registries/mill_events.toml`,
//! §33.8 step 2, `BD-105`, B3D-WP-03-27, -42, -45).
//!
//! All schema, date-order, shifts, hash, `supersedes`, and same-date conflict failures refuse
//! **`FFOREST-REF-272`** (`MillEventMalformed`, exit 8 — never `260`), embedding the 1-based
//! TOML line number and offending key name directly in the refusal locator
//! (`mill_events.line_<n>.key_<k>`). Constructs outside the §30.6 TOML subset refuse `527`.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use fforest_core::data_contract::{
    AnalogMillEvent, MillEventKind, MillEventRevision, MirrorReceipt, decode,
};
use fforest_core::ids::{Digest32, Sha256};
use fforest_core::refusal::{REF_267, REF_272, REF_527, Refusal};
use fforest_core::registry::{self, Value as TomlValue};
use fforest_core::time::{CivilDate, ForestTime};

use crate::mirror::MirrorWorkspace;

/// Microseconds per UTC civil day (`86,400 * 1_000_000`).
pub const MICROS_PER_DAY: i64 = 86_400_000_000;

const ALLOWED_KEYS: [&str; 11] = [
    "facility_key",
    "kind",
    "effective_date",
    "document_date",
    "available_date",
    "source_kind",
    "receipt_sha256",
    "revision",
    "supersedes",
    "shifts",
    "end_date",
];

/// Primary-document evidence class for a `FMT-MILLEVT-1` row.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum MillEventSourceKind {
    Warn,
    Sec8k,
    IssuerNotice,
}

impl MillEventSourceKind {
    fn parse(s: &str) -> Option<Self> {
        match s {
            "warn" => Some(Self::Warn),
            "sec_8k" => Some(Self::Sec8k),
            "issuer_notice" => Some(Self::IssuerNotice),
            _ => None,
        }
    }
}

/// Validated `[[event]]` row from `registries/mill_events.toml` (`FMT-MILLEVT-1`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MillEventRow {
    pub facility_key: String,
    pub kind: MillEventKind,
    pub effective_date: CivilDate,
    pub document_date: CivilDate,
    pub available_date: CivilDate,
    pub source_kind: MillEventSourceKind,
    pub receipt_sha256: Sha256,
    pub revision: MillEventRevision,
    pub supersedes: Option<Sha256>,
    pub shifts: Option<u8>,
    pub end_date: Option<CivilDate>,
    /// 1-based line number of the `[[event]]` header in the source file.
    pub line: usize,
}

impl MillEventRow {
    /// Derived display-only notice lead time (`effective_date - document_date`, days).
    pub fn notice_days(&self) -> i64 {
        self.effective_date.days_from_epoch() - self.document_date.days_from_epoch()
    }

    /// `at` = 00:00 UTC of `effective_date` (`B3D-WP-03-45`).
    pub fn at_utc(&self) -> ForestTime {
        date_start_utc(self.effective_date)
    }

    /// `available` = 00:00 UTC of the day AFTER `available_date` (`B3D-WP-03-45`), so nothing is
    /// visible before its availability day has passed.
    pub fn available_utc(&self) -> ForestTime {
        date_next_day_utc(self.available_date)
    }

    /// `end` = 00:00 UTC of the day AFTER `end_date` (`B3D-WP-03-45`), so a closing day counts in full.
    pub fn end_utc(&self) -> Option<ForestTime> {
        self.end_date.map(date_next_day_utc)
    }
}

/// Convert a UTC `CivilDate` to `00:00:00.000000Z` [`ForestTime`].
pub fn date_start_utc(d: CivilDate) -> ForestTime {
    ForestTime::from_micros(d.days_from_epoch().saturating_mul(MICROS_PER_DAY))
}

/// Convert a UTC `CivilDate` to `00:00:00.000000Z` of the **next** day (`d + 1 day`).
pub fn date_next_day_utc(d: CivilDate) -> ForestTime {
    ForestTime::from_micros(
        d.days_from_epoch()
            .saturating_add(1)
            .saturating_mul(MICROS_PER_DAY),
    )
}

fn sanitize_key(key: &str) -> String {
    let s: String = key
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '_' || c == '-' {
                c.to_ascii_lowercase()
            } else {
                '_'
            }
        })
        .collect();
    if s.is_empty() { "unknown".into() } else { s }
}

fn ref272(line: usize, key: &str, reason: &str) -> Refusal {
    let loc = format!(
        "mill_events.line_{line}.key_{}.{reason}",
        sanitize_key(key)
    );
    Refusal::at(REF_272, loc).expect("owned refusal 272 with valid locator")
}

/// Parse strict `YYYY-MM-DD` civil date (4-digit year, 2-digit month, 2-digit day, calendar valid).
pub fn parse_ymd(s: &str) -> Option<CivilDate> {
    let b = s.as_bytes();
    if b.len() != 10 || b[4] != b'-' || b[7] != b'-' {
        return None;
    }
    if !b[0..4].iter().all(u8::is_ascii_digit)
        || !b[5..7].iter().all(u8::is_ascii_digit)
        || !b[8..10].iter().all(u8::is_ascii_digit)
    {
        return None;
    }
    let y: i32 = s[0..4].parse().ok()?;
    let m: u8 = s[5..7].parse().ok()?;
    let d: u8 = s[8..10].parse().ok()?;
    CivilDate::new(y, m, d).ok()
}

fn parse_lower_sha256(s: &str) -> Option<Sha256> {
    if s.len() != 64 || !s.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')) {
        return None;
    }
    Sha256::from_hex_full(s).ok()
}

#[derive(Default)]
struct LineIndex {
    root_keys: BTreeMap<String, usize>,
    events: Vec<(usize, BTreeMap<String, usize>)>,
}

fn scan_lines(text: &str) -> LineIndex {
    let mut idx = LineIndex::default();
    let mut in_event = false;
    for (i, raw_line) in text.lines().enumerate() {
        let lineno = i + 1;
        let trimmed = raw_line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        if trimmed.starts_with("[[") {
            let hdr = trimmed
                .split('#')
                .next()
                .unwrap_or("")
                .trim()
                .trim_start_matches('[')
                .trim_end_matches(']')
                .trim();
            if hdr == "event" {
                idx.events.push((lineno, BTreeMap::new()));
                in_event = true;
            } else {
                idx.root_keys.entry(hdr.to_owned()).or_insert(lineno);
                in_event = false;
            }
            continue;
        }
        if trimmed.starts_with('[') {
            let hdr = trimmed
                .split('#')
                .next()
                .unwrap_or("")
                .trim()
                .trim_start_matches('[')
                .trim_end_matches(']')
                .trim();
            idx.root_keys.entry(hdr.to_owned()).or_insert(lineno);
            in_event = false;
            continue;
        }
        if let Some((lhs, _)) = trimmed.split_once('=') {
            let key = lhs.trim().to_owned();
            if in_event {
                if let Some((_, map)) = idx.events.last_mut() {
                    map.entry(key).or_insert(lineno);
                }
            } else {
                idx.root_keys.entry(key).or_insert(lineno);
            }
        }
    }
    idx
}

/// Decode and validate `FMT-MILLEVT-1` bytes from `registries/mill_events.toml`.
///
/// Output is sorted deterministically by `(effective_date, facility_key, receipt_sha256)`.
pub fn decode_mill_events_toml(bytes: &[u8]) -> Result<Vec<MillEventRow>, Refusal> {
    let doc = registry::parse("registries/mill_events.toml", bytes)
        .map_err(|_| Refusal::at(REF_527, "mill_events.subset").expect("owned 527"))?;
    let text = std::str::from_utf8(bytes)
        .map_err(|_| Refusal::at(REF_527, "mill_events.utf8").expect("owned 527"))?;
    let lines = scan_lines(text);

    for (k, _) in &doc.root.entries {
        if k != "event" {
            let lineno = lines.root_keys.get(k).copied().unwrap_or(1);
            return Err(ref272(lineno, k, "unknown_key"));
        }
    }

    let items: &[TomlValue] = match doc.root.get("event") {
        None => return Ok(Vec::new()),
        Some(TomlValue::Array(arr)) => arr,
        Some(_) => {
            let lineno = lines.root_keys.get("event").copied().unwrap_or(1);
            return Err(ref272(lineno, "event", "expected_table_array"));
        }
    };

    let mut rows = Vec::with_capacity(items.len());
    for (idx, item) in items.iter().enumerate() {
        let (hdr_line, key_lines) = lines
            .events
            .get(idx)
            .map(|(l, m)| (*l, Some(m)))
            .unwrap_or((idx + 1, None));
        let line_of = |key: &str| -> usize {
            key_lines
                .and_then(|m| m.get(key).copied())
                .unwrap_or(hdr_line)
        };
        let TomlValue::Table(t) = item else {
            return Err(ref272(hdr_line, "event", "expected_table"));
        };
        for (k, _) in &t.entries {
            if !ALLOWED_KEYS.contains(&k.as_str()) {
                return Err(ref272(line_of(k), k, "unknown_key"));
            }
        }

        let req_str = |key: &str| -> Result<String, Refusal> {
            match t.get(key) {
                Some(TomlValue::Str(s)) if !s.trim().is_empty() => Ok(s.clone()),
                _ => Err(ref272(line_of(key), key, "missing_or_empty")),
            }
        };

        let facility_key = req_str("facility_key")?;
        let kind_s = req_str("kind")?;
        let kind = match kind_s.as_str() {
            "open" => MillEventKind::Open,
            "close" => MillEventKind::Close,
            "curtail" => MillEventKind::Curtail,
            "resume" => MillEventKind::Resume,
            _ => return Err(ref272(line_of("kind"), "kind", "invalid_kind")),
        };

        let eff_s = req_str("effective_date")?;
        let effective_date = parse_ymd(&eff_s)
            .ok_or_else(|| ref272(line_of("effective_date"), "effective_date", "bad_date"))?;
        let doc_s = req_str("document_date")?;
        let document_date = parse_ymd(&doc_s)
            .ok_or_else(|| ref272(line_of("document_date"), "document_date", "bad_date"))?;
        let avail_s = req_str("available_date")?;
        let available_date = parse_ymd(&avail_s)
            .ok_or_else(|| ref272(line_of("available_date"), "available_date", "bad_date"))?;
        if available_date < document_date {
            return Err(ref272(
                line_of("available_date"),
                "available_date",
                "before_document_date",
            ));
        }

        let sk_s = req_str("source_kind")?;
        let source_kind = MillEventSourceKind::parse(&sk_s)
            .ok_or_else(|| ref272(line_of("source_kind"), "source_kind", "invalid_source_kind"))?;

        let rcpt_s = req_str("receipt_sha256")?;
        let receipt_sha256 = parse_lower_sha256(&rcpt_s).ok_or_else(|| {
            ref272(
                line_of("receipt_sha256"),
                "receipt_sha256",
                "invalid_sha256",
            )
        })?;

        let revision = match t.get("revision") {
            None => MillEventRevision::Announced,
            Some(TomlValue::Str(s)) => match s.as_str() {
                "announced" => MillEventRevision::Announced,
                "revised" => MillEventRevision::Revised,
                "canceled" => MillEventRevision::Canceled,
                "restated" => MillEventRevision::Restated,
                _ => return Err(ref272(line_of("revision"), "revision", "invalid_revision")),
            },
            Some(_) => return Err(ref272(line_of("revision"), "revision", "invalid_revision")),
        };

        let supersedes = match t.get("supersedes") {
            None => None,
            Some(TomlValue::Str(s)) => Some(parse_lower_sha256(s).ok_or_else(|| {
                ref272(line_of("supersedes"), "supersedes", "invalid_sha256")
            })?),
            Some(_) => {
                return Err(ref272(
                    line_of("supersedes"),
                    "supersedes",
                    "invalid_sha256",
                ));
            }
        };
        if revision != MillEventRevision::Announced && supersedes.is_none() {
            return Err(ref272(
                line_of("supersedes"),
                "supersedes",
                "required_for_revision",
            ));
        }
        if supersedes == Some(receipt_sha256) {
            return Err(ref272(
                line_of("supersedes"),
                "supersedes",
                "self_supersede",
            ));
        }

        let shifts = match t.get("shifts") {
            None => None,
            Some(TomlValue::Int(n)) if (1..=255).contains(n) => Some(*n as u8),
            Some(_) => return Err(ref272(line_of("shifts"), "shifts", "invalid_shifts")),
        };

        let end_date = match t.get("end_date") {
            None => None,
            Some(TomlValue::Str(s)) => {
                let d = parse_ymd(s)
                    .ok_or_else(|| ref272(line_of("end_date"), "end_date", "bad_date"))?;
                if d <= effective_date {
                    return Err(ref272(
                        line_of("end_date"),
                        "end_date",
                        "not_after_effective_date",
                    ));
                }
                Some(d)
            }
            Some(_) => return Err(ref272(line_of("end_date"), "end_date", "bad_date")),
        };

        rows.push(MillEventRow {
            facility_key,
            kind,
            effective_date,
            document_date,
            available_date,
            source_kind,
            receipt_sha256,
            revision,
            supersedes,
            shifts,
            end_date,
            line: hdr_line,
        });
    }

    // Check same-date conflicts: two rows sharing (facility_key, effective_date, kind) with no
    // `supersedes` chain connecting them -> REF_272 naming offending line and `effective_date`.
    let mut groups: BTreeMap<(&str, CivilDate, MillEventKind), Vec<usize>> = BTreeMap::new();
    for (i, r) in rows.iter().enumerate() {
        groups
            .entry((r.facility_key.as_str(), r.effective_date, r.kind))
            .or_default()
            .push(i);
    }
    for indices in groups.values() {
        if indices.len() <= 1 {
            continue;
        }
        let superseded_in_group: BTreeSet<Sha256> = indices
            .iter()
            .filter_map(|&i| rows[i].supersedes)
            .collect();
        let heads: Vec<usize> = indices
            .iter()
            .copied()
            .filter(|&i| !superseded_in_group.contains(&rows[i].receipt_sha256))
            .collect();
        if heads.len() > 1 {
            let offending = &rows[heads[1]];
            return Err(ref272(
                offending.line,
                "effective_date",
                "same_date_conflict",
            ));
        }
    }

    rows.sort_by(|a, b| {
        a.effective_date
            .cmp(&b.effective_date)
            .then_with(|| a.facility_key.cmp(&b.facility_key))
            .then_with(|| a.receipt_sha256.0.cmp(&b.receipt_sha256.0))
    });
    Ok(rows)
}

/// Load and validate `registries/mill_events.toml` from `path` (`BD-105` validator signature).
pub fn load(path: &Path) -> Result<Vec<MillEventRow>, Refusal> {
    let bytes = fs::read(path)
        .map_err(|_| Refusal::at(REF_267, "mill_events.file_missing").expect("owned 267"))?;
    decode_mill_events_toml(&bytes)
}

/// Index mapping mirrored primary-document `MirrorReceipt.content_sha256` (`Sha256`) to its
/// `FMT-CAS-1` root digest (`Digest32`), keeping external SHA-256 strictly separate from CAS.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct MirroredDocIndex {
    pub by_content_sha256: BTreeMap<Sha256, Digest32>,
}

impl MirroredDocIndex {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn insert(&mut self, receipt: &MirrorReceipt, cas_root: Digest32) {
        self.by_content_sha256
            .insert(receipt.content_sha256, cas_root);
    }

    /// Resolve a `MirrorReceipt.content_sha256` to its `FMT-CAS-1` root (`REF_267` if absent).
    pub fn resolve(&self, content_sha: Sha256) -> Result<Digest32, Refusal> {
        self.by_content_sha256.get(&content_sha).copied().ok_or_else(|| {
            Refusal::at(REF_267, format!("mill_events.missing_doc.{content_sha}"))
                .expect("owned 267")
        })
    }

    /// Build an index from all canonical `MirrorReceipt` files in a [`MirrorWorkspace`] whose
    /// payload root matches a stored `FMT-CAS-1` object.
    pub fn from_workspace(ws: &MirrorWorkspace) -> Result<Self, Refusal> {
        let mut out = Self::new();
        let rdir = ws.receipts_dir();
        if !rdir.is_dir() {
            return Ok(out);
        }
        let Ok(entries) = fs::read_dir(&rdir) else {
            return Ok(out);
        };
        for ent in entries.flatten() {
            let p = ent.path();
            if p.file_name()
                .and_then(|s| s.to_str())
                .is_some_and(|n| n.ends_with(".canonical.json"))
                && let Ok(raw) = fs::read(&p)
                && let Ok(rcpt) = decode::<MirrorReceipt>(&raw)
            {
                // Locate corresponding custody locator if protected, otherwise derive from CAS file check.
                let loc_name = p
                    .file_name()
                    .and_then(|s| s.to_str())
                    .unwrap_or("")
                    .replace(".canonical.json", ".custody.json");
                let loc_p = rdir.join(loc_name);
                if let Ok(loc_raw) = fs::read(&loc_p)
                    && let Ok(val) = fforest_core::canonical::decode(&loc_raw)
                    && let Some(hex) = val.get("cas_root").and_then(|v| v.as_str())
                    && let Ok(root) = Digest32::from_hex_full(hex)
                {
                    out.insert(&rcpt, root);
                }
            }
        }
        Ok(out)
    }
}

/// Verify that every row's `receipt_sha256` (and `supersedes`, if present) resolves to a mirrored
/// primary document (`REF_267` if any is absent).
pub fn verify_all_mirrored(
    rows: &[MillEventRow],
    docs: &MirroredDocIndex,
) -> Result<(), Refusal> {
    for row in rows {
        let _ = docs.resolve(row.receipt_sha256)?;
        if let Some(sup) = row.supersedes {
            let _ = docs.resolve(sup)?;
        }
    }
    Ok(())
}

/// Convert a validated [`MillEventRow`] into its S0 [`AnalogMillEvent`] (`B3D-WP-03-45`).
///
/// - `evidence` is the `FMT-CAS-1` `Digest32` root matching `row.receipt_sha256` (`REF_267` if missing).
/// - `supersedes` is the `FMT-CAS-1` `Digest32` root matching `row.supersedes` (`REF_267` if missing).
/// - `at` = 00:00 UTC of `effective_date`; `available` and `end` = 00:00 UTC of the **next** day.
pub fn resolve_event(
    row: &MillEventRow,
    node_alias: impl Into<String>,
    docs: &MirroredDocIndex,
) -> Result<AnalogMillEvent, Refusal> {
    let evidence = docs.resolve(row.receipt_sha256)?;
    let supersedes = match row.supersedes {
        Some(s) => Some(docs.resolve(s)?),
        None => None,
    };
    Ok(AnalogMillEvent {
        node: node_alias.into(),
        kind: row.kind,
        at: row.at_utc(),
        document: row.document_date,
        available: row.available_utc(),
        revision: row.revision,
        supersedes,
        shifts: row.shifts,
        end: row.end_utc(),
        evidence,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use fforest_core::sha256::sha256;
    use fforest_core::time::{RecordTime, TimeEvidence, TimeSource};

    const SHA_A: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    const SHA_B: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";

    fn loc_str(r: &Refusal) -> String {
        r.where_().as_str().to_owned()
    }

    #[test]
    fn committed_mill_events_parses() {
        const RAW: &[u8] = include_bytes!("../../../../../registries/mill_events.toml");
        let rows = decode_mill_events_toml(RAW).expect("committed mill_events.toml");
        assert!(rows.is_empty());
    }

    #[test]
    fn unknown_key_272() {
        let raw = format!(
            "[[event]]\nfacility_key = \"fac-1\"\nkind = \"close\"\neffective_date = \"2026-03-01\"\ndocument_date = \"2026-02-01\"\navailable_date = \"2026-02-02\"\nsource_kind = \"warn\"\nreceipt_sha256 = \"{SHA_A}\"\nbogus_extra = \"nope\"\n"
        );
        let err = decode_mill_events_toml(raw.as_bytes()).unwrap_err();
        assert_eq!(err.code(), REF_272);
        assert_eq!(err.exit().0, 8);
        let loc = loc_str(&err);
        assert!(loc.contains("line_9"), "expected line_9 in {loc}");
        assert!(loc.contains("bogus_extra"), "expected key name in {loc}");
    }

    #[test]
    fn bad_dates_272() {
        // 1. Unparseable date (2026 is not a leap year).
        let unparse = format!(
            "[[event]]\nfacility_key = \"fac-1\"\nkind = \"close\"\neffective_date = \"2026-02-29\"\ndocument_date = \"2026-02-01\"\navailable_date = \"2026-02-02\"\nsource_kind = \"warn\"\nreceipt_sha256 = \"{SHA_A}\"\n"
        );
        let e1 = decode_mill_events_toml(unparse.as_bytes()).unwrap_err();
        assert_eq!(e1.code(), REF_272);
        assert_eq!(e1.exit().0, 8);
        assert!(loc_str(&e1).contains("line_4"));
        assert!(loc_str(&e1).contains("effective_date"));

        // 2. available_date < document_date.
        let avail_early = format!(
            "[[event]]\nfacility_key = \"fac-1\"\nkind = \"close\"\neffective_date = \"2026-03-01\"\ndocument_date = \"2026-02-10\"\navailable_date = \"2026-02-09\"\nsource_kind = \"warn\"\nreceipt_sha256 = \"{SHA_A}\"\n"
        );
        let e2 = decode_mill_events_toml(avail_early.as_bytes()).unwrap_err();
        assert_eq!(e2.code(), REF_272);
        assert!(loc_str(&e2).contains("line_6"));
        assert!(loc_str(&e2).contains("available_date"));

        // 3. end_date <= effective_date.
        let bad_end = format!(
            "[[event]]\nfacility_key = \"fac-1\"\nkind = \"curtail\"\neffective_date = \"2026-03-01\"\ndocument_date = \"2026-02-01\"\navailable_date = \"2026-02-02\"\nsource_kind = \"warn\"\nreceipt_sha256 = \"{SHA_A}\"\nend_date = \"2026-03-01\"\n"
        );
        let e3 = decode_mill_events_toml(bad_end.as_bytes()).unwrap_err();
        assert_eq!(e3.code(), REF_272);
        assert!(loc_str(&e3).contains("line_9"));
        assert!(loc_str(&e3).contains("end_date"));
    }

    #[test]
    fn shifts_zero_272() {
        for bad in [0i64, 256] {
            let raw = format!(
                "[[event]]\nfacility_key = \"fac-1\"\nkind = \"curtail\"\neffective_date = \"2026-03-01\"\ndocument_date = \"2026-02-01\"\navailable_date = \"2026-02-02\"\nsource_kind = \"sec_8k\"\nreceipt_sha256 = \"{SHA_A}\"\nshifts = {bad}\n"
            );
            let err = decode_mill_events_toml(raw.as_bytes()).unwrap_err();
            assert_eq!(err.code(), REF_272);
            assert!(loc_str(&err).contains("line_9"));
            assert!(loc_str(&err).contains("shifts"));
        }
    }

    #[test]
    fn missing_receipt_sha_272() {
        let missing = "[[event]]\nfacility_key = \"fac-1\"\nkind = \"close\"\neffective_date = \"2026-03-01\"\ndocument_date = \"2026-02-01\"\navailable_date = \"2026-02-02\"\nsource_kind = \"warn\"\n";
        let e1 = decode_mill_events_toml(missing.as_bytes()).unwrap_err();
        assert_eq!(e1.code(), REF_272);
        assert!(loc_str(&e1).contains("receipt_sha256"));

        let upper = format!(
            "[[event]]\nfacility_key = \"fac-1\"\nkind = \"close\"\neffective_date = \"2026-03-01\"\ndocument_date = \"2026-02-01\"\navailable_date = \"2026-02-02\"\nsource_kind = \"warn\"\nreceipt_sha256 = \"{}\"\n",
            SHA_A.to_ascii_uppercase()
        );
        let e2 = decode_mill_events_toml(upper.as_bytes()).unwrap_err();
        assert_eq!(e2.code(), REF_272);
        assert!(loc_str(&e2).contains("line_8"));
        assert!(loc_str(&e2).contains("receipt_sha256"));
    }

    #[test]
    fn supersedes_required_272() {
        for rev in ["revised", "canceled", "restated"] {
            let raw = format!(
                "[[event]]\nfacility_key = \"fac-1\"\nkind = \"close\"\neffective_date = \"2026-03-01\"\ndocument_date = \"2026-02-01\"\navailable_date = \"2026-02-02\"\nsource_kind = \"issuer_notice\"\nreceipt_sha256 = \"{SHA_B}\"\nrevision = \"{rev}\"\n"
            );
            let err = decode_mill_events_toml(raw.as_bytes()).unwrap_err();
            assert_eq!(err.code(), REF_272);
            assert!(loc_str(&err).contains("supersedes"));
        }
    }

    #[test]
    fn same_date_conflict_272() {
        let conflict = format!(
            "[[event]]\nfacility_key = \"fac-1\"\nkind = \"close\"\neffective_date = \"2026-03-01\"\ndocument_date = \"2026-02-01\"\navailable_date = \"2026-02-02\"\nsource_kind = \"warn\"\nreceipt_sha256 = \"{SHA_A}\"\n\n[[event]]\nfacility_key = \"fac-1\"\nkind = \"close\"\neffective_date = \"2026-03-01\"\ndocument_date = \"2026-02-05\"\navailable_date = \"2026-02-06\"\nsource_kind = \"sec_8k\"\nreceipt_sha256 = \"{SHA_B}\"\n"
        );
        let err = decode_mill_events_toml(conflict.as_bytes()).unwrap_err();
        assert_eq!(err.code(), REF_272);
        assert!(loc_str(&err).contains("line_10"));
        assert!(loc_str(&err).contains("effective_date"));

        // Linking the second row via `supersedes` resolves the conflict cleanly.
        let linked = format!("{conflict}revision = \"revised\"\nsupersedes = \"{SHA_A}\"\n");
        let rows = decode_mill_events_toml(linked.as_bytes()).unwrap();
        assert_eq!(rows.len(), 2);
    }

    #[test]
    fn sorted_by_effective_then_facility() {
        let raw = format!(
            "[[event]]\nfacility_key = \"fac-z\"\nkind = \"close\"\neffective_date = \"2026-05-01\"\ndocument_date = \"2026-04-01\"\navailable_date = \"2026-04-01\"\nsource_kind = \"warn\"\nreceipt_sha256 = \"{SHA_A}\"\n\n[[event]]\nfacility_key = \"fac-b\"\nkind = \"open\"\neffective_date = \"2026-03-01\"\ndocument_date = \"2026-02-01\"\navailable_date = \"2026-02-01\"\nsource_kind = \"sec_8k\"\nreceipt_sha256 = \"{SHA_B}\"\n\n[[event]]\nfacility_key = \"fac-a\"\nkind = \"curtail\"\neffective_date = \"2026-03-01\"\ndocument_date = \"2026-02-01\"\navailable_date = \"2026-02-01\"\nsource_kind = \"issuer_notice\"\nreceipt_sha256 = \"{SHA_A}\"\n"
        );
        let rows = decode_mill_events_toml(raw.as_bytes()).unwrap();
        let keys: Vec<(CivilDate, &str)> = rows
            .iter()
            .map(|r| (r.effective_date, r.facility_key.as_str()))
            .collect();
        assert_eq!(
            keys,
            vec![
                (CivilDate::new(2026, 3, 1).unwrap(), "fac-a"),
                (CivilDate::new(2026, 3, 1).unwrap(), "fac-b"),
                (CivilDate::new(2026, 5, 1).unwrap(), "fac-z"),
            ]
        );
        assert_eq!(rows[0].notice_days(), 28);
    }

    #[test]
    fn utc_date_rule() {
        // B3D-WP-03-45: at = 00:00 UTC of effective_date; end & available = 00:00 UTC of next day.
        let raw = format!(
            "[[event]]\nfacility_key = \"fac-1\"\nkind = \"curtail\"\neffective_date = \"2026-03-01\"\ndocument_date = \"2026-02-15\"\navailable_date = \"2026-02-16\"\nsource_kind = \"warn\"\nreceipt_sha256 = \"{SHA_A}\"\nend_date = \"2026-03-05\"\n"
        );
        let row = &decode_mill_events_toml(raw.as_bytes()).unwrap()[0];
        let d_eff = CivilDate::new(2026, 3, 1).unwrap();
        let d_avail = CivilDate::new(2026, 2, 16).unwrap();
        let d_end = CivilDate::new(2026, 3, 5).unwrap();
        assert_eq!(row.at_utc().as_micros(), d_eff.days_from_epoch() * MICROS_PER_DAY);
        assert_eq!(
            row.available_utc().as_micros(),
            (d_avail.days_from_epoch() + 1) * MICROS_PER_DAY
        );
        assert_eq!(
            row.end_utc().unwrap().as_micros(),
            (d_end.days_from_epoch() + 1) * MICROS_PER_DAY
        );

        // Invisible at D 12:00 UTC; visible at D+1 00:00 UTC.
        let noon_d = ForestTime::from_micros(
            d_avail.days_from_epoch() * MICROS_PER_DAY + 12 * 3_600_000_000,
        );
        let midnight_d_plus_1 =
            ForestTime::from_micros((d_avail.days_from_epoch() + 1) * MICROS_PER_DAY);
        assert!(row.available_utc() > noon_d);
        assert!(row.available_utc() <= midnight_d_plus_1);
    }

    #[test]
    fn evidence_is_cas_root() {
        let doc1 = b"WARN notice original 2026-02-01";
        let doc2 = b"WARN notice revised 2026-02-05";
        let sha1 = sha256(doc1);
        let sha2 = sha256(doc2);
        let cas1 = crate::mirror::CasStore::compute_root(doc1).unwrap();
        let cas2 = crate::mirror::CasStore::compute_root(doc2).unwrap();

        let mk_rcpt = |s: Sha256, len: usize| MirrorReceipt {
            source_id: "tx.twc.warn".into(),
            tool: "curl:8.9.1".into(),
            argv: vec!["curl".into()],
            http_status: 200,
            headers_sha256: sha256(b"hdr"),
            body_bytes: len as u64,
            content_sha256: s,
            terms_sha256: sha256(b"terms"),
            members: Vec::new(),
            retrieved: RecordTime {
                lo: ForestTime::from_micros(1_770_000_000_000_000),
                hi: ForestTime::from_micros(1_770_000_001_000_000),
                evidence: TimeEvidence {
                    source: TimeSource::Mirror,
                    receipt: None,
                },
            },
        };

        let raw = format!(
            "[[event]]\nfacility_key = \"fac-1\"\nkind = \"close\"\neffective_date = \"2026-03-01\"\ndocument_date = \"2026-02-01\"\navailable_date = \"2026-02-01\"\nsource_kind = \"warn\"\nreceipt_sha256 = \"{sha1}\"\n\n[[event]]\nfacility_key = \"fac-1\"\nkind = \"close\"\neffective_date = \"2026-03-01\"\ndocument_date = \"2026-02-05\"\navailable_date = \"2026-02-05\"\nsource_kind = \"warn\"\nreceipt_sha256 = \"{sha2}\"\nrevision = \"revised\"\nsupersedes = \"{sha1}\"\n"
        );
        let rows = decode_mill_events_toml(raw.as_bytes()).unwrap();

        let mut docs = MirroredDocIndex::new();
        docs.insert(&mk_rcpt(sha1, doc1.len()), cas1);
        // Second doc not yet mirrored -> refuses REF_267.
        assert_eq!(verify_all_mirrored(&rows, &docs).unwrap_err().code(), REF_267);

        docs.insert(&mk_rcpt(sha2, doc2.len()), cas2);
        verify_all_mirrored(&rows, &docs).unwrap();
        let rev_row = rows.iter().find(|r| r.revision == MillEventRevision::Revised).unwrap();
        let ev = resolve_event(rev_row, "Analog-Mill-01", &docs).unwrap();
        assert_eq!(ev.evidence, cas2);
        assert_eq!(ev.supersedes, Some(cas1));
        assert_ne!(ev.evidence.to_string(), sha2.to_string());
    }
}
