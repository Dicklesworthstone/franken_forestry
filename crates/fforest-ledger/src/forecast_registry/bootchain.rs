//! §10.7 S1 `FMT-BOOTCHAIN-1` reader and main-side bootstrap importer (BD-289;
//! B3D-WP-02a-02/-13, B3D-WP-02b-12, B3D-WP-03-09/-10/-52, B3D-WP-08-01/-20/-32/-34/-65).
//!
//! Imports BD-116's UTF-8 NDJSON bootstrap chain into `CELL-FCST`:
//! - Strict P-8 canonical re-encoding of every line, `ForecastRecordSansWorld` body, and
//!   `info/<hex>.json` file (`FFOREST-REF-218` aborts and commits nothing).
//! - Sequential `seq` + `prev` hash-chain verification (`218`).
//! - Daily `GitReceive` receipt verification via BD-068's `GitReceiveToken` Ed25519 verifier
//!   against pinned `WitnessKeys` (`218` on bad signature/manifest/unknown key; no TOFU).
//! - First-covering-receipt attachment; uncovered trailing lines deferred cleanly.
//! - INV-FCST-1 & info-set snapshot gate checks (`FFOREST-REF-225`: line bytes retained in CAS,
//!   reported with `seq`, never receives a `Registration` record; rest of chain still imports).
//! - Same-batch baseline digest → `ForecastId` mapping (`FFOREST-REF-224` on cross-batch/missing).
//! - Atomic one-transaction-per-batch commit (`Witness` record carrying the covering `BootReceipt`
//!   line bytes + `Registration` records binding `(ForecastId, line_digest, seq, batch,
//!   receipt_line_digest)`), preserving original `BootReceipt.at` witness bounds forever.

use super::baselines::check_same_tx_baselines;
use super::snapshot_import::{ImportedSnapshot, first_publication, list_imported_snapshots};
use super::{FcstRegistry, map_store_err_to_refusal};
use crate::cas::CasStore;
use crate::ledger::store::{CommitPoint, check_author_required};
use crate::ledger::{ExpectedHead, LedgerRecord, RecordKind, record_digest};
use crate::witness::{self, GitReceiveToken, WitnessKind};
use fforest_core::canonical::{self, Canonical, Error as CanonicalError, Value, obj, require_fields, variant};
use fforest_core::ids::{CELL_FCST, Digest32, ForecastId, QuestionId, Sha256, StudyId};
use fforest_core::refusal::{REF_218, REF_224, REF_225, Refusal};
use fforest_core::time::{ForestTime, TimeBounds, TimeSource};
use fforest_verify::forecast::{
    ForecastRecord, Question, RegistrationRule, decode_v2, decode_without_world, encode_v2,
    encode_without_world, forecast_id, require_predictive_law_for_record,
};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io;
use std::path::Path;

/// BLAKE3 `derive_key` context for one `FMT-BOOTCHAIN-1` NDJSON line without its trailing LF.
pub const FORMAT_BOOTCHAIN_LINE: &str = "FMT-BOOTCHAIN-1/line";
/// BLAKE3 `derive_key` context for `info/<hex>.json` and `BootReceipt.info_sets`.
pub const FORMAT_BOOTCHAIN_INFO: &str = "FMT-BOOTCHAIN-1/info";
/// BLAKE3 `derive_key` context for a `BootReceipt`'s `GitReceive` manifest over
/// canonical P-8 `[head_seq, head, info_sets]`.
pub const FORMAT_BOOTCHAIN_RECEIPT: &str = "FMT-BOOTCHAIN-1/receipt";

// ------------------------------------------------------------------------------------------------ §10.7 Verbatim Reader Types

/// §10.7 `FMT-BOOTCHAIN-1` NDJSON line.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BootLine {
    pub seq: u64,
    pub prev: Digest32,
    pub body: BootBody,
}

/// §10.7 `FMT-BOOTCHAIN-1` line body.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum BootBody {
    Forecast { batch: u64, record: BootRecord },
    Receipt(BootReceipt),
}

/// §10.7 `FMT-FCST-2` P-8 body minus `world` (serialized in P-8 as a lowercase hex string).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BootRecord(pub Vec<u8>);

/// §10.7 M0 daily `GitReceive` witness receipt line body.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BootReceipt {
    pub head_seq: u64,
    pub head: Digest32,
    pub info_sets: Digest32,
    pub witness: WitnessKind,
    pub token: Vec<u8>,
    pub at: TimeBounds,
}

fn bytes_to_lower_hex(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        out.push(HEX[(b >> 4) as usize] as char);
        out.push(HEX[(b & 0x0f) as usize] as char);
    }
    out
}

fn lower_hex_to_bytes(s: &str, field: &str) -> Result<Vec<u8>, CanonicalError> {
    if !s.len().is_multiple_of(2)
        || !s
            .bytes()
            .all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
    {
        return Err(CanonicalError::new(
            0,
            format!("{field} must be even-length lowercase hex"),
        ));
    }
    let mut out = Vec::with_capacity(s.len() / 2);
    for chunk in s.as_bytes().as_chunks::<2>().0 {
        let hi = hex_nibble(chunk[0]);
        let lo = hex_nibble(chunk[1]);
        out.push((hi << 4) | lo);
    }
    Ok(out)
}

const fn hex_nibble(b: u8) -> u8 {
    match b {
        b'0'..=b'9' => b - b'0',
        b'a'..=b'f' => b - b'a' + 10,
        _ => 0,
    }
}

fn witness_kind_to_value(kind: WitnessKind) -> Value {
    Value::str(match kind {
        WitnessKind::GitReceive => "GitReceive",
        WitnessKind::Rfc3161Tsa => "Rfc3161Tsa",
        WitnessKind::HarnessVirtual => "HarnessVirtual",
    })
}

fn witness_kind_from_value(value: &Value) -> Result<WitnessKind, CanonicalError> {
    match value.as_str() {
        Some("GitReceive") => Ok(WitnessKind::GitReceive),
        Some("Rfc3161Tsa") => Ok(WitnessKind::Rfc3161Tsa),
        Some("HarnessVirtual") => Ok(WitnessKind::HarnessVirtual),
        _ => Err(CanonicalError::new(0, "unknown WitnessKind variant")),
    }
}

impl Canonical for BootRecord {
    fn to_value(&self) -> Value {
        Value::Str(bytes_to_lower_hex(&self.0))
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        let s = value
            .as_str()
            .ok_or_else(|| CanonicalError::new(0, "BootRecord must be a lowercase hex string"))?;
        Ok(Self(lower_hex_to_bytes(s, "BootRecord")?))
    }
}

impl Canonical for BootReceipt {
    fn to_value(&self) -> Value {
        obj([
            ("at", self.at.to_value()),
            ("head", self.head.to_value()),
            ("head_seq", self.head_seq.to_value()),
            ("info_sets", self.info_sets.to_value()),
            ("token", Value::Str(bytes_to_lower_hex(&self.token))),
            ("witness", witness_kind_to_value(self.witness)),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        require_fields(
            value,
            &["at", "head", "head_seq", "info_sets", "token", "witness"],
        )?;
        let token_hex = value
            .get("token")
            .and_then(Value::as_str)
            .ok_or_else(|| CanonicalError::new(0, "BootReceipt.token must be a hex string"))?;
        Ok(Self {
            head_seq: u64::from_value(value.get("head_seq").expect("checked"))?,
            head: Digest32::from_value(value.get("head").expect("checked"))?,
            info_sets: Digest32::from_value(value.get("info_sets").expect("checked"))?,
            witness: witness_kind_from_value(value.get("witness").expect("checked"))?,
            token: lower_hex_to_bytes(token_hex, "BootReceipt.token")?,
            at: TimeBounds::from_value(value.get("at").expect("checked"))?,
        })
    }
}

impl Canonical for BootBody {
    fn to_value(&self) -> Value {
        match self {
            Self::Forecast { batch, record } => variant(
                "Forecast",
                obj([("batch", batch.to_value()), ("record", record.to_value())]),
            ),
            Self::Receipt(receipt) => variant("Receipt", receipt.to_value()),
        }
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        let fields = value
            .as_object()
            .filter(|f| f.len() == 1)
            .ok_or_else(|| CanonicalError::new(0, "BootBody must be a single-key variant object"))?;
        let (tag, payload) = &fields[0];
        match tag.as_str() {
            "Forecast" => {
                require_fields(payload, &["batch", "record"])?;
                Ok(Self::Forecast {
                    batch: u64::from_value(payload.get("batch").expect("checked"))?,
                    record: BootRecord::from_value(payload.get("record").expect("checked"))?,
                })
            }
            "Receipt" => Ok(Self::Receipt(BootReceipt::from_value(payload)?)),
            _ => Err(CanonicalError::new(0, "unknown BootBody variant")),
        }
    }
}

impl Canonical for BootLine {
    fn to_value(&self) -> Value {
        obj([
            ("body", self.body.to_value()),
            ("prev", self.prev.to_value()),
            ("seq", self.seq.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        require_fields(value, &["body", "prev", "seq"])?;
        Ok(Self {
            seq: u64::from_value(value.get("seq").expect("checked"))?,
            prev: Digest32::from_value(value.get("prev").expect("checked"))?,
            body: BootBody::from_value(value.get("body").expect("checked"))?,
        })
    }
}

fn ref_218(where_: &str) -> Refusal {
    Refusal::at(REF_218, where_).expect("owned refusal 218")
}

fn ref_224(reason: &str) -> Refusal {
    Refusal::at(REF_224, format!("forecast.224/{reason}")).expect("owned refusal 224")
}

fn ref_225(where_: &str) -> Refusal {
    Refusal::at(REF_225, where_).expect("owned refusal 225")
}

// ------------------------------------------------------------------------------------------------ Derivations & Codecs

/// Compute the §10.7 line digest = `BLAKE3 derive_key("FMT-BOOTCHAIN-1/line")` over the raw line
/// bytes without its trailing LF.
pub fn line_digest(raw_without_lf: &[u8]) -> Digest32 {
    Digest32::derive(FORMAT_BOOTCHAIN_LINE, raw_without_lf)
}

/// Encode sorted unique `Sha256` snapshot hashes as a canonical P-8 JSON array (`info/<hex>.json`).
pub fn encode_info_set_file(sorted_shas: &[Sha256]) -> Result<Vec<u8>, Refusal> {
    if sorted_shas.windows(2).any(|w| w[0] >= w[1]) {
        return Err(ref_218("bootchain.info_set.not_sorted_unique"));
    }
    let val = Value::Array(sorted_shas.iter().map(|s| s.to_value()).collect());
    canonical::encode(&val).map_err(|_| ref_218("bootchain.info_set.encode"))
}

/// Compute `derive_key("FMT-BOOTCHAIN-1/info")` over the canonical P-8 JSON array of sorted
/// `FMT-SNAP-1` `sha256` values.
pub fn info_set_digest(sorted_shas: &[Sha256]) -> Result<Digest32, Refusal> {
    let bytes = encode_info_set_file(sorted_shas)?;
    Ok(Digest32::derive(FORMAT_BOOTCHAIN_INFO, &bytes))
}

/// Compute `BootReceipt.info_sets` = `derive_key("FMT-BOOTCHAIN-1/info")` over the canonical P-8
/// JSON array of sorted unique `info_set` digests covered since the previous receipt.
pub fn receipt_info_sets_digest(sorted_info_sets: &[Digest32]) -> Result<Digest32, Refusal> {
    if sorted_info_sets.windows(2).any(|w| w[0] >= w[1]) {
        return Err(ref_218("bootchain.receipt.info_sets_not_sorted"));
    }
    let val = Value::Array(sorted_info_sets.iter().map(|d| d.to_value()).collect());
    let bytes = canonical::encode(&val).map_err(|_| ref_218("bootchain.receipt.info_sets_encode"))?;
    Ok(Digest32::derive(FORMAT_BOOTCHAIN_INFO, &bytes))
}

/// Compute the `BootReceipt` manifest = `derive_key("FMT-BOOTCHAIN-1/receipt")` over the
/// canonical P-8 JSON array `[head_seq, head, info_sets]` (B3D-WP-03-09).
pub fn bootreceipt_manifest(head_seq: u64, head: Digest32, info_sets: Digest32) -> Digest32 {
    let val = Value::Array(vec![
        head_seq.to_value(),
        head.to_value(),
        info_sets.to_value(),
    ]);
    let bytes = canonical::encode(&val).expect("BootReceipt manifest P-8 encoding is infallible");
    Digest32::derive(FORMAT_BOOTCHAIN_RECEIPT, &bytes)
}

/// Encode a [`BootLine`] to canonical P-8 JSON bytes (without trailing LF).
pub fn encode_boot_line(line: &BootLine) -> Result<Vec<u8>, Refusal> {
    canonical::encode(&line.to_value()).map_err(|_| ref_218("bootchain.line.encode"))
}

/// Strictly decode one `FMT-BOOTCHAIN-1` line (without trailing LF); re-encoding MUST reproduce
/// the exact input bytes, else `FFOREST-REF-218` (exit 8).
pub fn decode_boot_line(raw_without_lf: &[u8]) -> Result<BootLine, Refusal> {
    let val = canonical::decode(raw_without_lf).map_err(|_| ref_218("bootchain.line.decode"))?;
    let line = BootLine::from_value(&val).map_err(|_| ref_218("bootchain.line.schema"))?;
    let reencoded = encode_boot_line(&line)?;
    if reencoded != raw_without_lf {
        return Err(ref_218("bootchain.line.noncanonical"));
    }
    Ok(line)
}

// ------------------------------------------------------------------------------------------------ Archive Drill Verification (B3D-WP-03-52)

/// Owner-provided archive drill inputs checked at import (B3D-WP-03-52).
#[derive(Clone, Debug, Default)]
pub struct ArchiveInputs {
    /// Set of verified BD-115 `MirrorReceipt.content_sha256` capture hashes.
    pub capture_sha256s: BTreeSet<Sha256>,
    /// `docs/delivery/archive_drill/<stream_id>.csv` files keyed by `stream_id`.
    pub stream_csvs: BTreeMap<String, Vec<u8>>,
    /// Optional `docs/delivery/archive_drill/ids.csv` mapping stream ids to week-2 typed ids.
    pub ids_csv: Option<Vec<u8>>,
}

/// One row of `docs/delivery/archive_drill/ids.csv` (B3D-WP-03-52).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct IdMappingRow {
    pub stream_id: String,
    pub resolver_id: String,
    pub lane_id: String,
    pub series_id: String,
    pub region_id: String,
}

// The archive drill uses one record per physical line. In particular a quoted
// outcome name may contain commas, and a broken quote must not consume another sale.
fn archive_fields(line: &str) -> Result<Vec<String>, Refusal> {
    let mut chars = line.chars().peekable();
    let mut fields = Vec::new();
    loop {
        let mut field = String::new();
        if chars.next_if_eq(&'"').is_some() {
            loop {
                match chars.next() {
                    Some('"') if chars.next_if_eq(&'"').is_some() => field.push('"'),
                    Some('"') => break,
                    Some(c) => field.push(c),
                    None => return Err(ref_218("bootchain.archive.quote")),
                }
            }
        } else {
            while let Some(c) = chars.next_if(|c| *c != ',') {
                field.push(c);
            }
        }
        fields.push(field.trim().to_owned());
        match chars.next() {
            None => return Ok(fields),
            Some(',') => {}
            _ => return Err(ref_218("bootchain.archive.quote")),
        }
    }
}

fn archive_ids(raw: &[u8]) -> Result<Vec<IdMappingRow>, Refusal> {
    let text = std::str::from_utf8(raw).map_err(|_| ref_218("bootchain.archive.ids_utf8"))?;
    let mut lines = text.lines().filter(|line| !line.trim().is_empty());
    let header = lines
        .next()
        .ok_or_else(|| ref_218("bootchain.archive.ids_empty"))?;
    if archive_fields(header)?
        != [
            "stream_id",
            "resolver_id",
            "lane_id",
            "series_id",
            "region_id",
        ]
    {
        return Err(ref_218("bootchain.archive.ids_header"));
    }
    let mut mappings = Vec::new();
    let mut seen = BTreeSet::new();
    for line in lines {
        let cells = archive_fields(line)?;
        if cells.len() != 5 || cells.iter().any(String::is_empty) {
            return Err(ref_218("bootchain.archive.ids_row"));
        }
        let stream = &cells[0];
        if stream.contains(['/', '\\', '\0']) || !seen.insert(stream.clone()) {
            return Err(ref_218("bootchain.archive.ids_stream"));
        }
        mappings.push(IdMappingRow {
            stream_id: stream.clone(),
            resolver_id: cells[1].clone(),
            lane_id: cells[2].clone(),
            series_id: cells[3].clone(),
            region_id: cells[4].clone(),
        });
    }
    if mappings.is_empty() {
        return Err(ref_218("bootchain.archive.ids_empty"));
    }
    Ok(mappings)
}

impl ArchiveInputs {
    /// Freeze the same three inputs as the BD-116 archive drill before opening
    /// the store. Import checks these bytes again without reopening any paths.
    pub fn load(directory: &Path, ids: &Path, receipts: &Path) -> Result<Self, Refusal> {
        let ids_csv = read_regular_file(ids, "bootchain.archive.read_ids")?;
        let mappings = archive_ids(&ids_csv)?;
        let raw = read_regular_file(receipts, "bootchain.archive.read_receipts")?;
        let bytes = raw.strip_suffix(b"\n").unwrap_or(&raw);
        let array = canonical::decode(bytes).map_err(|_| ref_218("bootchain.archive.receipts"))?;
        let items = array
            .as_array()
            .ok_or_else(|| ref_218("bootchain.archive.receipts"))?;
        let mut capture_sha256s = BTreeSet::new();
        for item in items {
            capture_sha256s.insert(
                Sha256::from_value(item)
                    .map_err(|_| ref_218("bootchain.archive.capture_sha256"))?,
            );
        }
        let mut stream_csvs = BTreeMap::new();
        for mapping in mappings {
            let name = mapping.stream_id;
            let csv = read_regular_file(
                &directory.join(format!("{name}.csv")),
                "bootchain.archive.read_stream",
            )?;
            stream_csvs.insert(name, csv);
        }
        let inputs = Self {
            capture_sha256s,
            stream_csvs,
            ids_csv: Some(ids_csv),
        };
        verify_archive_drill(&inputs)?;
        Ok(inputs)
    }
}

fn archive_quarter(date: &str) -> Option<String> {
    let mut parts = date.split('-');
    let year: i32 = parts.next()?.parse().ok()?;
    let month = parts.next()?.parse().ok()?;
    let day = parts.next()?.parse().ok()?;
    let civil = fforest_core::time::CivilDate::new(year, month, day).ok()?;
    if date.len() != 10 || year < 1 || civil.to_string() != date {
        return None;
    }
    Some(format!("{year:04}Q{}", (month - 1) / 3 + 1))
}

// As in fpivot.load_archive_stream_csv, check the inputs before balancing
// quarters. These numbers are never used to score or register a forecast.
fn check_archive_row(row: &BTreeMap<&str, &str>) -> Result<(), Refusal> {
    for col in [
        "stream_id",
        "quarter",
        "outcome_id",
        "date",
        "value",
        "unit",
        "content_sha256",
        "locator",
    ] {
        if row.get(col).is_none_or(|v| v.is_empty()) {
            return Err(ref_218("bootchain.archive.csv_row"));
        }
    }
    if archive_quarter(row["date"]).as_deref() != Some(row["quarter"]) {
        return Err(ref_218("bootchain.archive.bad_quarter"));
    }
    let number = |s: &str| {
        s.parse::<f64>()
            .ok()
            .filter(|v| v.is_finite())
            .ok_or_else(|| ref_218("bootchain.archive.bad_number"))
    };
    number(row["value"])?;
    match (row.get("baseline_score"), row.get("forecast_score")) {
        (None, None) => {}
        (Some(base), Some(forecast)) => {
            if !(number(base)? - number(forecast)?).is_finite() {
                return Err(ref_218("bootchain.archive.bad_score"));
            }
        }
        _ => return Err(ref_218("bootchain.archive.bad_score")),
    }
    if let Some(span) = row.get("span")
        && !span.is_empty()
        && number(span)? <= 0.0
    {
        return Err(ref_218("bootchain.archive.bad_span"));
    }
    Ok(())
}

/// Re-derive and verify archive drill CSVs and `ids.csv` at import (B3D-WP-03-52):
/// any cited 64-hex digest not in `capture_sha256s`, or any malformed CSV row, refuses `218`.
pub fn verify_archive_drill(inputs: &ArchiveInputs) -> Result<Vec<IdMappingRow>, Refusal> {
    let mappings = match &inputs.ids_csv {
        Some(raw) => {
            let rows = archive_ids(raw)?;
            if rows.len() != inputs.stream_csvs.len()
                || rows
                    .iter()
                    .any(|row| !inputs.stream_csvs.contains_key(&row.stream_id))
            {
                return Err(ref_218("bootchain.archive.stream_roster"));
            }
            rows
        }
        None => Vec::new(),
    };
    for (stream_id, raw) in &inputs.stream_csvs {
        let text = std::str::from_utf8(raw).map_err(|_| ref_218("bootchain.archive.csv_utf8"))?;
        let mut lines = text.lines().filter(|line| !line.trim().is_empty());
        let header = lines
            .next()
            .ok_or_else(|| ref_218("bootchain.archive.csv_empty"))?;
        let cols = archive_fields(header)?;
        let names: BTreeSet<&str> = cols.iter().map(String::as_str).collect();
        if names.len() != cols.len()
            || names.contains("")
            || (names.contains("sha256") && names.contains("content_sha256"))
        {
            return Err(ref_218("bootchain.archive.csv_header"));
        }
        let mut outcomes = BTreeSet::new();
        let mut lines = lines.peekable();
        if lines.peek().is_none() {
            return Err(ref_218("bootchain.archive.csv_empty"));
        }
        for line in lines {
            let cells = archive_fields(line)?;
            if cells.len() != cols.len() {
                return Err(ref_218("bootchain.archive.csv_row"));
            }
            let row: BTreeMap<_, _> = cols
                .iter()
                .map(String::as_str)
                .zip(cells.iter().map(String::as_str))
                .collect();
            if inputs.ids_csv.is_some() {
                check_archive_row(&row)?;
            }
            if row
                .get("stream_id")
                .is_some_and(|&id| id != stream_id.as_str())
            {
                return Err(ref_218("bootchain.archive.stream_mismatch"));
            }
            if row
                .get("outcome_id")
                .is_some_and(|&id| !outcomes.insert(id.to_owned()))
            {
                return Err(ref_218("bootchain.archive.duplicate"));
            }
            let digest = row
                .get("content_sha256")
                .or_else(|| row.get("sha256"))
                .ok_or_else(|| ref_218("bootchain.archive.missing_sha256_col"))?;
            let sha = Sha256::from_hex_full(digest)
                .map_err(|_| ref_218("bootchain.archive.bad_sha256"))?;
            if !inputs.capture_sha256s.contains(&sha) {
                return Err(ref_218("bootchain.archive.digest_not_capture"));
            }
        }
    }

    Ok(mappings)
}

fn check_archive_identity(
    mappings: &[IdMappingRow],
    record: &fforest_verify::forecast::ForecastRecordSansWorld,
) -> Result<(), Refusal> {
    // Match the Python registrar's frozen row, never a mix of columns from
    // different streams. An import without an ids table keeps its old behavior.
    if !mappings.is_empty()
        && (record.lane != record.segment.lane
            || !mappings.iter().any(|row| {
                row.resolver_id == record.resolver.as_str()
                    && row.lane_id == record.lane.as_str()
                    && row.region_id == record.segment.region.as_str()
            }))
    {
        return Err(ref_218("bootchain.ids.stream"));
    }
    Ok(())
}

// ------------------------------------------------------------------------------------------------ CELL-FCST Registration Binding (B3D-WP-08-65)

/// Canonical P-8 `CELL-FCST` `RecordKind::Registration` CAS body committed for each imported
/// `FMT-BOOTCHAIN-1` forecast (B3D-WP-08-65).
///
/// Binds `(forecast_id, line_digest, seq, batch, receipt_line_digest)` alongside the exact
/// reconstructed `FMT-FCST-2` bytes (`record_hex`) and its CAS root (`record_root`) so both pure
/// BD-064 projections and BD-282 eligibility reads operate directly on committed ledger bytes
/// without ever substituting import time for `BootReceipt.at`.
#[derive(Clone, Debug, PartialEq)]
pub struct BootRegistrationBinding {
    pub batch: u64,
    pub forecast_id: ForecastId,
    pub line_digest: Digest32,
    pub receipt_line_digest: Digest32,
    pub record_root: Digest32,
    pub seq: u64,
    pub record: ForecastRecord,
}

/// Encode a [`BootRegistrationBinding`] to canonical P-8 JSON bytes.
pub fn encode_boot_registration(binding: &BootRegistrationBinding) -> Result<Vec<u8>, Refusal> {
    let record_bytes = encode_v2(&binding.record)?;
    if forecast_id(&record_bytes) != binding.forecast_id {
        return Err(ref_218("bootchain.binding.forecast_id_mismatch"));
    }
    let val = obj([
        ("batch", binding.batch.to_value()),
        ("boot_import", Value::Bool(true)),
        ("forecast_id", binding.forecast_id.to_value()),
        ("line_digest", binding.line_digest.to_value()),
        ("receipt_line_digest", binding.receipt_line_digest.to_value()),
        ("record_hex", Value::Str(bytes_to_lower_hex(&record_bytes))),
        ("record_root", binding.record_root.to_value()),
        ("seq", binding.seq.to_value()),
    ]);
    canonical::encode(&val).map_err(|_| ref_218("bootchain.binding.encode"))
}

/// Attempt to decode `bytes` as a [`BootRegistrationBinding`]. Returns `Ok(None)` if `bytes` is a
/// plain `FMT-FCST-2` forecast body (does not carry `"boot_import": true`), or `Err(218)` if
/// malformed or inconsistent.
pub fn try_decode_boot_registration(bytes: &[u8]) -> Result<Option<BootRegistrationBinding>, Refusal> {
    let val = canonical::decode(bytes).map_err(|_| ref_218("bootchain.binding.decode"))?;
    if val.get("boot_import") != Some(&Value::Bool(true)) {
        return Ok(None);
    }
    require_fields(
        &val,
        &[
            "batch",
            "boot_import",
            "forecast_id",
            "line_digest",
            "receipt_line_digest",
            "record_hex",
            "record_root",
            "seq",
        ],
    )
    .map_err(|_| ref_218("bootchain.binding.fields"))?;
    let batch = u64::from_value(val.get("batch").expect("checked"))
        .map_err(|_| ref_218("bootchain.binding.batch"))?;
    let fid = ForecastId::from_value(val.get("forecast_id").expect("checked"))
        .map_err(|_| ref_218("bootchain.binding.forecast_id"))?;
    let line_dig = Digest32::from_value(val.get("line_digest").expect("checked"))
        .map_err(|_| ref_218("bootchain.binding.line_digest"))?;
    let receipt_line_dig = Digest32::from_value(val.get("receipt_line_digest").expect("checked"))
        .map_err(|_| ref_218("bootchain.binding.receipt_line_digest"))?;
    let record_root = Digest32::from_value(val.get("record_root").expect("checked"))
        .map_err(|_| ref_218("bootchain.binding.record_root"))?;
    let seq = u64::from_value(val.get("seq").expect("checked"))
        .map_err(|_| ref_218("bootchain.binding.seq"))?;
    let rec_hex = val
        .get("record_hex")
        .and_then(Value::as_str)
        .ok_or_else(|| ref_218("bootchain.binding.record_hex"))?;
    let rec_bytes = lower_hex_to_bytes(rec_hex, "record_hex")
        .map_err(|_| ref_218("bootchain.binding.record_hex_parse"))?;
    let record = decode_v2(&rec_bytes)?;
    if forecast_id(&rec_bytes) != fid {
        return Err(ref_218("bootchain.binding.id_verify"));
    }
    let binding = BootRegistrationBinding {
        batch,
        forecast_id: fid,
        line_digest: line_dig,
        receipt_line_digest: receipt_line_dig,
        record_root,
        seq,
        record,
    };
    if encode_boot_registration(&binding)? != bytes {
        return Err(ref_218("bootchain.binding.noncanonical"));
    }
    Ok(Some(binding))
}

// ------------------------------------------------------------------------------------------------ Import API & Reports

/// One line rejected at import for INV-FCST-1 / unsnapshotted info-set (`FFOREST-REF-225`, exit 3).
/// Its raw bytes remain retained in CAS; it never receives a `Registration` record.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct IneligibleBootLine {
    pub seq: u64,
    pub batch: u64,
    pub line_digest: Digest32,
    pub refusal: Refusal,
}

/// One forecast successfully imported (or matched idempotently) from `FMT-BOOTCHAIN-1`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ImportedBootForecast {
    pub seq: u64,
    pub batch: u64,
    pub line_digest: Digest32,
    pub receipt_line_digest: Digest32,
    pub forecast_id: ForecastId,
    pub study_id: Option<StudyId>,
    pub witness_bounds: TimeBounds,
}

/// Structured report returned by [`import`] and [`import_observed`].
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BootImportReport {
    pub imported: Vec<ImportedBootForecast>,
    pub already_present: Vec<ForecastId>,
    pub ineligible: Vec<IneligibleBootLine>,
    pub deferred_seqs: Vec<u64>,
    pub stored_cas_digests: Vec<Digest32>,
    pub archive_ids: Vec<IdMappingRow>,
}

/// Optional contextual inputs for [`import`].
#[derive(Clone, Debug, Default)]
pub struct BootImportOptions<'a> {
    /// Question metadata (`QuestionId -> Question`) enabling `first_publication` availability
    /// lookups for `Availability` and `Strict` INV-FCST-1 checks.
    pub questions: Option<&'a BTreeMap<QuestionId, Question>>,
    /// Optional owner archive drill inputs (`stream_id.csv`, `ids.csv`, BD-115 `content_sha256`s).
    pub archive: Option<&'a ArchiveInputs>,
}

struct ParsedLine {
    raw: Vec<u8>,
    digest: Digest32,
    line: BootLine,
}

struct VerifiedForecastLine {
    seq: u64,
    batch: u64,
    line_digest: Digest32,
    sans_world: fforest_verify::forecast::ForecastRecordSansWorld,
    info_shas: Vec<Sha256>,
    info_file_bytes: Vec<u8>,
}

struct VerifiedReceiptLine {
    line_digest: Digest32,
    receipt: BootReceipt,
    manifest: Digest32,
}

fn read_regular_file(path: &Path, where_: &str) -> Result<Vec<u8>, Refusal> {
    let meta = fs::symlink_metadata(path).map_err(|_| ref_218(where_))?;
    if meta.file_type().is_symlink() || !meta.is_file() {
        return Err(ref_218(where_));
    }
    fs::read(path).map_err(|_| ref_218(where_))
}

/// Import a `FMT-BOOTCHAIN-1` directory (`chain.ndjson` + `info/<hex>.json`) into `CELL-FCST`
/// (BD-289 §10.7 steps 1–10).
pub fn import(
    reg: &mut FcstRegistry,
    chain_dir: &Path,
    expected: ExpectedHead,
    opts: &BootImportOptions<'_>,
) -> Result<BootImportReport, Refusal> {
    import_observed(reg, chain_dir, expected, opts, |_| Ok(()))
}

/// Same as [`import`], exposing `observe` on BD-060's 7 [`CommitPoint`] boundaries for atomic
/// crash-injection tests (`batch_is_one_transaction`).
pub fn import_observed(
    reg: &mut FcstRegistry,
    chain_dir: &Path,
    expected: ExpectedHead,
    opts: &BootImportOptions<'_>,
    mut observe: impl FnMut(CommitPoint) -> io::Result<()>,
) -> Result<BootImportReport, Refusal> {
    // Step 0: Archive drill re-derivation check (B3D-WP-03-52; 218 aborts before touching ledger).
    let archive_ids = match opts.archive {
        Some(archive) => verify_archive_drill(archive)?,
        None => Vec::new(),
    };

    // Step 1: Read LF-ended UTF-8 lines and verify exact P-8 canonical round-trip (218).
    let chain_path = chain_dir.join("chain.ndjson");
    let raw_chain = read_regular_file(&chain_path, "bootchain.read_chain")?;
    if raw_chain.is_empty() {
        return Ok(BootImportReport {
            imported: Vec::new(),
            already_present: Vec::new(),
            ineligible: Vec::new(),
            deferred_seqs: Vec::new(),
            stored_cas_digests: Vec::new(),
            archive_ids,
        });
    }
    if !raw_chain.ends_with(b"\n") {
        return Err(ref_218("bootchain.missing_trailing_lf"));
    }

    let mut parsed_lines: Vec<ParsedLine> = Vec::new();
    let mut expected_prev = Digest32([0u8; 32]);
    let mut line_digests: Vec<Digest32> = Vec::new();

    for (idx, slice) in raw_chain[..raw_chain.len() - 1].split(|&b| b == b'\n').enumerate() {
        if slice.is_empty() || slice.contains(&b'\r') {
            return Err(ref_218("bootchain.empty_or_crlf_line"));
        }
        let line = decode_boot_line(slice)?;
        // Step 2: Check sequential seq and prev link (218 aborts, commits nothing).
        if line.seq != idx as u64 {
            return Err(ref_218("bootchain.seq_gap"));
        }
        if line.prev != expected_prev {
            return Err(ref_218("bootchain.broken_prev"));
        }
        let dig = line_digest(slice);
        expected_prev = dig;
        line_digests.push(dig);
        parsed_lines.push(ParsedLine {
            raw: slice.to_vec(),
            digest: dig,
            line,
        });
    }

    // Steps 3, 4, 5: Validate every Forecast body, info/<hex>.json file, and Receipt line BEFORE
    // committing anything so any 218 corruption aborts with zero ledger writes.
    let mut forecast_lines: Vec<VerifiedForecastLine> = Vec::new();
    let mut receipt_lines: Vec<VerifiedReceiptLine> = Vec::new();
    let mut info_sets_by_seq: BTreeMap<u64, Digest32> = BTreeMap::new();
    let mut prev_receipt_head_seq: Option<u64> = None;

    for pl in &parsed_lines {
        match &pl.line.body {
            BootBody::Forecast { batch, record } => {
                // Step 3: Decode & re-encode FMT-FCST-2 without world (218).
                let sans = decode_without_world(&record.0)?;
                let reencoded = encode_without_world(&sans)?;
                if reencoded != record.0 {
                    return Err(ref_218("bootchain.record.reencode_mismatch"));
                }
                check_archive_identity(&archive_ids, &sans)?;

                // Step 4: Verify info/<hex>.json rehashes under FMT-BOOTCHAIN-1/info (218).
                let info_hex = sans.info_set.0.to_hex();
                let info_path = chain_dir.join("info").join(format!("{info_hex}.json"));
                let info_bytes = read_regular_file(&info_path, "bootchain.info.read")?;
                let info_val = canonical::decode(&info_bytes)
                    .map_err(|_| ref_218("bootchain.info.decode"))?;
                let arr = info_val
                    .as_array()
                    .ok_or_else(|| ref_218("bootchain.info.not_array"))?;
                let mut shas = Vec::with_capacity(arr.len());
                for item in arr {
                    let s = Sha256::from_value(item)
                        .map_err(|_| ref_218("bootchain.info.bad_sha256"))?;
                    shas.push(s);
                }
                let canonical_info_bytes = encode_info_set_file(&shas)?;
                if canonical_info_bytes != info_bytes {
                    return Err(ref_218("bootchain.info.noncanonical"));
                }
                let computed_info_dig = Digest32::derive(FORMAT_BOOTCHAIN_INFO, &info_bytes);
                if computed_info_dig != sans.info_set.0 {
                    return Err(ref_218("bootchain.info.rehash_mismatch"));
                }

                info_sets_by_seq.insert(pl.line.seq, sans.info_set.0);
                forecast_lines.push(VerifiedForecastLine {
                    seq: pl.line.seq,
                    batch: *batch,
                    line_digest: pl.digest,
                    sans_world: sans,
                    info_shas: shas,
                    info_file_bytes: info_bytes,
                });
            }
            BootBody::Receipt(receipt) => {
                // Step 5: Verify receipt head_seq, head, info_sets, witness kind, token manifest,
                // at == [received, received], and Ed25519 signature via BD-068 (218).
                if receipt.head_seq >= pl.line.seq {
                    return Err(ref_218("bootchain.receipt.head_seq_not_prior"));
                }
                let head_idx = usize::try_from(receipt.head_seq)
                    .map_err(|_| ref_218("bootchain.receipt.head_seq_range"))?;
                let actual_head = *line_digests
                    .get(head_idx)
                    .ok_or_else(|| ref_218("bootchain.receipt.head_seq_oob"))?;
                if receipt.head != actual_head {
                    return Err(ref_218("bootchain.receipt.head_digest_mismatch"));
                }
                if let Some(prev_head) = prev_receipt_head_seq
                    && receipt.head_seq < prev_head
                {
                    return Err(ref_218("bootchain.receipt.head_seq_regressed"));
                }

                // Recompute info_sets over forecast lines strictly after prev_receipt_head_seq
                // and <= receipt.head_seq.
                let mut covered_info_sets: BTreeSet<Digest32> = BTreeSet::new();
                for (&f_seq, &info_dig) in &info_sets_by_seq {
                    let after_prev = prev_receipt_head_seq.is_none_or(|p| f_seq > p);
                    if after_prev && f_seq <= receipt.head_seq {
                        covered_info_sets.insert(info_dig);
                    }
                }
                let sorted_vec: Vec<Digest32> = covered_info_sets.into_iter().collect();
                let recomputed_info_sets = receipt_info_sets_digest(&sorted_vec)?;
                if recomputed_info_sets != receipt.info_sets {
                    return Err(ref_218("bootchain.receipt.info_sets_mismatch"));
                }

                if receipt.witness != WitnessKind::GitReceive {
                    return Err(ref_218("bootchain.receipt.witness_must_be_git_receive"));
                }

                let expected_manifest =
                    bootreceipt_manifest(receipt.head_seq, receipt.head, receipt.info_sets);
                let token = GitReceiveToken::decode(&receipt.token)
                    .map_err(|_| ref_218("bootchain.receipt.token_decode"))?;
                if token.manifest != expected_manifest {
                    return Err(ref_218("bootchain.receipt.manifest_mismatch"));
                }
                if receipt.at.lo != token.received
                    || receipt.at.hi != token.received
                    || receipt.at.evidence.source != TimeSource::Witness
                {
                    return Err(ref_218("bootchain.receipt.at_mismatch"));
                }
                let Some(key_row) = reg.witness_keys().lookup(reg.witness_remote(), &token.key_id)
                else {
                    return Err(ref_218("bootchain.receipt.unknown_key"));
                };
                token
                    .verify_signature(&key_row.ed25519_pub)
                    .map_err(|_| ref_218("bootchain.receipt.bad_signature"))?;

                prev_receipt_head_seq = Some(receipt.head_seq);
                receipt_lines.push(VerifiedReceiptLine {
                    line_digest: pl.digest,
                    receipt: receipt.clone(),
                    manifest: expected_manifest,
                });
            }
        }
    }

    // Verify metadata for the entire chain before retaining inputs or
    // committing the first batch. Retries must check the same evidence.
    let questions = reg.registration_questions(
        &reg.build_index()?,
        forecast_lines.iter().map(|fl| fl.sans_world.question),
        opts.questions,
    )?;
    for fl in &forecast_lines {
        if let Some(q) = questions.get(&fl.sans_world.question)
            && q.target_window() != fl.sans_world.window
        {
            return Err(ref_218("bootchain.question_mismatch"));
        }
    }

    // All structural / cryptographic checks (Steps 1–5) passed.
    // Step 6 & CAS retention: store every line's raw bytes and every info/<hex>.json file in CAS.
    let mut cas = CasStore::open(reg.base())
        .map_err(|_| ref_218("bootchain.cas_open"))?;
    let mut stored_cas_digests: Vec<Digest32> = Vec::new();
    let mut cas_root_by_line_digest: BTreeMap<Digest32, Digest32> = BTreeMap::new();
    for pl in &parsed_lines {
        let obj = cas
            .put_bytes(&pl.raw)
            .map_err(|_| ref_218("bootchain.cas_put_line"))?;
        cas_root_by_line_digest.insert(pl.digest, obj.root);
        stored_cas_digests.push(obj.root);
    }
    let mut stored_info: BTreeSet<Digest32> = BTreeSet::new();
    for fl in &forecast_lines {
        if stored_info.insert(fl.sans_world.info_set.0) {
            // The CAS root and FMT-BOOTCHAIN-1/info digest are different.
            // Keep the checked preimage addressable by the committed key.
            super::inputs::retain(
                reg.base(),
                "info",
                fl.sans_world.info_set.0,
                &fl.info_file_bytes,
            )?;
            let obj = cas
                .put_bytes(&fl.info_file_bytes)
                .map_err(|_| ref_218("bootchain.cas_put_info"))?;
            stored_cas_digests.push(obj.root);
        }
    }

    // Map each forecast line to its first covering receipt (head_seq >= line.seq), or defer it.
    let mut deferred_seqs: Vec<u64> = Vec::new();
    let mut batches_in_order: Vec<u64> = Vec::new();
    let mut covered_by_batch: BTreeMap<u64, Vec<(&VerifiedForecastLine, &VerifiedReceiptLine)>> =
        BTreeMap::new();

    for fl in &forecast_lines {
        let Some(covering) = receipt_lines.iter().find(|r| r.receipt.head_seq >= fl.seq) else {
            deferred_seqs.push(fl.seq);
            continue;
        };
        if !covered_by_batch.contains_key(&fl.batch) {
            batches_in_order.push(fl.batch);
        }
        covered_by_batch
            .entry(fl.batch)
            .or_default()
            .push((fl, covering));
    }

    // Multiple releases can share a SHA-256. Keep them in journal order
    // so an exact retry can use its original input cut.
    let wanted: BTreeSet<_> = covered_by_batch
        .values()
        .flatten()
        .flat_map(|(fl, _)| fl.info_shas.iter().copied())
        .collect();
    let mut imported_snaps: BTreeMap<Sha256, Vec<ImportedSnapshot>> = BTreeMap::new();
    for imp in list_imported_snapshots(reg)? {
        let sha = imp.snapshot.sha256();
        if wanted.contains(&sha) {
            let releases = imported_snaps.entry(sha).or_default();
            if releases.is_empty() {
                imp.publisher_bytes(&cas, 64 * 1024 * 1024)?;
            }
            releases.push(imp);
        }
    }

    let mut report = BootImportReport {
        imported: Vec::new(),
        already_present: Vec::new(),
        ineligible: Vec::new(),
        deferred_seqs,
        stored_cas_digests,
        archive_ids,
    };

    let mut cur_expected = expected;

    // Steps 7, 8, 9, 10: Process each covered batch atomically.
    for batch_no in batches_in_order {
        let items = &covered_by_batch[&batch_no];

        // Step 7: INV-FCST-1 and info-set snapshot checks per line (225 -> keep in CAS, skip import).
        let mut eligible_items: Vec<(&VerifiedForecastLine, &VerifiedReceiptLine)> = Vec::new();
        for &(fl, covering) in items {
            // B3D-WP-03-10: every sha256 in info/<hex>.json must map to an imported FMT-SNAP-1 snapshot.
            let missing_snapshot = fl
                .info_shas
                .iter()
                .any(|sha| !imported_snaps.contains_key(sha));
            if missing_snapshot {
                report.ineligible.push(IneligibleBootLine {
                    seq: fl.seq,
                    batch: fl.batch,
                    line_digest: fl.line_digest,
                    refusal: ref_225("bootchain.info_set.unsnapshotted"),
                });
                continue;
            }

            // INV-FCST-1: Strict compares against valid.lo (= window.lo) and first_publication (if imported);
            // Availability compares against first_publication.published.lo (if already imported).
            let first_pub = match questions.get(&fl.sans_world.question) {
                Some(q) => first_publication(reg, q)?,
                None => None,
            };
            let earliest_available_lo = match fl.sans_world.rule {
                RegistrationRule::Strict => match &first_pub {
                    Some(fp) => (*fl.sans_world.window.lo()).min(fp.snapshot.published().lo),
                    None => *fl.sans_world.window.lo(),
                },
                RegistrationRule::Availability => match &first_pub {
                    Some(fp) => fp.snapshot.published().lo,
                    None => ForestTime::MAX,
                },
            };

            // Reuse BD-068's single gate_eligible predicate (B3D-WP-02b-12).
            if witness::gate_eligible_for_manifest(
                covering.receipt.witness,
                covering.manifest,
                covering.manifest,
                &covering.receipt.token,
                covering.receipt.at,
                earliest_available_lo,
                reg.world(),
                reg.witness_remote(),
                reg.witness_keys(),
            )
            .is_err()
            {
                report.ineligible.push(IneligibleBootLine {
                    seq: fl.seq,
                    batch: fl.batch,
                    line_digest: fl.line_digest,
                    refusal: ref_225("bootchain.inv_fcst_1.late_receipt"),
                });
                continue;
            }

            eligible_items.push((fl, covering));
        }

        if eligible_items.is_empty() {
            continue;
        }

        // Step 8: Map same-batch baseline line digests -> ForecastIds and reconstruct FMT-FCST-2
        // under Real { tenant: "public" } (B3D-WP-08-32, B3D-WP-08-65).
        let mut line_digest_to_fid: BTreeMap<Digest32, ForecastId> = BTreeMap::new();
        let mut prepared: Vec<(
            &VerifiedForecastLine,
            &VerifiedReceiptLine,
            ForecastId,
            Vec<u8>,
            ForecastRecord,
        )> = Vec::with_capacity(eligible_items.len());

        for &(fl, covering) in &eligible_items {
            let mut mapped_baselines = Vec::with_capacity(fl.sans_world.baselines.len());
            for base_line_dig in &fl.sans_world.baselines {
                let Some(&base_fid) = line_digest_to_fid.get(base_line_dig) else {
                    return Err(ref_224("baseline_not_in_same_batch"));
                };
                mapped_baselines.push(base_fid);
            }
            let full_rec = fl.sans_world.clone().into_public_v2(mapped_baselines);
            let v2_bytes = encode_v2(&full_rec)?;
            require_predictive_law_for_record(&full_rec, |dig| {
                cas.verify_tree(dig, 64 * 1024 * 1024).is_ok()
            })?;
            let fid = forecast_id(&v2_bytes);
            line_digest_to_fid.insert(fl.line_digest, fid);
            prepared.push((fl, covering, fid, v2_bytes, full_rec));
        }

        // The original registration sequence is known only after mapping
        // baseline line digests to ForecastIds. A new batch must qualify
        // against all imports already present, even if it reuses a baseline.
        let index = reg.build_index()?;
        let prior = index.query(|states| {
            let mut registered = BTreeMap::new();
            if let Some(state) = states.get(&CELL_FCST) {
                for (_, _, fid, _, _) in &prepared {
                    if let Some(seq) = state.by_forecast_id.get(fid) {
                        registered.insert(*fid, *seq);
                    }
                }
            }
            registered
        });
        let registered = prior.value;
        let retry = prepared.iter().all(|item| registered.contains_key(&item.2));
        prepared.retain(|(fl, covering, fid, _, _)| {
            let before = if retry { registered[fid] } else { u64::MAX };
            let available = fl.info_shas.iter().all(|sha| {
                let releases = &imported_snaps[sha];
                let count = releases.partition_point(|i| i.record.seq < before);
                let [input] = &releases[..count] else {
                    return false;
                };
                input.snapshot.published().hi <= covering.receipt.at.hi
                    && input.snapshot.fetched() <= covering.receipt.at.hi
            });
            if !available {
                report.ineligible.push(IneligibleBootLine {
                    seq: fl.seq,
                    batch: fl.batch,
                    line_digest: fl.line_digest,
                    refusal: ref_225("bootchain.info_set.ambiguous_or_late"),
                });
            }
            available
        });
        if prepared.is_empty() {
            continue;
        }

        // Verify BD-279 same-transaction pairable baseline invariants across the reconstructed batch.
        let id_refs: Vec<(ForecastId, &ForecastRecord)> =
            prepared.iter().map(|(_, _, fid, _, r)| (*fid, r)).collect();
        check_same_tx_baselines(&id_refs)?;

        // Step 10: Idempotency check — if every ForecastId in this batch is already committed in
        // CELL-FCST, append nothing and report them as already_present.
        if prepared.iter().all(|item| registered.contains_key(&item.2)) {
            for (_, _, fid, _, _) in &prepared {
                report.already_present.push(*fid);
            }
            continue;
        }

        // Step 9: Commit this batch in ONE atomic CELL-FCST transaction:
        // - Unique covering Witness record(s) whose CAS body is the exact BootReceipt line bytes;
        // - One Registration record per forecast whose CAS body binds
        //   (ForecastId, line_digest, seq, batch, receipt_line_digest, record_root, record).
        let mut batch_records: Vec<LedgerRecord> = Vec::new();
        let mut next_seq = cur_expected.seq + 1;
        let mut prev_dig = cur_expected.digest;

        let mut emitted_receipts: BTreeSet<Digest32> = BTreeSet::new();
        for (_, covering, _, _, _) in &prepared {
            if emitted_receipts.insert(covering.line_digest) {
                let receipt_cas_root = *cas_root_by_line_digest
                    .get(&covering.line_digest)
                    .expect("all lines already stored in CAS");
                let lr = LedgerRecord {
                    cell: CELL_FCST,
                    epoch: cur_expected.epoch,
                    seq: next_seq,
                    prev: prev_dig,
                    body: receipt_cas_root,
                    cites: Vec::new(),
                    kind: RecordKind::Witness,
                    author: None,
                    recorded: covering.receipt.at,
                };
                prev_dig = record_digest(&lr)
                    .map_err(|_| ref_218("bootchain.commit.witness_digest"))?;
                next_seq += 1;
                batch_records.push(lr);
            }
        }

        let mut batch_imported: Vec<ImportedBootForecast> = Vec::with_capacity(prepared.len());
        for (fl, covering, fid, v2_bytes, full_rec) in prepared {
            if let Some(q) = questions.get(&full_rec.question) {
                super::inputs::retain(reg.base(), "questions", full_rec.question.0, &q.p8_bytes())?;
            }
            let v2_obj = cas
                .put_bytes(&v2_bytes)
                .map_err(|_| ref_218("bootchain.commit.cas_put_v2"))?;
            let binding = BootRegistrationBinding {
                batch: fl.batch,
                forecast_id: fid,
                line_digest: fl.line_digest,
                receipt_line_digest: covering.line_digest,
                record_root: v2_obj.root,
                seq: fl.seq,
                record: full_rec.clone(),
            };
            let binding_bytes = encode_boot_registration(&binding)?;
            let binding_obj = cas
                .put_bytes(&binding_bytes)
                .map_err(|_| ref_218("bootchain.commit.cas_put_binding"))?;
            let lr = LedgerRecord {
                cell: CELL_FCST,
                epoch: cur_expected.epoch,
                seq: next_seq,
                prev: prev_dig,
                body: binding_obj.root,
                cites: Vec::new(),
                kind: RecordKind::Registration,
                author: Some(full_rec.author.clone()),
                recorded: covering.receipt.at,
            };
            check_author_required(&lr, &reg.options().author_required_custom_kinds)
                .map_err(map_store_err_to_refusal)?;
            prev_dig = record_digest(&lr)
                .map_err(|_| ref_218("bootchain.commit.reg_digest"))?;
            next_seq += 1;
            batch_records.push(lr);

            let study_id = reg
                .studies_for(full_rec.question, None)?
                .value
                .into_iter()
                .next()
                .map(|(sid, _)| sid);
            batch_imported.push(ImportedBootForecast {
                seq: fl.seq,
                batch: fl.batch,
                line_digest: fl.line_digest,
                receipt_line_digest: covering.line_digest,
                forecast_id: fid,
                study_id,
                witness_bounds: covering.receipt.at,
            });
        }

        let mut journal = reg.open_fcst_journal()?;
        let anchor = journal.anchor().map_err(map_store_err_to_refusal)?;
        let new_head = journal
            .append_observed(cur_expected, &anchor, &batch_records, |_| Ok(()), &mut observe)
            .map_err(map_store_err_to_refusal)?;
        cur_expected = new_head.head.expected();
        report.imported.extend(batch_imported);
    }

    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::forecast_registry::baselines::build_persistence_dirac;
    use crate::forecast_registry::eligibility::{Eligibility, InfoSetSnapshots, batch_eligibility};
    use crate::forecast_registry::snapshot_import::{
        LocalGitReceiveSubmitter, MIRROR_ROLE, StagedSnapshotBundle, import_snapshot,
    };
    use crate::ledger::store::{StorageModel, StoreOptions};
    use crate::witness::{WitnessKeyRow, WitnessKeys, synthetic_keypair};
    use fforest_claim::claim::representation::Representation;
    use fforest_claim::claim::support::{SpatialSupport, Support, TemporalSupport};
    use fforest_core::data_contract::{Cadence, OutcomeVintageRule, ResolverSourceSpec};
    use fforest_core::ids::{
        BaselineId, InputManifestDigest, LaneId, MethodEditionId, ModelId, PersonId, Principal,
        RegionId, ReleaseId, ResolverId, RoleId, SemVer, SeriesId, SourceId,
    };
    use fforest_core::time::VintageRef;
    use fforest_core::lift::philox::philox4x32_10;
    use fforest_core::sha256::sha256;
    use fforest_core::snapshot::Snapshot;
    use fforest_core::time::{Days, TimeEvidence, TimeInterval};
    use fforest_core::units::{
        BasisSet, DistSpec, ExactQty, FamilyKind, MeasUnit, MeasurandId, QuantityKind, Ratio,
    };
    use fforest_verify::forecast::{
        CorrectionTag, ForecastRecordSansWorld, SegmentKey, StudyPurpose, StudyRecord, TestRegime,
        UpdateDesign, public_real_world, question_id,
    };
    use fforest_verify::scores::{
        AuctionStatus, LossSpan, PriceNorm, ScoringRule, SlotWeights, Span, StatusSet,
    };
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU64, Ordering};

    static DIR_SEQ: AtomicU64 = AtomicU64::new(1);

    struct ScratchDir(PathBuf);
    impl ScratchDir {
        fn new(tag: &str) -> Self {
            let n = DIR_SEQ.fetch_add(1, Ordering::Relaxed);
            let root = Path::new(env!("CARGO_MANIFEST_DIR"))
                .ancestors()
                .nth(2)
                .unwrap()
                .join("target")
                .join("fforest-bootchain-tests")
                .join(format!("{tag}-{}-{n}", std::process::id()));
            let _ = fs::remove_dir_all(&root);
            fs::create_dir_all(&root).unwrap();
            Self(root)
        }
    }
    impl Drop for ScratchDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    const WITNESS_SEED: [u8; 32] = [0x42; 32];
    const COMMIT_HEX: &str = "0123456789abcdef0123456789abcdef01234567";
    const REFNAME: &str = "refs/heads/bootchain";

    fn t(days_from_2026: i64) -> ForestTime {
        // 2026-01-01T00:00:00Z = 1_767_225_600 s
        ForestTime::from_micros((1_767_225_600 + days_from_2026 * 86_400) * 1_000_000)
    }

    fn bounds_witness(at: ForestTime) -> TimeBounds {
        TimeBounds::new(
            at,
            at,
            TimeEvidence {
                source: TimeSource::Witness,
                receipt: None,
            },
        )
        .unwrap()
    }

    fn bounds_mirror(lo: ForestTime, hi: ForestTime) -> TimeBounds {
        TimeBounds::new(
            lo,
            hi,
            TimeEvidence {
                source: TimeSource::Mirror,
                receipt: None,
            },
        )
        .unwrap()
    }

    fn human_owner() -> Principal {
        Principal::Human {
            person: PersonId("owner".into()),
            role: RoleId("owner".into()),
        }
    }

    fn mirror_principal() -> Principal {
        Principal::Human {
            person: PersonId("mirror-bot".into()),
            role: RoleId(MIRROR_ROLE.into()),
        }
    }

    fn model_author() -> Principal {
        Principal::Model {
            id: ModelId("boot-forecaster".into()),
            version: SemVer {
                major: 1,
                minor: 0,
                patch: 0,
            },
        }
    }

    fn baseline_author() -> Principal {
        Principal::Baseline {
            id: BaselineId("persistence".into()),
        }
    }

    fn witness_keys() -> WitnessKeys {
        let (pubkey, key_id) = synthetic_keypair(&WITNESS_SEED);
        WitnessKeys::from_rows(vec![WitnessKeyRow {
            remote: "origin".into(),
            ed25519_pub: pubkey,
            key_id,
            added_by: human_owner(),
        }])
        .unwrap()
    }

    fn write_opts() -> StoreOptions {
        StoreOptions {
            storage_model: StorageModel::RecordedExt4LinuxX86_64 {
                evidence: Digest32([0xee; 32]),
            },
            ..StoreOptions::default()
        }
    }

    fn open_public_registry(base: &Path) -> FcstRegistry {
        fs::create_dir_all(base).unwrap();
        let mut reg = FcstRegistry::open(base, public_real_world(), write_opts()).unwrap();
        reg.set_witness_config("origin", witness_keys());
        reg.set_ledger_clock(bounds_mirror(t(100), t(100)));
        reg.register_resolver(ResolverSourceSpec {
            source_key: "tx.tfs.ttpt".into(),
            stream_id: "tx.ttpt.pine_saw".into(),
            region_domain: "tx-east".into(),
            cluster_unit: "release_epoch".into(),
            unit_basis: "USD/green_short_ton".into(),
            outcome_vintage_rule: OutcomeVintageRule::FirstPublicationHashed,
            expected_lag_days: (46, 72),
            cadence: Cadence::Bimonthly,
            prior_rho: None,
        })
        .unwrap();
        reg.register_resolver(ResolverSourceSpec {
            source_key: "bls.ppi".into(),
            stream_id: "bls.ppi.wpu0811".into(),
            region_domain: "us-national".into(),
            cluster_unit: "release_month".into(),
            unit_basis: "index_1982_100".into(),
            outcome_vintage_rule: OutcomeVintageRule::FirstPublicationHashed,
            expected_lag_days: (14, 21),
            cadence: Cadence::Monthly,
            prior_rho: None,
        })
        .unwrap();
        reg.register_resolver(ResolverSourceSpec {
            source_key: "bc.bcts".into(),
            stream_id: "bc.bcts.auction".into(),
            region_domain: "bc-coast".into(),
            cluster_unit: "business_area_quarter".into(),
            unit_basis: "CAD/m3".into(),
            outcome_vintage_rule: OutcomeVintageRule::FirstPublicationHashed,
            expected_lag_days: (3, 14),
            cadence: Cadence::Monthly,
            prior_rho: None,
        })
        .unwrap();
        reg
    }

    fn sample_measurand(tag: &str) -> MeasurandId {
        MeasurandId::new(
            QuantityKind::Price,
            MethodEditionId::new(tag).unwrap(),
            BasisSet::new(),
        )
        .unwrap()
    }

    fn sample_support() -> Support {
        Support {
            landbase: None,
            space: SpatialSupport::Region(RegionId("tx-east".into())),
            time: TemporalSupport::Span(ttpt_question().target_window()),
            cluster: None,
        }
    }

    fn crps_rule() -> ScoringRule {
        ScoringRule::Crps {
            span: Span::Constant(LossSpan::from_ratio(Ratio::new(100, 1).unwrap()).unwrap()),
            weights: SlotWeights::Equal,
        }
    }

    fn auction_rule() -> ScoringRule {
        ScoringRule::AuctionOutcome {
            statuses: StatusSet::new(vec![
                AuctionStatus::AwardPriced,
                AuctionStatus::NoAward,
                AuctionStatus::Withdrawn,
            ])
            .unwrap(),
            norm: PriceNorm::UpsetRate,
            w: Ratio::new(1, 2).unwrap(),
            span: Span::Constant(LossSpan::from_ratio(Ratio::new(100, 1).unwrap()).unwrap()),
            weights: SlotWeights::Equal,
        }
    }

    fn ttpt_question() -> Question {
        Question {
            source: SourceId("tx.tfs.ttpt".into()),
            series: SeriesId("tx.ttpt.pine_saw".into()),
            target: TimeInterval::new(t(30), t(90)).unwrap(),
        }
    }

    fn ppi_question() -> Question {
        Question {
            source: SourceId("bls.ppi".into()),
            series: SeriesId("bls.ppi.wpu0811".into()),
            target: TimeInterval::new(t(30), t(60)).unwrap(),
        }
    }

    fn auction_question() -> Question {
        Question {
            source: SourceId("bc.bcts".into()),
            series: SeriesId("bc.bcts.auction".into()),
            target: TimeInterval::new(t(30), t(45)).unwrap(),
        }
    }

    fn make_study(
        lane: &str,
        resolver: &str,
        region: &str,
        q: &Question,
        scoring: ScoringRule,
    ) -> StudyRecord {
        StudyRecord {
            version: 1,
            lane: LaneId(lane.into()),
            calendar: vec![t(10), t(40)],
            roster: vec![(t(10), question_id(q))],
            design: UpdateDesign::QuarterMerge,
            estimand: sample_measurand("m0-price-v1"),
            support: sample_support(),
            family: FamilyKind::World,
            region: RegionId(region.into()),
            horizon: Days(30),
            resolver: ResolverId(resolver.into()),
            vintage: OutcomeVintageRule::FirstPublicationHashed,
            scoring,
            domain: None,
            regime: TestRegime::AnytimeValid,
            clusters: vec![("release_epoch".into(), 1)],
            hindcast_weight: Ratio::ZERO,
            tolerances: vec![],
            power: None,
            purpose: StudyPurpose::Calibration,
        }
    }

    fn import_input_snapshot(
        reg: &mut FcstRegistry,
        source: &str,
        release: &str,
        blob: &[u8],
        published_day: i64,
    ) -> Sha256 {
        let blob_sha = sha256(blob);
        let snap = Snapshot::new(
            SourceId(source.into()),
            VintageRef {
                source: SourceId(source.into()),
                tag: release.into(),
            },
            ReleaseId(release.into()),
            bounds_mirror(t(published_day), t(published_day)),
            blob_sha,
            t(published_day),
            sha256(b"terms-v1"),
            mirror_principal(),
        )
        .unwrap();
        let snap_id = snap.id();
        let snap_bytes = snap.p8_bytes();
        let bundle = StagedSnapshotBundle {
            snapshot_bytes: snap_bytes,
            publisher_blob: blob.to_vec(),
            mirror_receipt: None,
        };
        let submitter = LocalGitReceiveSubmitter {
            seed: WITNESS_SEED,
            commit_id: COMMIT_HEX.into(),
            refname: "refs/heads/snapshots".into(),
            received: t(published_day),
        };
        let head = reg.expected_head().unwrap();
        import_snapshot(reg, &bundle, snap_id, head, &submitter).unwrap();
        blob_sha
    }

    struct ChainBuilder {
        dir: PathBuf,
        lines: Vec<(Vec<u8>, Digest32, BootLine)>,
        info_sets_since_receipt: BTreeSet<Digest32>,
    }

    impl ChainBuilder {
        fn new(dir: PathBuf) -> Self {
            fs::create_dir_all(dir.join("info")).unwrap();
            Self {
                dir,
                lines: Vec::new(),
                info_sets_since_receipt: BTreeSet::new(),
            }
        }

        fn prev(&self) -> Digest32 {
            self.lines.last().map_or(Digest32([0u8; 32]), |(_, d, _)| *d)
        }

        fn next_seq(&self) -> u64 {
            self.lines.len() as u64
        }

        fn write_info_set(&self, shas: &[Sha256]) -> InputManifestDigest {
            let mut sorted = shas.to_vec();
            sorted.sort();
            sorted.dedup();
            let bytes = encode_info_set_file(&sorted).unwrap();
            let dig = Digest32::derive(FORMAT_BOOTCHAIN_INFO, &bytes);
            fs::write(self.dir.join("info").join(format!("{}.json", dig.to_hex())), &bytes)
                .unwrap();
            InputManifestDigest(dig)
        }

        fn push_forecast(&mut self, batch: u64, sans: &ForecastRecordSansWorld) -> Digest32 {
            let rec_bytes = encode_without_world(sans).unwrap();
            let line = BootLine {
                seq: self.next_seq(),
                prev: self.prev(),
                body: BootBody::Forecast {
                    batch,
                    record: BootRecord(rec_bytes),
                },
            };
            let raw = encode_boot_line(&line).unwrap();
            let dig = line_digest(&raw);
            self.info_sets_since_receipt.insert(sans.info_set.0);
            self.lines.push((raw, dig, line));
            dig
        }

        fn push_receipt(&mut self, received: ForestTime, seed: &[u8; 32]) -> Digest32 {
            let head_seq = (self.lines.len() - 1) as u64;
            let head = self.lines[head_seq as usize].1;
            let sorted_infos: Vec<Digest32> = self.info_sets_since_receipt.iter().copied().collect();
            let info_sets = receipt_info_sets_digest(&sorted_infos).unwrap();
            let manifest = bootreceipt_manifest(head_seq, head, info_sets);
            let token =
                GitReceiveToken::sign_with_seed(seed, manifest, COMMIT_HEX, REFNAME, received)
                    .unwrap();
            let receipt = BootReceipt {
                head_seq,
                head,
                info_sets,
                witness: WitnessKind::GitReceive,
                token: token.encode().unwrap(),
                at: bounds_witness(received),
            };
            let line = BootLine {
                seq: self.next_seq(),
                prev: self.prev(),
                body: BootBody::Receipt(receipt),
            };
            let raw = encode_boot_line(&line).unwrap();
            let dig = line_digest(&raw);
            self.info_sets_since_receipt.clear();
            self.lines.push((raw, dig, line));
            dig
        }

        fn flush(&self) {
            let mut out = Vec::new();
            for (raw, _, _) in &self.lines {
                out.extend_from_slice(raw);
                out.push(b'\n');
            }
            fs::write(self.dir.join("chain.ndjson"), out).unwrap();
        }
    }

    fn make_ttpt_sans(
        reg: &FcstRegistry,
        q: &Question,
        info_set: InputManifestDigest,
        rule: RegistrationRule,
        author: Principal,
        baselines: Vec<Digest32>,
        dist: Representation,
    ) -> ForecastRecordSansWorld {
        let _ = reg;
        ForecastRecordSansWorld {
            question: question_id(q),
            estimand: sample_measurand("m0-price-v1"),
            support: sample_support(),
            dist,
            info_set,
            rule,
            resolver: ResolverId("tx.ttpt.pine_saw".into()),
            vintage: OutcomeVintageRule::FirstPublicationHashed,
            window: q.target_window(),
            scoring: crps_rule(),
            baselines,
            author,
            segment: SegmentKey {
                family: FamilyKind::World,
                estimand: sample_measurand("m0-price-v1"),
                lane: LaneId("ttpt.pine_saw".into()),
                region: RegionId("tx-east".into()),
                horizon: Days(30),
                procedure: Digest32([0x55; 32]),
                correction: CorrectionTag::Raw,
            },
            lane: LaneId("ttpt.pine_saw".into()),
            status_p: None,
        }
    }

    fn make_auction_sans(
        q: &Question,
        info_set: InputManifestDigest,
        author: Principal,
        baselines: Vec<Digest32>,
        dist: Representation,
    ) -> ForecastRecordSansWorld {
        ForecastRecordSansWorld {
            question: question_id(q),
            estimand: sample_measurand("m0-price-v1"),
            support: sample_support(),
            dist,
            info_set,
            rule: RegistrationRule::Availability,
            resolver: ResolverId("bc.bcts.auction".into()),
            vintage: OutcomeVintageRule::FirstPublicationHashed,
            window: q.target_window(),
            scoring: auction_rule(),
            baselines,
            author,
            segment: SegmentKey {
                family: FamilyKind::World,
                estimand: sample_measurand("m0-price-v1"),
                lane: LaneId("bcts.auction".into()),
                region: RegionId("bc-coast".into()),
                horizon: Days(30),
                procedure: Digest32([0x66; 32]),
                correction: CorrectionTag::Raw,
            },
            lane: LaneId("bcts.auction".into()),
            status_p: Some(vec![
                (AuctionStatus::AwardPriced, Ratio::new(7, 10).unwrap()),
                (AuctionStatus::NoAward, Ratio::new(2, 10).unwrap()),
                (AuctionStatus::Withdrawn, Ratio::new(1, 10).unwrap()),
            ]),
        }
    }

    fn build_two_batch_chain(reg: &mut FcstRegistry, chain_dir: PathBuf) -> (ChainBuilder, Question, Question, Sha256) {
        let hist_blob = format!(
            "{{\"covers\":{{\"end\":{},\"start\":{}}}}}",
            t(0).as_micros(),
            t(-60).as_micros()
        );
        let snap_sha = import_input_snapshot(
            reg,
            "tx.tfs.ttpt",
            "2026-01-hist",
            hist_blob.as_bytes(),
            5,
        );
        let q1 = ttpt_question();
        let q2 = auction_question();
        let mut cas = CasStore::open(reg.base()).unwrap();
        let base_dirac = build_persistence_dirac(
            &mut cas,
            ExactQty::new(30, 0, MeasUnit(1)),
            &q1.source,
            "last_eligible_ttpt",
        )
        .unwrap();
        let auction_dirac = build_persistence_dirac(
            &mut cas,
            ExactQty::new(1, 0, MeasUnit(1)),
            &q2.source,
            "bcts_upset_norm_1",
        )
        .unwrap();

        let mut cb = ChainBuilder::new(chain_dir);
        let info = cb.write_info_set(&[snap_sha]);

        // Batch 1: TTPT baseline + candidate
        let b1 = make_ttpt_sans(
            reg,
            &q1,
            info,
            RegistrationRule::Strict,
            baseline_author(),
            vec![],
            Representation::Closed(base_dirac),
        );
        let b1_dig = cb.push_forecast(1, &b1);
        let c1 = make_ttpt_sans(
            reg,
            &q1,
            info,
            RegistrationRule::Strict,
            model_author(),
            vec![b1_dig],
            Representation::Closed(DistSpec::Normal { mu: 31.5, sd: 2.5 }),
        );
        cb.push_forecast(1, &c1);

        // Batch 2: Auction baseline + candidate (with status_p)
        let b2 = make_auction_sans(
            &q2,
            info,
            baseline_author(),
            vec![],
            Representation::Closed(auction_dirac),
        );
        let b2_dig = cb.push_forecast(2, &b2);
        let c2 = make_auction_sans(
            &q2,
            info,
            model_author(),
            vec![b2_dig],
            Representation::Closed(DistSpec::Normal { mu: 1.1, sd: 0.15 }),
        );
        cb.push_forecast(2, &c2);

        cb.push_receipt(t(15), &WITNESS_SEED);
        cb.flush();
        (cb, q1, q2, snap_sha)
    }

    #[test]
    fn golden_chain_imports() {
        let dir = ScratchDir::new("golden");
        let mut reg = open_public_registry(&dir.0.join("store"));
        let (_cb, q1, q2, _sha) = build_two_batch_chain(&mut reg, dir.0.join("chain"));
        let mut qs = BTreeMap::new();
        qs.insert(question_id(&q1), q1);
        qs.insert(question_id(&q2), q2);

        let head = reg.expected_head().unwrap();
        let report = import(
            &mut reg,
            &dir.0.join("chain"),
            head,
            &BootImportOptions {
                questions: Some(&qs),
                archive: None,
            },
        )
        .unwrap();
        assert_eq!(report.imported.len(), 4);
        assert!(report.ineligible.is_empty());
        assert!(report.deferred_seqs.is_empty());
        // Verify candidate baselines were mapped from line digests to committed ForecastIds.
        let idx = reg.build_index().unwrap();
        let regs = idx.query(|m| m.get(&CELL_FCST).unwrap().registrations.clone()).value;
        assert_eq!(regs.len(), 4);
        assert_eq!(regs[1].record.baselines, vec![regs[0].id]);
        assert_eq!(regs[3].record.baselines, vec![regs[2].id]);
        assert!(regs[3].record.status_p.is_some());
    }

    #[test]
    fn import_checks_later_question_before_first_batch_and_on_retry() {
        let dir = ScratchDir::new("import-question");
        let mut reg = open_public_registry(&dir.0.join("store"));
        let chain = dir.0.join("chain");
        let (_, price, auction, _) = build_two_batch_chain(&mut reg, chain.clone());
        let head = reg.expected_head().unwrap();
        let id = question_id(&auction);
        let mut questions = BTreeMap::from([(question_id(&price), price.clone()), (id, price)]);
        let opts = BootImportOptions {
            questions: Some(&questions),
            archive: None,
        };
        let err = import(&mut reg, &chain, head, &opts).unwrap_err();
        assert_eq!(err.code(), REF_218);
        assert_eq!(reg.expected_head().unwrap(), head);
        assert!(!reg.base().join("questions").exists());

        questions.insert(id, auction);
        let opts = BootImportOptions {
            questions: Some(&questions),
            archive: None,
        };
        let report = import(&mut reg, &chain, head, &opts).unwrap();
        assert_eq!(report.imported.len(), 4);
        let after = reg.expected_head().unwrap();
        let retry = BootImportOptions::default();
        let report = import(&mut reg, &chain, after, &retry).unwrap();
        assert_eq!(report.already_present.len(), 4);
        let path = reg
            .base()
            .join("questions")
            .join(format!("{}.json", id.0.to_hex()));
        fs::write(&path, b"[]").unwrap();
        let err = import(&mut reg, &chain, after, &retry).unwrap_err();
        assert_eq!(err.code(), REF_218);
        assert_eq!(reg.expected_head().unwrap(), after);
        assert_eq!(fs::read(path).unwrap(), b"[]");
    }

    #[test]
    fn seq_gap_218() {
        let dir = ScratchDir::new("seq-gap");
        let mut reg = open_public_registry(&dir.0.join("store"));
        let (mut cb, _, _, _) = build_two_batch_chain(&mut reg, dir.0.join("chain"));
        // Corrupt seq of line 1 from 1 to 2 and re-encode canonically.
        cb.lines[1].2.seq = 2;
        cb.lines[1].0 = encode_boot_line(&cb.lines[1].2).unwrap();
        cb.flush();
        let before = reg.expected_head().unwrap();
        let err = import(&mut reg, &dir.0.join("chain"), before, &BootImportOptions::default()).unwrap_err();
        assert_eq!(err.code(), REF_218);
        assert_eq!(err.exit().0, 8);
        assert_eq!(reg.expected_head().unwrap(), before);
    }

    #[test]
    fn broken_prev_218() {
        let dir = ScratchDir::new("broken-prev");
        let mut reg = open_public_registry(&dir.0.join("store"));
        let (mut cb, _, _, _) = build_two_batch_chain(&mut reg, dir.0.join("chain"));
        cb.lines[1].2.prev = Digest32([0xaa; 32]);
        cb.lines[1].0 = encode_boot_line(&cb.lines[1].2).unwrap();
        cb.flush();
        let before = reg.expected_head().unwrap();
        let err = import(&mut reg, &dir.0.join("chain"), before, &BootImportOptions::default()).unwrap_err();
        assert_eq!(err.code(), REF_218);
        assert_eq!(err.exit().0, 8);
        assert_eq!(reg.expected_head().unwrap(), before);
    }

    #[test]
    fn edited_line_218() {
        let dir = ScratchDir::new("edited-line");
        let mut reg = open_public_registry(&dir.0.join("store"));
        let (mut cb, _, _, _) = build_two_batch_chain(&mut reg, dir.0.join("chain"));
        // Edit batch number on line 0 without updating line 1's prev link.
        if let BootBody::Forecast { batch, .. } = &mut cb.lines[0].2.body {
            *batch = 99;
        }
        cb.lines[0].0 = encode_boot_line(&cb.lines[0].2).unwrap();
        cb.flush();
        let before = reg.expected_head().unwrap();
        let err = import(&mut reg, &dir.0.join("chain"), before, &BootImportOptions::default()).unwrap_err();
        assert_eq!(err.code(), REF_218);
        assert_eq!(err.exit().0, 8);
        assert_eq!(reg.expected_head().unwrap(), before);
    }

    #[test]
    fn noncanonical_line_218() {
        let dir = ScratchDir::new("noncanon");
        let mut reg = open_public_registry(&dir.0.join("store"));
        let (mut cb, _, _, _) = build_two_batch_chain(&mut reg, dir.0.join("chain"));
        // Reorder top-level keys of line 0 (`seq` before `body`).
        let s = String::from_utf8(cb.lines[0].0.clone()).unwrap();
        let reordered = format!("{{\"seq\":0,{}", &s[1..s.len() - 9]) + "}";
        cb.lines[0].0 = reordered.into_bytes();
        cb.flush();
        let before = reg.expected_head().unwrap();
        let err = import(&mut reg, &dir.0.join("chain"), before, &BootImportOptions::default()).unwrap_err();
        assert_eq!(err.code(), REF_218);
        assert_eq!(err.exit().0, 8);
        assert_eq!(reg.expected_head().unwrap(), before);
    }

    #[test]
    fn late_receipt_225_never_imports() {
        let dir = ScratchDir::new("late-225");
        let mut reg = open_public_registry(&dir.0.join("store"));
        let snap_sha = import_input_snapshot(&mut reg, "tx.tfs.ttpt", "2026-01-hist", b"hist", 5);
        let q1 = ttpt_question(); // target starts at t(30)
        let mut cas = CasStore::open(reg.base()).unwrap();
        let base_dirac = build_persistence_dirac(
            &mut cas,
            ExactQty::new(30, 0, MeasUnit(1)),
            &q1.source,
            "last_eligible",
        )
        .unwrap();

        let mut cb = ChainBuilder::new(dir.0.join("chain"));
        let info = cb.write_info_set(&[snap_sha]);
        let b1 = make_ttpt_sans(
            &reg,
            &q1,
            info,
            RegistrationRule::Strict,
            baseline_author(),
            vec![],
            Representation::Closed(base_dirac),
        );
        let b1_dig = cb.push_forecast(1, &b1);
        let c1 = make_ttpt_sans(
            &reg,
            &q1,
            info,
            RegistrationRule::Strict,
            model_author(),
            vec![b1_dig],
            Representation::Closed(DistSpec::Normal { mu: 31.0, sd: 2.0 }),
        );
        cb.push_forecast(1, &c1);
        // Receipt received AT t(30) == valid.lo -> fails Strict INV-FCST-1!
        cb.push_receipt(t(30), &WITNESS_SEED);
        cb.flush();

        let before = reg.expected_head().unwrap();
        let report = import(&mut reg, &dir.0.join("chain"), before, &BootImportOptions::default()).unwrap();
        assert!(report.imported.is_empty());
        assert_eq!(report.ineligible.len(), 2);
        assert_eq!(report.ineligible[0].seq, 0);
        assert_eq!(report.ineligible[0].refusal.code(), REF_225);
        assert_eq!(report.ineligible[0].refusal.exit().0, 3);
        assert_eq!(report.ineligible[1].seq, 1);
        // No Registration record committed, yet raw line bytes ARE retained in CAS!
        assert_eq!(reg.expected_head().unwrap(), before);
        let cas_read = CasStore::open(reg.base()).unwrap();
        assert!(!report.stored_cas_digests.is_empty());
        for dig in &report.stored_cas_digests {
            assert!(cas_read.contains(*dig).unwrap());
        }
    }

    #[test]
    fn witness_bounds_first_covering_receipt() {
        let dir = ScratchDir::new("first-cover");
        let mut reg = open_public_registry(&dir.0.join("store"));
        let snap_sha = import_input_snapshot(&mut reg, "tx.tfs.ttpt", "2026-01-hist", b"hist", 5);
        let q1 = ttpt_question();
        let mut cas = CasStore::open(reg.base()).unwrap();
        let d1 = build_persistence_dirac(&mut cas, ExactQty::new(30, 0, MeasUnit(1)), &q1.source, "c1").unwrap();
        let d2 = build_persistence_dirac(&mut cas, ExactQty::new(31, 0, MeasUnit(1)), &q1.source, "c2").unwrap();
        let mut cb = ChainBuilder::new(dir.0.join("chain"));
        let info = cb.write_info_set(&[snap_sha]);
        // Lines 0,1,2,3 (batch 1 + padding forecasts) covered by first receipt at seq 4 (head_seq=3) at t(10).
        let b1 = make_ttpt_sans(&reg, &q1, info, RegistrationRule::Strict, baseline_author(), vec![], Representation::Closed(d1));
        let b1_d = cb.push_forecast(1, &b1);
        let c1 = make_ttpt_sans(&reg, &q1, info, RegistrationRule::Strict, model_author(), vec![b1_d], Representation::Closed(DistSpec::Normal { mu: 30.0, sd: 2.0 }));
        cb.push_forecast(1, &c1);
        let c1b = make_ttpt_sans(&reg, &q1, info, RegistrationRule::Strict, model_author(), vec![b1_d], Representation::Closed(DistSpec::Normal { mu: 30.5, sd: 2.0 }));
        cb.push_forecast(1, &c1b);
        let c1c = make_ttpt_sans(&reg, &q1, info, RegistrationRule::Strict, model_author(), vec![b1_d], Representation::Closed(DistSpec::Normal { mu: 30.8, sd: 2.0 }));
        cb.push_forecast(1, &c1c);
        cb.push_receipt(t(10), &WITNESS_SEED); // seq 4, head_seq = 3
        // Lines 5,6,7 (batch 2) covered by second receipt at seq 8 (head_seq=7) at t(20).
        let b2 = make_ttpt_sans(&reg, &q1, info, RegistrationRule::Strict, baseline_author(), vec![], Representation::Closed(d2));
        let b2_d = cb.push_forecast(2, &b2); // seq 5!
        let c2 = make_ttpt_sans(&reg, &q1, info, RegistrationRule::Strict, model_author(), vec![b2_d], Representation::Closed(DistSpec::Normal { mu: 31.0, sd: 2.0 }));
        cb.push_forecast(2, &c2); // seq 6
        let c2b = make_ttpt_sans(&reg, &q1, info, RegistrationRule::Strict, model_author(), vec![b2_d], Representation::Closed(DistSpec::Normal { mu: 31.5, sd: 2.0 }));
        cb.push_forecast(2, &c2b); // seq 7
        cb.push_receipt(t(20), &WITNESS_SEED); // seq 8, head_seq = 7
        cb.flush();

        let head = reg.expected_head().unwrap();
        let report = import(&mut reg, &dir.0.join("chain"), head, &BootImportOptions::default()).unwrap();
        let line_5 = report.imported.iter().find(|r| r.seq == 5).unwrap();
        assert_eq!(line_5.witness_bounds, bounds_witness(t(20)));
        let line_0 = report.imported.iter().find(|r| r.seq == 0).unwrap();
        assert_eq!(line_0.witness_bounds, bounds_witness(t(10)));
    }

    #[test]
    fn uncovered_line_deferred() {
        let dir = ScratchDir::new("deferred");
        let mut reg = open_public_registry(&dir.0.join("store"));
        let (mut cb, _, _, sha) = build_two_batch_chain(&mut reg, dir.0.join("chain"));
        let info = cb.write_info_set(&[sha]);
        let q1 = ttpt_question();
        let mut cas = CasStore::open(reg.base()).unwrap();
        let d3 = build_persistence_dirac(&mut cas, ExactQty::new(33, 0, MeasUnit(1)), &q1.source, "c3").unwrap();
        let b3 = make_ttpt_sans(&reg, &q1, info, RegistrationRule::Strict, baseline_author(), vec![], Representation::Closed(d3));
        let seq_uncovered = cb.next_seq();
        cb.push_forecast(3, &b3);
        cb.flush();

        let head = reg.expected_head().unwrap();
        let r1 = import(&mut reg, &dir.0.join("chain"), head, &BootImportOptions::default()).unwrap();
        assert_eq!(r1.imported.len(), 4);
        assert_eq!(r1.deferred_seqs, vec![seq_uncovered]);

        // Later receipt covers the deferred line; re-importing commits ONLY the new batch.
        cb.push_receipt(t(20), &WITNESS_SEED);
        cb.flush();
        let head2 = reg.expected_head().unwrap();
        let r2 = import(&mut reg, &dir.0.join("chain"), head2, &BootImportOptions::default()).unwrap();
        assert_eq!(r2.already_present.len(), 4);
        assert_eq!(r2.imported.len(), 1);
        assert_eq!(r2.imported[0].seq, seq_uncovered);
        assert!(r2.deferred_seqs.is_empty());
    }

    #[test]
    fn bad_token_218() {
        let dir = ScratchDir::new("bad-tok");
        let mut reg = open_public_registry(&dir.0.join("store"));
        let (mut cb, _, _, _) = build_two_batch_chain(&mut reg, dir.0.join("chain"));
        // Case A: flip one signature byte in the receipt token.
        let mut cb_sig = ChainBuilder {
            dir: dir.0.join("chain_sig"),
            lines: cb.lines.clone(),
            info_sets_since_receipt: BTreeSet::new(),
        };
        fs::create_dir_all(cb_sig.dir.join("info")).unwrap();
        for entry in fs::read_dir(dir.0.join("chain/info")).unwrap() {
            let p = entry.unwrap().path();
            fs::copy(&p, cb_sig.dir.join("info").join(p.file_name().unwrap())).unwrap();
        }
        if let BootBody::Receipt(r) = &mut cb_sig.lines.last_mut().unwrap().2.body {
            let last = r.token.len() - 1;
            r.token[last] ^= 0x01;
        }
        let last_idx = cb_sig.lines.len() - 1;
        cb_sig.lines[last_idx].0 = encode_boot_line(&cb_sig.lines[last_idx].2).unwrap();
        cb_sig.flush();

        let before = reg.expected_head().unwrap();
        let err = import(&mut reg, &cb_sig.dir, before, &BootImportOptions::default()).unwrap_err();
        assert_eq!(err.code(), REF_218);
        assert_eq!(err.exit().0, 8);
        assert_eq!(reg.expected_head().unwrap(), before);

        // Case B: validly signed token over the WRONG manifest refuses 218 too.
        if let BootBody::Receipt(r) = &mut cb.lines.last_mut().unwrap().2.body {
            let wrong_tok = GitReceiveToken::sign_with_seed(
                &WITNESS_SEED,
                Digest32([0x99; 32]),
                COMMIT_HEX,
                REFNAME,
                t(15),
            )
            .unwrap();
            r.token = wrong_tok.encode().unwrap();
        }
        let last_idx = cb.lines.len() - 1;
        cb.lines[last_idx].0 = encode_boot_line(&cb.lines[last_idx].2).unwrap();
        cb.flush();
        let err2 = import(&mut reg, &cb.dir, before, &BootImportOptions::default()).unwrap_err();
        assert_eq!(err2.code(), REF_218);
        assert_eq!(err2.exit().0, 8);
        assert_eq!(reg.expected_head().unwrap(), before);
    }

    #[test]
    fn bootreceipt_manifest_golden() {
        let m = bootreceipt_manifest(7, Digest32([0x11; 32]), Digest32([0x22; 32]));
        // Deterministic golden for derive_key("FMT-BOOTCHAIN-1/receipt", [7,"11..11","22..22"])
        let raw = format!(
            "[7,\"{}\",\"{}\"]",
            Digest32([0x11; 32]).to_hex(),
            Digest32([0x22; 32]).to_hex()
        );
        let expected = Digest32::derive("FMT-BOOTCHAIN-1/receipt", raw.as_bytes());
        assert_eq!(m, expected);
        assert_eq!(
            m.to_hex(),
            include_str!("../../tests/golden/bootreceipt_manifest.txt").trim()
        );
    }

    #[test]
    fn input_evidence_requires_one_release_before_import() {
        let dir = ScratchDir::new("info-duplicate");
        let mut reg = open_public_registry(&dir.0.join("store"));
        let chain = dir.0.join("chain");
        let (_, _, _, sha) = build_two_batch_chain(&mut reg, chain.clone());
        let input = list_imported_snapshots(&reg).unwrap().remove(0);
        let cas = CasStore::open(reg.base()).unwrap();
        let data = cas.get(input.blob_root, 1024).unwrap();
        let duplicate = import_input_snapshot(&mut reg, "tx.tfs.ttpt", "other", &data, 6);
        assert_eq!(sha, duplicate);
        let head = reg.expected_head().unwrap();
        let report = import(&mut reg, &chain, head, &BootImportOptions::default()).unwrap();
        assert_eq!(report.imported.len(), 0);
        assert_eq!(report.ineligible.len(), 4);
        assert!(
            report
                .ineligible
                .iter()
                .all(|r| r.refusal.code() == REF_225)
        );
        assert_eq!(reg.expected_head().unwrap(), head);
    }

    #[test]
    fn input_evidence_checked_before_import_without_question_map() {
        let dir = ScratchDir::new("info-before");
        let mut reg = open_public_registry(&dir.0.join("store"));
        let chain = dir.0.join("chain");
        build_two_batch_chain(&mut reg, chain.clone());
        let input = list_imported_snapshots(&reg).unwrap().remove(0);
        let path = CasStore::open(reg.base())
            .unwrap()
            .object_path(input.blob_root);
        let held = dir.0.join("held");
        fs::rename(&path, &held).unwrap();
        let head = reg.expected_head().unwrap();
        let opts = BootImportOptions::default();
        let result = import(&mut reg, &chain, head, &opts);
        assert_eq!(reg.expected_head().unwrap(), head);
        assert_eq!(result.unwrap_err().code(), REF_218);
        fs::rename(held, path).unwrap();

        // An unreferenced file from another source does not supply evidence
        // for this chain and must not stop its import.
        import_input_snapshot(&mut reg, "bls.ppi", "other", b"unused", 5);
        let other = list_imported_snapshots(&reg).unwrap().remove(1);
        let cas = CasStore::open(reg.base()).unwrap();
        fs::rename(cas.object_path(other.blob_root), dir.0.join("unused")).unwrap();
        let next = reg.expected_head().unwrap();
        let report = import(&mut reg, &chain, next, &opts).unwrap();
        assert_eq!(report.imported.len(), 4);
    }

    #[test]
    fn input_evidence_rechecked_at_original_registration_on_retry() {
        let dir = ScratchDir::new("info-after");
        let mut reg = open_public_registry(&dir.0.join("store"));
        let chain = dir.0.join("chain");
        let (_, _, _, sha) = build_two_batch_chain(&mut reg, chain.clone());
        let head = reg.expected_head().unwrap();
        let opts = BootImportOptions::default();
        let report = import(&mut reg, &chain, head, &opts).unwrap();
        assert_eq!(report.imported.len(), 4);
        let seq = reg
            .build_index()
            .unwrap()
            .query(|states| states[&CELL_FCST].by_forecast_id[&report.imported[1].forecast_id]);
        let eligible = |reg: &FcstRegistry| {
            batch_eligibility(reg, &[seq.value], Some(t(99)), &InfoSetSnapshots::default())
        };
        assert_eq!(eligible(&reg).unwrap().eligibility, Eligibility::Eligible);
        let input = list_imported_snapshots(&reg).unwrap().remove(0);
        let cas = CasStore::open(reg.base()).unwrap();
        let data = cas.get(input.blob_root, 1024).unwrap();
        let path = cas.object_path(input.blob_root);
        let held = dir.0.join("held");
        let after = reg.expected_head().unwrap();
        fs::rename(&path, &held).unwrap();
        assert_eq!(eligible(&reg).unwrap_err().code(), REF_218);
        let err = import(&mut reg, &chain, after, &opts).unwrap_err();
        assert_eq!(err.code(), REF_218);
        fs::write(&path, b"damaged").unwrap();
        assert_eq!(eligible(&reg).unwrap_err().code(), REF_218);
        assert_eq!(reg.expected_head().unwrap(), after);
        fs::rename(held, path).unwrap();
        assert_eq!(eligible(&reg).unwrap().eligibility, Eligibility::Eligible);
        let duplicate = import_input_snapshot(&mut reg, "tx.tfs.ttpt", "later", &data, 20);
        assert_eq!(sha, duplicate);
        let latest = reg.expected_head().unwrap();
        let retry = import(&mut reg, &chain, latest, &opts).unwrap();
        assert_eq!(retry.already_present.len(), 4);
        assert!(retry.ineligible.is_empty());
        assert_eq!(eligible(&reg).unwrap().eligibility, Eligibility::Eligible);
        assert_eq!(reg.expected_head().unwrap(), latest);
    }

    #[test]
    fn info_set_unsnapshotted_225() {
        let dir = ScratchDir::new("unsnap-225");
        let mut reg = open_public_registry(&dir.0.join("store"));
        let q1 = ttpt_question();
        let mut cas = CasStore::open(reg.base()).unwrap();
        let d1 = build_persistence_dirac(&mut cas, ExactQty::new(30, 0, MeasUnit(1)), &q1.source, "c").unwrap();
        let mut cb = ChainBuilder::new(dir.0.join("chain"));
        // Cite a sha256 that has NO imported FMT-SNAP-1 entry in CELL-FCST.
        let unimported_sha = sha256(b"never-imported");
        let info = cb.write_info_set(&[unimported_sha]);
        let b1 = make_ttpt_sans(&reg, &q1, info, RegistrationRule::Strict, baseline_author(), vec![], Representation::Closed(d1));
        cb.push_forecast(1, &b1);
        cb.push_receipt(t(15), &WITNESS_SEED);
        cb.flush();

        let before = reg.expected_head().unwrap();
        let report = import(&mut reg, &dir.0.join("chain"), before, &BootImportOptions::default()).unwrap();
        assert!(report.imported.is_empty());
        assert_eq!(report.ineligible.len(), 1);
        assert_eq!(report.ineligible[0].refusal.code(), REF_225);
        assert_eq!(report.ineligible[0].refusal.exit().0, 3);
        assert_eq!(reg.expected_head().unwrap(), before);

        // The snapshot now exists, but its publication postdates the
        // original receipt. Importing it cannot repair the old forecast.
        let late = import_input_snapshot(&mut reg, "tx.tfs.ttpt", "late", b"never-imported", 16);
        assert_eq!(late, unimported_sha);
        let head = reg.expected_head().unwrap();
        let report = import(
            &mut reg,
            &dir.0.join("chain"),
            head,
            &BootImportOptions::default(),
        )
        .unwrap();
        assert!(report.imported.is_empty());
        assert_eq!(report.ineligible.len(), 1);
        assert_eq!(report.ineligible[0].refusal.code(), REF_225);
        assert_eq!(reg.expected_head().unwrap(), head);
    }

    #[test]
    fn archive_load_rechecks_frozen_population_and_every_citation() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tools/bootchain/goldens");
        let ids = root.join("ids.csv");
        let captures = root.join("bd115_receipts.json");
        let archive = root.join("archive");
        let original = ArchiveInputs::load(&archive, &ids, &captures).unwrap();
        let mappings = verify_archive_drill(&original).unwrap();
        assert_eq!(mappings.len(), 3);
        assert_eq!(original.capture_sha256s.len(), 3);
        assert_eq!(mappings[0].stream_id, "tx.ttpt.pine_saw");
        let golden = fs::read(root.join("golden.ndjson")).unwrap();
        let mut checked = 0;
        for line in golden
            .split(|b| *b == b'\n')
            .filter(|line| !line.is_empty())
        {
            if let BootBody::Forecast { record, .. } = decode_boot_line(line).unwrap().body {
                let mut forecast = decode_without_world(&record.0).unwrap();
                check_archive_identity(&mappings, &forecast).unwrap();
                let other = mappings
                    .iter()
                    .find(|row| row.region_id != forecast.segment.region.as_str())
                    .unwrap();
                forecast.segment.region = RegionId::new(other.region_id.clone()).unwrap();
                assert_eq!(
                    check_archive_identity(&mappings, &forecast)
                        .unwrap_err()
                        .code(),
                    REF_218
                );
                check_archive_identity(&[], &forecast).unwrap();
                checked += 1;
            }
        }
        assert_eq!(checked, 5);
        let mut altered = original.clone();
        let auction = altered.stream_csvs.remove("bc.bcts.auction").unwrap();
        fn refused(archive: &ArchiveInputs) -> String {
            verify_archive_drill(archive)
                .unwrap_err()
                .where_()
                .as_str()
                .to_owned()
        }
        assert_eq!(refused(&altered), "bootchain.archive.stream_roster");
        altered.stream_csvs.insert("other".into(), auction.clone());
        assert_eq!(refused(&altered), "bootchain.archive.stream_roster");
        let mut swapped = original.clone();
        swapped
            .stream_csvs
            .insert("tx.ttpt.pine_saw".into(), auction);
        assert_eq!(refused(&swapped), "bootchain.archive.stream_mismatch");
        let mut changed = original;
        changed.capture_sha256s.clear();
        assert_eq!(refused(&changed), "bootchain.archive.digest_not_capture");
    }

    #[test]
    fn archive_load_wrong_market_stops_import_before_cas_or_journal() {
        let gold = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tools/bootchain/goldens");
        let dir = ScratchDir::new("archive-no-writes");
        let store = dir.0.join("store");
        fs::create_dir(&store).unwrap();
        let mut reg =
            FcstRegistry::open_existing(&store, public_real_world(), StoreOptions::default())
                .unwrap();
        let ids = dir.0.join("ids.csv");
        let swapped = fs::read_to_string(gold.join("ids.csv"))
            .unwrap()
            .replace("tx-east", "bc-interior");
        fs::write(&ids, swapped).unwrap();
        let inputs = ArchiveInputs::load(
            &gold.join("archive"),
            &ids,
            &gold.join("bd115_receipts.json"),
        )
        .unwrap();
        fs::copy(gold.join("golden.ndjson"), dir.0.join("chain.ndjson")).unwrap();
        let opts = BootImportOptions {
            questions: None,
            archive: Some(&inputs),
        };
        // A refusal on the first forecast must precede even an info file
        // lookup. There is deliberately no info directory or genesis here.
        let unused = ExpectedHead {
            epoch: 0,
            seq: 0,
            digest: Digest32([0; 32]),
        };
        let err = import(&mut reg, &dir.0, unused, &opts).unwrap_err();
        assert_eq!(err.where_().as_str(), "bootchain.ids.stream");
        assert_eq!(fs::read_dir(&store).unwrap().count(), 0);
    }

    #[test]
    fn archive_load_preserves_quoted_commas_and_refuses_incomplete_inputs() {
        let dir = ScratchDir::new("archive-files");
        let ids = dir.0.join("ids.csv");
        let captures = dir.0.join("receipts.json");
        let sale = dir.0.join("auction.csv");
        let load = || ArchiveInputs::load(&dir.0, &ids, &captures);
        let refused = || load().unwrap_err().where_().as_str().to_owned();
        let id_header = "stream_id,resolver_id,lane_id,series_id,region_id\n";
        let id_row = "auction,resolver,lane,\"series, one\",region\n";
        let header = "stream_id,quarter,outcome_id,date,value,unit,content_sha256,locator\n";
        let digest = Sha256([0xab; 32]).to_hex();
        let row = format!("auction,2024Q1,\"sale, \"\"A\"\"\",2024-01-01,12,ratio,{digest},p1\n");
        fs::write(&ids, format!("{id_header}{id_row}")).unwrap();
        fs::write(&captures, format!("[\"{digest}\"]\n")).unwrap();
        assert_eq!(refused(), "bootchain.archive.read_stream");
        fs::write(&sale, format!("{header}{row}")).unwrap();
        let snapshot = load().unwrap();
        assert_eq!(
            verify_archive_drill(&snapshot).unwrap()[0].series_id,
            "series, one"
        );
        assert_eq!(archive_quarter("2024-02-29").as_deref(), Some("2024Q1"));
        assert_eq!(archive_quarter("2024-04-01").as_deref(), Some("2024Q2"));
        for bad in [
            header.to_owned(),
            format!("{header}{row}{row}"),
            format!("{header}{row}auction,\"not closed\n{row}"),
            format!("{header}{row}short,row\n"),
            format!("{}{row}", header.replace("unit", "content_sha256")),
            format!("{header}{}", row.replace("auction,", "other,")),
            format!("{header}{}", row.replace("2024-01-01", "2023-02-29")),
            format!("{header}{}", row.replace("2024Q1", "2024Q2")),
            format!("{header}{}", row.replace(",12,", ",NaN,")),
            format!("{},span\n{},0\n", header.trim_end(), row.trim_end()),
            format!(
                "{},baseline_score\n{},1\n",
                header.trim_end(),
                row.trim_end()
            ),
            format!(
                "{},baseline_score,forecast_score\n{},1e308,-1e308\n",
                header.trim_end(),
                row.trim_end()
            ),
            format!(
                "{header}{}",
                row.replace(&digest, &Sha256([0; 32]).to_hex())
            ),
        ] {
            fs::write(&sale, bad).unwrap();
            assert_eq!(load().unwrap_err().code(), REF_218);
        }
        // A path change cannot substitute bytes after the owner's preflight.
        assert_eq!(verify_archive_drill(&snapshot).unwrap().len(), 1);
        fs::write(&sale, format!("{header}{row}")).unwrap();
        for bad in [
            format!("{id_row}{id_row}"),
            id_row.replace("auction", "../auction"),
            String::new(),
        ] {
            fs::write(&ids, format!("{id_header}{bad}")).unwrap();
            assert_eq!(load().unwrap_err().code(), REF_218);
        }
        fs::write(&ids, format!("{id_header}{id_row}")).unwrap();
        for bad in ["{}", "[]", "[\"bad\"]", "not JSON"] {
            fs::write(&captures, bad).unwrap();
            assert_eq!(load().unwrap_err().code(), REF_218);
        }
        // The older in-memory hash-only check has no frozen roster.
        let mut hashes_only = snapshot;
        hashes_only.ids_csv = None;
        hashes_only.stream_csvs.insert(
            "auction".into(),
            format!("release,sha256\nsale,{digest}\n").into_bytes(),
        );
        assert!(verify_archive_drill(&hashes_only).unwrap().is_empty());
    }

    #[test]
    fn archive_import_checks_one_frozen_market_before_any_registration() {
        let dir = ScratchDir::new("archive-import");
        let chain = dir.0.join("chain");
        let mut reg = open_public_registry(&dir.0.join("store"));
        let (_, price, auction, sha) = build_two_batch_chain(&mut reg, chain.clone());
        let questions = BTreeMap::from([
            (question_id(&price), price),
            (question_id(&auction), auction),
        ]);
        let ids = dir.0.join("ids.csv");
        let receipts = dir.0.join("receipts.json");
        let rows = "stream_id,resolver_id,lane_id,series_id,region_id\n\
                    tx.ttpt.pine_saw,tx.ttpt.pine_saw,ttpt.pine_saw,tx.ttpt.pine_saw,tx-east\n\
                    bc.bcts.auction,bc.bcts.auction,bcts.auction,bc.bcts.auction,bc-coast\n";
        fs::write(&receipts, format!("[\"{sha}\"]\n")).unwrap();
        for stream in ["tx.ttpt.pine_saw", "bc.bcts.auction"] {
            fs::write(
                dir.0.join(format!("{stream}.csv")),
                format!(
                    "stream_id,quarter,outcome_id,date,value,unit,content_sha256,locator\n\
                         {stream},2025Q4,id1,2025-12-01,10,units,{sha},p1\n"
                ),
            )
            .unwrap();
        }
        let head = reg.expected_head().unwrap();
        fs::write(&ids, rows.replace("bc-coast", "tx-east")).unwrap();
        let wrong = ArchiveInputs::load(&dir.0, &ids, &receipts).unwrap();
        let opts = BootImportOptions {
            questions: Some(&questions),
            archive: Some(&wrong),
        };
        let err = import(&mut reg, &chain, head, &opts).unwrap_err();
        assert_eq!(err.where_().as_str(), "bootchain.ids.stream");
        assert_eq!(reg.expected_head().unwrap(), head);

        fs::write(&ids, rows).unwrap();
        let matched = ArchiveInputs::load(&dir.0, &ids, &receipts).unwrap();
        let opts = BootImportOptions {
            questions: Some(&questions),
            archive: Some(&matched),
        };
        let report = import(&mut reg, &chain, head, &opts).unwrap();
        assert_eq!(report.archive_ids.len(), 2);
        assert_eq!(report.imported.len(), 4);
        assert!(report.ineligible.is_empty());
        assert!(report.deferred_seqs.is_empty());
    }

    #[test]
    fn archive_digest_not_capture_218() {
        let dir = ScratchDir::new("archive-218");
        let mut reg = open_public_registry(&dir.0.join("store"));
        let (_cb, _, _, sha) = build_two_batch_chain(&mut reg, dir.0.join("chain"));

        let mut captures = BTreeSet::new();
        captures.insert(sha);
        let bogus = Sha256([0xde; 32]);
        let mut csvs = BTreeMap::new();
        csvs.insert(
            "tx.ttpt.pine_saw".into(),
            format!(
                "stream_id,quarter,outcome_id,date,value,unit,content_sha256,locator\n\
                 tx.ttpt.pine_saw,2026Q1,issue-1,2026-01-01,32,usd,{},p1\n",
                bogus.to_hex()
            )
            .into_bytes(),
        );
        let archive = ArchiveInputs {
            capture_sha256s: captures,
            stream_csvs: csvs,
            ids_csv: Some(
                b"stream_id,resolver_id,lane_id,series_id,region_id\ntx.ttpt.pine_saw,tx.ttpt.pine_saw,ttpt.pine_saw,tx.ttpt.pine_saw,tx-east\n"
                    .to_vec(),
            ),
        };
        let before = reg.expected_head().unwrap();
        let err = import(
            &mut reg,
            &dir.0.join("chain"),
            before,
            &BootImportOptions {
                questions: None,
                archive: Some(&archive),
            },
        )
        .unwrap_err();
        assert_eq!(err.code(), REF_218);
        assert_eq!(
            err.where_().as_str(),
            "bootchain.archive.digest_not_capture"
        );
        assert_eq!(err.exit().0, 8);
        assert_eq!(reg.expected_head().unwrap(), before);
    }

    #[test]
    fn import_records_layout() {
        let dir = ScratchDir::new("layout");
        let mut reg = open_public_registry(&dir.0.join("store"));
        let (cb, _, _, _) = build_two_batch_chain(&mut reg, dir.0.join("chain"));
        let head = reg.expected_head().unwrap();
        let before_count = reg.open_fcst_journal().unwrap().records().unwrap().len();
        let report = import(&mut reg, &dir.0.join("chain"), head, &BootImportOptions::default()).unwrap();
        assert_eq!(report.imported.len(), 4);

        let all = reg.open_fcst_journal().unwrap().records().unwrap();
        let added = &all[before_count..];
        // Two batches: each batch has 1 Witness + 2 Registrations = 3 records -> 6 records total.
        assert_eq!(added.len(), 6);
        assert_eq!(added[0].kind, RecordKind::Witness);
        assert_eq!(added[1].kind, RecordKind::Registration);
        assert_eq!(added[2].kind, RecordKind::Registration);
        assert_eq!(added[3].kind, RecordKind::Witness);
        assert_eq!(added[4].kind, RecordKind::Registration);
        assert_eq!(added[5].kind, RecordKind::Registration);

        let cas = CasStore::open(reg.base()).unwrap();
        let receipt_bytes = cas.get(added[0].body, 1024 * 1024).unwrap();
        assert_eq!(receipt_bytes, cb.lines.last().unwrap().0);
        let reg_bytes = cas.get(added[1].body, 1024 * 1024).unwrap();
        let binding = try_decode_boot_registration(&reg_bytes).unwrap().unwrap();
        assert_eq!(binding.batch, 1);
        assert_eq!(binding.seq, 0);
        assert_eq!(binding.line_digest, cb.lines[0].1);
        assert_eq!(binding.receipt_line_digest, cb.lines.last().unwrap().1);
        assert_eq!(binding.forecast_id, report.imported[0].forecast_id);
    }

    #[test]
    fn import_forecast_id_public_tenant() {
        let dir = ScratchDir::new("public-fid");
        let mut reg = open_public_registry(&dir.0.join("store"));
        let (cb, _, _, _) = build_two_batch_chain(&mut reg, dir.0.join("chain"));
        let head = reg.expected_head().unwrap();
        let report = import(&mut reg, &dir.0.join("chain"), head, &BootImportOptions::default()).unwrap();
        let BootBody::Forecast { record, .. } = &cb.lines[0].2.body else {
            unreachable!()
        };
        let sans = decode_without_world(&record.0).unwrap();
        let expected_v2 = sans.into_public_v2(vec![]);
        assert_eq!(expected_v2.world, public_real_world());
        let expected_fid = forecast_id(&encode_v2(&expected_v2).unwrap());
        assert_eq!(report.imported[0].forecast_id, expected_fid);
    }

    #[test]
    fn import_binds_study() {
        let dir = ScratchDir::new("binds-study");
        let mut reg = open_public_registry(&dir.0.join("store"));
        let q1 = ttpt_question();
        let study = make_study(
            "ttpt.pine_saw",
            "tx.ttpt.pine_saw",
            "tx-east",
            &q1,
            crps_rule(),
        );
        let head = reg.expected_head().unwrap();
        let (sid, _) = reg.commit_study(&study, human_owner(), head).unwrap();
        let (_cb, _, _, _) = build_two_batch_chain(&mut reg, dir.0.join("chain"));
        let head2 = reg.expected_head().unwrap();
        let report = import(&mut reg, &dir.0.join("chain"), head2, &BootImportOptions::default()).unwrap();
        // Batch 1 (TTPT) binds to `sid`; batch 2 (auction, no study committed here) binds to None.
        assert_eq!(report.imported[0].study_id, Some(sid));
        assert_eq!(report.imported[1].study_id, Some(sid));
        assert_eq!(report.imported[2].study_id, None);
    }

    #[test]
    fn m0_studies_purpose_calibration() {
        let dir = ScratchDir::new("m0-studies");
        let mut reg = open_public_registry(&dir.0.join("store"));
        let q_ttpt = ttpt_question();
        let q_ppi = ppi_question();
        let q_auc = auction_question();

        let s_ttpt = make_study(
            "ttpt.pine_saw",
            "tx.ttpt.pine_saw",
            "tx-east",
            &q_ttpt,
            crps_rule(),
        );
        let s_ppi = make_study(
            "ppi.wpu0811",
            "bls.ppi.wpu0811",
            "us-national",
            &q_ppi,
            crps_rule(),
        );
        let s_auc = make_study(
            "bcts.auction",
            "bc.bcts.auction",
            "bc-coast",
            &q_auc,
            auction_rule(),
        );
        for s in [&s_ttpt, &s_ppi, &s_auc] {
            let h = reg.expected_head().unwrap();
            reg.commit_study(s, human_owner(), h).unwrap();
        }
        for q in [&q_ttpt, &q_ppi, &q_auc] {
            let found = reg.studies_for(question_id(q), None).unwrap().value;
            assert_eq!(found.len(), 1);
            assert_eq!(found[0].1.purpose, StudyPurpose::Calibration);
        }
    }

    #[test]
    fn info_file_rehash() {
        let dir = ScratchDir::new("info-rehash");
        let mut reg = open_public_registry(&dir.0.join("store"));
        let (_cb, _, _, _) = build_two_batch_chain(&mut reg, dir.0.join("chain"));
        // Tamper with info/<hex>.json so its contents no longer match its filename digest.
        let info_dir = dir.0.join("chain/info");
        let entry = fs::read_dir(&info_dir).unwrap().next().unwrap().unwrap().path();
        fs::write(&entry, b"[]").unwrap();
        let before = reg.expected_head().unwrap();
        let err = import(&mut reg, &dir.0.join("chain"), before, &BootImportOptions::default()).unwrap_err();
        assert_eq!(err.code(), REF_218);
        assert_eq!(reg.expected_head().unwrap(), before);
        // Removing info/<hex>.json also refuses 218.
        fs::remove_file(&entry).unwrap();
        let err2 = import(&mut reg, &dir.0.join("chain"), before, &BootImportOptions::default()).unwrap_err();
        assert_eq!(err2.code(), REF_218);
    }

    #[test]
    fn receipt_info_sets_recompute() {
        let dir = ScratchDir::new("info-sets-218");
        let mut reg = open_public_registry(&dir.0.join("store"));
        let (mut cb, _, _, _) = build_two_batch_chain(&mut reg, dir.0.join("chain"));
        if let BootBody::Receipt(r) = &mut cb.lines.last_mut().unwrap().2.body {
            r.info_sets = Digest32([0x77; 32]);
            let m = bootreceipt_manifest(r.head_seq, r.head, r.info_sets);
            r.token = GitReceiveToken::sign_with_seed(&WITNESS_SEED, m, COMMIT_HEX, REFNAME, t(15))
                .unwrap()
                .encode()
                .unwrap();
        }
        let last = cb.lines.len() - 1;
        cb.lines[last].0 = encode_boot_line(&cb.lines[last].2).unwrap();
        cb.flush();
        let before = reg.expected_head().unwrap();
        let err = import(&mut reg, &dir.0.join("chain"), before, &BootImportOptions::default()).unwrap_err();
        assert_eq!(err.code(), REF_218);
        assert_eq!(reg.expected_head().unwrap(), before);
    }

    #[test]
    fn baseline_other_batch_224() {
        let dir = ScratchDir::new("other-batch-224");
        let mut reg = open_public_registry(&dir.0.join("store"));
        let snap_sha = import_input_snapshot(&mut reg, "tx.tfs.ttpt", "2026-01-hist", b"hist", 5);
        let q1 = ttpt_question();
        let mut cas = CasStore::open(reg.base()).unwrap();
        let d1 = build_persistence_dirac(&mut cas, ExactQty::new(30, 0, MeasUnit(1)), &q1.source, "c").unwrap();
        let mut cb = ChainBuilder::new(dir.0.join("chain"));
        let info = cb.write_info_set(&[snap_sha]);
        // Baseline in batch 1, candidate in batch 2 citing batch 1's line digest -> 224!
        let b1 = make_ttpt_sans(&reg, &q1, info, RegistrationRule::Strict, baseline_author(), vec![], Representation::Closed(d1));
        let b1_dig = cb.push_forecast(1, &b1);
        let c2 = make_ttpt_sans(&reg, &q1, info, RegistrationRule::Strict, model_author(), vec![b1_dig], Representation::Closed(DistSpec::Normal { mu: 31.0, sd: 2.0 }));
        cb.push_forecast(2, &c2);
        cb.push_receipt(t(15), &WITNESS_SEED);
        cb.flush();

        let head = reg.expected_head().unwrap();
        let err = import(&mut reg, &dir.0.join("chain"), head, &BootImportOptions::default()).unwrap_err();
        assert_eq!(err.code(), REF_224);
        assert_eq!(err.exit().0, 3);
    }

    #[test]
    fn batch_is_one_transaction() {
        let dir = ScratchDir::new("atomic-tx");
        let mut reg = open_public_registry(&dir.0.join("store"));
        let (_cb, _, _, _) = build_two_batch_chain(&mut reg, dir.0.join("chain"));
        let before = reg.expected_head().unwrap();
        let res = import_observed(
            &mut reg,
            &dir.0.join("chain"),
            before,
            &BootImportOptions::default(),
            |point| {
                if point == CommitPoint::TemporaryHeadSynced {
                    return Err(io::Error::other("injected crash before head rename"));
                }
                Ok(())
            },
        );
        assert!(res.is_err());
        assert_eq!(reg.expected_head().unwrap(), before);
        let idx = reg.build_index().unwrap();
        assert!(
            idx.query(|m| m.get(&CELL_FCST).unwrap().registrations.is_empty())
                .value
        );
    }

    #[test]
    fn reimport_idempotent() {
        let dir = ScratchDir::new("reimport");
        let mut reg = open_public_registry(&dir.0.join("store"));
        let (mut cb, _, _, sha) = build_two_batch_chain(&mut reg, dir.0.join("chain"));
        let h1 = reg.expected_head().unwrap();
        let r1 = import(&mut reg, &dir.0.join("chain"), h1, &BootImportOptions::default()).unwrap();
        assert_eq!(r1.imported.len(), 4);
        let h2 = reg.expected_head().unwrap();

        // Re-importing the exact same chain appends nothing.
        let r2 = import(&mut reg, &dir.0.join("chain"), h2, &BootImportOptions::default()).unwrap();
        assert!(r2.imported.is_empty());
        assert_eq!(r2.already_present.len(), 4);
        assert_eq!(reg.expected_head().unwrap(), h2);

        // Extending the chain with a new batch + receipt appends ONLY the new batch.
        let q1 = ttpt_question();
        let mut cas = CasStore::open(reg.base()).unwrap();
        let d3 = build_persistence_dirac(&mut cas, ExactQty::new(35, 0, MeasUnit(1)), &q1.source, "c3").unwrap();
        let info = cb.write_info_set(&[sha]);
        let b3 = make_ttpt_sans(&reg, &q1, info, RegistrationRule::Strict, baseline_author(), vec![], Representation::Closed(d3));
        cb.push_forecast(3, &b3);
        cb.push_receipt(t(20), &WITNESS_SEED);
        cb.flush();

        let r3 = import(&mut reg, &dir.0.join("chain"), h2, &BootImportOptions::default()).unwrap();
        assert_eq!(r3.already_present.len(), 4);
        assert_eq!(r3.imported.len(), 1);
    }

    #[test]
    fn original_bounds_kept() {
        let dir = ScratchDir::new("orig-bounds");
        let mut reg = open_public_registry(&dir.0.join("store"));
        // Import clock is t(100), WELL AFTER target start t(30), yet BootReceipt.at is t(15) < t(30)!
        reg.set_ledger_clock(bounds_mirror(t(100), t(100)));
        let (_cb, _, _, _) = build_two_batch_chain(&mut reg, dir.0.join("chain"));
        let h = reg.expected_head().unwrap();
        let report = import(&mut reg, &dir.0.join("chain"), h, &BootImportOptions::default()).unwrap();
        assert_eq!(report.imported.len(), 4);

        let idx = reg.build_index().unwrap();
        let first_reg = idx.query(|m| m.get(&CELL_FCST).unwrap().registrations[0].clone()).value;
        // Eligibility evaluated at earliest_available_lo = t(30) MUST read BootReceipt.at = t(15),
        // NOT import time t(100), so it is Eligible!
        let elig = batch_eligibility(&reg, &[first_reg.seq], Some(t(30)), &InfoSetSnapshots::default()).unwrap();
        assert_eq!(elig.eligibility, Eligibility::Eligible);
        assert_eq!(elig.witness_bounds, Some(bounds_witness(t(15))));
    }

    mod prop {
        use super::*;

        #[test]
        fn reencode_identity() {
            let key = [0x1337_cafe_u32, 0xdead_beef_u32];
            let q = ttpt_question();
            let base_dig = Digest32([0xaa; 32]);
            let info_dig = InputManifestDigest(Digest32([0xbb; 32]));
            let mut prev = Digest32([0u8; 32]);
            let dirac_basis = Digest32([0xcc; 32]);

            for case in 0u32..10_000 {
                let words = philox4x32_10([case, 0, 0, 0], key);
                let form = words[0] % 4;
                let line = if form == 3 {
                    let head_seq = if case == 0 { 0 } else { (case - 1) as u64 };
                    let head = prev;
                    let info_sets = Digest32([((words[1] & 0xff) as u8); 32]);
                    let m = bootreceipt_manifest(head_seq, head, info_sets);
                    let received = t(1 + (words[2] % 20) as i64);
                    let tok = GitReceiveToken::sign_with_seed(
                        &WITNESS_SEED,
                        m,
                        COMMIT_HEX,
                        REFNAME,
                        received,
                    )
                    .unwrap();
                    BootLine {
                        seq: case as u64,
                        prev,
                        body: BootBody::Receipt(BootReceipt {
                            head_seq,
                            head,
                            info_sets,
                            witness: WitnessKind::GitReceive,
                            token: tok.encode().unwrap(),
                            at: bounds_witness(received),
                        }),
                    }
                } else {
                    let dist = match form {
                        0 => Representation::Closed(DistSpec::Normal {
                            mu: 10.0 + (words[1] % 500) as f64 / 10.0,
                            sd: 0.5 + (words[2] % 100) as f64 / 10.0,
                        }),
                        1 => Representation::Closed(DistSpec::Uniform {
                            lo: (words[1] % 50) as f64,
                            hi: (words[1] % 50) as f64 + 1.0 + (words[2] % 40) as f64,
                        }),
                        _ => Representation::Closed(DistSpec::Dirac {
                            at: ExactQty::new(1 + i128::from(words[1] % 100), 0, MeasUnit(1)),
                            basis: dirac_basis,
                        }),
                    };
                    let sans = ForecastRecordSansWorld {
                        question: question_id(&q),
                        estimand: sample_measurand("m0-price-v1"),
                        support: sample_support(),
                        dist,
                        info_set: info_dig,
                        rule: if words[3].is_multiple_of(2) {
                            RegistrationRule::Strict
                        } else {
                            RegistrationRule::Availability
                        },
                        resolver: ResolverId("tx.ttpt.pine_saw".into()),
                        vintage: OutcomeVintageRule::FirstPublicationHashed,
                        window: q.target_window(),
                        scoring: crps_rule(),
                        baselines: if form == 2 { vec![] } else { vec![base_dig] },
                        author: if form == 2 { baseline_author() } else { model_author() },
                        segment: SegmentKey {
                            family: FamilyKind::World,
                            estimand: sample_measurand("m0-price-v1"),
                            lane: LaneId("ttpt.pine_saw".into()),
                            region: RegionId("tx-east".into()),
                            horizon: Days(30),
                            procedure: Digest32([0x55; 32]),
                            correction: CorrectionTag::Raw,
                        },
                        lane: LaneId("ttpt.pine_saw".into()),
                        status_p: None,
                    };
                    let rec_bytes = encode_without_world(&sans).unwrap();
                    BootLine {
                        seq: case as u64,
                        prev,
                        body: BootBody::Forecast {
                            batch: (words[3] % 7) as u64 + 1,
                            record: BootRecord(rec_bytes),
                        },
                    }
                };

                let encoded = encode_boot_line(&line).unwrap();
                let decoded = decode_boot_line(&encoded).unwrap();
                assert_eq!(decoded, line);
                assert_eq!(encode_boot_line(&decoded).unwrap(), encoded);

                // Flipping a byte of the line either breaks decode/reencode directly or changes
                // its digest (which breaks the next line's prev link).
                let flip_pos = (words[2] as usize) % encoded.len();
                let mut flipped = encoded.clone();
                flipped[flip_pos] ^= 0x01;
                let orig_dig = line_digest(&encoded);
                let flip_dig = line_digest(&flipped);
                assert!(decode_boot_line(&flipped).is_err() || flip_dig != orig_dig);

                prev = orig_dig;
            }
        }
    }

    #[test]
    fn bd116_python_goldens_decode_in_rust() {
        let golden_dir = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../tools/bootchain/goldens");
        let chain_bytes =
            fs::read(golden_dir.join("golden.ndjson")).expect("read BD-116 golden.ndjson");
        assert!(chain_bytes.ends_with(b"\n"), "NDJSON must end with LF");
        assert!(!chain_bytes.contains(&b'\r'), "NDJSON must be LF-only");

        let raw_lines: Vec<&[u8]> = chain_bytes
            .split(|&b| b == b'\n')
            .filter(|l| !l.is_empty())
            .collect();
        assert_eq!(raw_lines.len(), 6, "golden.ndjson has 5 forecasts + 1 receipt");

        let mut prev = Digest32([0u8; 32]);
        let mut uncovered_info_sets: BTreeSet<Digest32> = BTreeSet::new();
        let mut last_forecast_seq = 0u64;
        let mut last_forecast_head = Digest32([0u8; 32]);

        for (idx, raw) in raw_lines.iter().enumerate() {
            let line = decode_boot_line(raw)
                .unwrap_or_else(|e| panic!("line {idx} failed strict Rust P-8 decode: {e:?}"));
            assert_eq!(line.seq, idx as u64);
            assert_eq!(line.prev, prev, "line {idx} prev link mismatch");
            assert_eq!(
                encode_boot_line(&line).unwrap(),
                *raw,
                "line {idx} re-encode not byte-identical"
            );

            let dig = line_digest(raw);
            match &line.body {
                BootBody::Forecast { record, .. } => {
                    let sans = decode_without_world(&record.0).unwrap_or_else(|e| {
                        panic!("line {idx} FMT-FCST-2 body failed Rust decode: {e:?}")
                    });
                    assert_eq!(
                        encode_without_world(&sans).unwrap(),
                        record.0,
                        "line {idx} FMT-FCST-2 re-encode not byte-identical"
                    );
                    let info_path = golden_dir
                        .join("info")
                        .join(format!("{}.json", sans.info_set.0));
                    let info_bytes = fs::read(&info_path)
                        .unwrap_or_else(|e| panic!("missing info file {info_path:?}: {e}"));
                    let info_val = canonical::decode(&info_bytes).expect("valid P-8 info file");
                    let arr = info_val.as_array().expect("info file array");
                    let shas: Vec<Sha256> = arr
                        .iter()
                        .map(|v| Sha256::from_value(v).expect("sha256 item"))
                        .collect();
                    assert_eq!(
                        encode_info_set_file(&shas).unwrap(),
                        info_bytes,
                        "info file not byte-identical P-8"
                    );
                    assert_eq!(
                        info_set_digest(&shas).unwrap(),
                        sans.info_set.0,
                        "info_set digest mismatch on line {idx}"
                    );
                    uncovered_info_sets.insert(sans.info_set.0);
                    last_forecast_seq = line.seq;
                    last_forecast_head = dig;
                }
                BootBody::Receipt(rcpt) => {
                    assert_eq!(rcpt.witness, WitnessKind::GitReceive);
                    assert_eq!(rcpt.head_seq, last_forecast_seq);
                    assert_eq!(rcpt.head, last_forecast_head);
                    let sorted_info: Vec<Digest32> = uncovered_info_sets.iter().copied().collect();
                    assert_eq!(
                        receipt_info_sets_digest(&sorted_info).unwrap(),
                        rcpt.info_sets,
                        "receipt info_sets digest mismatch"
                    );
                    let expected_manifest =
                        bootreceipt_manifest(rcpt.head_seq, rcpt.head, rcpt.info_sets);
                    let tok = GitReceiveToken::decode(&rcpt.token)
                        .expect("BD-068 binary GitReceiveToken decode");
                    assert_eq!(tok.manifest, expected_manifest);
                    assert_eq!(rcpt.at.lo, tok.received);
                    assert_eq!(rcpt.at.hi, tok.received);
                    assert_eq!(rcpt.at.evidence.source, TimeSource::Witness);
                    uncovered_info_sets.clear();
                }
            }
            prev = dig;
        }

        assert_eq!(
            prev,
            Digest32::from_hex_full(
                "ba5b77ac463d7128dadaad4471ebec9113098a356d7d44a330113902c5b51758"
            )
            .unwrap()
        );

        // Verify negative golden files break sequence/prev/canonical link integrity.
        for neg_name in [
            "neg_seq_gap.ndjson",
            "neg_broken_prev.ndjson",
            "neg_edited_line.ndjson",
        ] {
            let neg_bytes = fs::read(golden_dir.join(neg_name)).expect("read negative golden");
            let mut neg_prev = Digest32([0u8; 32]);
            let mut rejected = false;
            for (i, raw) in neg_bytes
                .split(|&b| b == b'\n')
                .filter(|l| !l.is_empty())
                .enumerate()
            {
                match decode_boot_line(raw) {
                    Ok(line) if line.seq == i as u64 && line.prev == neg_prev => {
                        neg_prev = line_digest(raw);
                    }
                    _ => {
                        rejected = true;
                        break;
                    }
                }
            }
            assert!(rejected, "{neg_name} must fail Rust chain check");
        }

        // Verify archive drill CSVs + ids.csv against bd115_receipts.json via Rust BD-289.
        let rcpts_bytes = fs::read(golden_dir.join("bd115_receipts.json")).unwrap();
        let rcpts_trimmed = rcpts_bytes.strip_suffix(b"\n").unwrap_or(&rcpts_bytes);
        let rcpts_val = canonical::decode(rcpts_trimmed).unwrap();
        let capture_sha256s: BTreeSet<Sha256> = rcpts_val
            .as_array()
            .unwrap()
            .iter()
            .map(|v| Sha256::from_value(v).unwrap())
            .collect();
        let mut stream_csvs = BTreeMap::new();
        for stream in ["bc.bcts.auction", "tx.ttpt.pine_saw", "us.bls.wpu0811"] {
            let csv = fs::read(golden_dir.join("archive").join(format!("{stream}.csv"))).unwrap();
            stream_csvs.insert(stream.to_owned(), csv);
        }
        let ids_csv = Some(fs::read(golden_dir.join("ids.csv")).unwrap());
        let mappings = verify_archive_drill(&ArchiveInputs {
            capture_sha256s,
            stream_csvs,
            ids_csv,
        })
        .expect("BD-116 golden archive drill inputs verify in Rust");
        assert_eq!(mappings.len(), 3);
    }
}
