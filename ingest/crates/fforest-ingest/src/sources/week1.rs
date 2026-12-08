//! Shared M0 Week-1 mirror admission, selection-rationale, custody-routing, and pinned-GDAL
//! `FMT-COVMASK-1` helpers consumed by `fiadb` (`BD-099`), `rasters_soils` (`BD-101`), and
//! `federal_at_risk` (`BD-102`).
//!
//! Confinement invariants:
//! - Never spawns OS subprocesses (`check-caps`): GDAL extent-to-WKT conversion flows through
//!   [`GdalMaskExtractor`] verified against its pinned `FF-ORA` [`OraclePin`] (`FFOREST-REF-526`).
//! - Never reads wall-clock or monotonic system timers.
//! - Protected raw bytes (`T3`, `Protected`, or statutorily marked sources) go strictly into
//!   `custody/`; `mirror/` receives only canonical `MirrorReceipt` JSON and custody locator JSON
//!   (B3D-WP-03-31).

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use fforest_core::data_contract::{
    CoverageMask, IsolationBoundary, LicenceTier, MirrorReceipt, encode,
};
use fforest_core::ids::{Digest32, Sha256};
use fforest_core::refusal::{REF_218, REF_268, REF_526, REF_553, Refusal};
use fforest_core::sha256::sha256;
use fforest_core::time::{CivilDate, RecordTime};

use crate::mirror::{IngestCasStore, OraclePin, mirror_role_check_uids};

/// Tier tag declared on a `docs/delivery/m0_week1_selection.md` rationale line.
/// Missing or unrecognized values fail closed to [`Self::Protected`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum SelectionTier {
    T1,
    T2,
    T3,
    Protected,
}

impl SelectionTier {
    pub fn parse_fail_closed(raw: &str) -> Self {
        match raw.trim() {
            "T1" => Self::T1,
            "T2" => Self::T2,
            "T3" => Self::T3,
            _ => Self::Protected,
        }
    }

    pub const fn is_protected(self) -> bool {
        matches!(self, Self::T3 | Self::Protected)
    }
}

/// One parsed bullet line from `docs/delivery/m0_week1_selection.md`:
/// `- <source_id> <release> | tier=<T1|T2|T3|PROTECTED> | verified=<YYYY-MM-DD> | terms=<url> | note=<text> | <rationale>`
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SelectionLine {
    pub source_id: String,
    pub release: String,
    pub tier: SelectionTier,
    pub verified_date: Option<String>,
    pub terms_url: Option<String>,
    pub note: Option<String>,
    pub rationale: String,
}

impl SelectionLine {
    /// True iff this line carries a strict `YYYY-MM-DD` publisher URL verification date.
    pub fn has_verified_date(&self) -> bool {
        self.verified_date.as_deref().is_some_and(is_valid_iso_date)
    }

    /// True iff this line carries a POP_EVAL same-table note (B3D-WP-03-82): the state SQLite's
    /// `POP_EVAL` member is recorded as the same table as the CSV on this rationale line.
    pub fn has_popeval_same_table_note(&self) -> bool {
        let Some(note) = self.note.as_deref() else {
            return false;
        };
        let lower = note.to_ascii_lowercase();
        let mentions_same = lower.contains("same table") || lower.contains("same-table");
        let mentions_sqlite = lower.contains("sqlite") || lower.contains("member");
        mentions_same && mentions_sqlite
    }
}

/// Strict `YYYY-MM-DD` calendar date validation delegating to S0 [`CivilDate`].
pub fn is_valid_iso_date(s: &str) -> bool {
    let bytes = s.as_bytes();
    if bytes.len() != 10 || bytes[4] != b'-' || bytes[7] != b'-' {
        return false;
    }
    let Ok(year) = s[0..4].parse::<i32>() else {
        return false;
    };
    let Ok(month) = s[5..7].parse::<u8>() else {
        return false;
    };
    let Ok(day) = s[8..10].parse::<u8>() else {
        return false;
    };
    CivilDate::new(year, month, day).is_ok()
}

/// Parse reviewed rationale lines from `docs/delivery/m0_week1_selection.md` markdown text.
///
/// Keyed by `(source_id, release)`. Lines outside the `- <source_id> <release> | ...` format
/// (headings, prose, tables, blank lines) are ignored. Missing or unknown `tier=` fails closed
/// to [`SelectionTier::Protected`]. Invalid `verified=` values yield `None` (fail closed to
/// Pending/268).
pub fn parse_selection_markdown(markdown: &str) -> BTreeMap<(String, String), SelectionLine> {
    let mut out = BTreeMap::new();
    for raw_line in markdown.lines() {
        let trimmed = raw_line.trim();
        let Some(rest) = trimmed.strip_prefix("- ") else {
            continue;
        };
        if !rest.contains('|') {
            continue;
        }
        let mut segments = rest.split('|').map(str::trim);
        let Some(head) = segments.next() else {
            continue;
        };
        let mut head_parts = head.splitn(2, char::is_whitespace);
        let Some(source_id) = head_parts.next().map(str::trim).filter(|s| !s.is_empty()) else {
            continue;
        };
        let Some(release) = head_parts.next().map(str::trim).filter(|s| !s.is_empty()) else {
            continue;
        };
        let mut tier = SelectionTier::Protected;
        let mut verified_date = None;
        let mut terms_url = None;
        let mut note = None;
        let mut rationale_parts: Vec<&str> = Vec::new();
        for seg in segments {
            if let Some(v) = seg.strip_prefix("tier=") {
                tier = SelectionTier::parse_fail_closed(v);
            } else if let Some(v) = seg.strip_prefix("verified=") {
                let candidate = v.trim();
                if is_valid_iso_date(candidate) {
                    verified_date = Some(candidate.to_owned());
                }
            } else if let Some(v) = seg.strip_prefix("terms=") {
                let candidate = v.trim();
                if !candidate.is_empty() {
                    terms_url = Some(candidate.to_owned());
                }
            } else if let Some(v) = seg.strip_prefix("note=") {
                let candidate = v.trim();
                if !candidate.is_empty() {
                    note = Some(candidate.to_owned());
                }
            } else if !seg.is_empty() {
                rationale_parts.push(seg);
            }
        }
        let entry = SelectionLine {
            source_id: source_id.to_owned(),
            release: release.to_owned(),
            tier,
            verified_date,
            terms_url,
            note,
            rationale: rationale_parts.join(" | "),
        };
        out.insert((entry.source_id.clone(), entry.release.clone()), entry);
    }
    out
}

/// Physical storage zone under B3D-WP-03-31.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum StorageZone {
    Mirror,
    Custody,
}

/// Pointer emitted for every admitted object recording its zone (`mirror/` vs `custody/`),
/// relative receipt/locator path, `FMT-CAS-1` root digest, and raw content `SHA-256`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StoredObjectRef {
    pub zone: StorageZone,
    pub receipt_rel_path: String,
    pub custody_locator_rel_path: Option<String>,
    pub cas_root: Digest32,
    pub content_sha256: Sha256,
}

/// Pending manifest row recorded with `FFOREST-REF-268` (exit 5, retryable) and held dependents.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PendingAdmission {
    pub source_id: String,
    pub release: String,
    pub refusal_code: u16,
    pub exit_code: u8,
    pub reason: String,
    pub held_dependents: Vec<String>,
}

/// Build a canonical `Pending/268` admission record with deterministically sorted dependents.
pub fn pending_268(
    source_id: impl Into<String>,
    release: impl Into<String>,
    reason: impl Into<String>,
    dependents: &[&str],
) -> PendingAdmission {
    let mut held: Vec<String> = dependents.iter().map(|s| (*s).to_owned()).collect();
    held.sort();
    held.dedup();
    PendingAdmission {
        source_id: source_id.into(),
        release: release.into(),
        refusal_code: REF_268.0,
        exit_code: 5,
        reason: reason.into(),
        held_dependents: held,
    }
}

/// Pre-captured stored release payload handed in by `BD-115` (`never re-fetched`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CapturedRelease {
    pub source_id: String,
    pub release: String,
    pub canonical_url: String,
    pub terms_url: String,
    pub terms_sha256: Sha256,
    /// True ONLY when the publisher terms bytes were verified and name no third-party restriction
    /// (App. E.1 rules 3 & 4; never inferred from a `.gov` hostname).
    pub terms_verified_no_third_party: bool,
    pub expected_content_sha256: Sha256,
    pub raw_bytes: Vec<u8>,
    /// Archive member `(path, sha256)` pairs (sorted deterministically at admission).
    pub members: Vec<(String, Sha256)>,
    pub headers_sha256: Sha256,
    pub http_status: u16,
    pub tool: String,
    pub argv: Vec<String>,
    pub retrieved: RecordTime,
}

/// Enforce App. E.1 rules 3 & 4: unverified terms stay `T3 FactsOnlyNoRawExport` (`max_verbatim_bytes = 0`),
/// regardless of `.gov` domain or claimed tier.
pub fn resolve_licence_e1(claimed: LicenceTier, terms_verified_no_third_party: bool) -> LicenceTier {
    if !terms_verified_no_third_party {
        return LicenceTier::T3IsolatedOrFactsOnly {
            boundary: IsolationBoundary::FactsOnlyNoRawExport,
            max_verbatim_bytes: 0,
        };
    }
    claimed
}

/// Sanitize a `<source_id>` / `<release>` component for receipt and locator filenames.
pub fn safe_filename_component(raw: &str) -> String {
    raw.chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_') {
                c
            } else {
                '_'
            }
        })
        .collect()
}

/// Verify stored bytes against `cap.expected_content_sha256` (`218` on mismatch), publish them
/// idempotently into `FMT-CAS-1` under `custody_root` (when `protected`) or `mirror_root`
/// (otherwise), and write the canonical P-8 `MirrorReceipt` (plus custody locator JSON when
/// `protected`) into `mirror_root`.
///
/// Guarantees:
/// - Zero network fetches are performed.
/// - Tampered bytes refuse `FFOREST-REF-218` (exit 8) before any write.
/// - Protected bytes NEVER appear anywhere under `mirror_root`.
/// - Re-admitting identical bytes yields byte-identical receipt JSON and identical CAS root.
pub fn verify_and_store_capture(
    mirror_root: &Path,
    custody_root: &Path,
    cap: &CapturedRelease,
    protected: bool,
) -> Result<(MirrorReceipt, StoredObjectRef), Refusal> {
    let observed = sha256(&cap.raw_bytes);
    if observed != cap.expected_content_sha256 {
        return Err(
            Refusal::at(REF_218, "ingest.week1.content_sha256_mismatch")
                .expect("owned refusal 218"),
        );
    }

    let mut members = cap.members.clone();
    members.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.0.cmp(&b.1.0)));

    let versioned_id = format!("{}.{}", cap.source_id, cap.release);
    let receipt = MirrorReceipt {
        source_id: versioned_id,
        tool: cap.tool.clone(),
        argv: cap.argv.clone(),
        http_status: cap.http_status,
        headers_sha256: cap.headers_sha256,
        body_bytes: cap.raw_bytes.len() as u64,
        content_sha256: observed,
        terms_sha256: cap.terms_sha256,
        members,
        retrieved: cap.retrieved,
    };
    receipt.validate()?;

    let zone = if protected {
        StorageZone::Custody
    } else {
        StorageZone::Mirror
    };
    let target_cas = IngestCasStore::new(if protected { custody_root } else { mirror_root });
    let cas_root = target_cas.put_bytes(&cap.raw_bytes)?;

    let stem = format!(
        "{}__{}",
        safe_filename_component(&cap.source_id),
        safe_filename_component(&cap.release)
    );
    let receipt_rel = format!("receipts/{stem}.json");
    let receipt_path = mirror_root.join(&receipt_rel);
    write_canonical_file(&receipt_path, &encode(&receipt)?)?;

    let custody_locator_rel = if protected {
        let loc_rel = format!("locators/{stem}.locator.json");
        let loc_path = mirror_root.join(&loc_rel);
        let loc_json = format!(
            "{{\"cas_root\":\"{cas_root}\",\"content_sha256\":\"{observed}\",\"release\":\"{}\",\"source_id\":\"{}\",\"zone\":\"custody\"}}",
            escape_json_str(&cap.release),
            escape_json_str(&cap.source_id),
        );
        write_canonical_file(&loc_path, loc_json.as_bytes())?;
        Some(loc_rel)
    } else {
        None
    };

    Ok((
        receipt,
        StoredObjectRef {
            zone,
            receipt_rel_path: receipt_rel,
            custody_locator_rel_path: custody_locator_rel,
            cas_root,
            content_sha256: observed,
        },
    ))
}

/// Output reported by a [`GdalMaskExtractor`] for pinned FF-ORA validation (B3D-WP-03-86).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GdalProbe {
    pub version: String,
    pub binary_sha256: Sha256,
}

/// Injected extent-layer-to-WKT converter representing the mirror role's pinned FF-ORA GDAL tool
/// (B3D-WP-03-86). Keeps `sources` free of direct OS subprocess spawning (`check-caps`).
pub trait GdalMaskExtractor {
    /// Report the binary's version string and SHA-256 digest before execution.
    fn probe(&self, pin: &OraclePin) -> Result<GdalProbe, Refusal>;
    /// Convert `extent_layer_ref` into native-CRS WKT `POLYGON` / `MULTIPOLYGON` strings,
    /// returning `(argv_used, wkt_polygons)`.
    fn extract_wkt(
        &self,
        pin: &OraclePin,
        extent_layer_ref: &str,
        native_crs: &str,
    ) -> Result<(Vec<String>, Vec<String>), Refusal>;
}

/// Stored `FMT-COVMASK-1` object and its provenance sidecar inside `FMT-CAS-1` (B3D-WP-03-86).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MaskCasArtifact {
    pub mask: CoverageMask,
    pub mask_root: Digest32,
    pub sidecar_root: Digest32,
    pub tool: String,
    pub argv: Vec<String>,
    pub output_sha256: Sha256,
}

/// Normalize (trim, sort, deduplicate) WKT geometries into a validated [`CoverageMask`],
/// serialize to canonical P-8 JSON (`FMT-COVMASK-1`), and persist in `cas`.
pub fn store_coverage_mask(
    cas: &IngestCasStore,
    source_id: &str,
    product_id: Option<&str>,
    crs: &str,
    raw_wkts: &[String],
) -> Result<(CoverageMask, Digest32), Refusal> {
    let mut set = BTreeSet::new();
    for w in raw_wkts {
        let trimmed = w.trim();
        if trimmed.is_empty() {
            return Err(
                Refusal::at(REF_218, "ingest.covmask.empty_wkt").expect("owned refusal 218"),
            );
        }
        set.insert(trimmed.to_owned());
    }
    let mask = CoverageMask {
        source_id: source_id.to_owned(),
        product_id: product_id.map(str::to_owned),
        crs: crs.to_owned(),
        covered: set.into_iter().collect(),
    };
    mask.validate()?;
    let bytes = encode(&mask)?;
    let root = cas.put_bytes(&bytes)?;
    Ok((mask, root))
}

/// Parameters for [`build_mask_via_pinned_gdal`] (B3D-WP-03-86).
#[derive(Clone, Copy, Debug)]
pub struct MaskBuildRequest<'a> {
    pub extent_layer_ref: &'a str,
    pub source_id: &'a str,
    pub product_id: Option<&'a str>,
    pub native_crs: &'a str,
    pub is_mirror_role: bool,
}

/// Produce a `FMT-COVMASK-1` mask using the mirror role's pinned FF-ORA GDAL row (B3D-WP-03-86).
///
/// - Refuses `FFOREST-REF-330` (exit 7) outside `fforest-mirror`.
/// - Refuses `FFOREST-REF-526` (exit 6) if GDAL version or binary SHA-256 differs from `pin`,
///   writing **no** mask or sidecar object into `cas`.
/// - Stores the canonical `CoverageMask` (`sorted`, `unique` WKT in `native_crs`) and a
///   provenance sidecar (`argv`, `binary_sha256`, `mask_root`, `output_sha256`, `tool`,
///   `version`) in `cas`.
pub fn build_mask_via_pinned_gdal(
    cas: &IngestCasStore,
    pin: &OraclePin,
    extractor: &dyn GdalMaskExtractor,
    req: &MaskBuildRequest<'_>,
) -> Result<MaskCasArtifact, Refusal> {
    if !req.is_mirror_role {
        mirror_role_check_uids(None, 0)?;
    }
    let probe = extractor.probe(pin)?;
    if probe.version != pin.expected_version || probe.binary_sha256 != pin.expected_sha256 {
        return Err(
            Refusal::at(REF_526, "ingest.covmask.gdal_oracle_unpinned")
                .expect("owned refusal 526"),
        );
    }
    let (argv, wkts) = extractor.extract_wkt(pin, req.extent_layer_ref, req.native_crs)?;
    let (mask, mask_root) =
        store_coverage_mask(cas, req.source_id, req.product_id, req.native_crs, &wkts)?;
    let mask_bytes = encode(&mask)?;
    let output_sha256 = sha256(&mask_bytes);

    let argv_json: Vec<String> = argv
        .iter()
        .map(|a| format!("\"{}\"", escape_json_str(a)))
        .collect();
    let sidecar_json = format!(
        "{{\"argv\":[{}],\"binary_sha256\":\"{}\",\"evidence_class\":\"Transferred\",\"mask_root\":\"{mask_root}\",\"output_sha256\":\"{output_sha256}\",\"tool\":\"{}\",\"version\":\"{}\"}}",
        argv_json.join(","),
        probe.binary_sha256,
        escape_json_str(&pin.tool),
        escape_json_str(&probe.version),
    );
    let sidecar_root = cas.put_bytes(sidecar_json.as_bytes())?;
    Ok(MaskCasArtifact {
        mask,
        mask_root,
        sidecar_root,
        tool: pin.tool.clone(),
        argv,
        output_sha256,
    })
}

/// Minimal RFC 8259 string escaping for canonical P-8 JSON strings emitted in locators/sidecars.
pub fn escape_json_str(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\x08' => out.push_str("\\b"),
            '\x0c' => out.push_str("\\f"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                out.push_str(&format!("\\u{:04x}", c as u32));
            }
            c => out.push(c),
        }
    }
    out
}

/// Write `bytes` deterministically to `path`, creating parent directories as needed.
pub fn write_canonical_file(path: &Path, bytes: &[u8]) -> Result<(), Refusal> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|_| {
            Refusal::at(REF_553, "ingest.week1.create_dir").expect("owned refusal 553")
        })?;
    }
    fs::write(path, bytes)
        .map_err(|_| Refusal::at(REF_553, "ingest.week1.write_file").expect("owned refusal 553"))
}

/// Recursively scan all regular files under `root` to confirm whether raw byte slice `needle`
/// appears anywhere in the directory tree (used by custody isolation tests, B3D-WP-03-31).
#[cfg(test)]
pub fn dir_contains_bytes(root: &Path, needle: &[u8]) -> bool {
    if needle.is_empty() || !root.exists() {
        return false;
    }
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let Ok(entries) = fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let p = entry.path();
            if p.is_dir() {
                stack.push(p);
            } else if p.is_file()
                && let Ok(data) = fs::read(&p)
                && data.windows(needle.len()).any(|w| w == needle)
            {
                return true;
            }
        }
    }
    false
}
