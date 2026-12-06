//! S0 exchange-promotion receipt, revocation tombstone journal, and M0 wire codecs
//! (§30.5, §33.4, §33.8, §33.10; `BD-117`, B3D-WP-03-49, -57, -66, -68, -73, -74, -88, -03F-14).
//!
//! Pure std-only canonical P-8 types with zero filesystem I/O, zero clocks, and zero bare floats.

use std::collections::BTreeSet;

use crate::authz::Label;
use crate::canonical::{self, Canonical, Error, Value, obj, require_fields};
use crate::data_contract::LicenceSet;
use crate::ids::{CellId, Digest32, Sha256, SnapshotId};
use crate::refusal::{REF_218, Refusal};
use crate::time::{CivilDate, ForestTime};
use crate::units::{EvidenceClass, ExactQty, ProductClass};

/// Ordered G-XCHG check names recorded in [`PromoteReceipt::checks`]
/// (B3D-WP-03-73 as amended by B3D-WP-03F-14).
pub const PROMOTE_CHECKS: [&str; 8] = [
    "regular_file",
    "digest",
    "listed_format",
    "ancestry",
    "terms",
    "authority",
    "scan",
    "parse",
];

/// BLAKE3 `derive_key` domain for `FMT-DATATOMB-1` tombstone chain links (B3D-WP-03-57, -74).
pub const FMT_DATATOMB_1_DOMAIN: &str = "FMT-DATATOMB-1";

fn ref218(loc: &str) -> Refusal {
    Refusal::at(REF_218, loc).expect("valid refusal locator")
}

fn decode_variant(value: &Value) -> Result<(&str, &Value), Error> {
    let Value::Object(entries) = value else {
        return Err(Error::new(0, "expected externally tagged variant object"));
    };
    let [(tag, payload)] = entries.as_slice() else {
        return Err(Error::new(
            0,
            "expected single-key externally tagged variant object",
        ));
    };
    Ok((tag.as_str(), payload))
}

fn read_field<T: Canonical>(value: &Value, name: &str) -> Result<T, Error> {
    T::from_value(
        value
            .get(name)
            .ok_or_else(|| Error::new(0, format!("missing field `{name}`")))?,
    )
}

// ----------------------------------------------------------------------------- PromoteReceipt

/// `FMT-DATASRC-1` promotion receipt written last in `exchange/<format-id>/<digest>/`
/// by `fforest data exchange promote` (§30.5, §33.4; B3D-WP-03-49, -66, -73, -03F-14).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PromoteReceipt {
    pub format_id: String,
    pub digest: Digest32,
    pub staged_path: String,
    pub promoted_path: String,
    pub checks: Vec<String>,
}

impl PromoteReceipt {
    /// Validate non-empty paths/format and exact §30.5 ordered check sequence.
    pub fn validate(&self) -> Result<(), Refusal> {
        if self.format_id.is_empty()
            || self.staged_path.is_empty()
            || self.promoted_path.is_empty()
        {
            return Err(ref218("promote_receipt.empty_field"));
        }
        let expected: Vec<&str> = PROMOTE_CHECKS.to_vec();
        let actual: Vec<&str> = self.checks.iter().map(String::as_str).collect();
        if actual != expected {
            return Err(ref218("promote_receipt.checks_order"));
        }
        Ok(())
    }
}

impl Canonical for PromoteReceipt {
    fn to_value(&self) -> Value {
        obj([
            ("checks", self.checks.to_value()),
            ("digest", self.digest.to_value()),
            ("format_id", self.format_id.to_value()),
            ("promoted_path", self.promoted_path.to_value()),
            ("staged_path", self.staged_path.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, Error> {
        require_fields(
            value,
            &[
                "checks",
                "digest",
                "format_id",
                "promoted_path",
                "staged_path",
            ],
        )?;
        Ok(Self {
            format_id: read_field(value, "format_id")?,
            digest: read_field(value, "digest")?,
            staged_path: read_field(value, "staged_path")?,
            promoted_path: read_field(value, "promoted_path")?,
            checks: read_field(value, "checks")?,
        })
    }
}

// ----------------------------------------------------------------------------- FMT-DATATOMB-1

/// KILL-DATA-03 revocation cause in `FMT-DATATOMB-1` (B3D-WP-03-74).
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum TombstoneCause {
    ExcludedTerms,
    ProtectedLinkage,
}

impl TombstoneCause {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::ExcludedTerms => "ExcludedTerms",
            Self::ProtectedLinkage => "ProtectedLinkage",
        }
    }

    pub fn parse(raw: &str) -> Option<Self> {
        match raw {
            "ExcludedTerms" => Some(Self::ExcludedTerms),
            "ProtectedLinkage" => Some(Self::ProtectedLinkage),
            _ => None,
        }
    }
}

impl Canonical for TombstoneCause {
    fn to_value(&self) -> Value {
        Value::str(self.as_str())
    }

    fn from_value(value: &Value) -> Result<Self, Error> {
        let s = String::from_value(value)?;
        Self::parse(&s).ok_or_else(|| Error::new(0, format!("unknown TombstoneCause `{s}`")))
    }
}

/// Externally tagged P-8 revocation target in `FMT-DATATOMB-1` (B3D-WP-03-74):
/// `{"Source":"<source id>"}` or `{"Entry":{"digest":"<hex>","format_id":"<id>"}}`.
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum TombstoneTarget {
    Source(String),
    Entry { format_id: String, digest: Digest32 },
}

impl Canonical for TombstoneTarget {
    fn to_value(&self) -> Value {
        match self {
            Self::Source(id) => obj([("Source", id.to_value())]),
            Self::Entry { format_id, digest } => obj([(
                "Entry",
                obj([
                    ("digest", digest.to_value()),
                    ("format_id", format_id.to_value()),
                ]),
            )]),
        }
    }

    fn from_value(value: &Value) -> Result<Self, Error> {
        let (tag, payload) = decode_variant(value)?;
        match tag {
            "Source" => {
                let id = String::from_value(payload)?;
                if id.is_empty() {
                    return Err(Error::new(0, "empty tombstone Source id"));
                }
                Ok(Self::Source(id))
            }
            "Entry" => {
                require_fields(payload, &["digest", "format_id"])?;
                let format_id: String = read_field(payload, "format_id")?;
                if format_id.is_empty() {
                    return Err(Error::new(0, "empty tombstone Entry format_id"));
                }
                let digest: Digest32 = read_field(payload, "digest")?;
                Ok(Self::Entry { format_id, digest })
            }
            other => Err(Error::new(
                0,
                format!("unknown TombstoneTarget variant `{other}`"),
            )),
        }
    }
}

/// Format a [`ForestTime`] as RFC 3339 UTC truncated to the whole second with trailing `Z`
/// (`YYYY-MM-DDTHH:MM:SSZ`, B3D-WP-03-74).
pub fn format_utc_second(time: ForestTime) -> String {
    let (date, micros) = time.to_civil();
    let hour = micros / 3_600_000_000;
    let minute = (micros / 60_000_000) % 60;
    let second = (micros / 1_000_000) % 60;
    format!("{date}T{hour:02}:{minute:02}:{second:02}Z")
}

/// Validate strict `YYYY-MM-DDTHH:MM:SSZ` UTC timestamp spelling (no fractional seconds).
pub fn is_valid_utc_second(raw: &str) -> bool {
    let b = raw.as_bytes();
    if b.len() != 20
        || b[4] != b'-'
        || b[7] != b'-'
        || b[10] != b'T'
        || b[13] != b':'
        || b[16] != b':'
        || b[19] != b'Z'
    {
        return false;
    }
    let parse_u = |slice: &str| -> Option<u32> {
        if !slice.bytes().all(|c| c.is_ascii_digit()) {
            return None;
        }
        slice.parse().ok()
    };
    let (Some(y), Some(mo), Some(d), Some(h), Some(mi), Some(s)) = (
        parse_u(&raw[0..4]),
        parse_u(&raw[5..7]),
        parse_u(&raw[8..10]),
        parse_u(&raw[11..13]),
        parse_u(&raw[14..16]),
        parse_u(&raw[17..19]),
    ) else {
        return false;
    };
    if h > 23 || mi > 59 || s > 59 {
        return false;
    }
    let Ok(mo_u8) = u8::try_from(mo) else {
        return false;
    };
    let Ok(d_u8) = u8::try_from(d) else {
        return false;
    };
    CivilDate::new(y as i32, mo_u8, d_u8).is_ok()
}

/// Validate strict `YYYY-MM-DD` date spelling.
pub fn is_valid_ymd_date(raw: &str) -> bool {
    let b = raw.as_bytes();
    if b.len() != 10 || b[4] != b'-' || b[7] != b'-' {
        return false;
    }
    let parse_u = |slice: &str| -> Option<u32> {
        if !slice.bytes().all(|c| c.is_ascii_digit()) {
            return None;
        }
        slice.parse().ok()
    };
    let (Some(y), Some(mo), Some(d)) = (
        parse_u(&raw[0..4]),
        parse_u(&raw[5..7]),
        parse_u(&raw[8..10]),
    ) else {
        return false;
    };
    let (Ok(mo_u8), Ok(d_u8)) = (u8::try_from(mo), u8::try_from(d)) else {
        return false;
    };
    CivilDate::new(y as i32, mo_u8, d_u8).is_ok()
}

/// One append-only P-8 NDJSON line of `FMT-DATATOMB-1` (`mirror/tombstones.ndjson`, §33.10;
/// B3D-WP-03-57, -68, -74).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TombstoneLine {
    pub seq: u64,
    pub prev: Option<Digest32>,
    pub target: TombstoneTarget,
    pub cause: TombstoneCause,
    pub evidence_sha256: Sha256,
    pub at: String,
}

impl TombstoneLine {
    /// Compute the `prev` link digest of a canonical `FMT-DATATOMB-1` line (without trailing `\n`).
    pub fn chain_digest(canonical_line_bytes: &[u8]) -> Digest32 {
        Digest32::derive(FMT_DATATOMB_1_DOMAIN, canonical_line_bytes)
    }

    /// Encode this line to canonical P-8 bytes (no trailing newline) after validating invariants.
    pub fn to_p8(&self) -> Result<Vec<u8>, Refusal> {
        self.validate()?;
        canonical::to_bytes(self).map_err(|_| ref218("datatomb.encode"))
    }

    /// Decode a canonical P-8 `FMT-DATATOMB-1` line (no trailing newline) and verify canonicality.
    pub fn from_p8(bytes: &[u8]) -> Result<Self, Refusal> {
        let line: Self = canonical::from_bytes(bytes).map_err(|_| ref218("datatomb.decode"))?;
        line.validate()?;
        let reencoded = canonical::to_bytes(&line).map_err(|_| ref218("datatomb.reencode"))?;
        if reencoded.as_slice() != bytes {
            return Err(ref218("datatomb.noncanonical"));
        }
        Ok(line)
    }

    /// Validate `seq >= 1`, `prev` null iff `seq == 1`, non-empty target, and `YYYY-MM-DDTHH:MM:SSZ`.
    pub fn validate(&self) -> Result<(), Refusal> {
        if self.seq == 0 {
            return Err(ref218("datatomb.seq_zero"));
        }
        if (self.seq == 1) != self.prev.is_none() {
            return Err(ref218("datatomb.prev_mismatch"));
        }
        match &self.target {
            TombstoneTarget::Source(id) if id.is_empty() => {
                return Err(ref218("datatomb.empty_source"));
            }
            TombstoneTarget::Entry { format_id, .. } if format_id.is_empty() => {
                return Err(ref218("datatomb.empty_format"));
            }
            _ => {}
        }
        if !is_valid_utc_second(&self.at) {
            return Err(ref218("datatomb.invalid_at"));
        }
        Ok(())
    }
}

impl Canonical for TombstoneLine {
    fn to_value(&self) -> Value {
        obj([
            ("at", self.at.to_value()),
            ("cause", self.cause.to_value()),
            ("evidence_sha256", self.evidence_sha256.to_value()),
            ("prev", self.prev.to_value()),
            ("seq", self.seq.to_value()),
            ("target", self.target.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, Error> {
        require_fields(
            value,
            &["at", "cause", "evidence_sha256", "prev", "seq", "target"],
        )?;
        Ok(Self {
            seq: read_field(value, "seq")?,
            prev: read_field(value, "prev")?,
            target: read_field(value, "target")?,
            cause: read_field(value, "cause")?,
            evidence_sha256: read_field(value, "evidence_sha256")?,
            at: read_field(value, "at")?,
        })
    }
}

/// Verify an entire `FMT-DATATOMB-1` NDJSON journal (`seq = 1, 2, ...`, every `prev` equal to
/// `derive_key("FMT-DATATOMB-1")` of the preceding canonical line, every line strict P-8).
///
/// An empty journal (`b""`) is valid and returns an empty vector.
pub fn verify_tombstone_journal(bytes: &[u8]) -> Result<Vec<TombstoneLine>, Refusal> {
    if bytes.is_empty() {
        return Ok(Vec::new());
    }
    if bytes.contains(&b'\r') {
        return Err(ref218("datatomb.journal.cr"));
    }
    let body = bytes.strip_suffix(b"\n").unwrap_or(bytes);
    let mut out = Vec::new();
    let mut expected_prev: Option<Digest32> = None;
    for (idx, raw_line) in body.split(|&b| b == b'\n').enumerate() {
        if raw_line.is_empty() {
            return Err(ref218("datatomb.journal.blank_line"));
        }
        let line = TombstoneLine::from_p8(raw_line)?;
        let expected_seq = (idx as u64) + 1;
        if line.seq != expected_seq {
            return Err(ref218("datatomb.journal.seq_gap"));
        }
        if line.prev != expected_prev {
            return Err(ref218("datatomb.journal.chain_broken"));
        }
        expected_prev = Some(TombstoneLine::chain_digest(raw_line));
        out.push(line);
    }
    Ok(out)
}

// ----------------------------------------------------------------------------- FMT-PRESALE-1

/// `FMT-PRESALE-1` pre-sale package classification manifest (§33.8, `BD-104`, B3D-WP-03-88).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PresaleManifest {
    pub source_id: String,
    pub package: String,
    pub sale_date: String,
    pub snapshot: SnapshotId,
    pub text_sha256: Option<Sha256>,
    pub patterns_sha256: Sha256,
    pub breakdowns: Vec<String>,
    pub qualifying: bool,
    pub review: bool,
    pub reason: Option<String>,
}

impl PresaleManifest {
    pub fn validate(&self) -> Result<(), Refusal> {
        if self.source_id.is_empty() || self.package.is_empty() {
            return Err(ref218("presale.empty_id"));
        }
        if !is_valid_ymd_date(&self.sale_date) {
            return Err(ref218("presale.invalid_sale_date"));
        }
        if self.breakdowns.iter().any(String::is_empty) {
            return Err(ref218("presale.empty_breakdown"));
        }
        for pair in self.breakdowns.windows(2) {
            if pair[0] >= pair[1] {
                return Err(ref218("presale.breakdowns_unsorted_or_dup"));
            }
        }
        if self.text_sha256.is_none() && self.reason.as_deref().is_none_or(str::is_empty) {
            return Err(ref218("presale.missing_failure_reason"));
        }
        Ok(())
    }
}

impl Canonical for PresaleManifest {
    fn to_value(&self) -> Value {
        obj([
            ("breakdowns", self.breakdowns.to_value()),
            ("package", self.package.to_value()),
            ("patterns_sha256", self.patterns_sha256.to_value()),
            ("qualifying", self.qualifying.to_value()),
            ("reason", self.reason.to_value()),
            ("review", self.review.to_value()),
            ("sale_date", self.sale_date.to_value()),
            ("snapshot", self.snapshot.to_value()),
            ("source_id", self.source_id.to_value()),
            ("text_sha256", self.text_sha256.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, Error> {
        require_fields(
            value,
            &[
                "breakdowns",
                "package",
                "patterns_sha256",
                "qualifying",
                "reason",
                "review",
                "sale_date",
                "snapshot",
                "source_id",
                "text_sha256",
            ],
        )?;
        Ok(Self {
            source_id: read_field(value, "source_id")?,
            package: read_field(value, "package")?,
            sale_date: read_field(value, "sale_date")?,
            snapshot: read_field(value, "snapshot")?,
            text_sha256: read_field(value, "text_sha256")?,
            patterns_sha256: read_field(value, "patterns_sha256")?,
            breakdowns: read_field(value, "breakdowns")?,
            qualifying: read_field(value, "qualifying")?,
            review: read_field(value, "review")?,
            reason: read_field(value, "reason")?,
        })
    }
}

// ----------------------------------------------------------------------------- FMT-MILLU-1

/// Uppercase two-letter jurisdiction postal code for analog mills (§33.8).
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum MillJurisdiction {
    Us([u8; 2]),
    Canada([u8; 2]),
}

impl MillJurisdiction {
    fn check_code(code: [u8; 2]) -> Result<String, Error> {
        if !code.iter().all(u8::is_ascii_uppercase) {
            return Err(Error::new(
                0,
                "mill jurisdiction postal code must be uppercase ASCII",
            ));
        }
        Ok(String::from_utf8(code.to_vec()).expect("ascii"))
    }

    fn parse_code(s: &str) -> Result<[u8; 2], Error> {
        let b = s.as_bytes();
        if b.len() != 2 || !b.iter().all(u8::is_ascii_uppercase) {
            return Err(Error::new(
                0,
                "mill jurisdiction postal code must be 2 uppercase ASCII letters",
            ));
        }
        Ok([b[0], b[1]])
    }
}

impl Canonical for MillJurisdiction {
    fn to_value(&self) -> Value {
        match *self {
            Self::Us(c) => obj([(
                "Us",
                Value::str(Self::check_code(c).unwrap_or_else(|_| "XX".into())),
            )]),
            Self::Canada(c) => obj([(
                "Canada",
                Value::str(Self::check_code(c).unwrap_or_else(|_| "XX".into())),
            )]),
        }
    }

    fn from_value(value: &Value) -> Result<Self, Error> {
        let (tag, payload) = decode_variant(value)?;
        let s = String::from_value(payload)?;
        let code = Self::parse_code(&s)?;
        match tag {
            "Us" => Ok(Self::Us(code)),
            "Canada" => Ok(Self::Canada(code)),
            other => Err(Error::new(0, format!("unknown MillJurisdiction `{other}`"))),
        }
    }
}

/// Mill lifecycle event kind (§33.8).
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum MillEventKind {
    Open,
    Close,
    Curtail,
    Resume,
}

impl MillEventKind {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Open => "Open",
            Self::Close => "Close",
            Self::Curtail => "Curtail",
            Self::Resume => "Resume",
        }
    }
}

impl Canonical for MillEventKind {
    fn to_value(&self) -> Value {
        Value::str(self.as_str())
    }

    fn from_value(value: &Value) -> Result<Self, Error> {
        match String::from_value(value)?.as_str() {
            "Open" => Ok(Self::Open),
            "Close" => Ok(Self::Close),
            "Curtail" => Ok(Self::Curtail),
            "Resume" => Ok(Self::Resume),
            other => Err(Error::new(0, format!("unknown MillEventKind `{other}`"))),
        }
    }
}

/// Mill lifecycle event revision status (§33.8).
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum MillEventRevision {
    Announced,
    Revised,
    Canceled,
    Restated,
}

impl MillEventRevision {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Announced => "Announced",
            Self::Revised => "Revised",
            Self::Canceled => "Canceled",
            Self::Restated => "Restated",
        }
    }
}

impl Canonical for MillEventRevision {
    fn to_value(&self) -> Value {
        Value::str(self.as_str())
    }

    fn from_value(value: &Value) -> Result<Self, Error> {
        match String::from_value(value)?.as_str() {
            "Announced" => Ok(Self::Announced),
            "Revised" => Ok(Self::Revised),
            "Canceled" => Ok(Self::Canceled),
            "Restated" => Ok(Self::Restated),
            other => Err(Error::new(
                0,
                format!("unknown MillEventRevision `{other}`"),
            )),
        }
    }
}

/// One promoted analog mill class node (`FMT-MILLU-1`, §33.8).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AnalogMillNode {
    pub id: String,
    pub kind: ProductClass,
    pub haul_cell: CellId,
    pub facility_group: String,
    pub receipts: ExactQty,
    pub receipt_year: u16,
    pub receipt_class: EvidenceClass,
    pub capacity: Option<ExactQty>,
    pub capacity_class: EvidenceClass,
    pub opened_at: Option<ForestTime>,
    pub residue_outlets: Vec<String>,
}

impl Canonical for AnalogMillNode {
    fn to_value(&self) -> Value {
        obj([
            ("capacity", self.capacity.to_value()),
            ("capacity_class", self.capacity_class.to_value()),
            ("facility_group", self.facility_group.to_value()),
            ("haul_cell", self.haul_cell.to_value()),
            ("id", self.id.to_value()),
            ("kind", self.kind.to_value()),
            ("opened_at", self.opened_at.to_value()),
            ("receipt_class", self.receipt_class.to_value()),
            ("receipt_year", self.receipt_year.to_value()),
            ("receipts", self.receipts.to_value()),
            ("residue_outlets", self.residue_outlets.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, Error> {
        require_fields(
            value,
            &[
                "capacity",
                "capacity_class",
                "facility_group",
                "haul_cell",
                "id",
                "kind",
                "opened_at",
                "receipt_class",
                "receipt_year",
                "receipts",
                "residue_outlets",
            ],
        )?;
        Ok(Self {
            id: read_field(value, "id")?,
            kind: read_field(value, "kind")?,
            haul_cell: read_field(value, "haul_cell")?,
            facility_group: read_field(value, "facility_group")?,
            receipts: read_field(value, "receipts")?,
            receipt_year: read_field(value, "receipt_year")?,
            receipt_class: read_field(value, "receipt_class")?,
            capacity: read_field(value, "capacity")?,
            capacity_class: read_field(value, "capacity_class")?,
            opened_at: read_field(value, "opened_at")?,
            residue_outlets: read_field(value, "residue_outlets")?,
        })
    }
}

/// Unselected reachable analog mill receipts (`FMT-MILLU-1`, §33.8).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AnalogFringe {
    pub kind: ProductClass,
    pub haul_cell: CellId,
    pub remainder: ExactQty,
    pub facilities: u32,
    pub cap: ExactQty,
}

impl Canonical for AnalogFringe {
    fn to_value(&self) -> Value {
        obj([
            ("cap", self.cap.to_value()),
            ("facilities", self.facilities.to_value()),
            ("haul_cell", self.haul_cell.to_value()),
            ("kind", self.kind.to_value()),
            ("remainder", self.remainder.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, Error> {
        require_fields(value, &["cap", "facilities", "haul_cell", "kind", "remainder"])?;
        Ok(Self {
            kind: read_field(value, "kind")?,
            haul_cell: read_field(value, "haul_cell")?,
            remainder: read_field(value, "remainder")?,
            facilities: read_field(value, "facilities")?,
            cap: read_field(value, "cap")?,
        })
    }
}

/// Dated analog mill lifecycle event (`FMT-MILLU-1`, §33.8).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AnalogMillEvent {
    pub node: String,
    pub kind: MillEventKind,
    pub at: ForestTime,
    pub document: CivilDate,
    pub available: ForestTime,
    pub revision: MillEventRevision,
    pub supersedes: Option<Digest32>,
    pub shifts: Option<u8>,
    pub end: Option<ForestTime>,
    pub evidence: Digest32,
}

impl Canonical for AnalogMillEvent {
    fn to_value(&self) -> Value {
        obj([
            ("at", self.at.to_value()),
            ("available", self.available.to_value()),
            ("document", self.document.to_value()),
            ("end", self.end.to_value()),
            ("evidence", self.evidence.to_value()),
            ("kind", self.kind.to_value()),
            ("node", self.node.to_value()),
            ("revision", self.revision.to_value()),
            ("shifts", self.shifts.to_value()),
            ("supersedes", self.supersedes.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, Error> {
        require_fields(
            value,
            &[
                "at",
                "available",
                "document",
                "end",
                "evidence",
                "kind",
                "node",
                "revision",
                "shifts",
                "supersedes",
            ],
        )?;
        Ok(Self {
            node: read_field(value, "node")?,
            kind: read_field(value, "kind")?,
            at: read_field(value, "at")?,
            document: read_field(value, "document")?,
            available: read_field(value, "available")?,
            revision: read_field(value, "revision")?,
            supersedes: read_field(value, "supersedes")?,
            shifts: read_field(value, "shifts")?,
            end: read_field(value, "end")?,
            evidence: read_field(value, "evidence")?,
        })
    }
}

/// `FMT-MILLU-1` promoted analog mill universe wire artifact (§33.8, `BD-105` / `BD-117`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AnalogMillUniverse {
    pub version: u16,
    pub id: String,
    pub wedge: String,
    pub as_of: ForestTime,
    pub nodes: Vec<AnalogMillNode>,
    pub fringe: Vec<AnalogFringe>,
    pub out_of_radius: Vec<(ProductClass, ExactQty)>,
    pub events: Vec<AnalogMillEvent>,
    pub sources: LicenceSet,
    pub label: Label,
}

impl AnalogMillUniverse {
    /// Validate canonical ordering and required event revision linkage (§33.8, `BD-117`):
    /// - `version >= 1`, non-empty `id` and `wedge`;
    /// - `nodes` strictly sorted by unique `id` (alias);
    /// - `events` sorted by `(at, node, kind)`;
    /// - non-`Announced` events must name `supersedes: Some(_)`;
    /// - `shifts`, if present, must be `>= 1`.
    pub fn validate(&self) -> Result<(), Refusal> {
        if self.version == 0 || self.id.is_empty() || self.wedge.is_empty() {
            return Err(ref218("millu.header"));
        }
        let mut node_ids = BTreeSet::new();
        for n in &self.nodes {
            if n.id.is_empty() || n.facility_group.is_empty() {
                return Err(ref218("millu.node.empty_id"));
            }
            if !node_ids.insert(n.id.as_str()) {
                return Err(ref218("millu.node.duplicate_id"));
            }
        }
        for pair in self.nodes.windows(2) {
            if pair[0].id >= pair[1].id {
                return Err(ref218("millu.nodes_unsorted"));
            }
        }
        for e in &self.events {
            if e.node.is_empty() {
                return Err(ref218("millu.event.empty_node"));
            }
            if e.revision != MillEventRevision::Announced && e.supersedes.is_none() {
                return Err(ref218("millu.event.missing_supersedes"));
            }
            if e.shifts == Some(0) {
                return Err(ref218("millu.event.zero_shifts"));
            }
            if let Some(end) = e.end
                && end <= e.at
            {
                return Err(ref218("millu.event.end_not_after_at"));
            }
        }
        for pair in self.events.windows(2) {
            let k0 = (pair[0].at, pair[0].node.as_str(), pair[0].kind);
            let k1 = (pair[1].at, pair[1].node.as_str(), pair[1].kind);
            if k0 > k1 {
                return Err(ref218("millu.events_unsorted"));
            }
        }
        Ok(())
    }
}

impl Canonical for AnalogMillUniverse {
    fn to_value(&self) -> Value {
        let oor = Value::Array(
            self.out_of_radius
                .iter()
                .map(|(k, q)| Value::Array(vec![k.to_value(), q.to_value()]))
                .collect(),
        );
        obj([
            ("as_of", self.as_of.to_value()),
            ("events", self.events.to_value()),
            ("fringe", self.fringe.to_value()),
            ("id", self.id.to_value()),
            ("label", self.label.to_value()),
            ("nodes", self.nodes.to_value()),
            ("out_of_radius", oor),
            ("sources", self.sources.to_value()),
            ("version", self.version.to_value()),
            ("wedge", self.wedge.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, Error> {
        require_fields(
            value,
            &[
                "as_of",
                "events",
                "fringe",
                "id",
                "label",
                "nodes",
                "out_of_radius",
                "sources",
                "version",
                "wedge",
            ],
        )?;
        let oor_val = value.get("out_of_radius").expect("checked");
        let Value::Array(oor_items) = oor_val else {
            return Err(Error::new(0, "out_of_radius must be an array"));
        };
        let mut out_of_radius = Vec::with_capacity(oor_items.len());
        for item in oor_items {
            let Value::Array(pair) = item else {
                return Err(Error::new(0, "out_of_radius entry must be a 2-array"));
            };
            if pair.len() != 2 {
                return Err(Error::new(0, "out_of_radius entry must have 2 elements"));
            }
            out_of_radius.push((
                ProductClass::from_value(&pair[0])?,
                ExactQty::from_value(&pair[1])?,
            ));
        }
        Ok(Self {
            version: read_field(value, "version")?,
            id: read_field(value, "id")?,
            wedge: read_field(value, "wedge")?,
            as_of: read_field(value, "as_of")?,
            nodes: read_field(value, "nodes")?,
            fringe: read_field(value, "fringe")?,
            out_of_radius,
            events: read_field(value, "events")?,
            sources: read_field(value, "sources")?,
            label: read_field(value, "label")?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sha256::sha256;

    #[test]
    fn promote_receipt_roundtrip_and_check_order() {
        let receipt = PromoteReceipt {
            format_id: "FMT-LB-1".into(),
            digest: Digest32([0x11; 32]),
            staged_path: "staging/FMT-LB-1/11".into(),
            promoted_path: "exchange/FMT-LB-1/11".into(),
            checks: PROMOTE_CHECKS.iter().map(|s| (*s).to_owned()).collect(),
        };
        receipt.validate().unwrap();
        let bytes = canonical::to_bytes(&receipt).unwrap();
        let back: PromoteReceipt = canonical::from_bytes(&bytes).unwrap();
        assert_eq!(back, receipt);

        let mut bad = receipt;
        bad.checks.swap(6, 7);
        assert_eq!(bad.validate().unwrap_err().code().0, 218);
    }

    #[test]
    fn tombstone_journal_chain_and_tamper() {
        let ev = sha256(b"counsel-memo");
        let at = format_utc_second(ForestTime::from_micros(1_772_323_200_123_456));
        assert_eq!(at, "2026-03-01T00:00:00Z");
        assert!(is_valid_utc_second(&at));
        assert!(!is_valid_utc_second("2026-03-01T00:00:00.000000Z"));

        let l1 = TombstoneLine {
            seq: 1,
            prev: None,
            target: TombstoneTarget::Source("tx.tfs.ttpt".into()),
            cause: TombstoneCause::ExcludedTerms,
            evidence_sha256: ev,
            at: at.clone(),
        };
        let b1 = l1.to_p8().unwrap();
        assert!(std::str::from_utf8(&b1).unwrap().contains(r#""target":{"Source":"tx.tfs.ttpt"}"#));
        let l2 = TombstoneLine {
            seq: 2,
            prev: Some(TombstoneLine::chain_digest(&b1)),
            target: TombstoneTarget::Entry {
                format_id: "FMT-MILLU-1".into(),
                digest: Digest32([0xab; 32]),
            },
            cause: TombstoneCause::ProtectedLinkage,
            evidence_sha256: ev,
            at,
        };
        let b2 = l2.to_p8().unwrap();
        let mut journal = Vec::new();
        journal.extend_from_slice(&b1);
        journal.push(b'\n');
        journal.extend_from_slice(&b2);
        journal.push(b'\n');

        let parsed = verify_tombstone_journal(&journal).unwrap();
        assert_eq!(parsed, vec![l1, l2]);

        // Editing the first line breaks line 2's prev digest.
        let tampered = String::from_utf8(journal)
            .unwrap()
            .replace("tx.tfs.ttpt", "tx.tfs.xxxx");
        assert_eq!(
            verify_tombstone_journal(tampered.as_bytes())
                .unwrap_err()
                .code()
                .0,
            218
        );
    }

    #[test]
    fn presale_manifest_validation() {
        let m = PresaleManifest {
            source_id: "wa.dnr.auction".into(),
            package: "sale-2026-01".into(),
            sale_date: "2026-03-01".into(),
            snapshot: SnapshotId(Digest32([0x22; 32])),
            text_sha256: Some(sha256(b"sale text")),
            patterns_sha256: sha256(b"patterns"),
            breakdowns: vec!["grade".into(), "species".into()],
            qualifying: true,
            review: false,
            reason: None,
        };
        m.validate().unwrap();
        let bytes = canonical::to_bytes(&m).unwrap();
        let back: PresaleManifest = canonical::from_bytes(&bytes).unwrap();
        assert_eq!(back, m);

        let mut unsorted = m;
        unsorted.breakdowns = vec!["species".into(), "grade".into()];
        assert_eq!(unsorted.validate().unwrap_err().code().0, 218);
    }
}
