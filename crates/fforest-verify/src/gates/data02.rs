//! §33.10 `GATE-DATA-02` M0 Week-1 mirror completeness, terms/vintage verification, frozen
//! `source_consumers.csv` parser, and scratch perturbation evaluator (`BD-110`, layer T under
//! `t-layer`, B3D-WP-03-31, -33, -34, -51, -53, -54, -56, B3D-WP-00F-2, -00F-a).
//!
//! Confinement invariants:
//! - Layer T pure evaluator: zero `fforest-ledger` dependency (`B3D-WP-08-94`), zero filesystem
//!   I/O, zero `std::process::Command` (`INV-CX-1`), zero clocks, zero floating-point arithmetic,
//!   and zero outbound network fetches (verified via explicit atomic counter).
//! - **Never opens `custody/`** (`B3D-WP-03-31`): protected rows are verified exclusively through
//!   the mirror role's `--verify-only` [`RoleVerifyReceipt`], and serialized gate measurements
//!   carry digests, counts, and identifiers only (never T3 payload or raw header bytes).
//! - Terms hash divergence between a captured receipt and the manifest row yields `Pending/268`
//!   with a terms-change event (`B3D-WP-03-34`), never `218`; stored terms bytes disagreeing with
//!   the receipt's own `terms_sha256` yield `Tampered/218`.
//! - Never files a canonical `docs/delivery/gates/GATE-DATA-02/` record while owner Week-1
//!   manifest rows and mirror captures remain pending.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::atomic::{AtomicU64, Ordering};

use fforest_core::assurance::{
    ClaimType, FMT_GATE_DOMAIN, FMT_GATEREC_DOMAIN, GateDef, Verdict,
};
use fforest_core::canonical::{self, Canonical, Value, obj};
use fforest_core::data_contract::MirrorReceipt;
use fforest_core::ids::{Digest32, Sha256};
use fforest_core::refusal::{
    REF_218, REF_240, REF_258, REF_267, REF_268, REF_527, Refusal,
};
use fforest_core::registry::{self, Value as TomlValue};
use fforest_core::sha256::sha256;
use fforest_core::time::{CivilDate, ForestTime, RecordTime, TimeEvidence, TimeSource};

pub use super::data01::{RegisterOutcome, register_run_slot_in_memory};

/// Canonical gate identifier in `registries/gates.toml`.
pub const GATE_DATA_02_ID: &str = "GATE-DATA-02";
/// Default M0 run-slot scope string proposed under `B3D-LEAD-09 (3)`.
pub const M0_DEFAULT_SCOPE: &str = "GATE-DATA-02 M0 week2 manifest";
/// Exact Week-1 receipt directory prefix (`B3D-WP-03-33`, `-53`).
pub const WEEK1_RECEIPT_DIR: &str = "mirror/week1/receipts";

fn r218(loc: &str) -> Refusal {
    Refusal::at(REF_218, loc).expect("built-in refusal 218")
}

fn r240(loc: &str) -> Refusal {
    Refusal::at(REF_240, loc).expect("built-in refusal 240")
}

fn r527(loc: &str) -> Refusal {
    Refusal::at(REF_527, loc).expect("built-in refusal 527")
}

/// Parse a strict 64-character lowercase ASCII hexadecimal SHA-256 digest (`REF_218` otherwise).
pub fn parse_lower_hex_sha256(hex: &str, loc: &str) -> Result<Sha256, Refusal> {
    let bytes = hex.as_bytes();
    if bytes.len() != 64 {
        return Err(r218(loc));
    }
    let mut out = [0u8; 32];
    for (slot, pair) in out.iter_mut().zip(bytes.as_chunks::<2>().0.iter()) {
        let hi = nibble(pair[0]).ok_or_else(|| r218(loc))?;
        let lo = nibble(pair[1]).ok_or_else(|| r218(loc))?;
        *slot = (hi << 4) | lo;
    }
    Ok(Sha256(out))
}

const fn nibble(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        _ => None,
    }
}

/// Exact Week-1 receipt relative path `mirror/week1/receipts/<source_id>__<release>.json`
/// (`B3D-WP-03-33`, `-53`).
pub fn week1_receipt_path(source_id: &str, release: &str) -> String {
    format!("{WEEK1_RECEIPT_DIR}/{source_id}__{release}.json")
}

/// One `[[source]]` row of `registries/m0_week1_mirror.toml` (`FMT-MIRROR-WEEK1-1`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Week1ManifestRow {
    pub source_id: String,
    pub url: String,
    pub release: String,
    pub terms_sha256: Sha256,
}

impl Week1ManifestRow {
    fn sort_key(&self) -> (&str, &str) {
        (self.source_id.as_str(), self.release.as_str())
    }
}

/// Parse `FMT-MIRROR-WEEK1-1` (`registries/m0_week1_mirror.toml`) under the §30.6 TOML subset.
///
/// Out-of-subset TOML refuses `527`; unknown keys, missing required fields, duplicate
/// `(source_id, release)` pairs, or non-lowercase-64-hex `terms_sha256` refuse `218`.
/// A comment-only manifest with zero active `[[source]]` rows returns `Ok(Vec::new())`.
pub fn parse_week1_manifest(file: &str, bytes: &[u8]) -> Result<Vec<Week1ManifestRow>, Refusal> {
    let doc = registry::parse(file, bytes).map_err(|_| r527("gates.data02.manifest.toml_subset"))?;
    for (k, _) in &doc.root.entries {
        if k != "source" {
            return Err(r218("gates.data02.manifest.unknown_root_key"));
        }
    }
    let Some(val) = doc.root.get("source") else {
        return Ok(Vec::new());
    };
    let TomlValue::Array(items) = val else {
        return Err(r218("gates.data02.manifest.source_not_array"));
    };

    let mut rows = Vec::with_capacity(items.len());
    let mut seen: BTreeSet<(String, String)> = BTreeSet::new();
    for item in items {
        let TomlValue::Table(tbl) = item else {
            return Err(r218("gates.data02.manifest.row_not_table"));
        };
        for (k, _) in &tbl.entries {
            if !matches!(k.as_str(), "source_id" | "url" | "release" | "terms_sha256") {
                return Err(r218("gates.data02.manifest.unknown_row_key"));
            }
        }
        let source_id = req_str(tbl, "source_id", "gates.data02.manifest.source_id")?;
        let url = req_str(tbl, "url", "gates.data02.manifest.url")?;
        let release = req_str(tbl, "release", "gates.data02.manifest.release")?;
        let terms_hex = req_str(tbl, "terms_sha256", "gates.data02.manifest.terms_sha256")?;
        let terms_sha256 =
            parse_lower_hex_sha256(&terms_hex, "gates.data02.manifest.terms_sha256")?;
        if !seen.insert((source_id.clone(), release.clone())) {
            return Err(r218("gates.data02.manifest.duplicate_key"));
        }
        rows.push(Week1ManifestRow {
            source_id,
            url,
            release,
            terms_sha256,
        });
    }
    rows.sort_by(|a, b| a.sort_key().cmp(&b.sort_key()));
    Ok(rows)
}

fn req_str(tbl: &registry::Table, key: &str, loc: &str) -> Result<String, Refusal> {
    match tbl.get(key) {
        Some(TomlValue::Str(s)) if !s.trim().is_empty() => Ok(s.clone()),
        _ => Err(r218(loc)),
    }
}

/// One row of frozen `docs/delivery/data/source_consumers.csv` (`B3D-WP-03-54`).
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct SourceConsumerRow {
    pub source_key: String,
    pub consumer: String,
    pub use_desc: String,
}

impl SourceConsumerRow {
    fn to_p8_value(&self) -> Value {
        obj([
            ("consumer", Value::str(&self.consumer)),
            ("source_key", Value::str(&self.source_key)),
            ("use", Value::str(&self.use_desc)),
        ])
    }
}

/// Parsed `source_consumers.csv` along with the exact SHA-256 of its raw frozen bytes.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ConsumerMap {
    rows: Vec<SourceConsumerRow>,
    sha256: Sha256,
}

impl ConsumerMap {
    pub fn rows(&self) -> &[SourceConsumerRow] {
        &self.rows
    }

    /// Exact SHA-256 over the raw CSV bytes, bound directly inside `GATE-DATA-02` `inputs`.
    pub const fn sha256(&self) -> Sha256 {
        self.sha256
    }

    /// Canonically sorted affected consumers for an unversioned `sources.toml` key.
    pub fn consumers_for(&self, source_key: &str) -> Vec<SourceConsumerRow> {
        let mut out: Vec<SourceConsumerRow> = self
            .rows
            .iter()
            .filter(|r| r.source_key == source_key)
            .cloned()
            .collect();
        out.sort();
        out
    }

    /// Unique `source_key` values present in this frozen table.
    pub fn source_keys(&self) -> BTreeSet<&str> {
        self.rows.iter().map(|r| r.source_key.as_str()).collect()
    }
}

/// Parse frozen `docs/delivery/data/source_consumers.csv` (`source_key,consumer,use`).
///
/// Blank lines and `#` comment lines are allowed before/between rows; the first non-comment
/// line must be `source_key,consumer,use` (exact 3 columns). Duplicate rows refuse `REF_218`.
/// Any byte edit (including comments or whitespace) changes [`ConsumerMap::sha256`].
pub fn parse_source_consumers_csv(bytes: &[u8]) -> Result<ConsumerMap, Refusal> {
    let text = std::str::from_utf8(bytes).map_err(|_| r218("gates.data02.consumers.utf8"))?;
    let mut saw_header = false;
    let mut rows = Vec::new();
    let mut seen: BTreeSet<SourceConsumerRow> = BTreeSet::new();

    for raw_line in text.lines() {
        let line = raw_line.trim_end_matches('\r').trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let cols: Vec<&str> = line.splitn(3, ',').map(str::trim).collect();
        if cols.len() != 3 {
            return Err(r218("gates.data02.consumers.column_count"));
        }
        if !saw_header {
            if cols[0] != "source_key" || cols[1] != "consumer" || cols[2] != "use" {
                return Err(r218("gates.data02.consumers.header"));
            }
            saw_header = true;
            continue;
        }
        if cols.iter().any(|c| c.is_empty()) {
            return Err(r218("gates.data02.consumers.empty_cell"));
        }
        let row = SourceConsumerRow {
            source_key: cols[0].to_owned(),
            consumer: cols[1].to_owned(),
            use_desc: cols[2].to_owned(),
        };
        if !seen.insert(row.clone()) {
            return Err(r218("gates.data02.consumers.duplicate_row"));
        }
        rows.push(row);
    }
    if !saw_header {
        return Err(r218("gates.data02.consumers.missing_header"));
    }
    rows.sort();
    Ok(ConsumerMap {
        rows,
        sha256: sha256(bytes),
    })
}

/// Mirror-role `data mirror --verify-only` verification receipt for a row whose raw bytes reside
/// in agent-unreadable `custody/` (`B3D-WP-03-31`). Carries digests/booleans only, never bytes.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RoleVerifyReceipt {
    pub source_id: String,
    pub release: String,
    pub body_sha256_ok: bool,
    pub members_ok: bool,
    pub headers_ok: bool,
    pub terms_bytes_ok: bool,
    pub receipt_terms_sha256: Sha256,
    pub role_receipt_digest: Digest32,
}

/// Stored representation checked for one manifest row.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum StoredObject {
    /// T1/T2 raw bytes stored under `mirror/week1/raw/<sha256>`.
    PublicBytes(Vec<u8>),
    /// T3/PROTECTED raw bytes held under `custody/`; verified via mirror role receipt only.
    ProtectedCustody(RoleVerifyReceipt),
    /// Registered CAS object absent (refuses `FFOREST-REF-267`, exit 8, zero live fetch).
    Absent,
}

/// Per-row evidence alongside the exact `receipt_files` map in [`Week1Snapshot`].
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RowEvidence {
    pub stored: StoredObject,
    pub member_bytes: BTreeMap<String, Vec<u8>>,
    pub stored_headers_bytes: Option<Vec<u8>>,
    pub stored_terms_bytes: Option<Vec<u8>>,
    /// Admitted `DataSourceRecord.vintage_tag` compared against the manifest row's `release`
    /// (`B3D-WP-03-53`). A mismatch refuses `258` (exit 6), never `218`.
    pub admitted_vintage_tag: Option<String>,
    /// False when the publisher lacks a configured `FMT-MIRROR-ID-1` contact (`268/5`).
    pub contact_set: bool,
    /// True when the scheduled fetch explicitly failed or timed out (`268/5`).
    pub fetch_failed: bool,
    /// Optional `(first_attempt, last_attempt)` bounds recorded for pending/held rows.
    pub attempt_window: Option<(RecordTime, RecordTime)>,
}

/// In-memory view of Week-1 receipts (`mirror/week1/receipts/<source_id>__<release>.json`) and
/// CAS/role evidence, carrying an explicit `fetch_attempts` counter confirming zero outbound
/// network fetches occur during verification.
#[derive(Debug, Default)]
pub struct Week1Snapshot {
    /// Exact relative path -> raw canonical P-8 `MirrorReceipt` bytes.
    pub receipt_files: BTreeMap<String, Vec<u8>>,
    /// `(source_id, release)` -> per-row stored evidence.
    pub row_evidence: BTreeMap<(String, String), RowEvidence>,
    /// Outbound fetch counter; strictly `0` for `GATE-DATA-02` verification.
    pub fetch_attempts: AtomicU64,
}

impl Week1Snapshot {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn insert_receipt_bytes(&mut self, source_id: &str, release: &str, raw_p8: Vec<u8>) {
        self.receipt_files
            .insert(week1_receipt_path(source_id, release), raw_p8);
    }

    pub fn insert_evidence(&mut self, source_id: &str, release: &str, ev: RowEvidence) {
        self.row_evidence
            .insert((source_id.to_owned(), release.to_owned()), ev);
    }

    pub fn fetch_count(&self) -> u64 {
        self.fetch_attempts.load(Ordering::Relaxed)
    }
}

/// Reason why a manifest row was assigned `Pending` (`FFOREST-REF-268`, exit 5).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PendingReason {
    MissingReceipt,
    FetchFailed,
    UnsetContact,
    /// Live/captured `terms_sha256` differs from manifest pin (`B3D-WP-03-34`): NOT tamper.
    TermsChanged { observed_terms_sha256: Sha256 },
}

impl PendingReason {
    fn tag(self) -> &'static str {
        match self {
            Self::MissingReceipt => "missing_receipt",
            Self::FetchFailed => "fetch_failed",
            Self::UnsetContact => "unset_contact",
            Self::TermsChanged { .. } => "terms_changed",
        }
    }

    pub const fn is_terms_change(self) -> bool {
        matches!(self, Self::TermsChanged { .. })
    }
}

/// Exact disposition assigned to each `FMT-MIRROR-WEEK1-1` row (`BD-110` §2).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RowDisposition {
    Verified,
    Missing,
    Tampered,
    VintageMismatch,
    Pending { reason: PendingReason },
}

impl RowDisposition {
    pub const fn code(self) -> Option<u16> {
        match self {
            Self::Verified => None,
            Self::Missing => Some(REF_267.0),
            Self::Tampered => Some(REF_218.0),
            Self::VintageMismatch => Some(REF_258.0),
            Self::Pending { .. } => Some(REF_268.0),
        }
    }

    pub const fn exit(self) -> u8 {
        match self {
            Self::Verified => 0,
            Self::Missing | Self::Tampered => 8,
            Self::VintageMismatch => 6,
            Self::Pending { .. } => 5,
        }
    }

    pub const fn retryable(self) -> bool {
        matches!(self, Self::Pending { .. })
    }

    pub const fn is_terms_change(self) -> bool {
        matches!(
            self,
            Self::Pending {
                reason: PendingReason::TermsChanged { .. }
            }
        )
    }

    fn name(self) -> &'static str {
        match self {
            Self::Verified => "Verified",
            Self::Missing => "Missing",
            Self::Tampered => "Tampered",
            Self::VintageMismatch => "VintageMismatch",
            Self::Pending { .. } => "Pending",
        }
    }
}

/// Per-row verification result (carries digests/counts/ids only — zero payload bytes).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RowOutcome {
    pub source_id: String,
    pub release: String,
    pub receipt_path: String,
    pub receipt_digest: Option<Digest32>,
    pub disposition: RowDisposition,
    pub code: Option<u16>,
    pub exit: u8,
    pub retryable: bool,
    pub terms_change: bool,
    pub affected_consumers: Vec<SourceConsumerRow>,
    pub held_calibration: bool,
    pub first_attempt: Option<RecordTime>,
    pub last_attempt: Option<RecordTime>,
}

impl RowOutcome {
    fn to_p8_value(&self) -> Value {
        let reason_val = match self.disposition {
            RowDisposition::Pending { reason } => match reason {
                PendingReason::TermsChanged {
                    observed_terms_sha256,
                } => obj([
                    ("kind", Value::str(reason.tag())),
                    ("observed_terms_sha256", observed_terms_sha256.to_value()),
                ]),
                _ => obj([("kind", Value::str(reason.tag()))]),
            },
            _ => Value::Null,
        };
        obj([
            (
                "affected_consumers",
                Value::Array(
                    self.affected_consumers
                        .iter()
                        .map(SourceConsumerRow::to_p8_value)
                        .collect(),
                ),
            ),
            (
                "code",
                match self.code {
                    Some(c) => Value::Int(i128::from(c)),
                    None => Value::Null,
                },
            ),
            ("disposition", Value::str(self.disposition.name())),
            ("exit", Value::Int(i128::from(self.exit))),
            ("first_attempt", opt_time_val(self.first_attempt)),
            ("held_calibration", Value::Bool(self.held_calibration)),
            ("last_attempt", opt_time_val(self.last_attempt)),
            ("pending_reason", reason_val),
            (
                "receipt_digest",
                match self.receipt_digest {
                    Some(d) => d.to_value(),
                    None => Value::Null,
                },
            ),
            ("receipt_path", Value::str(&self.receipt_path)),
            ("release", Value::str(&self.release)),
            ("retryable", Value::Bool(self.retryable)),
            ("source_id", Value::str(&self.source_id)),
            ("terms_change", Value::Bool(self.terms_change)),
        ])
    }
}

fn opt_time_val(t: Option<RecordTime>) -> Value {
    match t {
        Some(rt) => rt.to_value(),
        None => Value::Null,
    }
}

/// One held-calibration disposition row emitted per `(non-Verified row, affected consumer)`.
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct HeldDisposition {
    pub source_id: String,
    pub release: String,
    pub consumer: String,
    pub use_desc: String,
    pub code: u16,
    pub terms_change: bool,
}

impl HeldDisposition {
    fn to_p8_value(&self) -> Value {
        obj([
            ("code", Value::Int(i128::from(self.code))),
            ("consumer", Value::str(&self.consumer)),
            ("release", Value::str(&self.release)),
            ("source_id", Value::str(&self.source_id)),
            ("terms_change", Value::Bool(self.terms_change)),
            ("use", Value::str(&self.use_desc)),
        ])
    }
}

/// Counting summary enforcing `verified + missing + tampered + vintage_mismatch + pending == manifest_len`.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct CountingSummary {
    pub manifest_len: u64,
    pub verified: u64,
    pub missing: u64,
    pub tampered: u64,
    pub vintage_mismatch: u64,
    pub pending: u64,
}

impl CountingSummary {
    pub const fn sum(self) -> u64 {
        self.verified
            .saturating_add(self.missing)
            .saturating_add(self.tampered)
            .saturating_add(self.vintage_mismatch)
            .saturating_add(self.pending)
    }

    pub const fn identity_holds(self) -> bool {
        self.sum() == self.manifest_len
    }

    fn to_p8_value(self) -> Value {
        obj([
            ("manifest_len", Value::Int(i128::from(self.manifest_len))),
            ("missing", Value::Int(i128::from(self.missing))),
            ("pending", Value::Int(i128::from(self.pending))),
            ("tampered", Value::Int(i128::from(self.tampered))),
            ("verified", Value::Int(i128::from(self.verified))),
            (
                "vintage_mismatch",
                Value::Int(i128::from(self.vintage_mismatch)),
            ),
        ])
    }
}

/// Results of the three planted scratch perturbation controls (`BD-110` §3).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PerturbationResults {
    pub tamper_code: u16,
    pub tamper_exit: u8,
    pub tamper_fetches: u64,
    pub missing_code: u16,
    pub missing_exit: u8,
    pub missing_fetches: u64,
    pub fetch_fail_code: u16,
    pub fetch_fail_exit: u8,
}

impl PerturbationResults {
    pub const fn tamper_ok(self) -> bool {
        self.tamper_code == REF_218.0 && self.tamper_exit == 8 && self.tamper_fetches == 0
    }

    pub const fn missing_ok(self) -> bool {
        self.missing_code == REF_267.0 && self.missing_exit == 8 && self.missing_fetches == 0
    }

    pub const fn fetch_fail_ok(self) -> bool {
        self.fetch_fail_code == REF_268.0 && self.fetch_fail_exit == 5
    }

    pub const fn all_passed(self) -> bool {
        self.tamper_ok() && self.missing_ok() && self.fetch_fail_ok()
    }

    fn to_p8_value(self) -> Value {
        obj([
            (
                "fetch_fail",
                obj([
                    ("code", Value::Int(i128::from(self.fetch_fail_code))),
                    ("exit", Value::Int(i128::from(self.fetch_fail_exit))),
                    ("ok", Value::Bool(self.fetch_fail_ok())),
                ]),
            ),
            (
                "missing",
                obj([
                    ("code", Value::Int(i128::from(self.missing_code))),
                    ("exit", Value::Int(i128::from(self.missing_exit))),
                    ("fetches", Value::Int(i128::from(self.missing_fetches))),
                    ("ok", Value::Bool(self.missing_ok())),
                ]),
            ),
            (
                "tamper",
                obj([
                    ("code", Value::Int(i128::from(self.tamper_code))),
                    ("exit", Value::Int(i128::from(self.tamper_exit))),
                    ("fetches", Value::Int(i128::from(self.tamper_fetches))),
                    ("ok", Value::Bool(self.tamper_ok())),
                ]),
            ),
        ])
    }
}

/// Complete deterministic output of evaluating `GATE-DATA-02`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GateData02Evaluation {
    pub verdict: Verdict,
    pub synthetic: bool,
    /// True iff `synthetic == false` and the manifest contained at least one active row.
    pub eligible_as_canonical_m0: bool,
    /// `manifest_len + 3` (`BD-110` §6).
    pub n: u64,
    pub manifest_sha256: Sha256,
    pub consumers_sha256: Sha256,
    pub inputs_digest: Digest32,
    pub controls_digest: Digest32,
    pub measurements_p8: Vec<u8>,
    pub measurements_digest: Digest32,
    pub outputs_p8: Vec<u8>,
    pub outputs_digest: Digest32,
    pub counts: CountingSummary,
    pub rows: Vec<RowOutcome>,
    /// Every non-Verified row (missing, tampered, vintage mismatch, pending, terms change).
    pub pending_list: Vec<RowOutcome>,
    /// One entry per `(non-Verified row, affected consumer)` holding dependent calibration.
    pub held_dispositions: Vec<HeldDisposition>,
    pub perturb: PerturbationResults,
    pub fetch_count: u64,
    pub risk_07_triggered: bool,
    pub failures: Vec<String>,
}

/// Configuration header passed to [`evaluate_gate_data_02`] to keep parameter count tight.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EvalContext<'a> {
    pub manifest_sha256: Sha256,
    pub synthetic: bool,
    pub argv: &'a [String],
}

fn verify_one_row(
    row: &Week1ManifestRow,
    snapshot: &Week1Snapshot,
    consumers: &ConsumerMap,
) -> RowOutcome {
    let receipt_path = week1_receipt_path(&row.source_id, &row.release);
    let ev = snapshot
        .row_evidence
        .get(&(row.source_id.clone(), row.release.clone()));
    let contact_set = ev.is_none_or(|e| e.contact_set);
    let fetch_failed = ev.is_some_and(|e| e.fetch_failed);
    let (first_attempt, last_attempt) = match ev.and_then(|e| e.attempt_window) {
        Some((a, b)) => (Some(a), Some(b)),
        None => (None, None),
    };

    let (disposition, receipt_digest, rcpt_time) = match snapshot.receipt_files.get(&receipt_path) {
        None => {
            let reason = if !contact_set {
                PendingReason::UnsetContact
            } else if fetch_failed {
                PendingReason::FetchFailed
            } else {
                PendingReason::MissingReceipt
            };
            (RowDisposition::Pending { reason }, None, None)
        }
        Some(raw_p8) => {
            let r_dig = Digest32::derive(FMT_GATEREC_DOMAIN, raw_p8);
            match decode_canonical_receipt(raw_p8) {
                Err(_) => (RowDisposition::Tampered, Some(r_dig), None),
                Ok(rcpt) => {
                    let source_matches = rcpt.source_id == row.source_id
                        || rcpt
                            .source_id
                            .strip_prefix(&row.source_id)
                            .is_some_and(|rest| rest.starts_with('.'));
                    if !source_matches {
                        (RowDisposition::Tampered, Some(r_dig), Some(rcpt.retrieved))
                    } else {
                        let disp = classify_with_receipt(row, &rcpt, ev);
                        (disp, Some(r_dig), Some(rcpt.retrieved))
                    }
                }
            }
        }
    };

    let is_non_verified = disposition != RowDisposition::Verified;
    let affected_consumers = if is_non_verified {
        consumers.consumers_for(&row.source_id)
    } else {
        Vec::new()
    };

    RowOutcome {
        source_id: row.source_id.clone(),
        release: row.release.clone(),
        receipt_path,
        receipt_digest,
        disposition,
        code: disposition.code(),
        exit: disposition.exit(),
        retryable: disposition.retryable(),
        terms_change: disposition.is_terms_change(),
        affected_consumers,
        held_calibration: is_non_verified,
        first_attempt: first_attempt.or(rcpt_time),
        last_attempt: last_attempt.or(rcpt_time),
    }
}

fn decode_canonical_receipt(raw_p8: &[u8]) -> Result<MirrorReceipt, Refusal> {
    let val = canonical::decode(raw_p8).map_err(|_| r218("gates.data02.receipt.decode"))?;
    let rcpt =
        MirrorReceipt::from_value(&val).map_err(|_| r218("gates.data02.receipt.from_value"))?;
    rcpt.validate()?;
    let roundtrip =
        canonical::to_bytes(&rcpt).map_err(|_| r218("gates.data02.receipt.reencode"))?;
    if roundtrip != raw_p8 {
        return Err(r218("gates.data02.receipt.noncanonical"));
    }
    Ok(rcpt)
}

fn classify_with_receipt(
    row: &Week1ManifestRow,
    rcpt: &MirrorReceipt,
    ev: Option<&RowEvidence>,
) -> RowDisposition {
    let Some(ev) = ev else {
        return RowDisposition::Missing;
    };
    match &ev.stored {
        StoredObject::Absent => return RowDisposition::Missing,
        StoredObject::ProtectedCustody(role) => {
            if role.source_id != row.source_id
                || role.release != row.release
                || !role.body_sha256_ok
                || !role.members_ok
                || !role.headers_ok
                || !role.terms_bytes_ok
                || role.receipt_terms_sha256 != rcpt.terms_sha256
            {
                return RowDisposition::Tampered;
            }
        }
        StoredObject::PublicBytes(body) => {
            if (body.len() as u64) != rcpt.body_bytes || sha256(body) != rcpt.content_sha256 {
                return RowDisposition::Tampered;
            }
            for (member_name, want_sha) in &rcpt.members {
                match ev.member_bytes.get(member_name) {
                    None => return RowDisposition::Missing,
                    Some(got) if sha256(got) != *want_sha => return RowDisposition::Tampered,
                    Some(_) => {}
                }
            }
            if let Some(hdr) = &ev.stored_headers_bytes
                && sha256(hdr) != rcpt.headers_sha256
            {
                return RowDisposition::Tampered;
            }
            if let Some(terms_b) = &ev.stored_terms_bytes
                && sha256(terms_b) != rcpt.terms_sha256
            {
                return RowDisposition::Tampered;
            }
        }
    }

    // B3D-WP-03-34: receipt terms_sha256 differing from manifest pin is a terms change (Pending/268),
    // NOT a tamper (218). Stored terms bytes contradicting the receipt itself were already flagged 218.
    if rcpt.terms_sha256 != row.terms_sha256 {
        return RowDisposition::Pending {
            reason: PendingReason::TermsChanged {
                observed_terms_sha256: rcpt.terms_sha256,
            },
        };
    }

    // B3D-WP-03-53: admitted DataSourceRecord.vintage_tag differing from row.release refuses 258.
    if let Some(tag) = &ev.admitted_vintage_tag
        && tag != &row.release
    {
        return RowDisposition::VintageMismatch;
    }

    RowDisposition::Verified
}

/// Run the three in-memory scratch perturbation drills (flip one byte -> `218/8`, hide one
/// member -> `267/8`, unset contact / failed fetch -> `268/5`) with zero outbound fetches.
pub fn run_scratch_perturbation_drill(
    sample_body: &[u8],
    member_name: &str,
    member_bytes: &[u8],
) -> PerturbationResults {
    let t = ForestTime::from_civil(CivilDate::new(2026, 1, 15).expect("date"), 0).expect("time");
    let rt = RecordTime::new(
        t,
        t,
        TimeEvidence {
            source: TimeSource::Mirror,
            receipt: None,
        },
    )
    .expect("bounds");
    let terms_sha = sha256(b"scratch-terms-v1");
    let hdr_sha = sha256(b"http:200");
    let rcpt = MirrorReceipt {
        source_id: "scratch.sample".to_owned(),
        tool: "curl".to_owned(),
        argv: vec!["--silent".to_owned()],
        http_status: 200,
        headers_sha256: hdr_sha,
        body_bytes: sample_body.len() as u64,
        content_sha256: sha256(sample_body),
        terms_sha256: terms_sha,
        members: vec![(member_name.to_owned(), sha256(member_bytes))],
        retrieved: rt,
    };
    let rcpt_p8 = canonical::to_bytes(&rcpt).expect("canonical scratch receipt");
    let row = Week1ManifestRow {
        source_id: "scratch.sample".to_owned(),
        url: "https://data.example.gov/scratch".to_owned(),
        release: "2026-01".to_owned(),
        terms_sha256: terms_sha,
    };
    let empty_csv = parse_source_consumers_csv(b"source_key,consumer,use\n").expect("empty csv");

    // 1. Flip one byte of a scratch copy -> 218/8, 0 fetches.
    let mut tampered = if sample_body.is_empty() {
        vec![0x01]
    } else {
        sample_body.to_vec()
    };
    tampered[0] ^= 0x01;
    let mut s_tamper = Week1Snapshot::new();
    s_tamper.insert_receipt_bytes(&row.source_id, &row.release, rcpt_p8.clone());
    let mut members_full = BTreeMap::new();
    members_full.insert(member_name.to_owned(), member_bytes.to_vec());
    s_tamper.insert_evidence(
        &row.source_id,
        &row.release,
        RowEvidence {
            stored: StoredObject::PublicBytes(tampered),
            member_bytes: members_full,
            stored_headers_bytes: None,
            stored_terms_bytes: None,
            admitted_vintage_tag: Some(row.release.clone()),
            contact_set: true,
            fetch_failed: false,
            attempt_window: None,
        },
    );
    let o_tamper = verify_one_row(&row, &s_tamper, &empty_csv);

    // 2. Hide the registered member -> 267/8, 0 fetches.
    let mut s_missing = Week1Snapshot::new();
    s_missing.insert_receipt_bytes(&row.source_id, &row.release, rcpt_p8);
    s_missing.insert_evidence(
        &row.source_id,
        &row.release,
        RowEvidence {
            stored: StoredObject::PublicBytes(sample_body.to_vec()),
            member_bytes: BTreeMap::new(),
            stored_headers_bytes: None,
            stored_terms_bytes: None,
            admitted_vintage_tag: Some(row.release.clone()),
            contact_set: true,
            fetch_failed: false,
            attempt_window: None,
        },
    );
    let o_missing = verify_one_row(&row, &s_missing, &empty_csv);

    // 3. Unset contact / failed scheduled fetch -> 268/5.
    let mut s_fail = Week1Snapshot::new();
    s_fail.insert_evidence(
        &row.source_id,
        &row.release,
        RowEvidence {
            stored: StoredObject::Absent,
            member_bytes: BTreeMap::new(),
            stored_headers_bytes: None,
            stored_terms_bytes: None,
            admitted_vintage_tag: None,
            contact_set: false,
            fetch_failed: true,
            attempt_window: Some((rt, rt)),
        },
    );
    let o_fail = verify_one_row(&row, &s_fail, &empty_csv);

    PerturbationResults {
        tamper_code: o_tamper.code.unwrap_or(0),
        tamper_exit: o_tamper.exit,
        tamper_fetches: s_tamper.fetch_count(),
        missing_code: o_missing.code.unwrap_or(0),
        missing_exit: o_missing.exit,
        missing_fetches: s_missing.fetch_count(),
        fetch_fail_code: o_fail.code.unwrap_or(0),
        fetch_fail_exit: o_fail.exit,
    }
}

/// Evaluate `GATE-DATA-02` deterministically over manifest rows (in ANY order — sorted
/// internally by `(source_id, release)`), a Week-1 snapshot, frozen `source_consumers.csv`,
/// and perturbation drill results (`B3D-WP-03-31`, `-33`, `-34`, `-53`, `-54`, `-56`).
pub fn evaluate_gate_data_02(
    manifest_rows: &[Week1ManifestRow],
    snapshot: &Week1Snapshot,
    consumers: &ConsumerMap,
    perturb: PerturbationResults,
    ctx: &EvalContext<'_>,
) -> Result<GateData02Evaluation, Refusal> {
    let mut sorted: Vec<&Week1ManifestRow> = manifest_rows.iter().collect();
    sorted.sort_by(|a, b| a.sort_key().cmp(&b.sort_key()));
    for pair in sorted.windows(2) {
        if pair[0].sort_key() == pair[1].sort_key() {
            return Err(r218("gates.data02.duplicate_manifest_row"));
        }
    }

    let mut counts = CountingSummary {
        manifest_len: sorted.len() as u64,
        ..CountingSummary::default()
    };
    let mut outcomes = Vec::with_capacity(sorted.len());
    let mut pending_list = Vec::new();
    let mut held_dispositions = Vec::new();
    let mut receipt_digests = Vec::new();
    let mut failures = Vec::new();

    for row in sorted {
        let out = verify_one_row(row, snapshot, consumers);
        if let Some(d) = out.receipt_digest {
            receipt_digests.push(d);
        }
        match out.disposition {
            RowDisposition::Verified => counts.verified += 1,
            RowDisposition::Missing => {
                counts.missing += 1;
                failures.push(format!("row:{}__{}:missing_267", out.source_id, out.release));
            }
            RowDisposition::Tampered => {
                counts.tampered += 1;
                failures.push(format!("row:{}__{}:tampered_218", out.source_id, out.release));
            }
            RowDisposition::VintageMismatch => {
                counts.vintage_mismatch += 1;
                failures.push(format!(
                    "row:{}__{}:vintage_mismatch_258",
                    out.source_id, out.release
                ));
            }
            RowDisposition::Pending { .. } => counts.pending += 1,
        }
        if out.held_calibration {
            let code = out.code.unwrap_or(REF_268.0);
            for c in &out.affected_consumers {
                held_dispositions.push(HeldDisposition {
                    source_id: out.source_id.clone(),
                    release: out.release.clone(),
                    consumer: c.consumer.clone(),
                    use_desc: c.use_desc.clone(),
                    code,
                    terms_change: out.terms_change,
                });
            }
            pending_list.push(out.clone());
        }
        outcomes.push(out);
    }
    held_dispositions.sort();

    if !perturb.tamper_ok() {
        failures.push("perturb:tamper:expected_218_exit_8_zero_fetch".to_owned());
    }
    if !perturb.missing_ok() {
        failures.push("perturb:missing:expected_267_exit_8_zero_fetch".to_owned());
    }
    if !perturb.fetch_fail_ok() {
        failures.push("perturb:fetch_fail:expected_268_exit_5".to_owned());
    }

    let fetch_count = snapshot.fetch_count();
    if fetch_count != 0 {
        failures.push("verify:nonzero_outbound_fetches".to_owned());
    }

    // B3D-WP-03-56 verdict: Pass iff no 267/218/258 row, all three perturbation controls pass,
    // zero outbound fetches occurred, and every non-Verified row is a held Pending/268 row.
    let all_non_verified_pending = outcomes
        .iter()
        .all(|r| r.disposition == RowDisposition::Verified || (r.code == Some(REF_268.0) && r.held_calibration));
    let verdict = if counts.missing == 0
        && counts.tampered == 0
        && counts.vintage_mismatch == 0
        && all_non_verified_pending
        && perturb.all_passed()
        && fetch_count == 0
    {
        Verdict::Pass
    } else {
        Verdict::Fail
    };

    let risk_07_triggered = verdict == Verdict::Fail;
    let eligible_as_canonical_m0 = !ctx.synthetic && !outcomes.is_empty();
    let n = counts.manifest_len.saturating_add(3);

    let inputs_val = obj([
        ("consumers_csv_sha256", consumers.sha256().to_value()),
        ("manifest_sha256", ctx.manifest_sha256.to_value()),
        (
            "receipt_digests",
            Value::Array(receipt_digests.iter().map(Digest32::to_value).collect()),
        ),
    ]);
    let inputs_p8 = canonical::encode(&inputs_val).map_err(|_| r218("gates.data02.inputs_p8"))?;
    let inputs_digest = Digest32::derive(FMT_GATEREC_DOMAIN, &inputs_p8);

    let controls_p8 =
        canonical::encode(&perturb.to_p8_value()).map_err(|_| r218("gates.data02.controls_p8"))?;
    let controls_digest = Digest32::derive(FMT_GATEREC_DOMAIN, &controls_p8);

    let thresholds_val = obj([
        ("max_missing_267", Value::Int(0)),
        ("max_outbound_fetches", Value::Int(0)),
        ("max_tampered_218", Value::Int(0)),
        ("max_vintage_mismatch_258", Value::Int(0)),
        ("require_pending_held", Value::Bool(true)),
        ("require_perturb_controls", Value::Bool(true)),
    ]);
    let verdict_str = match verdict {
        Verdict::Pass => "Pass",
        Verdict::Fail => "Fail",
        Verdict::Indeterminate => "Indeterminate",
        Verdict::Pending => "Pending",
        Verdict::NotApplicable => "NotApplicable",
    };
    let results_val = obj([
        ("counts", counts.to_p8_value()),
        ("fetch_count", Value::Int(i128::from(fetch_count))),
        (
            "held_dispositions",
            Value::Array(held_dispositions.iter().map(HeldDisposition::to_p8_value).collect()),
        ),
        (
            "pending_list",
            Value::Array(pending_list.iter().map(RowOutcome::to_p8_value).collect()),
        ),
        ("risk_07_triggered", Value::Bool(risk_07_triggered)),
        (
            "rows",
            Value::Array(outcomes.iter().map(RowOutcome::to_p8_value).collect()),
        ),
        ("verdict", Value::str(verdict_str)),
    ]);
    let measurements_val = Value::Array(vec![
        Value::str("measurements"),
        inputs_val,
        thresholds_val,
        controls_digest.to_value(),
        results_val,
    ]);
    let measurements_p8 =
        canonical::encode(&measurements_val).map_err(|_| r218("gates.data02.measurements_p8"))?;
    let measurements_digest = Digest32::derive(FMT_GATEREC_DOMAIN, &measurements_p8);

    let exit_i: i128 = if verdict == Verdict::Pass { 0 } else { 8 };
    let outputs_val = Value::Array(vec![
        Value::str("execution"),
        Value::Array(ctx.argv.iter().map(Value::str).collect()),
        Value::Int(exit_i),
        measurements_digest.to_value(),
        Value::str(""),
    ]);
    let outputs_p8 =
        canonical::encode(&outputs_val).map_err(|_| r218("gates.data02.outputs_p8"))?;
    let outputs_digest = Digest32::derive(FMT_GATEREC_DOMAIN, &outputs_p8);

    Ok(GateData02Evaluation {
        verdict,
        synthetic: ctx.synthetic,
        eligible_as_canonical_m0,
        n,
        manifest_sha256: ctx.manifest_sha256,
        consumers_sha256: consumers.sha256(),
        inputs_digest,
        controls_digest,
        measurements_p8,
        measurements_digest,
        outputs_p8,
        outputs_digest,
        counts,
        rows: outcomes,
        pending_list,
        held_dispositions,
        perturb,
        fetch_count,
        risk_07_triggered,
        failures,
    })
}

/// Validate `GATE-DATA-02`'s seeded `registries/gates.toml` row matches `B3D-WP-03-51` and
/// `B3D-WP-00F-2` (`claim = Discipline`, `owner = "33.10"`, `arms = []`, `alpha = None`,
/// `operating_curve = []`).
pub fn verify_seeded_gate_def(row: &GateDef) -> Result<Digest32, Refusal> {
    if row.id.as_str() != GATE_DATA_02_ID
        || row.claim != ClaimType::Discipline
        || row.owner.as_str() != "33.10"
        || !row.arms.is_empty()
        || row.alpha.is_some()
        || !row.operating_curve.is_empty()
        || row.alias_of.is_some()
    {
        return Err(r240("gates.data02.seeded_row_fields"));
    }
    let p8 = row
        .to_p8()
        .map_err(|_| r240("gates.data02.seeded_row_p8"))?;
    Ok(Digest32::derive(FMT_GATE_DOMAIN, &p8))
}

#[cfg(test)]
mod tests {
    use super::*;
    use fforest_core::assurance::{GateRun, parse_gates_toml};
    use fforest_core::ids::Milestone;

    const REPO_GATES_TOML: &[u8] = include_bytes!("../../../../registries/gates.toml");
    const REPO_WEEK1_TOML: &[u8] = include_bytes!("../../../../registries/m0_week1_mirror.toml");
    const REPO_CONSUMERS_CSV: &[u8] =
        include_bytes!("../../../../docs/delivery/data/source_consumers.csv");

    fn rt() -> RecordTime {
        let t =
            ForestTime::from_civil(CivilDate::new(2026, 1, 20).expect("date"), 0).expect("time");
        RecordTime::new(
            t,
            t,
            TimeEvidence {
                source: TimeSource::Mirror,
                receipt: None,
            },
        )
        .expect("bounds")
    }

    fn mk_receipt(
        source_id: &str,
        body: &[u8],
        terms: &[u8],
        headers: &[u8],
        members: &[(&str, &[u8])],
    ) -> (MirrorReceipt, Vec<u8>) {
        let r = MirrorReceipt {
            source_id: source_id.to_owned(),
            tool: "curl".to_owned(),
            argv: vec!["--fail".to_owned()],
            http_status: 200,
            headers_sha256: sha256(headers),
            body_bytes: body.len() as u64,
            content_sha256: sha256(body),
            terms_sha256: sha256(terms),
            members: members
                .iter()
                .map(|(n, b)| ((*n).to_owned(), sha256(b)))
                .collect(),
            retrieved: rt(),
        };
        let bytes = canonical::to_bytes(&r).expect("encode receipt");
        (r, bytes)
    }

    fn mk_row(source_id: &str, release: &str, terms: &[u8]) -> Week1ManifestRow {
        Week1ManifestRow {
            source_id: source_id.to_owned(),
            url: format!("https://data.example.gov/{source_id}/{release}"),
            release: release.to_owned(),
            terms_sha256: sha256(terms),
        }
    }

    fn good_perturb() -> PerturbationResults {
        run_scratch_perturbation_drill(b"sample-zip-payload", "entry.csv", b"a,b\n1,2\n")
    }

    fn sample_consumers() -> ConsumerMap {
        let csv = b"source_key,consumer,use\n\
tamu.ttpt,BD-116,week-2 bootstrap TTPT price fixture\n\
tamu.ttpt,GATE-WEDGE-01,primary Southern stumpage anchor\n\
ldaf.quarterly,BD-428,VAL-only plausibility stream\n\
usfs.treemap,BD-101,stand prior raster capture\n\
usfs.lcms,BD-101,land-cover change layer\n\
ornl.bt23,BD-104,harvest and chipping cost driver\n\
usfs.fiadb,BD-100,EVALID pinned inventory query\n";
        parse_source_consumers_csv(csv).expect("parse sample csv")
    }

    fn sample_ctx(argv: &[String]) -> EvalContext<'_> {
        EvalContext {
            manifest_sha256: sha256(b"fixture-manifest-v1"),
            synthetic: false,
            argv,
        }
    }

    fn argv() -> Vec<String> {
        vec!["bash".to_owned(), "e2e/data_gate02.sh".to_owned()]
    }

    fn add_verified_public(
        snap: &mut Week1Snapshot,
        source_id: &str,
        release: &str,
        body: &[u8],
        terms: &[u8],
    ) -> Week1ManifestRow {
        let hdr = b"HTTP/2 200";
        let (_, r_p8) = mk_receipt(source_id, body, terms, hdr, &[]);
        snap.insert_receipt_bytes(source_id, release, r_p8);
        snap.insert_evidence(
            source_id,
            release,
            RowEvidence {
                stored: StoredObject::PublicBytes(body.to_vec()),
                member_bytes: BTreeMap::new(),
                stored_headers_bytes: Some(hdr.to_vec()),
                stored_terms_bytes: Some(terms.to_vec()),
                admitted_vintage_tag: Some(release.to_owned()),
                contact_set: true,
                fetch_failed: false,
                attempt_window: None,
            },
        );
        mk_row(source_id, release, terms)
    }

    #[test]
    fn one_disposition_per_row() {
        let mut snap = Week1Snapshot::new();
        let r_ok = add_verified_public(&mut snap, "usfs.treemap", "2023", b"tm-ok", b"t1");
        let r_miss = add_verified_public(&mut snap, "usfs.lcms", "v2025-11", b"lcms", b"t2");
        snap.row_evidence
            .get_mut(&("usfs.lcms".into(), "v2025-11".into()))
            .unwrap()
            .stored = StoredObject::Absent;
        let r_tamp = add_verified_public(&mut snap, "ornl.bt23", "BT23", b"bt-ok", b"t3");
        snap.row_evidence
            .get_mut(&("ornl.bt23".into(), "BT23".into()))
            .unwrap()
            .stored = StoredObject::PublicBytes(b"bt-XX".to_vec());
        let r_pend = mk_row("tamu.ttpt", "2026-Jul-Aug", b"t4");

        let av = argv();
        let eval = evaluate_gate_data_02(
            &[r_ok, r_miss, r_tamp, r_pend],
            &snap,
            &sample_consumers(),
            good_perturb(),
            &sample_ctx(&av),
        )
        .unwrap();
        assert_eq!(eval.rows.len(), 4);
        assert_eq!(eval.counts.verified, 1);
        assert_eq!(eval.counts.missing, 1);
        assert_eq!(eval.counts.tampered, 1);
        assert_eq!(eval.counts.pending, 1);
        assert_eq!(eval.n, 7);
    }

    #[test]
    fn counting_identity() {
        let mut snap = Week1Snapshot::new();
        let r1 = add_verified_public(&mut snap, "usfs.treemap", "2023", b"ok", b"t1");
        let r2 = add_verified_public(&mut snap, "usfs.lcms", "v2025-11", b"miss", b"t2");
        snap.row_evidence
            .get_mut(&("usfs.lcms".into(), "v2025-11".into()))
            .unwrap()
            .stored = StoredObject::Absent;
        let r3 = add_verified_public(&mut snap, "ornl.bt23", "BT23", b"tamp", b"t3");
        snap.row_evidence
            .get_mut(&("ornl.bt23".into(), "BT23".into()))
            .unwrap()
            .stored = StoredObject::PublicBytes(b"tamX".to_vec());
        let r4 = add_verified_public(&mut snap, "ldaf.quarterly", "2026-Q1", b"ldaf", b"t4");
        snap.row_evidence
            .get_mut(&("ldaf.quarterly".into(), "2026-Q1".into()))
            .unwrap()
            .admitted_vintage_tag = Some("2026-Q2".into());
        let r5 = mk_row("tamu.ttpt", "2026-Jul-Aug", b"t5");

        let av = argv();
        let eval = evaluate_gate_data_02(
            &[r1, r2, r3, r4, r5],
            &snap,
            &sample_consumers(),
            good_perturb(),
            &sample_ctx(&av),
        )
        .unwrap();
        assert_eq!(eval.counts.manifest_len, 5);
        assert_eq!(eval.counts.verified, 1);
        assert_eq!(eval.counts.missing, 1);
        assert_eq!(eval.counts.tampered, 1);
        assert_eq!(eval.counts.vintage_mismatch, 1);
        assert_eq!(eval.counts.pending, 1);
        assert!(eval.counts.identity_holds());
    }

    #[test]
    fn receipt_path_week1() {
        assert_eq!(
            week1_receipt_path("ldaf.quarterly", "2026-Q1"),
            "mirror/week1/receipts/ldaf.quarterly__2026-Q1.json"
        );
        let row_missing_file = mk_row("ldaf.quarterly", "2026-Q1", b"terms");
        let row_bad_json = mk_row("tamu.ttpt", "2026-Jul-Aug", b"terms");
        let mut snap = Week1Snapshot::new();
        // Wrong filename is ignored -> row stays Pending/268.
        snap.receipt_files.insert(
            "mirror/week1/receipts/ldaf.quarterly-2026-Q1.json".into(),
            b"{}".to_vec(),
        );
        // Non-canonical whitespace in exact Week-1 receipt path -> Tampered/218.
        let (_, mut noncanon) = mk_receipt("tamu.ttpt", b"pdf", b"terms", b"hdr", &[]);
        noncanon.push(b'\n');
        snap.insert_receipt_bytes("tamu.ttpt", "2026-Jul-Aug", noncanon);

        let av = argv();
        let eval = evaluate_gate_data_02(
            &[row_missing_file, row_bad_json],
            &snap,
            &sample_consumers(),
            good_perturb(),
            &sample_ctx(&av),
        )
        .unwrap();
        assert_eq!(eval.rows[0].code, Some(268));
        assert_eq!(eval.rows[0].exit, 5);
        assert_eq!(eval.rows[1].disposition, RowDisposition::Tampered);
        assert_eq!(eval.rows[1].code, Some(218));
        assert_eq!(eval.rows[1].exit, 8);
    }

    #[test]
    fn vintage_mismatch_is_258() {
        let mut snap = Week1Snapshot::new();
        let row = add_verified_public(&mut snap, "usfs.treemap", "2023", b"payload", b"terms");
        snap.row_evidence
            .get_mut(&("usfs.treemap".into(), "2023".into()))
            .unwrap()
            .admitted_vintage_tag = Some("2022".into());

        let av = argv();
        let eval = evaluate_gate_data_02(
            &[row],
            &snap,
            &sample_consumers(),
            good_perturb(),
            &sample_ctx(&av),
        )
        .unwrap();
        assert_eq!(eval.rows[0].disposition, RowDisposition::VintageMismatch);
        assert_eq!(eval.rows[0].code, Some(258));
        assert_eq!(eval.rows[0].exit, 6);
        assert_ne!(eval.rows[0].code, Some(218));
        assert_eq!(eval.verdict, Verdict::Fail);
    }

    #[test]
    fn protected_row_uses_role_receipt() {
        let terms = b"usfs-fia-terms";
        let (_, r_p8) = mk_receipt("usfs.fiadb", b"SECRET_CUSTODY_BYTES", terms, b"hdr", &[]);
        let mut snap = Week1Snapshot::new();
        snap.insert_receipt_bytes("usfs.fiadb", "TX-2025", r_p8);
        snap.insert_evidence(
            "usfs.fiadb",
            "TX-2025",
            RowEvidence {
                stored: StoredObject::ProtectedCustody(RoleVerifyReceipt {
                    source_id: "usfs.fiadb".into(),
                    release: "TX-2025".into(),
                    body_sha256_ok: true,
                    members_ok: true,
                    headers_ok: true,
                    terms_bytes_ok: true,
                    receipt_terms_sha256: sha256(terms),
                    role_receipt_digest: Digest32([0xaa; 32]),
                }),
                member_bytes: BTreeMap::new(),
                stored_headers_bytes: None,
                stored_terms_bytes: None,
                admitted_vintage_tag: Some("TX-2025".into()),
                contact_set: true,
                fetch_failed: false,
                attempt_window: None,
            },
        );
        let av = argv();
        let eval = evaluate_gate_data_02(
            &[mk_row("usfs.fiadb", "TX-2025", terms)],
            &snap,
            &sample_consumers(),
            good_perturb(),
            &sample_ctx(&av),
        )
        .unwrap();
        assert_eq!(eval.rows[0].disposition, RowDisposition::Verified);
        assert_eq!(eval.verdict, Verdict::Pass);

        // Source-level confinement: production code never touches std::fs (never opens custody/).
        let prod_src = include_str!("data02.rs")
            .split("\n#[cfg(test)]\n")
            .next()
            .expect("production section");
        assert!(!prod_src.contains("std::fs"));
    }

    #[test]
    fn verdict_mapping() {
        let av = argv();
        let c = sample_consumers();
        let p_ok = good_perturb();

        // All Verified -> Pass.
        let mut s_all = Week1Snapshot::new();
        let r1 = add_verified_public(&mut s_all, "usfs.treemap", "2023", b"a", b"t1");
        let e1 = evaluate_gate_data_02(std::slice::from_ref(&r1), &s_all, &c, p_ok, &sample_ctx(&av)).unwrap();
        assert_eq!(e1.verdict, Verdict::Pass);
        assert!(!e1.risk_07_triggered);

        // Verified + held Pending/268 -> Pass with pending row still held (B3D-WP-03-56).
        let r_pend = mk_row("tamu.ttpt", "2026-Jul-Aug", b"t2");
        let e2 = evaluate_gate_data_02(&[r1.clone(), r_pend], &s_all, &c, p_ok, &sample_ctx(&av)).unwrap();
        assert_eq!(e2.verdict, Verdict::Pass);
        assert_eq!(e2.counts.pending, 1);
        assert_eq!(e2.pending_list.len(), 1);
        assert!(e2.pending_list[0].held_calibration);
        assert_eq!(e2.held_dispositions.len(), 2);

        // Real 267 -> Fail.
        let mut s_267 = Week1Snapshot::new();
        let r_miss = add_verified_public(&mut s_267, "usfs.lcms", "v2025-11", b"x", b"t");
        s_267.row_evidence.get_mut(&("usfs.lcms".into(), "v2025-11".into())).unwrap().stored =
            StoredObject::Absent;
        let e3 = evaluate_gate_data_02(&[r_miss], &s_267, &c, p_ok, &sample_ctx(&av)).unwrap();
        assert_eq!(e3.verdict, Verdict::Fail);
        assert!(e3.risk_07_triggered);

        // Real 218 -> Fail.
        let mut s_218 = Week1Snapshot::new();
        let r_tamp = add_verified_public(&mut s_218, "usfs.lcms", "v2025-11", b"x", b"t");
        s_218.row_evidence.get_mut(&("usfs.lcms".into(), "v2025-11".into())).unwrap().stored =
            StoredObject::PublicBytes(b"y".to_vec());
        let e4 = evaluate_gate_data_02(&[r_tamp], &s_218, &c, p_ok, &sample_ctx(&av)).unwrap();
        assert_eq!(e4.verdict, Verdict::Fail);

        // Real 258 -> Fail.
        let mut s_258 = Week1Snapshot::new();
        let r_v = add_verified_public(&mut s_258, "usfs.lcms", "v2025-11", b"x", b"t");
        s_258.row_evidence.get_mut(&("usfs.lcms".into(), "v2025-11".into())).unwrap().admitted_vintage_tag =
            Some("v2024".into());
        let e5 = evaluate_gate_data_02(&[r_v], &s_258, &c, p_ok, &sample_ctx(&av)).unwrap();
        assert_eq!(e5.verdict, Verdict::Fail);

        // Perturbation control missing 218 or 267 -> Fail.
        let bad_p = PerturbationResults {
            tamper_code: 0,
            ..p_ok
        };
        let e6 = evaluate_gate_data_02(std::slice::from_ref(&r1), &s_all, &c, bad_p, &sample_ctx(&av)).unwrap();
        assert_eq!(e6.verdict, Verdict::Fail);

        let bad_p2 = PerturbationResults {
            missing_code: 218,
            ..p_ok
        };
        let e7 = evaluate_gate_data_02(&[r1], &s_all, &c, bad_p2, &sample_ctx(&av)).unwrap();
        assert_eq!(e7.verdict, Verdict::Fail);
    }

    #[test]
    fn consumers_from_frozen_csv() {
        let av = argv();
        let row = mk_row("tamu.ttpt", "2026-Jul-Aug", b"terms");
        let snap = Week1Snapshot::new();
        let c1 = parse_source_consumers_csv(b"source_key,consumer,use\ntamu.ttpt,BD-116,fixture\n")
            .unwrap();
        let c2 = parse_source_consumers_csv(
            b"source_key,consumer,use\ntamu.ttpt,BD-116,fixture-edited\n",
        )
        .unwrap();
        let e1 = evaluate_gate_data_02(
            std::slice::from_ref(&row),
            &snap,
            &c1,
            good_perturb(),
            &sample_ctx(&av),
        )
        .unwrap();
        let e2 = evaluate_gate_data_02(&[row], &snap, &c2, good_perturb(), &sample_ctx(&av))
            .unwrap();
        assert_eq!(e1.consumers_sha256, c1.sha256());
        assert_ne!(e1.inputs_digest, e2.inputs_digest);
        assert_ne!(e1.measurements_digest, e2.measurements_digest);
        assert_eq!(e1.pending_list[0].affected_consumers.len(), 1);
        assert_eq!(e1.pending_list[0].affected_consumers[0].consumer, "BD-116");
    }

    #[test]
    fn register_run_slot() {
        let mut rows =
            parse_gates_toml("registries/gates.toml", REPO_GATES_TOML).expect("parse gates.toml");
        let seeded = rows
            .iter()
            .find(|g| g.id.as_str() == GATE_DATA_02_ID)
            .expect("GATE-DATA-02 seeded row")
            .clone();
        assert_eq!(seeded.claim, ClaimType::Discipline);
        assert!(seeded.arms.is_empty());
        assert!(seeded.runs.is_empty());
        let seeded_digest = verify_seeded_gate_def(&seeded).expect("valid seeded GATE-DATA-02");
        assert_eq!(seeded_digest, seeded.definition_digest().unwrap());

        let m0_toml = format!(
            "[[gate]]\nid = \"GATE-DATA-02\"\nclaim = \"Discipline\"\nowner = \"33.10\"\nthreshold = \"{}\"\narms = []\noperating_curve = []\n\n[[gate.runs]]\nmilestone = \"M0\"\nscope = \"{M0_DEFAULT_SCOPE}\"\n",
            seeded.threshold
        );
        let out = register_run_slot_in_memory(&mut rows, GATE_DATA_02_ID, m0_toml.as_bytes(), false)
            .expect("append M0 slot");
        assert_eq!(
            out,
            RegisterOutcome::RunsAppended(vec![GateRun {
                milestone: Milestone::M0,
                scope: M0_DEFAULT_SCOPE.to_owned(),
                applicability: None,
            }])
        );

        // Duplicate row refuses REF_240 (exit 8).
        let dup = register_run_slot_in_memory(&mut rows, GATE_DATA_02_ID, m0_toml.as_bytes(), false)
            .unwrap_err();
        assert_eq!(dup.code(), REF_240);
        assert_eq!(dup.exit().0, 8);

        // Row carrying forbidden `argv` key refuses REF_240 (exit 8).
        let bad_argv = format!(
            "[[gate]]\nid = \"GATE-DATA-02\"\nclaim = \"Discipline\"\nowner = \"33.10\"\nthreshold = \"{}\"\narms = []\nargv = [\"bash\"]\noperating_curve = []\n",
            seeded.threshold
        );
        let argv_err =
            register_run_slot_in_memory(&mut rows, GATE_DATA_02_ID, bad_argv.as_bytes(), false)
                .unwrap_err();
        assert_eq!(argv_err.code(), REF_240);
        assert_eq!(argv_err.exit().0, 8);

        // Post-export change to `threshold` refuses REF_240 (exit 8).
        let bad_thresh = "[[gate]]\nid = \"GATE-DATA-02\"\nclaim = \"Discipline\"\nowner = \"33.10\"\nthreshold = \"weakened\"\narms = []\noperating_curve = []\n";
        let th_err =
            register_run_slot_in_memory(&mut rows, GATE_DATA_02_ID, bad_thresh.as_bytes(), true)
                .unwrap_err();
        assert_eq!(th_err.code(), REF_240);
        assert_eq!(th_err.exit().0, 8);
    }

    #[test]
    fn member_hash_mismatch_is_218() {
        let body = b"zip-outer-bytes";
        let terms = b"terms";
        let hdr = b"hdr";
        let (_, r_p8) = mk_receipt("usfs.treemap", body, terms, hdr, &[("layer.tif", b"orig")]);
        let mut snap = Week1Snapshot::new();
        snap.insert_receipt_bytes("usfs.treemap", "2023", r_p8);
        let mut members = BTreeMap::new();
        members.insert("layer.tif".into(), b"oriX".to_vec());
        snap.insert_evidence(
            "usfs.treemap",
            "2023",
            RowEvidence {
                stored: StoredObject::PublicBytes(body.to_vec()),
                member_bytes: members,
                stored_headers_bytes: Some(hdr.to_vec()),
                stored_terms_bytes: Some(terms.to_vec()),
                admitted_vintage_tag: Some("2023".into()),
                contact_set: true,
                fetch_failed: false,
                attempt_window: None,
            },
        );
        let av = argv();
        let eval = evaluate_gate_data_02(
            &[mk_row("usfs.treemap", "2023", terms)],
            &snap,
            &sample_consumers(),
            good_perturb(),
            &sample_ctx(&av),
        )
        .unwrap();
        assert_eq!(eval.rows[0].disposition, RowDisposition::Tampered);
        assert_eq!(eval.rows[0].code, Some(218));
        assert_eq!(eval.verdict, Verdict::Fail);
    }

    #[test]
    fn terms_change_is_pending_268() {
        let pinned_terms = b"old-pinned-terms-v1";
        let new_live_terms = b"updated-live-terms-v2";
        let body = b"captured-into-custody";
        let (_, r_p8) = mk_receipt("tamu.ttpt", body, new_live_terms, b"hdr", &[]);
        let mut snap = Week1Snapshot::new();
        snap.insert_receipt_bytes("tamu.ttpt", "2026-Jul-Aug", r_p8);
        snap.insert_evidence(
            "tamu.ttpt",
            "2026-Jul-Aug",
            RowEvidence {
                stored: StoredObject::PublicBytes(body.to_vec()),
                member_bytes: BTreeMap::new(),
                stored_headers_bytes: Some(b"hdr".to_vec()),
                stored_terms_bytes: Some(new_live_terms.to_vec()),
                admitted_vintage_tag: Some("2026-Jul-Aug".into()),
                contact_set: true,
                fetch_failed: false,
                attempt_window: None,
            },
        );
        let av = argv();
        let row = mk_row("tamu.ttpt", "2026-Jul-Aug", pinned_terms);
        let eval = evaluate_gate_data_02(
            std::slice::from_ref(&row),
            &snap,
            &sample_consumers(),
            good_perturb(),
            &sample_ctx(&av),
        )
        .unwrap();
        assert_eq!(
            eval.rows[0].disposition,
            RowDisposition::Pending {
                reason: PendingReason::TermsChanged {
                    observed_terms_sha256: sha256(new_live_terms),
                }
            }
        );
        assert_eq!(eval.rows[0].code, Some(268));
        assert_eq!(eval.rows[0].exit, 5);
        assert!(eval.rows[0].terms_change);
        assert_eq!(eval.pending_list.len(), 1);
        assert!(eval.pending_list[0].terms_change);
        assert_eq!(eval.verdict, Verdict::Pass);

        // Stored terms bytes that disagree with the receipt's own digest give Tampered/218.
        snap.row_evidence
            .get_mut(&("tamu.ttpt".into(), "2026-Jul-Aug".into()))
            .unwrap()
            .stored_terms_bytes = Some(b"corrupted-local-terms".to_vec());
        let eval_corrupt = evaluate_gate_data_02(
            &[row],
            &snap,
            &sample_consumers(),
            good_perturb(),
            &sample_ctx(&av),
        )
        .unwrap();
        assert_eq!(eval_corrupt.rows[0].disposition, RowDisposition::Tampered);
        assert_eq!(eval_corrupt.rows[0].code, Some(218));
        assert_eq!(eval_corrupt.verdict, Verdict::Fail);
    }

    #[test]
    fn absent_cas_object_is_267_without_fetch() {
        let mut snap = Week1Snapshot::new();
        let row = add_verified_public(&mut snap, "usfs.lcms", "v2025-11", b"data", b"terms");
        snap.row_evidence
            .get_mut(&("usfs.lcms".into(), "v2025-11".into()))
            .unwrap()
            .stored = StoredObject::Absent;
        let av = argv();
        let eval = evaluate_gate_data_02(
            &[row],
            &snap,
            &sample_consumers(),
            good_perturb(),
            &sample_ctx(&av),
        )
        .unwrap();
        assert_eq!(eval.rows[0].disposition, RowDisposition::Missing);
        assert_eq!(eval.rows[0].code, Some(267));
        assert_eq!(eval.rows[0].exit, 8);
        assert_eq!(snap.fetch_count(), 0);
        assert_eq!(eval.fetch_count, 0);
    }

    #[test]
    fn unset_contact_is_268_pending() {
        let mut snap = Week1Snapshot::new();
        snap.insert_evidence(
            "tamu.ttpt",
            "2026-Jul-Aug",
            RowEvidence {
                stored: StoredObject::Absent,
                member_bytes: BTreeMap::new(),
                stored_headers_bytes: None,
                stored_terms_bytes: None,
                admitted_vintage_tag: None,
                contact_set: false,
                fetch_failed: false,
                attempt_window: Some((rt(), rt())),
            },
        );
        let av = argv();
        let eval = evaluate_gate_data_02(
            &[mk_row("tamu.ttpt", "2026-Jul-Aug", b"terms")],
            &snap,
            &sample_consumers(),
            good_perturb(),
            &sample_ctx(&av),
        )
        .unwrap();
        assert_eq!(
            eval.rows[0].disposition,
            RowDisposition::Pending {
                reason: PendingReason::UnsetContact
            }
        );
        assert_eq!(eval.rows[0].code, Some(268));
        assert!(eval.rows[0].retryable);
    }

    #[test]
    fn pending_list_carries_affected_fits() {
        let mut snap = Week1Snapshot::new();
        let r_pend = mk_row("tamu.ttpt", "2026-Jul-Aug", b"t1");
        let r_miss = add_verified_public(&mut snap, "ldaf.quarterly", "2026-Q1", b"x", b"t2");
        snap.row_evidence
            .get_mut(&("ldaf.quarterly".into(), "2026-Q1".into()))
            .unwrap()
            .stored = StoredObject::Absent;

        let av = argv();
        let eval = evaluate_gate_data_02(
            &[r_pend, r_miss],
            &snap,
            &sample_consumers(),
            good_perturb(),
            &sample_ctx(&av),
        )
        .unwrap();
        assert_eq!(eval.pending_list.len(), 2);
        let ttpt = eval
            .pending_list
            .iter()
            .find(|r| r.source_id == "tamu.ttpt")
            .unwrap();
        let ttpt_consumers: Vec<&str> = ttpt
            .affected_consumers
            .iter()
            .map(|c| c.consumer.as_str())
            .collect();
        assert_eq!(ttpt_consumers, vec!["BD-116", "GATE-WEDGE-01"]);
        let ldaf = eval
            .pending_list
            .iter()
            .find(|r| r.source_id == "ldaf.quarterly")
            .unwrap();
        assert_eq!(ldaf.affected_consumers[0].consumer, "BD-428");
        assert_eq!(eval.held_dispositions.len(), 3);
    }

    #[test]
    fn no_t3_payload_in_record() {
        let secret = b"UNIQUE_T3_PROTECTED_PDF_SENTINEL_PAYLOAD_987654321";
        let secret_hdr = b"X-Publisher-Secret-Token: SECRET_HEADER_999";
        let terms = b"t3-terms";
        let (_, r_p8) = mk_receipt("tamu.ttpt", secret, terms, secret_hdr, &[]);
        let mut snap = Week1Snapshot::new();
        snap.insert_receipt_bytes("tamu.ttpt", "2026-Jul-Aug", r_p8);
        snap.insert_evidence(
            "tamu.ttpt",
            "2026-Jul-Aug",
            RowEvidence {
                stored: StoredObject::PublicBytes(secret.to_vec()),
                member_bytes: BTreeMap::new(),
                stored_headers_bytes: Some(secret_hdr.to_vec()),
                stored_terms_bytes: Some(terms.to_vec()),
                admitted_vintage_tag: Some("2026-Jul-Aug".into()),
                contact_set: true,
                fetch_failed: false,
                attempt_window: None,
            },
        );
        let av = argv();
        let eval = evaluate_gate_data_02(
            &[mk_row("tamu.ttpt", "2026-Jul-Aug", terms)],
            &snap,
            &sample_consumers(),
            good_perturb(),
            &sample_ctx(&av),
        )
        .unwrap();
        assert!(
            !eval.measurements_p8.windows(secret.len()).any(|w| w == secret),
            "T3 payload leaked into measurements_p8"
        );
        assert!(
            !eval
                .measurements_p8
                .windows(secret_hdr.len())
                .any(|w| w == secret_hdr),
            "raw HTTP header leaked into measurements_p8"
        );
        assert!(!eval.outputs_p8.windows(secret.len()).any(|w| w == secret));
    }

    #[test]
    fn committed_week1_manifest_and_consumers_csv_parse() {
        let manifest_rows =
            parse_week1_manifest("registries/m0_week1_mirror.toml", REPO_WEEK1_TOML)
                .expect("committed week1 manifest parses");
        let consumers = parse_source_consumers_csv(REPO_CONSUMERS_CSV)
            .expect("committed source_consumers.csv parses");
        let keys = consumers.source_keys();
        for required in [
            "usfs.fiadb",
            "usfs.tpo",
            "usfs.treemap",
            "usfs.lcms",
            "usfs.ids",
            "usfs.rda",
            "usfs.treesearch",
            "landfire.conus",
            "nrcs.ssurgo",
            "nrcs.sda",
            "epa.ghgrp_aa",
            "epa.ghgrp_reconsideration",
            "ldaf.quarterly",
            "tamu.ttpt",
            "wadnr.auction_results",
            "bcgov.bcts",
            "bcgov.iam",
            "bcgov.cam",
            "bls.ppi_wpu0811",
            "census.nrc",
            "census.bps",
            "fred.houst",
            "eia.diesel",
            "ornl.daymet",
            "prism.800m",
            "ornl.bt23",
            "epa.frs_echo",
            "eia.63c",
            "census.cbp",
            "woody.cogen",
        ] {
            assert!(keys.contains(required), "missing consumer row for {required}");
        }
        for row in &manifest_rows {
            assert!(
                keys.contains(row.source_id.as_str()),
                "active manifest row {} missing from source_consumers.csv",
                row.source_id
            );
        }
    }

    fn splitmix64(state: &mut u64) -> u64 {
        *state = state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = *state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    #[test]
    fn prop_idempotent() {
        let mut snap = Week1Snapshot::new();
        let rows = vec![
            add_verified_public(&mut snap, "usfs.treemap", "2023", b"tm", b"t1"),
            add_verified_public(&mut snap, "usfs.lcms", "v2025-11", b"lcms", b"t2"),
            mk_row("tamu.ttpt", "2026-Jul-Aug", b"t3"),
        ];
        let c = sample_consumers();
        let p = good_perturb();
        let av = argv();
        let a = evaluate_gate_data_02(&rows, &snap, &c, p, &sample_ctx(&av)).unwrap();
        let b = evaluate_gate_data_02(&rows, &snap, &c, p, &sample_ctx(&av)).unwrap();
        assert_eq!(a.measurements_p8, b.measurements_p8);
        assert_eq!(a.measurements_digest, b.measurements_digest);
        assert_eq!(a.outputs_digest, b.outputs_digest);
    }

    #[test]
    fn prop_single_fault_localisation() {
        let bodies: Vec<(&str, &str, Vec<u8>)> = vec![
            ("src.a", "r1", b"alpha-payload".to_vec()),
            ("src.b", "r1", b"bravo-payload".to_vec()),
            ("src.c", "r1", b"charlie-payload".to_vec()),
            ("src.d", "r1", b"delta-payload".to_vec()),
            ("src.e", "r1", b"echo-payload".to_vec()),
        ];
        let c = parse_source_consumers_csv(b"source_key,consumer,use\n").unwrap();
        let p = good_perturb();
        let av = argv();

        for target in 0..bodies.len() {
            let mut snap = Week1Snapshot::new();
            let mut rows = Vec::new();
            for (sid, rel, body) in &bodies {
                rows.push(add_verified_public(&mut snap, sid, rel, body, b"terms"));
            }
            let (tsid, trel, tbody) = &bodies[target];
            let mut flipped = tbody.clone();
            let idx = target % flipped.len();
            flipped[idx] ^= 0x80;
            snap.row_evidence
                .get_mut(&((*tsid).to_owned(), (*trel).to_owned()))
                .unwrap()
                .stored = StoredObject::PublicBytes(flipped);

            let eval = evaluate_gate_data_02(&rows, &snap, &c, p, &sample_ctx(&av)).unwrap();
            assert_eq!(eval.counts.tampered, 1);
            assert_eq!(eval.counts.verified, (bodies.len() - 1) as u64);
            for out in &eval.rows {
                if out.source_id == *tsid {
                    assert_eq!(out.disposition, RowDisposition::Tampered);
                } else {
                    assert_eq!(out.disposition, RowDisposition::Verified);
                }
            }
        }
    }

    #[test]
    fn prop_order_independent() {
        let mut snap = Week1Snapshot::new();
        let base_rows = vec![
            add_verified_public(&mut snap, "usfs.treemap", "2023", b"tm", b"t1"),
            add_verified_public(&mut snap, "usfs.lcms", "v2025-11", b"lcms", b"t2"),
            add_verified_public(&mut snap, "ornl.bt23", "BT23", b"bt", b"t3"),
            mk_row("tamu.ttpt", "2026-Jul-Aug", b"t4"),
            mk_row("ldaf.quarterly", "2026-Q1", b"t5"),
        ];
        let c = sample_consumers();
        let p = good_perturb();
        let av = argv();
        let base = evaluate_gate_data_02(&base_rows, &snap, &c, p, &sample_ctx(&av)).unwrap();

        let mut rng = 0x5eed_da02_u64;
        for _ in 0..32 {
            let mut perm = base_rows.clone();
            for i in (1..perm.len()).rev() {
                let j = (splitmix64(&mut rng) as usize) % (i + 1);
                perm.swap(i, j);
            }
            let got = evaluate_gate_data_02(&perm, &snap, &c, p, &sample_ctx(&av)).unwrap();
            assert_eq!(got.inputs_digest, base.inputs_digest);
            assert_eq!(got.measurements_digest, base.measurements_digest);
            assert_eq!(got.outputs_digest, base.outputs_digest);
        }
    }
}
