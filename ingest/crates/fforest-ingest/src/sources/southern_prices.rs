//! §33.8 M0 Week-1 East TX TTPT (primary Southern anchor) and LA LDAF (`ldaf.quarterly`,
//! VAL-only) stumpage price admission, custody guard, and quarantine parser (`BD-103`,
//! ingest closure, layer V, ADR-DATA-02, ADR-DATA-04, ADR-DATA-09, B3D-WP-03-01, -31, -37).
//!
//! Confinement invariants:
//! - Never spawns OS subprocesses directly (`check-caps`): PDF-to-text conversion goes
//!   through an injected [`PdfTextExtractor`] checked against its pinned `FF-ORA` tool digest
//!   (`FFOREST-REF-526`, exit 6 on mismatch).
//! - Never reads wall-clock or monotonic system timers directly.
//! - Raw T3 PDFs and `pdftotext -layout` outputs stay strictly under `custody/`; `mirror/`
//!   carries only the `MirrorReceipt` and custody locator. Quarantine parse refuses
//!   `FFOREST-REF-330` (exit 7) when called outside the `fforest-mirror` role.
//! - Never converts native units (`$/ton`, `$/MBF Doyle`, `$/standard cord`; E234) and keeps
//!   TTPT stumpage-only while `OPEN-DATA-6` remains open.

use std::collections::{BTreeMap, BTreeSet};

use fforest_core::authz::Label;
use fforest_core::data_contract::{
    DataSourceRecord, IsolationBoundary, LicenceTier, MirrorReceipt, MvcTier, QuarantineReport,
    RowState, SourceRow, Untrusted, decode_sources_toml,
};
use fforest_core::ids::{Digest32, Sha256};
use fforest_core::refusal::{
    REF_218, REF_254, REF_260, REF_261, REF_268, REF_270, REF_526, Refusal,
};
use fforest_core::sha256::sha256;
use fforest_core::time::RecordTime;

use crate::dialects::{CellEncoding, ColumnRole, ContainerKind, DialectRegistry, DialectRow};
use crate::mirror::{ManifestRow, OraclePin, mirror_role_check_uids};

mod ttpt;
pub use ttpt::TtptStumpageCounts;

/// Unversioned `registries/sources.toml` key for East TX Timber Price Trends (primary anchor).
pub const TTPT_SOURCE_KEY: &str = "tamu.ttpt";
/// Unversioned `registries/sources.toml` key for Louisiana LDAF quarterly stumpage (VAL-only).
pub const LDAF_SOURCE_KEY: &str = "ldaf.quarterly";
/// Unversioned `registries/sources.toml` key for Louisiana LDAF annual severance table.
pub const LDAF_SEVERANCE_SOURCE_KEY: &str = "ldaf.severance";

/// Candidate `FMT-UNITS-1` unit IDs proposed for `BD-103` (append-only after committed `id = 30`).
pub const UNIT_USD_PER_TON: u32 = 31;
pub const UNIT_USD_PER_MBF_DOYLE: u32 = 32;
pub const UNIT_USD_PER_STD_CORD: u32 = 33;

/// `FMT-UNITS-1` rows for `$/ton`, `$/MBF Doyle` (citing Doyle `[[rule_edition]]`), and
/// `$/standard cord` (with `Stacked` basis). No `[[constant]]` links Doyle to tons (E234).
pub const SOUTHERN_PRICE_UNITS_TOML: &str = r#"
[[unit]]
id = 31
dimension = "Price"
bases = []

[[unit]]
id = 32
dimension = "Price"
bases = ["Rule:doyle-la", "Merch:doyle-la-sawtimber"]

[[unit]]
id = 33
dimension = "Price"
bases = ["Stacked"]

[[rule_edition]]
id = "doyle-la"
family = "doyle"
source = "Louisiana Department of Agriculture and Forestry quarterly stumpage report"

[[merch_spec]]
id = "doyle-la-sawtimber"
rule_edition = "doyle-la"
limits = []
deductions = []
"#;

/// Canonical `FMT-DATASRC-1` `[[source]]` rows (`registries/sources.toml` schema, `B3D-WP-03-01`)
/// for TTPT, `ldaf.quarterly`, and `ldaf.severance`. Ready to append once Data Lead activates them.
pub const SOUTHERN_PRICE_SOURCES_TOML: &str = r#"
[[source]]
key = "tamu.ttpt"
publisher = "Texas A&M Forest Service"
canonical_url = "https://tfsweb.tamu.edu/forest-land/forest-industry-economics/timber-price-trends/"
terms_url = "https://tfsweb.tamu.edu/forest-land/forest-industry-economics/timber-price-trends/"
mvc_tier = "Mvc0Wedge"
proxy_for = ["timber.mart.south"]
gotchas = ["Thin samples (<=60 cooperators, 5 products, 4-83 sales/avg)", "$/ton native units", "Prior periods revised (fn. 4, C056)", "Delivered-price presence [U] (OPEN-DATA-6 stumpage-only default)"]

[source.licence]
tier = "T3IsolatedOrFactsOnly"
boundary = "FactsOnlyNoRawExport"
max_verbatim_bytes = 0

[[source]]
key = "ldaf.quarterly"
publisher = "Louisiana Department of Agriculture and Forestry"
canonical_url = "https://www.ldaf.la.gov/land/forestry/forestry-reports"
terms_url = "https://www.ldaf.la.gov/land/forestry/forestry-reports"
mvc_tier = "Mvc0Wedge"
proxy_for = ["timber.mart.south"]
gotchas = ["VAL-only plausibility stream (ADR-DATA-02)", "6/15 (40%) Q1-2026 & 8/15 (53%) Q2-2026 pine suppression (C100)", "-28% Q1 pine sawtimber revision", "$/MBF Doyle & $/standard cord kept unconverted (E234)"]

[source.licence]
tier = "T3IsolatedOrFactsOnly"
boundary = "FactsOnlyNoRawExport"
max_verbatim_bytes = 0

[[source]]
key = "ldaf.severance"
publisher = "Louisiana Department of Agriculture and Forestry"
canonical_url = "https://www.ldaf.la.gov/land/forestry/forestry-reports"
terms_url = "https://www.ldaf.la.gov/land/forestry/forestry-reports"
mvc_tier = "Mvc0Wedge"
proxy_for = ["timber.mart.south"]
gotchas = ["Annual severance table separate from ldaf.quarterly", "Native units unconverted"]

[source.licence]
tier = "T3IsolatedOrFactsOnly"
boundary = "FactsOnlyNoRawExport"
max_verbatim_bytes = 0
"#;

/// Dependent consumers held when a TTPT issue is missing (`Pending/268`).
pub const HELD_TTPT_CONSUMERS: &[&str] = &["BD-116", "BD-289", "BD-331", "GATE-WEDGE-01"];
/// Dependent consumers held when an LDAF issue is missing (`Pending/268`).
pub const HELD_LDAF_CONSUMERS: &[&str] = &["BD-428"];

/// Decode `SOUTHERN_PRICE_SOURCES_TOML` using S0 `decode_sources_toml`.
pub fn canonical_southern_source_rows() -> Result<Vec<SourceRow>, Refusal> {
    decode_sources_toml(SOUTHERN_PRICE_SOURCES_TOML.as_bytes())
}

/// Pinned `pdftotext -layout` extraction seam (`FF-ORA`, zero OS subprocess spawning in `sources`).
pub trait PdfTextExtractor {
    fn tool_name(&self) -> &str;
    fn tool_version(&self) -> &str;
    fn tool_sha256(&self) -> Sha256;
    fn extract_layout(&self, pdf_bytes: &[u8]) -> Result<Vec<u8>, Refusal>;
}

/// Both price issues and presale packages require the same layout converter.
pub(super) fn check_pdf_pin(
    extractor: &dyn PdfTextExtractor,
    pin: &OraclePin,
) -> Result<(), Refusal> {
    if pin.tool != "pdftotext"
        || pin.expected_version.trim().is_empty()
        || extractor.tool_name() != pin.tool
        || extractor.tool_version() != pin.expected_version
        || extractor.tool_sha256() != pin.expected_sha256
    {
        return Err(
            Refusal::at(REF_526, "sources.southern_prices.pdftotext_unpinned").expect("ref 526"),
        );
    }
    Ok(())
}

/// Verify the extractor matches its pinned `FF-ORA` `OraclePin` (`FFOREST-REF-526`, exit 6 otherwise)
/// and return the untrusted layout and both conversion digests.
pub fn extract_pdf_text_pinned(
    extractor: &dyn PdfTextExtractor,
    pin: &OraclePin,
    pdf_bytes: &[u8],
) -> Result<(Untrusted<String>, ConversionDigests), Refusal> {
    check_pdf_pin(extractor, pin)?;
    let pdf_sha256 = sha256(pdf_bytes);
    let text_bytes = extractor.extract_layout(pdf_bytes)?;
    let pdftotext_sha256 = sha256(&text_bytes);
    let text = String::from_utf8(text_bytes).map_err(|_| {
        Refusal::at(REF_261, "sources.southern_prices.pdftotext_utf8").expect("ref 261")
    })?;
    Ok((
        Untrusted(text),
        ConversionDigests {
            pdf_sha256,
            pdftotext_sha256,
        },
    ))
}

/// Paired original PDF and `pdftotext -layout` SHA-256 digests (`BD-103` §Per issue step 3).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ConversionDigests {
    pub pdf_sha256: Sha256,
    pub pdftotext_sha256: Sha256,
}

/// Custody locator written to `mirror/` for T3 raw PDF & converted text (`B3D-WP-03-31`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CustodyLocator {
    pub custody_pdf_path: String,
    pub custody_text_path: Option<String>,
    pub mirror_receipt_path: String,
    pub digests: ConversionDigests,
}

/// Dialect header/token provenance bound to the captured issue's PDF SHA-256 (`B3D-WP-03-37`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct IssueTokenProvenance {
    pub source_key: String,
    pub release: String,
    pub pdf_sha256: Sha256,
    pub headers: Vec<String>,
    pub absence: Vec<String>,
    pub suppressed: Vec<String>,
    /// `None` when the issue does not state a method edition -> dialect row stays unwritten (`260`).
    pub stated_method_edition: Option<String>,
    pub stated_basis_tags: Vec<String>,
}

impl IssueTokenProvenance {
    /// Enforce `B3D-WP-03-37`: an unstated method edition leaves the dialect row unwritten and
    /// refuses `FFOREST-REF-260` (exit 3); overlapping `absence` and `suppressed` refuse `260`.
    pub fn validate_for_dialect(&self) -> Result<(), Refusal> {
        if self
            .stated_method_edition
            .as_deref()
            .is_none_or(|s| s.trim().is_empty())
        {
            return Err(
                Refusal::at(REF_260, "sources.southern_prices.unstated_method_edition")
                    .expect("ref 260"),
            );
        }
        let abs: BTreeSet<&str> = self.absence.iter().map(String::as_str).collect();
        if self.suppressed.iter().any(|s| abs.contains(s.as_str())) {
            return Err(
                Refusal::at(REF_260, "sources.southern_prices.shared_absence_suppressed")
                    .expect("ref 260"),
            );
        }
        Ok(())
    }
}

/// Input captured (or 404/unavailable) issue from `BD-115` Week-1 manifest store.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CapturedPriceIssue {
    pub source_id: String,
    pub release: String,
    pub url: String,
    pub retrieved: RecordTime,
    pub http_status: u16,
    pub headers_sha256: Sha256,
    pub terms_sha256: Sha256,
    /// `None` when unavailable / 404 -> `Pending/268`.
    pub pdf_bytes: Option<Vec<u8>>,
    pub dialect_id: String,
}

/// Admitted T3 issue record with custody-only byte storage (`mirror/` holds receipt + locator only).
#[derive(Clone, Debug, PartialEq)]
pub struct AdmittedPriceIssue {
    pub record: DataSourceRecord,
    pub receipt: MirrorReceipt,
    pub custody: CustodyLocator,
    pub val_only: bool,
}

/// Held missing/unavailable issue (`FFOREST-REF-268`, exit 5, `retryable = true`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PendingPriceIssue {
    pub source_id: String,
    pub release: String,
    pub code: u16,
    pub exit: u8,
    pub retryable: bool,
    pub held_dependents: Vec<String>,
    pub reason: String,
}

/// Summary of admitting Week-1 TTPT and LDAF issues.
#[derive(Clone, Debug, PartialEq)]
pub struct SouthernAdmissionReport {
    pub admitted: Vec<AdmittedPriceIssue>,
    pub pending: Vec<PendingPriceIssue>,
    /// True iff at least two distinct expected TTPT bi-monthly issues were admitted.
    pub ttpt_two_issues_met: bool,
    /// Raw bytes deposited exclusively under `custody/` (relative path -> bytes).
    pub custody_store: BTreeMap<String, Vec<u8>>,
    /// Metadata deposited under `mirror/` (receipts + locators ONLY; zero PDF/text bytes).
    pub mirror_metadata: BTreeMap<String, CustodyLocator>,
}

fn issue_locator(source: &str, release: &str, digests: ConversionDigests) -> CustodyLocator {
    let pdf = hex32(digests.pdf_sha256.0);
    let text = hex32(digests.pdftotext_sha256.0);
    CustodyLocator {
        custody_pdf_path: format!("custody/week1/raw/{pdf}.pdf"),
        custody_text_path: Some(format!("custody/week1/text/{text}.txt")),
        mirror_receipt_path: format!("mirror/week1/receipts/{source}__{release}.json"),
        digests,
    }
}

fn invalid_capture() -> Refusal {
    Refusal::at(REF_218, "sources.southern_prices.capture_binding").expect("ref 218")
}

/// Admit ONLY issues listed in `manifest_expected` (`BD-103` §Issues admitted).
///
/// - Unlisted captures are ignored (never admitted or written to `custody/`).
/// - A listed issue missing from `captures`, with `pdf_bytes == None`, or with `http_status != 200`
///   becomes `Pending/268` with its held dependents listed.
/// - Re-submitting the same `(source_id, release)` with a different `pdf_sha256` against
///   `prior_canonical_hashes` refuses `FFOREST-REF-270` (`VintageRevisionConflict`, exit 6) while
///   leaving the first capture canonical.
pub fn admit_southern_issues(
    manifest_expected: &[ManifestRow],
    captures: &[CapturedPriceIssue],
    prior_canonical_hashes: &BTreeMap<(String, String), Sha256>,
    extractor: &dyn PdfTextExtractor,
    pdftotext_pin: &OraclePin,
) -> Result<SouthernAdmissionReport, Refusal> {
    let mut cap_map: BTreeMap<(&str, &str), Vec<&CapturedPriceIssue>> = BTreeMap::new();
    for cap in captures {
        cap_map
            .entry((&cap.source_id, &cap.release))
            .or_default()
            .push(cap);
    }

    let mut expected_sorted: Vec<&ManifestRow> = manifest_expected.iter().collect();
    expected_sorted.sort_by(|a, b| {
        a.source_id
            .cmp(&b.source_id)
            .then_with(|| a.release.cmp(&b.release))
    });

    let mut admitted = Vec::new();
    let mut pending = Vec::new();
    let mut custody_store = BTreeMap::new();
    let mut mirror_metadata = BTreeMap::new();
    let mut admitted_ttpt_releases = BTreeSet::new();

    let mut seen = BTreeSet::new();
    for row in expected_sorted {
        let held = held_dependents_for(&row.source_id);
        if held.is_empty() {
            // A complete Week-1 manifest can also contain unrelated public sources.
            continue;
        }
        let key = (row.source_id.as_str(), row.release.as_str());
        if !row.protected
            || !seen.insert(key)
            || row.release.is_empty()
            || crate::sources::week1::safe_filename_component(&row.release) != row.release
            || row.url.trim().is_empty()
            || row
                .terms_url
                .as_ref()
                .is_some_and(|url| url.trim().is_empty())
        {
            return Err(invalid_capture());
        }
        let hold = |reason: String| PendingPriceIssue {
            source_id: row.source_id.clone(),
            release: row.release.clone(),
            code: REF_268.0,
            exit: 5,
            retryable: true,
            held_dependents: held,
            reason,
        };
        let Some(copies) = cap_map.get(&key) else {
            pending.push(hold("missing_capture".into()));
            continue;
        };
        // Retrying the very same capture is harmless. A later entry must
        // never replace the first publication, even within a single batch.
        let mut publications = copies
            .iter()
            .filter(|c| c.http_status == 200)
            .filter_map(|c| c.pdf_bytes.as_deref());
        if let Some(first) = publications.next()
            && publications.any(|other| other != first)
        {
            return Err(
                Refusal::at(REF_270, "sources.southern_prices.restated_issue").expect("ref 270"),
            );
        }
        let cap = copies[0];
        if copies.iter().any(|&c| c != cap) || cap.url != row.url {
            return Err(invalid_capture());
        }
        let Some(pdf) = cap
            .pdf_bytes
            .as_ref()
            .filter(|p| cap.http_status == 200 && !p.is_empty())
        else {
            pending.push(hold(if cap.http_status == 200 {
                "missing_pdf".into()
            } else {
                format!("http_status_{}", cap.http_status)
            }));
            continue;
        };
        if cap.terms_sha256 != row.terms_sha256 {
            pending.push(hold("terms_changed".into()));
            continue;
        }
        if cap.dialect_id.trim().is_empty() || cap.retrieved.lo > cap.retrieved.hi {
            return Err(invalid_capture());
        }

        let pdf_sha = sha256(pdf);
        let key = (row.source_id.clone(), row.release.clone());
        if let Some(first_sha) = prior_canonical_hashes.get(&key)
            && *first_sha != pdf_sha
        {
            return Err(
                Refusal::at(REF_270, "sources.southern_prices.restated_issue").expect("ref 270"),
            );
        }

        let (untrusted_text, digests) = extract_pdf_text_pinned(extractor, pdftotext_pin, pdf)?;
        let locator = issue_locator(&row.source_id, &row.release, digests);
        custody_store.insert(locator.custody_pdf_path.clone(), pdf.clone());
        custody_store.insert(
            locator.custody_text_path.clone().expect("converted issue"),
            untrusted_text.0.into_bytes(),
        );
        mirror_metadata.insert(locator.mirror_receipt_path.clone(), locator.clone());

        let versioned_id = format!("{}.{}", row.source_id, row.release);
        let record = DataSourceRecord {
            source_id: versioned_id.clone(),
            canonical_url: row.url.clone(),
            retrieved: cap.retrieved,
            content_sha256: digests.pdf_sha256,
            terms_url: row.terms_url.as_ref().unwrap_or(&row.url).clone(),
            terms_sha256: cap.terms_sha256,
            vintage_tag: row.release.clone(),
            products: Vec::new(),
            coverage_mask_ref: None,
            licence: LicenceTier::T3IsolatedOrFactsOnly {
                boundary: IsolationBoundary::FactsOnlyNoRawExport,
                max_verbatim_bytes: 0,
            },
            confidentiality: Label::public(),
            mvc_tier: MvcTier::Mvc0Wedge,
            dialect_id: cap.dialect_id.clone(),
        };
        let receipt = MirrorReceipt {
            source_id: versioned_id,
            tool: "pdftotext".to_owned(),
            argv: vec!["-layout".to_owned()],
            http_status: cap.http_status,
            headers_sha256: cap.headers_sha256,
            body_bytes: pdf.len() as u64,
            content_sha256: digests.pdf_sha256,
            terms_sha256: cap.terms_sha256,
            members: Vec::new(),
            retrieved: cap.retrieved,
        };

        if row.source_id == TTPT_SOURCE_KEY {
            admitted_ttpt_releases.insert(row.release.clone());
        }
        let val_only = row.source_id != TTPT_SOURCE_KEY;
        admitted.push(AdmittedPriceIssue {
            record,
            receipt,
            custody: locator,
            val_only,
        });
    }

    Ok(SouthernAdmissionReport {
        ttpt_two_issues_met: admitted_ttpt_releases.len() >= 2,
        admitted,
        pending,
        custody_store,
        mirror_metadata,
    })
}

fn held_dependents_for(source_key: &str) -> Vec<String> {
    match source_key {
        TTPT_SOURCE_KEY => HELD_TTPT_CONSUMERS
            .iter()
            .map(|s| (*s).to_owned())
            .collect(),
        LDAF_SOURCE_KEY | LDAF_SEVERANCE_SOURCE_KEY => HELD_LDAF_CONSUMERS
            .iter()
            .map(|s| (*s).to_owned())
            .collect(),
        _ => Vec::new(),
    }
}

fn hex32(bytes: [u8; 32]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(64);
    for b in bytes {
        out.push(HEX[(b >> 4) as usize] as char);
        out.push(HEX[(b & 0x0f) as usize] as char);
    }
    out
}

/// One cell decoded from a pipe/tab/comma-delimited extracted PDF table row in native units.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PriceCell {
    /// Exact decimal string printed in the PDF (zero scaling or Doyle-to-ton conversion).
    NativeDecimal {
        column: String,
        text: String,
        unit_id: u32,
    },
    /// Suppressed cell (e.g. LDAF `*`), never zero (`KnowledgeState::Redacted`).
    Redacted { column: String },
    /// Absent cell (`NotObservable`), never zero.
    NotObservable { column: String },
    /// Identifier / period / text column.
    Label { column: String, text: String },
}

/// One row emitted by [`parse_price_table_in_quarantine`] with single-class precedence.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ParsedPriceRow {
    pub record_index: u64,
    pub state: RowState,
    pub cells: Vec<PriceCell>,
}

/// Guard refusing `FFOREST-REF-254` (exit 3) if any downstream caller tries to coerce a
/// `Redacted` or `NotObservable` cell (e.g. `*`) into numeric `0`.
pub fn check_no_suppressed_zero_coercion(
    raw_token: &str,
    suppressed_tokens: &[String],
    emitted_as_zero: bool,
) -> Result<(), Refusal> {
    if emitted_as_zero && suppressed_tokens.iter().any(|t| t == raw_token.trim()) {
        return Err(
            Refusal::at(REF_254, "sources.southern_prices.suppressed_coerced_zero")
                .expect("ref 254"),
        );
    }
    Ok(())
}

/// Options bundling quarantine parse inputs cleanly without exceeding argument limits.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PriceParseOptions<'a> {
    pub dialect_id: &'a str,
    pub source_id: &'a str,
    pub vendor: &'a str,
    pub version: &'a str,
    pub is_ttpt: bool,
    /// While `OPEN-DATA-6` is open, TTPT delivered-price columns are excluded (stumpage-only).
    pub open_data_6_stumpage_only: bool,
    /// Must be `true` (`fforest-mirror` OS role) when reading custody bytes (`B3D-WP-03-31`).
    pub is_mirror_role: bool,
    /// Required provenance carrying the PDF SHA-256 and publisher's stated method edition.
    pub provenance: &'a IssueTokenProvenance,
}

fn dialect_error() -> Refusal {
    Refusal::at(REF_260, "sources.southern_prices.issue_dialect").expect("ref 260")
}

fn same_tokens(got: &[String], expected: &BTreeSet<String>) -> bool {
    got.len() == expected.len() && got.iter().cloned().collect::<BTreeSet<_>>() == *expected
}

fn bind_price_dialect<'a>(
    registry: &'a DialectRegistry,
    opts: &PriceParseOptions<'_>,
) -> Result<&'a DialectRow, Refusal> {
    opts.provenance.validate_for_dialect()?;
    let row = crate::dialects::bind(
        registry,
        opts.dialect_id,
        opts.source_id,
        opts.vendor,
        opts.version,
    )?;
    let p = opts.provenance;
    if row.container != ContainerKind::Pdf
        || row.cells != CellEncoding::Plain
        || p.source_key != row.source_id
        || p.release != row.vintage
        || opts.is_ttpt != (row.source_id == TTPT_SOURCE_KEY)
        || !same_tokens(&p.absence, &row.absence)
        || !same_tokens(&p.suppressed, &row.suppressed)
    {
        return Err(dialect_error());
    }
    let mut bases = BTreeSet::new();
    let mut has_quantity = false;
    for column in &row.columns {
        if let ColumnRole::Qty(q) = &column.role {
            if opts.is_ttpt && opts.open_data_6_stumpage_only && is_delivered_column(&column.source)
            {
                continue;
            }
            if Some(q.method.as_str()) != p.stated_method_edition.as_deref() {
                return Err(dialect_error());
            }
            bases.extend(q.bases.iter().map(ToString::to_string));
            has_quantity = true;
        }
    }
    if !has_quantity || !same_tokens(&p.stated_basis_tags, &bases) {
        return Err(dialect_error());
    }
    Ok(row)
}

fn is_valid_decimal_literal(tok: &str) -> bool {
    let s = tok.strip_prefix('$').unwrap_or(tok);
    if s.is_empty() {
        return false;
    }
    let body = s.strip_prefix('-').unwrap_or(s);
    if body.is_empty() {
        return false;
    }
    let mut dots = 0u8;
    let mut digits = 0usize;
    for b in body.bytes() {
        if b.is_ascii_digit() {
            digits += 1;
        } else if b == b'.' {
            dots += 1;
            if dots > 1 {
                return false;
            }
        } else {
            return false;
        }
    }
    digits > 0
}

fn is_delivered_column(header: &str) -> bool {
    header.to_ascii_lowercase().contains("delivered")
}

/// Quarantine-parse an `Untrusted<String>` pipe-delimited (`|`) `pdftotext -layout` price table.
///
/// Enforces:
/// - Mirror-role custody guard (`REF_330`, exit 7).
/// - Pre-parse dialect binding + stated method check + disjoint absence/suppressed tokens (`REF_260`).
/// - OPEN-DATA-6 TTPT stumpage-only filter (delivered-price columns excluded from emitted cells).
/// - Single-class precedence (`Redacted > NotObservable > Emitted`), native units unconverted.
/// - Exact conservation `emitted + redacted + not_observable + dropped == records` and
///   `dropped == 0`; any malformed column count or unparseable quantity refuses `REF_261` (exit 8).
pub fn parse_price_table_in_quarantine(
    untrusted: &Untrusted<String>,
    registry: &DialectRegistry,
    opts: &PriceParseOptions<'_>,
) -> Result<(QuarantineReport, Vec<ParsedPriceRow>), Refusal> {
    if !opts.is_mirror_role {
        mirror_role_check_uids(None, 0)?;
    }
    let dialect = bind_price_dialect(registry, opts)?;
    parse_bound_table(&untrusted.0, dialect, opts)
}

fn parse_bound_table(
    text: &str,
    dialect: &DialectRow,
    opts: &PriceParseOptions<'_>,
) -> Result<(QuarantineReport, Vec<ParsedPriceRow>), Refusal> {
    if text.len() as u64 > dialect.max_bytes {
        return Err(Refusal::at(REF_261, "sources.southern_prices.byte_limit").expect("ref 261"));
    }
    let mut non_empty_lines = text
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'));
    let Some(header_line) = non_empty_lines.next() else {
        return Err(Refusal::at(REF_261, "sources.southern_prices.empty_table").expect("ref 261"));
    };
    let headers: Vec<&str> = header_line
        .split('|')
        .take(dialect.columns.len() + 1)
        .map(str::trim)
        .collect();
    // A registered delivered column may be absent under OPEN-DATA-6. Every
    // remaining header must be present exactly once, in dialect order.
    let mut observed = headers.iter().copied().peekable();
    let mut columns = Vec::new();
    for column in &dialect.columns {
        let delivered = opts.is_ttpt
            && opts.open_data_6_stumpage_only
            && matches!(column.role, ColumnRole::Qty(_))
            && is_delivered_column(&column.source);
        if delivered && observed.peek().copied() != Some(column.source.as_str()) {
            continue;
        }
        if observed.next() != Some(column.source.as_str()) {
            return Err(Refusal::at(REF_261, "sources.southern_prices.header").expect("ref 261"));
        }
        columns.push((column, delivered));
    }
    if observed.next().is_some()
        || headers
            .iter()
            .copied()
            .ne(opts.provenance.headers.iter().map(String::as_str))
    {
        return Err(Refusal::at(REF_261, "sources.southern_prices.header").expect("ref 261"));
    }

    let mut rows = Vec::new();
    let mut emitted = 0u64;
    let mut redacted = 0u64;
    let mut not_observable = 0u64;

    for (idx, line) in non_empty_lines.enumerate() {
        if idx as u64 >= dialect.max_rows {
            return Err(Refusal::at(REF_261, "sources.southern_prices.row_limit").expect("ref 261"));
        }
        let fields: Vec<&str> = line
            .split('|')
            .take(headers.len() + 1)
            .map(str::trim)
            .collect();
        if fields.len() != headers.len() {
            return Err(
                Refusal::at(REF_261, "sources.southern_prices.malformed_row_width")
                    .expect("ref 261"),
            );
        }
        let mut cells = Vec::new();
        let mut has_redacted = false;
        let mut has_absent = false;

        for (&(spec, delivered), raw) in columns.iter().zip(fields) {
            if delivered {
                continue;
            }
            let hdr = &spec.source;
            match &spec.role {
                ColumnRole::Qty(q) => {
                    if dialect.suppressed.iter().any(|t| t == raw) {
                        has_redacted = true;
                        cells.push(PriceCell::Redacted {
                            column: hdr.to_owned(),
                        });
                    } else if dialect.absence.iter().any(|t| t == raw) {
                        has_absent = true;
                        cells.push(PriceCell::NotObservable {
                            column: hdr.to_owned(),
                        });
                    } else if is_valid_decimal_literal(raw) {
                        let cleaned = raw.trim().trim_start_matches('$').to_owned();
                        cells.push(PriceCell::NativeDecimal {
                            column: hdr.to_owned(),
                            text: cleaned,
                            unit_id: q.unit.0,
                        });
                    } else {
                        return Err(
                            Refusal::at(REF_261, "sources.southern_prices.malformed_qty")
                                .expect("ref 261"),
                        );
                    }
                }
                ColumnRole::Id | ColumnRole::Time | ColumnRole::Text => {
                    cells.push(PriceCell::Label {
                        column: hdr.to_owned(),
                        text: raw.to_owned(),
                    });
                }
                ColumnRole::Pii | ColumnRole::Bytes => {}
            }
        }

        let state = if has_redacted {
            redacted += 1;
            RowState::Redacted
        } else if has_absent {
            not_observable += 1;
            RowState::NotObservable
        } else {
            emitted += 1;
            RowState::Emitted
        };
        rows.push(ParsedPriceRow {
            record_index: idx as u64,
            state,
            cells,
        });
    }

    let records = emitted + redacted + not_observable;
    let input_bytes = text.as_bytes();
    let report = QuarantineReport {
        source_id: opts.source_id.to_owned(),
        dialect_id: dialect.dialect_id.clone(),
        vendor: opts.vendor.to_owned(),
        version: opts.version.to_owned(),
        input_sha256: sha256(input_bytes),
        max_bytes: dialect.max_bytes,
        max_rows: dialect.max_rows,
        rows_read: records,
        rows_emitted: emitted,
        rows_redacted: redacted,
        rows_not_observable: not_observable,
        rows_dropped: 0,
        notices: Vec::new(),
        pii_tokens_detected: 0,
        cas_digest: Digest32::derive("FMT-DATASRC-1", input_bytes),
        stderr_digest: None,
        transferred: false,
    };
    Ok((report, rows))
}

#[cfg(test)]
mod tests {
    mod issue_checks;

    use super::*;
    use fforest_core::refusal::REF_330;
    use fforest_core::time::{CivilDate, ForestTime, TimeEvidence, TimeSource};
    use fforest_core::units::{MeasUnit, QuantityKind, UnitRegistry};

    const BASE_UNITS_TOML: &str = include_str!("../../../../../registries/units.toml");

    struct MockPdfText {
        name: String,
        version: String,
        sha: Sha256,
        output: Vec<u8>,
    }

    impl PdfTextExtractor for MockPdfText {
        fn tool_name(&self) -> &str {
            &self.name
        }
        fn tool_version(&self) -> &str {
            &self.version
        }
        fn tool_sha256(&self) -> Sha256 {
            self.sha
        }
        fn extract_layout(&self, _pdf_bytes: &[u8]) -> Result<Vec<u8>, Refusal> {
            Ok(self.output.clone())
        }
    }

    fn pin() -> OraclePin {
        OraclePin {
            tool: "pdftotext".into(),
            path: std::path::PathBuf::from("/usr/bin/pdftotext"),
            expected_version: "24.08.0".into(),
            expected_sha256: sha256(b"pdftotext-24.08.0"),
        }
    }

    fn extractor(text: &str) -> MockPdfText {
        let p = pin();
        MockPdfText {
            name: p.tool,
            version: p.expected_version,
            sha: p.expected_sha256,
            output: text.as_bytes().to_vec(),
        }
    }

    fn rt() -> RecordTime {
        let t = ForestTime::from_civil(CivilDate::new(2026, 9, 15).unwrap(), 0).unwrap();
        RecordTime::new(
            t,
            t,
            TimeEvidence {
                source: TimeSource::Mirror,
                receipt: None,
            },
        )
        .unwrap()
    }

    fn extended_units() -> UnitRegistry {
        let combined = format!("{BASE_UNITS_TOML}\n{SOUTHERN_PRICE_UNITS_TOML}");
        UnitRegistry::parse(combined.as_bytes()).expect("parse extended units")
    }

    fn price_dialects() -> DialectRegistry {
        parse_dialects(PRICE_DIALECTS)
    }

    fn parse_dialects(toml: &str) -> DialectRegistry {
        crate::dialects::parse_bytes("fixture_dialects.toml", toml.as_bytes(), &extended_units())
            .expect("parse fixture price dialects")
    }

    const PRICE_DIALECTS: &str = r#"
[[dialect]]
dialect_id = "tamu.ttpt.bimonthly.v1"
source_id = "tamu.ttpt"
vendor = "Texas A&M Forest Service"
version = "2026"
container = "pdf"
cells = "plain"
vintage = "2026-Jul-Aug"
absence = ["NA", "--"]
suppressed = ["*"]
max_bytes = 67108864
max_rows = 100000

[[dialect.column]]
source = "Product"
role = "id"

[[dialect.column]]
source = "Stumpage_Price"
role = "qty"
kind = "Price"
method = "tamu.ttpt.volwt.2026"
unit = 31
bases = []
support = "Region"

[[dialect.column]]
source = "Delivered_Price"
role = "qty"
kind = "Price"
method = "tamu.ttpt.volwt.2026"
unit = 31
bases = []
support = "Region"

[[dialect]]
dialect_id = "ldaf.quarterly.v1"
source_id = "ldaf.quarterly"
vendor = "Louisiana Department of Agriculture and Forestry"
version = "2026"
container = "pdf"
cells = "plain"
vintage = "2026-Q1"
absence = ["NR"]
suppressed = ["*"]
max_bytes = 67108864
max_rows = 100000

[[dialect.column]]
source = "Area"
role = "id"

[[dialect.column]]
source = "Sawtimber_Doyle"
role = "qty"
kind = "Price"
method = "ldaf.quarterly.stumpage.2026"
unit = 32
bases = ["Rule:doyle-la", "Merch:doyle-la-sawtimber"]
support = "Region"

[[dialect.column]]
source = "Pulpwood_Cord"
role = "qty"
kind = "Price"
method = "ldaf.quarterly.stumpage.2026"
unit = 33
bases = ["Stacked"]
support = "Region"
"#;

    const TTPT_METHOD: &str = "tamu.ttpt.volwt.2026";
    const LDAF_METHOD: &str = "ldaf.quarterly.stumpage.2026";

    fn prov(
        source_key: &str,
        release: &str,
        pdf: &[u8],
        method: Option<&str>,
    ) -> IssueTokenProvenance {
        let ttpt = source_key == TTPT_SOURCE_KEY;
        IssueTokenProvenance {
            source_key: source_key.into(),
            release: release.into(),
            pdf_sha256: sha256(pdf),
            headers: if ttpt {
                vec!["Product".into(), "Stumpage_Price".into()]
            } else {
                vec![
                    "Area".into(),
                    "Sawtimber_Doyle".into(),
                    "Pulpwood_Cord".into(),
                ]
            },
            absence: if ttpt {
                vec!["NA".into(), "--".into()]
            } else {
                vec!["NR".into()]
            },
            suppressed: vec!["*".into()],
            stated_method_edition: method.map(str::to_owned),
            stated_basis_tags: if ttpt {
                Vec::new()
            } else {
                vec![
                    "Rule:doyle-la".into(),
                    "Merch:doyle-la-sawtimber".into(),
                    "Stacked".into(),
                ]
            },
        }
    }

    fn mrow(sid: &str, rel: &str) -> ManifestRow {
        ManifestRow {
            source_id: sid.into(),
            url: format!("https://agency.example.gov/{sid}/{rel}.pdf"),
            release: rel.into(),
            terms_sha256: sha256(b"terms"),
            terms_url: None,
            protected: true,
        }
    }

    fn capture(row: &ManifestRow) -> CapturedPriceIssue {
        CapturedPriceIssue {
            source_id: row.source_id.clone(),
            release: row.release.clone(),
            url: row.url.clone(),
            retrieved: rt(),
            http_status: 200,
            headers_sha256: sha256(b"headers"),
            terms_sha256: row.terms_sha256,
            pdf_bytes: Some(b"%PDF-ttpt-original".to_vec()),
            dialect_id: "tamu.ttpt.bimonthly.v1".into(),
        }
    }

    fn admit(
        manifest: &[ManifestRow],
        captures: &[CapturedPriceIssue],
    ) -> Result<SouthernAdmissionReport, Refusal> {
        admit_southern_issues(
            manifest,
            captures,
            &BTreeMap::new(),
            &extractor("table"),
            &pin(),
        )
    }

    #[test]
    fn conflicting_publications_are_not_last_writer_wins() {
        let manifest = [mrow(TTPT_SOURCE_KEY, "2026-Jul-Aug")];
        let original = capture(&manifest[0]);
        let mut copies = [original.clone(), original.clone()];
        assert_eq!(admit(&manifest, &copies).unwrap().admitted.len(), 1);
        copies[1].pdf_bytes = Some(b"%PDF-restatement".to_vec());
        for _ in 0..2 {
            assert_eq!(admit(&manifest, &copies).unwrap_err().code(), REF_270);
            copies.reverse();
        }
    }

    #[test]
    fn changed_terms_hold_a_successful_download() {
        let manifest = [
            mrow(TTPT_SOURCE_KEY, "2026-May-Jun"),
            mrow(TTPT_SOURCE_KEY, "2026-Jul-Aug"),
        ];
        let mut captures = [capture(&manifest[0]), capture(&manifest[1])];
        captures[1].terms_sha256 = sha256(b"unreviewed");
        let report = admit(&manifest, &captures).unwrap();
        assert!(!report.ttpt_two_issues_met);
        assert_eq!(report.admitted.len(), 1);
        assert_eq!(report.pending.len(), 1);
        assert_eq!(report.pending[0].code, 268);
        assert_eq!(report.pending[0].reason, "terms_changed");
        assert!(
            report.pending[0]
                .held_dependents
                .iter()
                .any(|s| s == "BD-331")
        );
    }

    #[test]
    fn a_price_capture_cannot_substitute_another_url() {
        let manifest = [mrow(TTPT_SOURCE_KEY, "2026-Jul-Aug")];
        let mut other = capture(&manifest[0]);
        other.url.push_str(".other");
        assert!(admit(&manifest, &[other]).is_err());
    }

    #[test]
    fn price_headers_cannot_lose_or_double_count_a_column() {
        let reg = price_dialects();
        let p = prov(LDAF_SOURCE_KEY, "2026-Q1", b"pdf", Some(LDAF_METHOD));
        let opts = PriceParseOptions {
            dialect_id: "ldaf.quarterly.v1",
            source_id: LDAF_SOURCE_KEY,
            vendor: "Louisiana Department of Agriculture and Forestry",
            version: "2026",
            is_ttpt: false,
            open_data_6_stumpage_only: true,
            is_mirror_role: true,
            provenance: &p,
        };
        for text in [
            "Area|Sawtimber_Doyle|Renamed\nA|22|*",
            "Area|Sawtimber_Doyle|Sawtimber_Doyle\nA|22|*",
            "Area|Sawtimber_Doyle\nA|22",
            "Area|Pulpwood_Cord|Sawtimber_Doyle\nA|22|*",
        ] {
            let err =
                parse_price_table_in_quarantine(&Untrusted(text.into()), &reg, &opts).unwrap_err();
            assert_eq!(err.code(), REF_261);
        }
    }

    #[test]
    fn two_ttpt_issues_or_pending() {
        let manifest = vec![
            mrow(TTPT_SOURCE_KEY, "2026-May-Jun"),
            mrow(TTPT_SOURCE_KEY, "2026-Jul-Aug"),
        ];
        let captures = vec![
            CapturedPriceIssue {
                source_id: TTPT_SOURCE_KEY.into(),
                release: "2026-May-Jun".into(),
                url: manifest[0].url.clone(),
                retrieved: rt(),
                http_status: 200,
                headers_sha256: sha256(b"h1"),
                terms_sha256: sha256(b"terms"),
                pdf_bytes: Some(b"%PDF-ttpt-may-jun".to_vec()),
                dialect_id: "tamu.ttpt.bimonthly.v1".into(),
            },
            CapturedPriceIssue {
                source_id: TTPT_SOURCE_KEY.into(),
                release: "2026-Jul-Aug".into(),
                url: manifest[1].url.clone(),
                retrieved: rt(),
                http_status: 404,
                headers_sha256: sha256(b"h2"),
                terms_sha256: sha256(b"terms"),
                pdf_bytes: None,
                dialect_id: "tamu.ttpt.bimonthly.v1".into(),
            },
        ];
        let rep = admit_southern_issues(
            &manifest,
            &captures,
            &BTreeMap::new(),
            &extractor("Product | Stumpage_Price\nPine Saw | 28.45\n"),
            &pin(),
        )
        .unwrap();
        assert_eq!(rep.admitted.len(), 1);
        assert_eq!(rep.pending.len(), 1);
        assert_eq!(rep.pending[0].code, 268);
        assert_eq!(rep.pending[0].exit, 5);
        assert!(rep.pending[0].retryable);
        assert!(!rep.ttpt_two_issues_met);
    }

    #[test]
    fn ldaf_key() {
        let manifest = vec![mrow(LDAF_SOURCE_KEY, "2026-Q1")];
        let cap = CapturedPriceIssue {
            source_id: LDAF_SOURCE_KEY.into(),
            release: "2026-Q1".into(),
            url: manifest[0].url.clone(),
            retrieved: rt(),
            http_status: 200,
            headers_sha256: sha256(b"h"),
            terms_sha256: sha256(b"terms"),
            pdf_bytes: Some(b"%PDF-ldaf-q1".to_vec()),
            dialect_id: "ldaf.quarterly.v1".into(),
        };
        let rep = admit_southern_issues(
            &manifest,
            &[cap],
            &BTreeMap::new(),
            &extractor("Area | Sawtimber_Doyle | Pulpwood_Cord\nA1 | 240.50 | 18.25\n"),
            &pin(),
        )
        .unwrap();
        assert_eq!(rep.admitted[0].record.unversioned_key(), "ldaf.quarterly");
        assert_eq!(rep.admitted[0].record.vintage_tag, "2026-Q1");
        assert!(rep.admitted[0].val_only);
    }

    #[test]
    fn dialect_binds_before_parse() {
        let reg = price_dialects();
        let p = prov(LDAF_SOURCE_KEY, "2026-Q1", b"pdf", Some(LDAF_METHOD));
        let opts = PriceParseOptions {
            dialect_id: "ldaf.missing.v9",
            source_id: LDAF_SOURCE_KEY,
            vendor: "Louisiana Department of Agriculture and Forestry",
            version: "2026",
            is_ttpt: false,
            open_data_6_stumpage_only: true,
            is_mirror_role: true,
            provenance: &p,
        };
        let err =
            parse_price_table_in_quarantine(&Untrusted("x\n".into()), &reg, &opts).unwrap_err();
        assert_eq!(err.code(), REF_260);
        assert_eq!(err.exit().0, 3);

        // Shared token in absence and suppressed refuses 260.
        let mut bad_p = p;
        bad_p.absence = vec!["*".into()];
        assert_eq!(bad_p.validate_for_dialect().unwrap_err().code(), REF_260);
    }

    #[test]
    fn ldaf_star_is_redacted() {
        let reg = price_dialects();
        let p = prov(LDAF_SOURCE_KEY, "2026-Q1", b"pdf", Some(LDAF_METHOD));
        let opts = PriceParseOptions {
            dialect_id: "ldaf.quarterly.v1",
            source_id: LDAF_SOURCE_KEY,
            vendor: "Louisiana Department of Agriculture and Forestry",
            version: "2026",
            is_ttpt: false,
            open_data_6_stumpage_only: true,
            is_mirror_role: true,
            provenance: &p,
        };
        let text =
            "Area | Sawtimber_Doyle | Pulpwood_Cord\nArea1 | * | 21.10\nArea2 | 255.00 | NR\n";
        let (rep, rows) =
            parse_price_table_in_quarantine(&Untrusted(text.into()), &reg, &opts).unwrap();
        assert_eq!(rep.rows_redacted, 1);
        assert_eq!(rep.rows_not_observable, 1);
        assert_eq!(rep.rows_emitted, 0);
        assert_eq!(rows[0].state, RowState::Redacted);
        assert!(matches!(
            rows[0].cells[1],
            PriceCell::Redacted { ref column } if column == "Sawtimber_Doyle"
        ));
        let e254 = check_no_suppressed_zero_coercion("*", &["*".into()], true).unwrap_err();
        assert_eq!(e254.code(), REF_254);
        assert_eq!(e254.exit().0, 3);
    }

    #[test]
    fn rows_dropped_zero() {
        let reg = price_dialects();
        let p = prov(LDAF_SOURCE_KEY, "2026-Q1", b"pdf", Some(LDAF_METHOD));
        let opts = PriceParseOptions {
            dialect_id: "ldaf.quarterly.v1",
            source_id: LDAF_SOURCE_KEY,
            vendor: "Louisiana Department of Agriculture and Forestry",
            version: "2026",
            is_ttpt: false,
            open_data_6_stumpage_only: true,
            is_mirror_role: true,
            provenance: &p,
        };
        let good = "Area | Sawtimber_Doyle | Pulpwood_Cord\nA1 | 240.00 | 19.50\nA2 | * | 20.00\nA3 | NR | 18.00\n";
        let (rep, _) =
            parse_price_table_in_quarantine(&Untrusted(good.into()), &reg, &opts).unwrap();
        assert_eq!(rep.rows_dropped, 0);
        assert_eq!(
            rep.rows_emitted + rep.rows_redacted + rep.rows_not_observable + rep.rows_dropped,
            rep.rows_read
        );

        let bad = "Area | Sawtimber_Doyle | Pulpwood_Cord\nA1 | 240.00\n";
        let err = parse_price_table_in_quarantine(&Untrusted(bad.into()), &reg, &opts).unwrap_err();
        assert_eq!(err.code(), REF_261);
        assert_eq!(err.exit().0, 8);
    }

    #[test]
    fn native_units() {
        let reg = price_dialects();
        let p_t = prov(TTPT_SOURCE_KEY, "2026-Jul-Aug", b"t", Some(TTPT_METHOD));
        let (_, t_rows) = parse_price_table_in_quarantine(
            &Untrusted("Product | Stumpage_Price\nPine Saw | $29.73\n".into()),
            &reg,
            &PriceParseOptions {
                dialect_id: "tamu.ttpt.bimonthly.v1",
                source_id: TTPT_SOURCE_KEY,
                vendor: "Texas A&M Forest Service",
                version: "2026",
                is_ttpt: true,
                open_data_6_stumpage_only: true,
                is_mirror_role: true,
                provenance: &p_t,
            },
        )
        .unwrap();
        assert_eq!(
            t_rows[0].cells[1],
            PriceCell::NativeDecimal {
                column: "Stumpage_Price".into(),
                text: "29.73".into(),
                unit_id: UNIT_USD_PER_TON,
            }
        );

        let p_l = prov(LDAF_SOURCE_KEY, "2026-Q1", b"l", Some(LDAF_METHOD));
        let (_, l_rows) = parse_price_table_in_quarantine(
            &Untrusted("Area | Sawtimber_Doyle | Pulpwood_Cord\nA1 | 312.40 | 22.15\n".into()),
            &reg,
            &PriceParseOptions {
                dialect_id: "ldaf.quarterly.v1",
                source_id: LDAF_SOURCE_KEY,
                vendor: "Louisiana Department of Agriculture and Forestry",
                version: "2026",
                is_ttpt: false,
                open_data_6_stumpage_only: true,
                is_mirror_role: true,
                provenance: &p_l,
            },
        )
        .unwrap();
        assert_eq!(
            l_rows[0].cells[1],
            PriceCell::NativeDecimal {
                column: "Sawtimber_Doyle".into(),
                text: "312.40".into(),
                unit_id: UNIT_USD_PER_MBF_DOYLE,
            }
        );
        assert_eq!(
            l_rows[0].cells[2],
            PriceCell::NativeDecimal {
                column: "Pulpwood_Cord".into(),
                text: "22.15".into(),
                unit_id: UNIT_USD_PER_STD_CORD,
            }
        );
    }

    #[test]
    fn stumpage_only() {
        let reg = price_dialects();
        let mut p = prov(TTPT_SOURCE_KEY, "2026-Jul-Aug", b"t", Some(TTPT_METHOD));
        p.headers.push("Delivered_Price".into());
        let (_, rows) = parse_price_table_in_quarantine(
            &Untrusted(
                "Product | Stumpage_Price | Delivered_Price\nPine Saw | 28.00 | 49.50\n".into(),
            ),
            &reg,
            &PriceParseOptions {
                dialect_id: "tamu.ttpt.bimonthly.v1",
                source_id: TTPT_SOURCE_KEY,
                vendor: "Texas A&M Forest Service",
                version: "2026",
                is_ttpt: true,
                open_data_6_stumpage_only: true,
                is_mirror_role: true,
                provenance: &p,
            },
        )
        .unwrap();
        assert_eq!(rows[0].cells.len(), 2);
        assert!(rows[0].cells.iter().all(|c| !matches!(
            c,
            PriceCell::NativeDecimal { column, .. } if column == "Delivered_Price"
        )));
    }

    #[test]
    fn conversion_digest_kept() {
        let pdf = b"%PDF-1.7-ttpt-bytes";
        let txt = "Product | Stumpage_Price\nPine Pulp | 8.50\n";
        let (_, dig) = extract_pdf_text_pinned(&extractor(txt), &pin(), pdf).unwrap();
        assert_eq!(dig.pdf_sha256, sha256(pdf));
        assert_eq!(dig.pdftotext_sha256, sha256(txt.as_bytes()));
    }

    #[test]
    fn restated_270() {
        let manifest = vec![mrow(LDAF_SOURCE_KEY, "2026-Q1")];
        let mut prior = BTreeMap::new();
        prior.insert(
            (LDAF_SOURCE_KEY.into(), "2026-Q1".into()),
            sha256(b"%PDF-original-first-release"),
        );
        let repost = CapturedPriceIssue {
            source_id: LDAF_SOURCE_KEY.into(),
            release: "2026-Q1".into(),
            url: manifest[0].url.clone(),
            retrieved: rt(),
            http_status: 200,
            headers_sha256: sha256(b"h"),
            terms_sha256: sha256(b"terms"),
            pdf_bytes: Some(b"%PDF-revised-minus-28pct".to_vec()),
            dialect_id: "ldaf.quarterly.v1".into(),
        };
        let err = admit_southern_issues(&manifest, &[repost], &prior, &extractor("ok"), &pin())
            .unwrap_err();
        assert_eq!(err.code(), REF_270);
        assert_eq!(err.exit().0, 6);
        assert_eq!(
            prior[&(LDAF_SOURCE_KEY.into(), "2026-Q1".into())],
            sha256(b"%PDF-original-first-release")
        );
    }

    #[test]
    fn unlisted_issue_not_captured() {
        let manifest = vec![mrow(TTPT_SOURCE_KEY, "2026-Jul-Aug")];
        let unlisted = CapturedPriceIssue {
            source_id: TTPT_SOURCE_KEY.into(),
            release: "2025-Jan-Feb".into(),
            url: "https://agency.example.gov/old.pdf".into(),
            retrieved: rt(),
            http_status: 200,
            headers_sha256: sha256(b"h"),
            terms_sha256: sha256(b"terms"),
            pdf_bytes: Some(b"%PDF-unlisted".to_vec()),
            dialect_id: "tamu.ttpt.bimonthly.v1".into(),
        };
        let rep = admit_southern_issues(
            &manifest,
            &[unlisted],
            &BTreeMap::new(),
            &extractor("x"),
            &pin(),
        )
        .unwrap();
        assert!(rep.admitted.is_empty());
        assert!(rep.custody_store.is_empty());
        assert_eq!(rep.pending.len(), 1);
        assert_eq!(rep.pending[0].code, 268);
    }

    #[test]
    fn unit_rows_added() {
        let reg = extended_units();
        let find_u = |id: u32| reg.units().find(|u| u.id == MeasUnit(id)).unwrap();
        assert_eq!(find_u(UNIT_USD_PER_TON).dimension, QuantityKind::Price);
        let doyle = find_u(UNIT_USD_PER_MBF_DOYLE);
        assert_eq!(doyle.dimension, QuantityKind::Price);
        assert!(doyle.si.is_none());
        let cord = find_u(UNIT_USD_PER_STD_CORD);
        assert_eq!(cord.dimension, QuantityKind::Price);
        assert!(
            reg.rule_edition(&fforest_core::units::RuleEditionId("doyle-la".into()))
                .is_some()
        );
        assert!(
            reg.merch_spec(&fforest_core::units::MerchSpecId(
                "doyle-la-sawtimber".into()
            ))
            .is_some()
        );
        // No constant links Doyle (32) to $/ton (31).
        assert!(!SOUTHERN_PRICE_UNITS_TOML.contains("[[constant]]"));
        // Duplicate unit id is rejected by BD-032's loader.
        let dup = format!(
            "{BASE_UNITS_TOML}\n{SOUTHERN_PRICE_UNITS_TOML}\n[[unit]]\nid = 31\ndimension = \"Price\"\nbases = []\n"
        );
        assert!(UnitRegistry::parse(dup.as_bytes()).is_err());
    }

    #[test]
    fn tokens_bound_to_pdf_digest() {
        let pdf = b"%PDF-ldaf-q2-2026";
        let p = prov(LDAF_SOURCE_KEY, "2026-Q2", pdf, Some(LDAF_METHOD));
        assert_eq!(p.pdf_sha256, sha256(pdf));
        assert_eq!(p.suppressed, vec!["*"]);
        assert_eq!(p.absence, vec!["NR"]);
    }

    #[test]
    fn unstated_method_no_row() {
        let reg = price_dialects();
        let p = prov(LDAF_SOURCE_KEY, "2026-Q2", b"pdf", None);
        let opts = PriceParseOptions {
            dialect_id: "ldaf.quarterly.v1",
            source_id: LDAF_SOURCE_KEY,
            vendor: "Louisiana Department of Agriculture and Forestry",
            version: "2026",
            is_ttpt: false,
            open_data_6_stumpage_only: true,
            is_mirror_role: true,
            provenance: &p,
        };
        let err = parse_price_table_in_quarantine(
            &Untrusted("Area | Sawtimber_Doyle | Pulpwood_Cord\nA1 | 100 | 10\n".into()),
            &reg,
            &opts,
        )
        .unwrap_err();
        assert_eq!(err.code(), REF_260);
    }

    #[test]
    fn source_rows_added() {
        let rows = canonical_southern_source_rows().expect("SourceRows decode via S0 codec");
        let keys: Vec<&str> = rows.iter().map(|r| r.key.as_str()).collect();
        assert_eq!(keys, vec!["tamu.ttpt", "ldaf.quarterly", "ldaf.severance"]);
        for r in &rows {
            let sid = format!("{}.2026q1", r.key);
            assert!(sid.starts_with(&r.key));
        }
    }

    #[test]
    fn custody_only() {
        let manifest = vec![mrow(TTPT_SOURCE_KEY, "2026-Jul-Aug")];
        let cap = CapturedPriceIssue {
            source_id: TTPT_SOURCE_KEY.into(),
            release: "2026-Jul-Aug".into(),
            url: manifest[0].url.clone(),
            retrieved: rt(),
            http_status: 200,
            headers_sha256: sha256(b"h"),
            terms_sha256: sha256(b"terms"),
            pdf_bytes: Some(b"%PDF-secret-t3".to_vec()),
            dialect_id: "tamu.ttpt.bimonthly.v1".into(),
        };
        let rep = admit_southern_issues(
            &manifest,
            &[cap],
            &BTreeMap::new(),
            &extractor("txt"),
            &pin(),
        )
        .unwrap();
        assert!(rep.custody_store.keys().all(|k| k.starts_with("custody/")));
        assert!(rep.mirror_metadata.keys().all(|k| k.starts_with("mirror/")));

        // Quarantine parse under an agent account refuses REF_330 (exit 7).
        let reg = price_dialects();
        let p = prov(TTPT_SOURCE_KEY, "2026-Jul-Aug", b"x", Some(TTPT_METHOD));
        let err = parse_price_table_in_quarantine(
            &Untrusted("Product | Stumpage_Price\nPine | 20\n".into()),
            &reg,
            &PriceParseOptions {
                dialect_id: "tamu.ttpt.bimonthly.v1",
                source_id: TTPT_SOURCE_KEY,
                vendor: "Texas A&M Forest Service",
                version: "2026",
                is_ttpt: true,
                open_data_6_stumpage_only: true,
                is_mirror_role: false,
                provenance: &p,
            },
        )
        .unwrap_err();
        assert_eq!(err.code(), REF_330);
        assert_eq!(err.exit().0, 7);
    }

    #[test]
    fn pdftotext_pin_526() {
        let mut wrong_pin = pin();
        wrong_pin.expected_sha256 = sha256(b"different-pdftotext-binary");
        let err = extract_pdf_text_pinned(&extractor("x"), &wrong_pin, b"%PDF").unwrap_err();
        assert_eq!(err.code(), REF_526);
        assert_eq!(err.exit().0, 6);
    }

    #[test]
    fn prop_conservation_and_unit_invariance_and_suppression_monotonicity() {
        let reg = price_dialects();
        let p = prov(LDAF_SOURCE_KEY, "2026-Q1", b"p", Some(LDAF_METHOD));
        let opts = PriceParseOptions {
            dialect_id: "ldaf.quarterly.v1",
            source_id: LDAF_SOURCE_KEY,
            vendor: "Louisiana Department of Agriculture and Forestry",
            version: "2026",
            is_ttpt: false,
            open_data_6_stumpage_only: true,
            is_mirror_role: true,
            provenance: &p,
        };
        let mut state = 0x5eed_0103_u64;
        for _ in 0..32 {
            let mut base_lines = vec!["Area | Sawtimber_Doyle | Pulpwood_Cord".to_owned()];
            let mut expected_vals = Vec::new();
            for r in 0..8 {
                state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
                let mode = (state >> 32) % 4;
                let (c1, c2) = match mode {
                    0 => ("*".to_owned(), format!("{}.{:02}", 10 + r, r * 7)),
                    1 => ("NR".to_owned(), format!("{}.{:02}", 12 + r, r * 3)),
                    _ => (
                        format!("{}.{:02}", 200 + r * 11, (state % 99)),
                        format!("{}.{:02}", 15 + r, ((state >> 8) % 99)),
                    ),
                };
                expected_vals.push((c1.clone(), c2.clone()));
                base_lines.push(format!("A{r} | {c1} | {c2}"));
            }
            let txt = base_lines.join("\n");
            let (rep, rows) =
                parse_price_table_in_quarantine(&Untrusted(txt), &reg, &opts).unwrap();
            assert_eq!(rep.rows_dropped, 0);
            assert_eq!(
                rep.rows_emitted + rep.rows_redacted + rep.rows_not_observable,
                rep.rows_read
            );
            // Unit invariance: printed decimal tokens preserved verbatim.
            for (row, (want1, want2)) in rows.iter().zip(expected_vals.iter()) {
                if let PriceCell::NativeDecimal { text, .. } = &row.cells[1] {
                    assert_eq!(text, want1);
                }
                if let PriceCell::NativeDecimal { text, .. } = &row.cells[2] {
                    assert_eq!(text, want2);
                }
            }
            // Suppression monotonicity: replacing one numeric cell with `*` never increases emitted
            // and increases redacted by at most 1.
            for r in 0..8 {
                if expected_vals[r].0 != "*" && expected_vals[r].0 != "NR" {
                    let mut mod_lines = base_lines.clone();
                    mod_lines[r + 1] = format!("A{r} | * | {}", expected_vals[r].1);
                    let (rep2, _) = parse_price_table_in_quarantine(
                        &Untrusted(mod_lines.join("\n")),
                        &reg,
                        &opts,
                    )
                    .unwrap();
                    assert!(rep2.rows_emitted <= rep.rows_emitted);
                    assert!(rep2.rows_redacted <= rep.rows_redacted + 1);
                    assert!(rep2.rows_redacted >= rep.rows_redacted);
                    break;
                }
            }
        }
    }
}
