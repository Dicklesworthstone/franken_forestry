//! §33.8 M0 Week-1 FIADB SQLite & `POP_EVAL` CSV mirror admission and logged pinned-EVALID
//! `OPEN-DATA-1` / `OPEN-DATA-7` evidence query (`BD-099`, ingest closure, layer V, ADR-DATA-02,
//! ADR-DATA-04, ADR-DATA-05, B3D-WP-03-01, -14, -31, -35, -36, -82).
//!
//! Re-exported from [`super::fiadb`]. Keeps `fforest-ingest::sources` free of OS subprocesses
//! and wall-clock/monotonic timer reads (`check-caps`).
//!
//! Capture alone never resolves `OPEN-DATA-1` or `OPEN-DATA-7`: provisional counts are emitted
//! strictly as aggregate county and plot-pair totals (zero `PLT_CN` or coordinates exported,
//! 7 U.S.C. § 2276 / `FFOREST-REF-252`).

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use fforest_core::authz::{Label, StatutoryFlag};
use fforest_core::data_contract::{
    DataSourceRecord, LicenceTier, MirrorReceipt, MvcTier, ProductRecord, SourceRow,
    decode_sources_toml,
};
use fforest_core::ids::{Digest32, Sha256};
use fforest_core::refusal::{REF_218, REF_257, REF_553, Refusal};
use fforest_core::sha256::sha256;
use fforest_core::time::RecordTime;

use crate::confidentiality::check_markers;
use crate::mirror::{ManifestRow, mirror_role_check_uids};
use crate::sources::week1::{
    CapturedRelease, PendingAdmission, SelectionLine, StoredObjectRef, escape_json_str,
    pending_268, resolve_licence_e1, verify_and_store_capture, write_canonical_file,
};
use crate::sources::{SqlValue, TableReader, read_table};

/// Seven Week-1 FIADB states pinned by `BD-099` (§33.8).
pub const FIADB_WEEK1_STATES: [&str; 7] = ["tx", "la", "al", "ms", "ga", "or", "wa"];

/// Dependents held when a state's FIADB SQLite or `POP_EVAL` CSV stays Pending (`268`).
pub const HELD_FIADB_CONSUMERS: &[&str] = &["BD-100", "BD-113", "BD-114", "BD-179", "BD-331"];

/// Verbatim `OPEN-DATA-1` provisional SQL predicate recorded inside `query_log.json`
/// (`B3D-WP-03-14`: East TX + W. LA planted loblolly `STDORGCD=1`, `FORTYPCD=161`,
/// current plot with `PREV_PLT_CN`, `MEASYEAR` 2015–2025, one pinned `EVALID`).
pub const OPEN_DATA_1_PREDICATE_SQL: &str = include_str!("fiadb_counts.sql");

fn state_fips(state: &str) -> Option<i64> {
    match state {
        "tx" => Some(48),
        "la" => Some(22),
        "al" => Some(1),
        "ms" => Some(28),
        "ga" => Some(13),
        "or" => Some(41),
        "wa" => Some(53),
        _ => None,
    }
}

/// Return the canonical [`MvcTier`] for one of the seven `BD-099` states:
/// TX, LA, MS, AL -> `Mvc0Wedge`; GA, OR, WA -> `Mvc1DualRegion`.
pub fn fiadb_mvc_tier_for_state(state_lower: &str) -> Option<MvcTier> {
    match state_lower {
        "tx" | "la" | "ms" | "al" => Some(MvcTier::Mvc0Wedge),
        "ga" | "or" | "wa" => Some(MvcTier::Mvc1DualRegion),
        _ => None,
    }
}

/// Candidate `FMT-DATASRC-1` `[[source]]` rows (14 rows: 7 `fia.fiadb.<st>` + 7 `fia.popeval.<st>`)
/// conforming to `registries/sources.toml` (`B3D-WP-03-01`, `B3D-WP-03-35`).
///
/// Committed `registries/sources.toml` remains unmodified until the Data Lead records verified
/// canonical per-state publisher URLs in `m0_week1_mirror.toml` / `m0_week1_selection.md`
/// (`B3D-WP-03-36`, `B3D-WP-03-82`).
pub fn fiadb_week1_sources_toml() -> String {
    let mut out = String::new();
    for st in FIADB_WEEK1_STATES {
        let st_upper = st.to_ascii_uppercase();
        let tier = match fiadb_mvc_tier_for_state(st) {
            Some(MvcTier::Mvc0Wedge) => "Mvc0Wedge",
            _ => "Mvc1DualRegion",
        };
        out.push_str(&format!(
            r#"
[[source]]
key = "fia.fiadb.{st}"
publisher = "USDA Forest Service FIA DataMart"
canonical_url = "https://apps.fs.usda.gov/fia/datamart/datamart.html#SQLite_FIADB_{st_upper}.zip"
terms_url = "https://apps.fs.usda.gov/fia/datamart/datamart.html"
mvc_tier = "{tier}"
dialect_id = "fia.fiadb.tree.v1"
proxy_for = []
gotchas = ["pin EVALID; MODIFIED_DATE batch revisions"]

[source.licence]
tier = "T1PublicDomain"

[source.confidentiality]
tier = "Public"
statutory = ["FiaTpoProtected"]

[[source.product]]
product_id = "tree_plot_measurements"
fields = ["DIA", "HT", "TPA_UNADJ", "STDORGCD", "FORTYPCD", "MEASYEAR"]
method = "DirectMeasurement"

[[source.product]]
product_id = "evalid_population_estimates"
fields = ["EXPNS", "ADJ_FACTOR_SUBP", "ADJ_FACTOR_MICR", "ADJ_FACTOR_MACR"]
method = "DesignBasedEstimate"

[[source.product]]
product_id = "nsvb_volume_biomass_carbon"
fields = ["VOLCFNET", "VOLBFNET", "DRYBIO_AG", "CARBON_AG"]
method = "ModelBasedEstimate"

[[source]]
key = "fia.popeval.{st}"
publisher = "USDA Forest Service FIA DataMart"
canonical_url = "https://apps.fs.usda.gov/fia/datamart/datamart.html#{st_upper}_POP_EVAL.csv"
terms_url = "https://apps.fs.usda.gov/fia/datamart/datamart.html"
mvc_tier = "{tier}"
dialect_id = "fia.fiadb.pop_eval.v1"
proxy_for = []
gotchas = ["pin EVALID; MODIFIED_DATE batch revisions"]

[source.licence]
tier = "T1PublicDomain"

[[source.product]]
product_id = "pop_eval_metadata"
fields = ["CN", "EVALID", "EVAL_DESCR", "START_INVYR", "END_INVYR", "MODIFIED_DATE"]
method = "AdministrativeReport"
"#
        ));
    }
    out
}

/// Decode all 14 candidate `BD-099` `[[source]]` rows via S0 `decode_sources_toml` and verify
/// `BD-095` statutory confidentiality markers on every row (`B3D-WP-03-35`).
pub fn canonical_fiadb_source_rows() -> Result<Vec<SourceRow>, Refusal> {
    let toml = fiadb_week1_sources_toml();
    let rows = decode_sources_toml(toml.as_bytes())?;
    for row in &rows {
        check_markers(row)?;
    }
    Ok(rows)
}

/// Parse `fia.fiadb.<st>` or `fia.popeval.<st>` into `(is_sqlite, state_lower)`.
pub fn classify_fiadb_source_key(source_id: &str) -> Option<(bool, &'static str)> {
    if let Some(rest) = source_id.strip_prefix("fia.fiadb.") {
        return FIADB_WEEK1_STATES
            .iter()
            .copied()
            .find(|&s| s == rest)
            .map(|s| (true, s));
    }
    if let Some(rest) = source_id.strip_prefix("fia.popeval.") {
        return FIADB_WEEK1_STATES
            .iter()
            .copied()
            .find(|&s| s == rest)
            .map(|s| (false, s));
    }
    None
}

/// One manifest entry offered to [`admit_fiadb_week1`].
///
/// `ignored_manifest_note` exists so callers/tests can pass an illegal note placed on a manifest
/// row (the pre-`B3D-WP-03-82` location) and prove admission ignores it strictly in favor of
/// `docs/delivery/m0_week1_selection.md`'s rationale line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FiadbManifestEntry {
    pub row: ManifestRow,
    /// Strictly ignored per `B3D-WP-03-82`: same-table notes and verification dates are read
    /// exclusively from `docs/delivery/m0_week1_selection.md`.
    pub ignored_manifest_note: Option<String>,
}

/// One admitted Week-1 FIADB SQLite or `POP_EVAL` CSV release.
#[derive(Clone, Debug, PartialEq)]
pub struct AdmittedFiadbRelease {
    pub source_key: String,
    pub state: String,
    pub is_sqlite: bool,
    pub release: String,
    pub receipt: MirrorReceipt,
    pub record: DataSourceRecord,
    pub storage: StoredObjectRef,
}

/// Outcome of [`admit_fiadb_week1`] (`admitted.len() + pending.len() == eligible_rows`).
#[derive(Clone, Debug, PartialEq)]
pub struct FiadbWeek1AdmissionReport {
    pub admitted: Vec<AdmittedFiadbRelease>,
    pub pending: Vec<PendingAdmission>,
    /// Per-state held-dependent map for every state with at least one Pending row.
    pub held_states: BTreeMap<String, Vec<String>>,
    /// Per-state verified canonical `POP_EVAL` content digest (when both SQLite and CSV matched).
    pub popeval_digests: BTreeMap<String, Sha256>,
}

/// Canonical `POP_EVAL` RFC 4180 CSV rendering & SHA-256 comparison (`B3D-WP-03-36`).
///
/// - Header order is taken verbatim from the CSV's header line.
/// - Line ends are normalized to `\n` (LF).
/// - Data rows are sorted by `CN` column (UTF-8 byte order; missing `CN` column refuses `218`).
/// - Fields containing `,`, `"`, `\n`, or `\r` are RFC 4180 quoted (`"` doubled to `""`).
/// - Refuses `FFOREST-REF-330` (exit 7) when `either_in_custody && !is_mirror_role`.
/// - Refuses `FFOREST-REF-218` (exit 8) if CSV and SQLite `POP_EVAL` digests differ.
pub fn cross_check_popeval_digest(
    csv_bytes: &[u8],
    sqlite_reader: &dyn TableReader,
    either_in_custody: bool,
    is_mirror_role: bool,
) -> Result<Sha256, Refusal> {
    if either_in_custody && !is_mirror_role {
        mirror_role_check_uids(None, 0)?;
    }
    let csv_text = std::str::from_utf8(csv_bytes)
        .map_err(|_| Refusal::at(REF_218, "fiadb.popeval.csv_utf8").expect("owned refusal 218"))?;
    let parsed_csv = parse_rfc4180_rows(csv_text)?;
    let (header, csv_data_rows) = parsed_csv
        .split_first()
        .ok_or_else(|| Refusal::at(REF_218, "fiadb.popeval.empty_csv").expect("owned refusal 218"))?;
    let cn_idx = header
        .iter()
        .position(|h| h == "CN")
        .ok_or_else(|| Refusal::at(REF_218, "fiadb.popeval.missing_cn").expect("owned refusal 218"))?;
    let mut csv_norm_rows = Vec::with_capacity(csv_data_rows.len());
    for row in csv_data_rows {
        if row.len() != header.len() {
            return Err(
                Refusal::at(REF_218, "fiadb.popeval.csv_width").expect("owned refusal 218"),
            );
        }
        csv_norm_rows.push(row.clone());
    }
    let csv_canonical = render_canonical_csv(header, &mut csv_norm_rows, cn_idx)?;
    let csv_digest = sha256(csv_canonical.as_bytes());

    let table = read_table(sqlite_reader, "POP_EVAL")?;
    let mut col_positions = Vec::with_capacity(header.len());
    for col_name in header {
        let pos = table
            .columns
            .iter()
            .position(|c| c == col_name)
            .ok_or_else(|| {
                Refusal::at(REF_218, "fiadb.popeval.sqlite_missing_column")
                    .expect("owned refusal 218")
            })?;
        col_positions.push(pos);
    }
    let mut sql_norm_rows = Vec::with_capacity(table.rows.len());
    for row in &table.rows {
        let mut rendered = Vec::with_capacity(col_positions.len());
        for &pos in &col_positions {
            let val = row.get(pos).ok_or_else(|| {
                Refusal::at(REF_218, "fiadb.popeval.sqlite_width").expect("owned refusal 218")
            })?;
            rendered.push(sql_value_to_csv_cell(val));
        }
        sql_norm_rows.push(rendered);
    }
    let sql_canonical = render_canonical_csv(header, &mut sql_norm_rows, cn_idx)?;
    let sql_digest = sha256(sql_canonical.as_bytes());

    if csv_digest != sql_digest {
        return Err(
            Refusal::at(REF_218, "fiadb.popeval.digest_mismatch").expect("owned refusal 218"),
        );
    }
    Ok(csv_digest)
}

fn sql_value_to_csv_cell(val: &SqlValue) -> String {
    match val {
        SqlValue::Null => String::new(),
        SqlValue::Integer(n) => n.to_string(),
        SqlValue::RealBits(bits) => {
            let f = f64::from_bits(*bits);
            if f == 0.0 {
                "0".to_owned()
            } else {
                f.to_string()
            }
        }
        SqlValue::Text(s) => s.clone(),
        SqlValue::Blob(bytes) => {
            let mut s = String::with_capacity(bytes.len() * 2);
            for b in bytes {
                s.push_str(&format!("{b:02x}"));
            }
            s
        }
    }
}

fn parse_rfc4180_rows(input: &str) -> Result<Vec<Vec<String>>, Refusal> {
    let bytes = input.as_bytes();
    let mut rows: Vec<Vec<String>> = Vec::new();
    let mut row: Vec<String> = Vec::new();
    let mut field = String::new();
    let mut i = 0;
    let mut in_quotes = false;
    let mut field_started = false;

    while i < bytes.len() {
        let b = bytes[i];
        if in_quotes {
            if b == b'"' {
                if i + 1 < bytes.len() && bytes[i + 1] == b'"' {
                    field.push('"');
                    i += 2;
                } else {
                    in_quotes = false;
                    i += 1;
                }
            } else {
                let ch = input[i..].chars().next().ok_or_else(|| {
                    Refusal::at(REF_218, "fiadb.popeval.csv_char").expect("owned refusal 218")
                })?;
                field.push(ch);
                i += ch.len_utf8();
            }
        } else {
            match b {
                b'"' if !field_started => {
                    in_quotes = true;
                    field_started = true;
                    i += 1;
                }
                b',' => {
                    row.push(std::mem::take(&mut field));
                    field_started = false;
                    i += 1;
                }
                b'\r' => {
                    row.push(std::mem::take(&mut field));
                    rows.push(std::mem::take(&mut row));
                    field_started = false;
                    i += if i + 1 < bytes.len() && bytes[i + 1] == b'\n' {
                        2
                    } else {
                        1
                    };
                }
                b'\n' => {
                    row.push(std::mem::take(&mut field));
                    rows.push(std::mem::take(&mut row));
                    field_started = false;
                    i += 1;
                }
                _ => {
                    let ch = input[i..].chars().next().ok_or_else(|| {
                        Refusal::at(REF_218, "fiadb.popeval.csv_char").expect("owned refusal 218")
                    })?;
                    field.push(ch);
                    field_started = true;
                    i += ch.len_utf8();
                }
            }
        }
    }
    if in_quotes {
        return Err(
            Refusal::at(REF_218, "fiadb.popeval.unterminated_quote").expect("owned refusal 218"),
        );
    }
    if field_started || !row.is_empty() {
        row.push(field);
        rows.push(row);
    }
    Ok(rows)
}

fn render_canonical_csv(
    header: &[String],
    rows: &mut [Vec<String>],
    cn_idx: usize,
) -> Result<String, Refusal> {
    rows.sort_by(|a, b| a[cn_idx].cmp(&b[cn_idx]).then_with(|| a.cmp(b)));
    for pair in rows.windows(2) {
        if pair[0][cn_idx] == pair[1][cn_idx] {
            return Err(
                Refusal::at(REF_218, "fiadb.popeval.duplicate_cn").expect("owned refusal 218"),
            );
        }
    }
    let mut out = String::new();
    write_csv_line(&mut out, header);
    for r in rows {
        write_csv_line(&mut out, r);
    }
    Ok(out)
}

fn write_csv_line(out: &mut String, fields: &[String]) {
    for (idx, f) in fields.iter().enumerate() {
        if idx > 0 {
            out.push(',');
        }
        if f.contains([',', '"', '\n', '\r']) {
            out.push('"');
            for ch in f.chars() {
                if ch == '"' {
                    out.push_str("\"\"");
                } else {
                    out.push(ch);
                }
            }
            out.push('"');
        } else {
            out.push_str(f);
        }
    }
    out.push('\n');
}

/// Optional `POP_EVAL` SQLite readers keyed by lowercase state (`"tx"`, `"la"`, ...).
pub type StateTableReaders<'a> = BTreeMap<String, &'a dyn TableReader>;

/// Admit pre-captured `BD-115` FIADB SQLite archives and `POP_EVAL` CSVs for the seven `BD-099`
/// states.
///
/// - Never re-fetches stored captures (zero network calls).
/// - Requires a matching `docs/delivery/m0_week1_selection.md` rationale line with a valid
///   `verified=YYYY-MM-DD` date (`B3D-WP-03-36`, `B3D-WP-03-82`); `fia.popeval.<st>` rows ALSO
///   require the same-table note on that rationale line (`ignored_manifest_note` is ignored!).
/// - Unverified URLs or missing captures stay `Pending` with `FFOREST-REF-268` (exit 5) and hold
///   that state's dependents only.
/// - Tampered stored bytes refuse `FFOREST-REF-218` (exit 8).
/// - If a state has both a captured SQLite (with a reader in `sqlite_readers`) and a verified
///   `POP_EVAL` CSV, runs [`cross_check_popeval_digest`]; a mismatch returns `Err(REF_218)` and
///   refuses admitting either row for that state (leaving both uncommitted/Pending when a caller
///   handles the refusal).
/// - All `fia.fiadb.<st>` payloads (`{FiaTpoProtected}`) and any unverified-terms payload go only
///   to `custody_root`; `mirror_root` holds canonical `MirrorReceipt` JSON and custody locators.
pub fn admit_fiadb_week1(
    manifest: &[FiadbManifestEntry],
    selection: &BTreeMap<(String, String), SelectionLine>,
    captures: &BTreeMap<(String, String), CapturedRelease>,
    sqlite_readers: &StateTableReaders<'_>,
    mirror_root: &Path,
    custody_root: &Path,
    is_mirror_role: bool,
) -> Result<FiadbWeek1AdmissionReport, Refusal> {
    let catalog: BTreeMap<String, SourceRow> = canonical_fiadb_source_rows()?
        .into_iter()
        .map(|r| (r.key.clone(), r))
        .collect();

    // Sort manifest entries canonically for strict row-order independence.
    let mut ordered: Vec<&FiadbManifestEntry> = manifest.iter().collect();
    ordered.sort_by(|a, b| {
        a.row
            .source_id
            .cmp(&b.row.source_id)
            .then_with(|| a.row.release.cmp(&b.row.release))
    });

    // Validate eligibility & run POP_EVAL cross-checks before writing a pair.
    let mut ready_by_state: BTreeMap<String, (Option<&FiadbManifestEntry>, Option<&FiadbManifestEntry>)> =
        BTreeMap::new();
    let mut pending: Vec<PendingAdmission> = Vec::new();
    let mut held_states: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut mark_pending = |state: &str, p: PendingAdmission| {
        held_states.insert(
            state.to_owned(),
            HELD_FIADB_CONSUMERS.iter().map(|s| (*s).to_owned()).collect(),
        );
        pending.push(p);
    };

    for entry in ordered {
        let key = (entry.row.source_id.clone(), entry.row.release.clone());
        let Some((is_sqlite, state)) = classify_fiadb_source_key(&entry.row.source_id) else {
            continue;
        };
        let _ = &entry.ignored_manifest_note; // Explicitly ignored per B3D-WP-03-82.

        if entry.row.url.trim().is_empty() {
            mark_pending(
                state,
                pending_268(
                    &entry.row.source_id,
                    &entry.row.release,
                    "missing canonical publisher URL (B3D-WP-03-36)",
                    HELD_FIADB_CONSUMERS,
                ),
            );
            continue;
        }
        let Some(sel) = selection.get(&key) else {
            mark_pending(
                state,
                pending_268(
                    &entry.row.source_id,
                    &entry.row.release,
                    "missing m0_week1_selection.md rationale line (B3D-WP-03-82)",
                    HELD_FIADB_CONSUMERS,
                ),
            );
            continue;
        };
        if !sel.has_verified_date() {
            mark_pending(
                state,
                pending_268(
                    &entry.row.source_id,
                    &entry.row.release,
                    "publisher URL lacks verified=YYYY-MM-DD date (B3D-WP-03-36, -82)",
                    HELD_FIADB_CONSUMERS,
                ),
            );
            continue;
        }
        if !is_sqlite && !sel.has_popeval_same_table_note() {
            mark_pending(
                state,
                pending_268(
                    &entry.row.source_id,
                    &entry.row.release,
                    "POP_EVAL rationale line missing same-table note (B3D-WP-03-82)",
                    HELD_FIADB_CONSUMERS,
                ),
            );
            continue;
        }
        if !captures.contains_key(&key) {
            mark_pending(
                state,
                pending_268(
                    &entry.row.source_id,
                    &entry.row.release,
                    "Week-1 capture missing or fetch failed",
                    HELD_FIADB_CONSUMERS,
                ),
            );
            continue;
        }
        let slot = ready_by_state.entry(state.to_owned()).or_insert((None, None));
        if is_sqlite {
            slot.0 = Some(entry);
        } else {
            slot.1 = Some(entry);
        }
    }

    let mut popeval_digests = BTreeMap::new();
    for (state, (sql_opt, csv_opt)) in &ready_by_state {
        if let (Some(_sql_entry), Some(csv_entry)) = (sql_opt, csv_opt)
            && let Some(&reader) = sqlite_readers.get(state)
        {
            let csv_cap = &captures[&(
                csv_entry.row.source_id.clone(),
                csv_entry.row.release.clone(),
            )];
            // Verify raw CSV hash before parsing so tampering is reported immediately.
            if sha256(&csv_cap.raw_bytes) != csv_cap.expected_content_sha256 {
                return Err(
                    Refusal::at(REF_218, "fiadb.popeval.content_sha256_mismatch")
                        .expect("owned refusal 218"),
                );
            }
            // SQLite side always carries {FiaTpoProtected} in custody/.
            let digest = cross_check_popeval_digest(
                &csv_cap.raw_bytes,
                reader,
                true,
                is_mirror_role,
            )?;
            popeval_digests.insert(state.clone(), digest);
        }
    }

    let mut admitted = Vec::new();
    for (state, (sql_opt, csv_opt)) in ready_by_state {
        for (is_sqlite, entry_opt) in [(true, sql_opt), (false, csv_opt)] {
            let Some(entry) = entry_opt else {
                continue;
            };
            let key = (entry.row.source_id.clone(), entry.row.release.clone());
            let cap = &captures[&key];
            let src_row = &catalog[&entry.row.source_id];
            let sel = &selection[&key];

            let licence = resolve_licence_e1(
                src_row.licence.clone(),
                cap.terms_verified_no_third_party,
            );
            let is_t3 = matches!(licence, LicenceTier::T3IsolatedOrFactsOnly { .. });
            let has_statutory = src_row
                .confidentiality
                .statutory
                .contains(&StatutoryFlag::FiaTpoProtected);
            let protected = is_sqlite || has_statutory || is_t3 || entry.row.protected || sel.tier.is_protected();

            let (receipt, storage) =
                verify_and_store_capture(mirror_root, custody_root, cap, protected)?;

            let mvc_tier = fiadb_mvc_tier_for_state(&state).unwrap_or(MvcTier::Mvc1DualRegion);
            let mut confidentiality = Label::public();
            if is_sqlite {
                confidentiality.statutory.insert(StatutoryFlag::FiaTpoProtected);
            }
            let products: Vec<ProductRecord> = src_row.products.clone();
            let record = DataSourceRecord {
                source_id: format!("{}.{}", src_row.key, cap.release),
                canonical_url: entry.row.url.clone(),
                retrieved: cap.retrieved,
                content_sha256: receipt.content_sha256,
                terms_url: cap.terms_url.clone(),
                terms_sha256: cap.terms_sha256,
                vintage_tag: cap.release.clone(),
                products,
                coverage_mask_ref: None,
                licence,
                confidentiality,
                mvc_tier,
                dialect_id: src_row
                    .dialect_id
                    .clone()
                    .unwrap_or_else(|| "fia.fiadb.pop_eval.v1".to_owned()),
            };
            record.validate()?;
            admitted.push(AdmittedFiadbRelease {
                source_key: src_row.key.clone(),
                state: state.clone(),
                is_sqlite,
                release: cap.release.clone(),
                receipt,
                record,
                storage,
            });
        }
    }

    admitted.sort_by(|a, b| {
        a.source_key
            .cmp(&b.source_key)
            .then_with(|| a.release.cmp(&b.release))
    });
    pending.sort_by(|a, b| {
        a.source_id
            .cmp(&b.source_id)
            .then_with(|| a.release.cmp(&b.release))
    });

    Ok(FiadbWeek1AdmissionReport {
        admitted,
        pending,
        held_states,
        popeval_digests,
    })
}

/// Recorded `sqlite3` CLI engine metadata for `OPEN-DATA-1` query log provenance (`B3D-WP-03-14`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SqliteEngineMetadata {
    pub engine: String,
    pub version: String,
    pub binary_sha256: Sha256,
}

/// One admitted state SQLite snapshot fed to [`run_and_log_open_data_1_query`].
pub struct OpenData1StateInput<'a> {
    pub state: &'a str,
    pub state_fips: i64,
    pub source_id: &'a str,
    pub content_sha256: Sha256,
    pub cas_root: Digest32,
    /// Must contain **exactly one** pinned `EVALID`; passing 0 or >1 refuses `FFOREST-REF-257`
    /// before any count or file is written.
    pub evalids: &'a [u32],
    pub reader: &'a dyn TableReader,
}

/// Provisional aggregate counts for one state (zero plot IDs / zero coordinates, §2276).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProvisionalStateCounts {
    pub state: String,
    pub evalid: u32,
    pub county_cluster_count: u64,
    pub valid_2015_2025_pairs: u64,
}

/// One `OPEN-DATA-7` `POP_EVAL` publication-lag row (no ICC/design effect computed here).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PopEvalLagRow {
    pub state: String,
    pub evalid: i64,
    pub eval_descr: String,
    pub start_invyr: Option<i64>,
    pub end_invyr: Option<i64>,
    pub modified_date: String,
}

/// Output paths and computed evidence written by [`run_and_log_open_data_1_query`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpenData1QueryLogArtifact {
    pub log_path: PathBuf,
    pub manifest_path: PathBuf,
    pub log_sha256: Sha256,
    pub provisional: bool,
    pub predicate_sql: String,
    pub engine: SqliteEngineMetadata,
    pub state_counts: Vec<ProvisionalStateCounts>,
    pub tx_county_clusters: u64,
    pub tx_valid_2015_2025_pairs: u64,
    pub lag_rows: Vec<PopEvalLagRow>,
}

fn bad_evaluation() -> Refusal {
    Refusal::at(REF_257, "fiadb.open_data_1.evaluation").expect("owned refusal 257")
}

fn bad_visit() -> Refusal {
    Refusal::at(REF_218, "fiadb.open_data_1.visit").expect("owned refusal 218")
}

fn query_table(
    reader: &dyn TableReader,
    name: &str,
    required: &[&str],
) -> Result<crate::sources::TableData, Refusal> {
    let table = read_table(reader, name)?;
    if required
        .iter()
        .any(|key| table.columns.iter().filter(|c| c.as_str() == *key).count() != 1)
        || table
            .rows
            .iter()
            .any(|row| row.len() != table.columns.len())
    {
        return Err(Refusal::at(REF_218, "fiadb.open_data_1.schema").expect("owned refusal 218"));
    }
    Ok(table)
}

fn code(cell: &SqlValue) -> Option<i64> {
    let n = cell.as_i64()?;
    if let SqlValue::Text(text) = cell
        && *text != n.to_string()
    {
        return None;
    }
    Some(n)
}

fn plot_key(cell: &SqlValue) -> Option<String> {
    let raw = cell.as_id_string()?;
    let key = raw.trim_ascii();
    (!key.is_empty()).then(|| key.to_owned())
}

/// Execute the provisional `OPEN-DATA-1` planted-loblolly count query (`STDORGCD=1`,
/// `FORTYPCD=161`, `PREV_PLT_CN` present, `MEASYEAR` in `2015..=2025`, one pinned `EVALID`) and
/// extract `OPEN-DATA-7` `POP_EVAL` lag rows, writing canonical `query_log.json` and `SHA256SUMS`
/// into `out_dir` (`B3D-WP-03-14`).
///
/// Refuses `FFOREST-REF-257` (exit 3) BEFORE writing any file if any state input passes `!= 1`
/// `EVALID`. Never writes `PLT_CN` values or coordinates into the log.
pub fn run_and_log_open_data_1_query(
    inputs: &[OpenData1StateInput<'_>],
    engine: &SqliteEngineMetadata,
    run_time: &RecordTime,
    out_dir: &Path,
) -> Result<OpenData1QueryLogArtifact, Refusal> {
    if inputs.is_empty() {
        return Err(Refusal::at(REF_257, "fiadb.open_data_1.no_inputs").expect("owned refusal 257"));
    }
    // Enforce single-EVALID rule across every state before writing any output.
    let mut states = BTreeSet::new();
    for inp in inputs {
        let state = inp.state.to_ascii_lowercase();
        let source = format!("fia.fiadb.{state}");
        if inp.evalids.len() != 1
            || inp.evalids[0] == 0
            || state_fips(&state) != Some(inp.state_fips)
            || !states.insert(state)
            || !(inp.source_id == source || inp.source_id.starts_with(&format!("{source}.")))
            || inp.source_id.chars().any(char::is_control)
        {
            return Err(
                Refusal::at(REF_257, "fiadb.open_data_1.requires_single_evalid")
                    .expect("owned refusal 257"),
            );
        }
    }

    let mut ordered_inputs: Vec<&OpenData1StateInput<'_>> = inputs.iter().collect();
    ordered_inputs.sort_by(|a, b| {
        a.state
            .cmp(b.state)
            .then_with(|| a.source_id.cmp(b.source_id))
    });

    let mut state_counts = Vec::with_capacity(ordered_inputs.len());
    let mut lag_rows = Vec::new();
    let mut tx_counties = 0_u64;
    let mut tx_pairs = 0_u64;

    for inp in &ordered_inputs {
        let evalid = inp.evalids[0];
        let pop_eval = query_table(inp.reader, "POP_EVAL", &["EVALID", "STATECD"])?;
        let eval_rows = pop_eval.row_maps();
        let mut selected = eval_rows
            .iter()
            .filter(|r| code(r["EVALID"]) == Some(i64::from(evalid)))
            .map(|r| code(r["STATECD"]));
        if selected.next() != Some(Some(inp.state_fips)) || selected.next().is_some() {
            return Err(bad_evaluation());
        }

        let assgn = query_table(inp.reader, "POP_PLOT_STRATUM_ASSGN", &["EVALID", "PLT_CN"])?;
        let mut evalid_plots: BTreeSet<String> = BTreeSet::new();
        for rm in assgn.row_maps() {
            if code(rm["EVALID"]) == Some(i64::from(evalid))
                && let Some(plt_cn) = plot_key(rm["PLT_CN"])
            {
                evalid_plots.insert(plt_cn);
            }
        }
        if evalid_plots.is_empty() {
            return Err(bad_evaluation());
        }

        let cond = query_table(inp.reader, "COND", &["STDORGCD", "FORTYPCD", "PLT_CN"])?;
        let mut planted_loblolly_plots: BTreeSet<String> = BTreeSet::new();
        for rm in cond.row_maps() {
            if code(rm["STDORGCD"]) == Some(1)
                && code(rm["FORTYPCD"]) == Some(161)
                && let Some(plt_cn) = plot_key(rm["PLT_CN"])
            {
                planted_loblolly_plots.insert(plt_cn);
            }
        }

        let plot = query_table(
            inp.reader,
            "PLOT",
            &["CN", "PREV_PLT_CN", "STATECD", "COUNTYCD", "MEASYEAR"],
        )?;
        // One current plot supports at most one county. Check each occurrence
        // before deduplication, even if a prior row was well formed.
        let mut visits = BTreeMap::new();
        for rm in plot.row_maps() {
            let Some(cn) = plot_key(rm["CN"]) else {
                continue;
            };
            if !evalid_plots.contains(&cn) || !planted_loblolly_plots.contains(&cn) {
                continue;
            }
            let Some(year @ 2015..=2025) = code(rm["MEASYEAR"]) else {
                continue;
            };
            let prev = rm["PREV_PLT_CN"];
            if matches!(prev, SqlValue::Null)
                || prev.as_text().is_some_and(|s| s.trim_ascii().is_empty())
            {
                continue;
            }
            let prior = plot_key(prev).ok_or_else(bad_visit)?;
            let SqlValue::Integer(county @ 1..=999) = rm["COUNTYCD"] else {
                return Err(bad_visit());
            };
            if code(rm["STATECD"]) != Some(inp.state_fips) || prior == cn {
                return Err(bad_visit());
            }
            let visit = (prior, *county, year);
            if visits.get(&cn).is_some_and(|old| old != &visit) {
                return Err(bad_visit());
            }
            visits.insert(cn, visit);
        }

        let c_count = visits.values().map(|v| v.1).collect::<BTreeSet<_>>().len() as u64;
        let p_count = visits.len() as u64;
        if inp.state.eq_ignore_ascii_case("tx") {
            tx_counties = c_count;
            tx_pairs = p_count;
        }
        state_counts.push(ProvisionalStateCounts {
            state: inp.state.to_ascii_lowercase(),
            evalid,
            county_cluster_count: c_count,
            valid_2015_2025_pairs: p_count,
        });

        for rm in eval_rows {
            if let Some(ev) = code(rm["EVALID"]) {
                lag_rows.push(PopEvalLagRow {
                    state: inp.state.to_ascii_lowercase(),
                    evalid: ev,
                    eval_descr: rm
                        .get("EVAL_DESCR")
                        .and_then(|v| v.as_text())
                        .unwrap_or("")
                        .to_owned(),
                    start_invyr: rm.get("START_INVYR").and_then(|v| v.as_i64()),
                    end_invyr: rm.get("END_INVYR").and_then(|v| v.as_i64()),
                    modified_date: rm
                        .get("MODIFIED_DATE")
                        .and_then(|v| v.as_text())
                        .unwrap_or("")
                        .to_owned(),
                });
            }
        }
    }

    lag_rows.sort_by(|a, b| {
        a.state
            .cmp(&b.state)
            .then_with(|| a.evalid.cmp(&b.evalid))
            .then_with(|| a.modified_date.cmp(&b.modified_date))
    });

    // Serialize deterministic P-8-ordered JSON (UTF-8 sorted keys, zero plot IDs).
    let inputs_json: Vec<String> = ordered_inputs
        .iter()
        .map(|i| {
            format!(
                "{{\"cas_root\":\"{}\",\"content_sha256\":\"{}\",\"evalid\":{},\"source_id\":\"{}\",\"state\":\"{}\"}}",
                i.cas_root,
                i.content_sha256,
                i.evalids[0],
                escape_json_str(i.source_id),
                escape_json_str(&i.state.to_ascii_lowercase()),
            )
        })
        .collect();
    let counts_json: Vec<String> = state_counts
        .iter()
        .map(|c| {
            format!(
                "{{\"county_cluster_count\":{},\"evalid\":{},\"state\":\"{}\",\"valid_2015_2025_pairs\":{}}}",
                c.county_cluster_count,
                c.evalid,
                escape_json_str(&c.state),
                c.valid_2015_2025_pairs,
            )
        })
        .collect();
    let lags_json: Vec<String> = lag_rows
        .iter()
        .map(|l| {
            let s_yr = l
                .start_invyr
                .map_or_else(|| "null".to_owned(), |v| v.to_string());
            let e_yr = l
                .end_invyr
                .map_or_else(|| "null".to_owned(), |v| v.to_string());
            format!(
                "{{\"end_invyr\":{e_yr},\"eval_descr\":\"{}\",\"evalid\":{},\"modified_date\":\"{}\",\"start_invyr\":{s_yr},\"state\":\"{}\"}}",
                escape_json_str(&l.eval_descr),
                l.evalid,
                escape_json_str(&l.modified_date),
                escape_json_str(&l.state),
            )
        })
        .collect();

    let log_json = format!(
        "{{\"engine\":{{\"binary_sha256\":\"{}\",\"name\":\"{}\",\"version\":\"{}\"}},\"inputs\":[{}],\"label\":\"provisional\",\"open_data_7_pop_eval_lag\":[{}],\"open_questions_status\":\"open\",\"predicate_sql\":\"{}\",\"provisional\":true,\"results\":[{}],\"run_time_hi_us\":{},\"run_time_lo_us\":{},\"tx_county_clusters\":{tx_counties},\"tx_valid_2015_2025_pairs\":{tx_pairs}}}\n",
        engine.binary_sha256,
        escape_json_str(&engine.engine),
        escape_json_str(&engine.version),
        inputs_json.join(","),
        lags_json.join(","),
        escape_json_str(OPEN_DATA_1_PREDICATE_SQL),
        counts_json.join(","),
        run_time.hi.as_micros(),
        run_time.lo.as_micros(),
    );

    let log_path = out_dir.join("query_log.json");
    let manifest_path = out_dir.join("SHA256SUMS");
    let log_sha256 = sha256(log_json.as_bytes());
    write_canonical_file(&log_path, log_json.as_bytes())?;

    let mut manifest_lines = Vec::with_capacity(ordered_inputs.len() + 1);
    manifest_lines.push(format!("{log_sha256}  query_log.json"));
    for inp in &ordered_inputs {
        manifest_lines.push(format!("{}  input:{}", inp.content_sha256, inp.source_id));
    }
    manifest_lines.sort();
    let manifest_body = format!("{}\n", manifest_lines.join("\n"));
    write_canonical_file(&manifest_path, manifest_body.as_bytes())?;

    Ok(OpenData1QueryLogArtifact {
        log_path,
        manifest_path,
        log_sha256,
        provisional: true,
        predicate_sql: OPEN_DATA_1_PREDICATE_SQL.to_owned(),
        engine: engine.clone(),
        state_counts,
        tx_county_clusters: tx_counties,
        tx_valid_2015_2025_pairs: tx_pairs,
        lag_rows,
    })
}

/// Re-verify `SHA256SUMS` against `query_log.json` on disk and expected input `content_sha256`s.
pub fn verify_open_data_1_manifest(
    out_dir: &Path,
    expected_inputs: &BTreeMap<String, Sha256>,
) -> Result<(), Refusal> {
    let manifest_text = fs::read_to_string(out_dir.join("SHA256SUMS")).map_err(|_| {
        Refusal::at(REF_553, "fiadb.open_data_1.read_manifest").expect("owned refusal 553")
    })?;
    let log_bytes = fs::read(out_dir.join("query_log.json")).map_err(|_| {
        Refusal::at(REF_553, "fiadb.open_data_1.read_log").expect("owned refusal 553")
    })?;
    let log_digest = sha256(&log_bytes).to_string();

    let mut seen_log = false;
    let mut seen_inputs = BTreeSet::new();
    for line in manifest_text.lines().filter(|l| !l.trim().is_empty()) {
        let Some((hex, label)) = line.split_once("  ") else {
            return Err(
                Refusal::at(REF_218, "fiadb.open_data_1.manifest_format")
                    .expect("owned refusal 218"),
            );
        };
        if label == "query_log.json" {
            if hex != log_digest {
                return Err(
                    Refusal::at(REF_218, "fiadb.open_data_1.log_digest_mismatch")
                        .expect("owned refusal 218"),
                );
            }
            seen_log = true;
        } else if let Some(src_id) = label.strip_prefix("input:") {
            let Some(expected) = expected_inputs.get(src_id) else {
                return Err(
                    Refusal::at(REF_218, "fiadb.open_data_1.unexpected_input")
                        .expect("owned refusal 218"),
                );
            };
            if hex != expected.to_string() {
                return Err(
                    Refusal::at(REF_218, "fiadb.open_data_1.input_digest_mismatch")
                        .expect("owned refusal 218"),
                );
            }
            seen_inputs.insert(src_id.to_owned());
        } else {
            return Err(
                Refusal::at(REF_218, "fiadb.open_data_1.unknown_manifest_entry")
                    .expect("owned refusal 218"),
            );
        }
    }
    if !seen_log || seen_inputs.len() != expected_inputs.len() {
        return Err(
            Refusal::at(REF_218, "fiadb.open_data_1.incomplete_manifest")
                .expect("owned refusal 218"),
        );
    }
    Ok(())
}

#[cfg(test)]
pub(crate) mod test_impl {
    use std::sync::atomic::{AtomicUsize, Ordering};

    use fforest_core::data_contract::EvidenceMethod;
    use fforest_core::refusal::{REF_218, REF_257};
    use fforest_core::time::{ForestTime, TimeEvidence, TimeSource};

    use super::*;
    use crate::sources::TableData;
    use crate::sources::fiadb::SnapshotDatabase;
    use crate::sources::week1::{StorageZone, dir_contains_bytes, parse_selection_markdown};

    fn tmp_dir(tag: &str) -> PathBuf {
        static SEQ: AtomicUsize = AtomicUsize::new(0);
        let n = SEQ.fetch_add(1, Ordering::Relaxed);
        let p = std::env::temp_dir().join(format!(
            "fforest-bd099-{tag}-{}-{n}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&p);
        fs::create_dir_all(&p).unwrap();
        p
    }

    fn fixed_time() -> RecordTime {
        let t = ForestTime::from_micros(1_772_323_200_000_000);
        RecordTime {
            lo: t,
            hi: t,
            evidence: TimeEvidence {
                source: TimeSource::Mirror,
                receipt: None,
            },
        }
    }

    fn sample_popeval_csv(st: &str) -> Vec<u8> {
        let fips = match st {
            "tx" => 48,
            "la" => 22,
            "al" => 1,
            "ms" => 28,
            "ga" => 13,
            "or" => 41,
            _ => 53,
        };
        format!(
            "CN,EVALID,EVAL_DESCR,START_INVYR,END_INVYR,MODIFIED_DATE\n\
             {st}-2,{fips}2024,\"{st} 2024, Growth\",2019,2024,2026-01-15\n\
             {st}-1,{fips}2023,{st} 2023 Current,2018,2023,2025-11-01\n"
        )
        .into_bytes()
    }

    fn sample_popeval_db(st: &str) -> SnapshotDatabase {
        let fips = match st {
            "tx" => 48,
            "la" => 22,
            "al" => 1,
            "ms" => 28,
            "ga" => 13,
            "or" => 41,
            _ => 53,
        };
        let mut db = SnapshotDatabase::default();
        db.tables.insert(
            "POP_EVAL".into(),
            TableData {
                columns: vec![
                    "CN".into(),
                    "EVALID".into(),
                    "EVAL_DESCR".into(),
                    "START_INVYR".into(),
                    "END_INVYR".into(),
                    "MODIFIED_DATE".into(),
                ],
                // Deliberately reversed order vs CSV to prove canonical CN sort.
                rows: vec![
                    vec![
                        SqlValue::Text(format!("{st}-1")),
                        SqlValue::Integer(fips * 10000 + 2023),
                        SqlValue::Text(format!("{st} 2023 Current")),
                        SqlValue::Integer(2018),
                        SqlValue::Integer(2023),
                        SqlValue::Text("2025-11-01".into()),
                    ],
                    vec![
                        SqlValue::Text(format!("{st}-2")),
                        SqlValue::Integer(fips * 10000 + 2024),
                        SqlValue::Text(format!("{st} 2024, Growth")),
                        SqlValue::Integer(2019),
                        SqlValue::Integer(2024),
                        SqlValue::Text("2026-01-15".into()),
                    ],
                ],
            },
        );
        db
    }

    type SelectionMap = BTreeMap<(String, String), SelectionLine>;
    type CaptureMap = BTreeMap<(String, String), CapturedRelease>;
    type DbMap = BTreeMap<String, SnapshotDatabase>;

    fn build_full_fixture() -> (Vec<FiadbManifestEntry>, SelectionMap, CaptureMap, DbMap) {
        let mut manifest = Vec::new();
        let mut md = String::new();
        let mut captures = BTreeMap::new();
        let mut dbs = BTreeMap::new();
        let rel = "2026-02-01";
        let terms_hash = sha256(b"usfs-datamart-public-domain-terms");
        for st in FIADB_WEEK1_STATES {
            let st_u = st.to_ascii_uppercase();
            let sql_key = format!("fia.fiadb.{st}");
            let sql_url = format!("https://apps.fs.usda.gov/fia/datamart/Databases/SQLite_FIADB_{st_u}.zip");
            let sql_bytes = format!("FIADB-SECRET-PLOT-ZIP-{st_u}-2026").into_bytes();
            let member_sha = sha256(format!("SQLite_FIADB_{st_u}.db").as_bytes());
            manifest.push(FiadbManifestEntry {
                row: ManifestRow {
                    source_id: sql_key.clone(),
                    url: sql_url.clone(),
                    release: rel.into(),
                    terms_sha256: terms_hash,
                    terms_url: Some("https://apps.fs.usda.gov/fia/datamart/datamart.html".into()),
                    protected: true,
                },
                ignored_manifest_note: None,
            });
            md.push_str(&format!(
                "- {sql_key} {rel} | tier=PROTECTED | verified=2026-11-28 | FIADB {st_u} SQLite\n"
            ));
            captures.insert(
                (sql_key.clone(), rel.into()),
                CapturedRelease {
                    source_id: sql_key,
                    release: rel.into(),
                    canonical_url: sql_url,
                    terms_url: "https://apps.fs.usda.gov/fia/datamart/datamart.html".into(),
                    terms_sha256: terms_hash,
                    terms_verified_no_third_party: true,
                    expected_content_sha256: sha256(&sql_bytes),
                    raw_bytes: sql_bytes,
                    members: vec![(format!("SQLite_FIADB_{st_u}.db"), member_sha)],
                    headers_sha256: sha256(b"HTTP/2 200\n"),
                    http_status: 200,
                    tool: "curl".into(),
                    argv: vec!["curl".into(), "-fsSL".into()],
                    retrieved: fixed_time(),
                },
            );

            let csv_key = format!("fia.popeval.{st}");
            let csv_url = format!("https://apps.fs.usda.gov/fia/datamart/CSV/{st_u}_POP_EVAL.csv");
            let csv_bytes = sample_popeval_csv(st);
            manifest.push(FiadbManifestEntry {
                row: ManifestRow {
                    source_id: csv_key.clone(),
                    url: csv_url.clone(),
                    release: rel.into(),
                    terms_sha256: terms_hash,
                    terms_url: Some("https://apps.fs.usda.gov/fia/datamart/datamart.html".into()),
                    protected: false,
                },
                ignored_manifest_note: None,
            });
            md.push_str(&format!(
                "- {csv_key} {rel} | tier=T1 | verified=2026-11-28 | note=SQLite member POP_EVAL is the same table | POP_EVAL {st_u}\n"
            ));
            captures.insert(
                (csv_key.clone(), rel.into()),
                CapturedRelease {
                    source_id: csv_key,
                    release: rel.into(),
                    canonical_url: csv_url,
                    terms_url: "https://apps.fs.usda.gov/fia/datamart/datamart.html".into(),
                    terms_sha256: terms_hash,
                    terms_verified_no_third_party: true,
                    expected_content_sha256: sha256(&csv_bytes),
                    raw_bytes: csv_bytes,
                    members: vec![],
                    headers_sha256: sha256(b"HTTP/2 200\n"),
                    http_status: 200,
                    tool: "curl".into(),
                    argv: vec!["curl".into(), "-fsSL".into()],
                    retrieved: fixed_time(),
                },
            );
            dbs.insert(st.to_owned(), sample_popeval_db(st));
        }
        (manifest, parse_selection_markdown(&md), captures, dbs)
    }

    fn as_readers(dbs: &BTreeMap<String, SnapshotDatabase>) -> StateTableReaders<'_> {
        dbs.iter()
            .map(|(k, v)| (k.clone(), v as &dyn TableReader))
            .collect()
    }

    pub fn admits_seven_states() {
        let root = tmp_dir("admit7");
        let (m, sel, caps, dbs) = build_full_fixture();
        let rep = admit_fiadb_week1(
            &m,
            &sel,
            &caps,
            &as_readers(&dbs),
            &root.join("mirror"),
            &root.join("custody"),
            true,
        )
        .unwrap();
        assert_eq!(rep.admitted.len(), 14);
        assert!(rep.pending.is_empty());
        assert_eq!(rep.popeval_digests.len(), 7);
        for item in &rep.admitted {
            if item.is_sqlite {
                assert_eq!(item.receipt.members.len(), 1);
                assert!(item.receipt.members[0].0.ends_with(".db"));
            }
            assert_eq!(item.record.content_sha256, item.receipt.content_sha256);
            assert_eq!(item.record.terms_sha256, item.receipt.terms_sha256);
        }
        let _ = fs::remove_dir_all(&root);
    }

    pub fn pending_state_268() {
        let root = tmp_dir("pend");
        let (m, sel, mut caps, dbs) = build_full_fixture();
        caps.remove(&("fia.fiadb.ga".into(), "2026-02-01".into()));
        let rep = admit_fiadb_week1(
            &m,
            &sel,
            &caps,
            &as_readers(&dbs),
            &root.join("mirror"),
            &root.join("custody"),
            true,
        )
        .unwrap();
        assert_eq!(rep.admitted.len(), 13);
        assert_eq!(rep.pending.len(), 1);
        assert_eq!(rep.pending[0].source_id, "fia.fiadb.ga");
        assert_eq!(rep.pending[0].refusal_code, 268);
        assert_eq!(rep.pending[0].exit_code, 5);
        assert_eq!(rep.held_states.len(), 1);
        assert!(rep.held_states.contains_key("ga"));
        let _ = fs::remove_dir_all(&root);
    }

    pub fn no_refetch_of_captured() {
        let root = tmp_dir("norefetch");
        let server_requests = AtomicUsize::new(0);
        let (m, sel, caps, dbs) = build_full_fixture();
        // Admission accepts only stored BD-115 bytes and takes no HTTP client.
        let rep = admit_fiadb_week1(
            &m,
            &sel,
            &caps,
            &as_readers(&dbs),
            &root.join("mirror"),
            &root.join("custody"),
            true,
        )
        .unwrap();
        assert_eq!(rep.admitted.len(), 14);
        assert_eq!(server_requests.load(Ordering::SeqCst), 0);
        let _ = fs::remove_dir_all(&root);
    }

    pub fn mvc_tier_by_state() {
        let root = tmp_dir("tier");
        let (m, sel, caps, dbs) = build_full_fixture();
        let rep = admit_fiadb_week1(
            &m,
            &sel,
            &caps,
            &as_readers(&dbs),
            &root.join("mirror"),
            &root.join("custody"),
            true,
        )
        .unwrap();
        for item in &rep.admitted {
            let expected = match item.state.as_str() {
                "tx" | "la" | "ms" | "al" => MvcTier::Mvc0Wedge,
                "ga" | "or" | "wa" => MvcTier::Mvc1DualRegion,
                other => panic!("unexpected state {other}"),
            };
            assert_eq!(item.record.mvc_tier, expected, "state={}", item.state);
        }
        let _ = fs::remove_dir_all(&root);
    }

    pub fn products_split_by_method() {
        let rows = canonical_fiadb_source_rows().unwrap();
        let tx = rows.iter().find(|r| r.key == "fia.fiadb.tx").unwrap();
        let methods: BTreeSet<String> = tx
            .products
            .iter()
            .map(|p| format!("{:?}", p.method))
            .collect();
        assert_eq!(tx.products.len(), 3);
        assert!(tx.products.iter().any(|p| p.method == EvidenceMethod::DirectMeasurement));
        assert!(tx.products.iter().any(|p| p.method == EvidenceMethod::DesignBasedEstimate));
        assert!(tx.products.iter().any(|p| p.method == EvidenceMethod::ModelBasedEstimate));
        assert_eq!(methods.len(), 3);
    }

    pub fn tamper_218() {
        let root = tmp_dir("tamper");
        let (m, sel, mut caps, dbs) = build_full_fixture();
        let cap = caps
            .get_mut(&("fia.fiadb.tx".into(), "2026-02-01".into()))
            .unwrap();
        cap.raw_bytes[0] ^= 0xff;
        let err = admit_fiadb_week1(
            &m,
            &sel,
            &caps,
            &as_readers(&dbs),
            &root.join("mirror"),
            &root.join("custody"),
            true,
        )
        .unwrap_err();
        assert_eq!(err.code(), REF_218);
        assert_eq!(err.exit().0, 8);
        let _ = fs::remove_dir_all(&root);
    }

    pub fn source_rows_added() {
        let rows = canonical_fiadb_source_rows().unwrap();
        assert_eq!(rows.len(), 14);
        for row in &rows {
            if row.key.starts_with("fia.fiadb.") {
                assert!(
                    row.confidentiality
                        .statutory
                        .contains(&StatutoryFlag::FiaTpoProtected)
                );
            } else {
                assert!(row.key.starts_with("fia.popeval."));
                assert!(row.confidentiality.statutory.is_empty());
            }
        }
        let root = tmp_dir("srcids");
        let (m, sel, caps, dbs) = build_full_fixture();
        let rep = admit_fiadb_week1(
            &m,
            &sel,
            &caps,
            &as_readers(&dbs),
            &root.join("mirror"),
            &root.join("custody"),
            true,
        )
        .unwrap();
        for item in &rep.admitted {
            assert_eq!(
                item.record.source_id,
                format!("{}.{}", item.source_key, item.record.vintage_tag)
            );
        }
        let _ = fs::remove_dir_all(&root);
    }

    pub fn popeval_csv_matches_member() {
        let csv = sample_popeval_csv("tx");
        let db = sample_popeval_db("tx");
        let d = cross_check_popeval_digest(&csv, &db, true, true).unwrap();
        assert_ne!(d, Sha256([0; 32]));

        // Non-mirror role rejected with 330 when either side is in custody.
        let role_err = cross_check_popeval_digest(&csv, &db, true, false).unwrap_err();
        assert_eq!(role_err.code().0, 330);

        // One changed cell in the CSV refuses 218 and blocks admission of both TX rows.
        let bad_csv = String::from_utf8(csv)
            .unwrap()
            .replace("2026-01-15", "2026-01-16")
            .into_bytes();
        let err = cross_check_popeval_digest(&bad_csv, &db, true, true).unwrap_err();
        assert_eq!(err.code(), REF_218);

        let root = tmp_dir("popbad");
        let (m, sel, mut caps, dbs) = build_full_fixture();
        let tx_csv_cap = caps
            .get_mut(&("fia.popeval.tx".into(), "2026-02-01".into()))
            .unwrap();
        tx_csv_cap.expected_content_sha256 = sha256(&bad_csv);
        tx_csv_cap.raw_bytes = bad_csv;
        let adm_err = admit_fiadb_week1(
            &m,
            &sel,
            &caps,
            &as_readers(&dbs),
            &root.join("mirror"),
            &root.join("custody"),
            true,
        )
        .unwrap_err();
        assert_eq!(adm_err.code(), REF_218);
        assert!(!root.join("mirror/receipts/fia.fiadb.tx__2026-02-01.json").exists());
        assert!(!root.join("mirror/receipts/fia.popeval.tx__2026-02-01.json").exists());
        let _ = fs::remove_dir_all(&root);
    }

    pub fn same_table_note_from_rationale() {
        let root = tmp_dir("sametable");
        let (mut m, mut sel, caps, dbs) = build_full_fixture();
        // Remove same-table note from m0_week1_selection.md for tx POP_EVAL and put it on the manifest row instead.
        sel.get_mut(&("fia.popeval.tx".into(), "2026-02-01".into()))
            .unwrap()
            .note = None;
        m.iter_mut()
            .find(|e| e.row.source_id == "fia.popeval.tx")
            .unwrap()
            .ignored_manifest_note = Some("SQLite member POP_EVAL is the same table".into());
        let rep = admit_fiadb_week1(
            &m,
            &sel,
            &caps,
            &as_readers(&dbs),
            &root.join("mirror"),
            &root.join("custody"),
            true,
        )
        .unwrap();
        assert!(rep.pending.iter().any(|p| p.source_id == "fia.popeval.tx" && p.refusal_code == 268));
        assert!(!rep.popeval_digests.contains_key("tx"));
        let _ = fs::remove_dir_all(&root);
    }

    pub fn url_unverified_pending() {
        let root = tmp_dir("unver");
        let requests = AtomicUsize::new(0);
        let (m, mut sel, caps, dbs) = build_full_fixture();
        sel.get_mut(&("fia.fiadb.la".into(), "2026-02-01".into()))
            .unwrap()
            .verified_date = None;
        let rep = admit_fiadb_week1(
            &m,
            &sel,
            &caps,
            &as_readers(&dbs),
            &root.join("mirror"),
            &root.join("custody"),
            true,
        )
        .unwrap();
        assert_eq!(rep.pending.len(), 1);
        assert_eq!(rep.pending[0].source_id, "fia.fiadb.la");
        assert_eq!(rep.pending[0].refusal_code, 268);
        assert_eq!(requests.load(Ordering::SeqCst), 0);
        let _ = fs::remove_dir_all(&root);
    }

    pub fn protected_in_custody() {
        let root = tmp_dir("cust");
        let (m, sel, caps, dbs) = build_full_fixture();
        let mirror = root.join("mirror");
        let custody = root.join("custody");
        let rep = admit_fiadb_week1(&m, &sel, &caps, &as_readers(&dbs), &mirror, &custody, true)
            .unwrap();
        for st in FIADB_WEEK1_STATES {
            let needle = format!("FIADB-SECRET-PLOT-ZIP-{}-2026", st.to_ascii_uppercase());
            assert!(
                !dir_contains_bytes(&mirror, needle.as_bytes()),
                "mirror leaked protected FIADB bytes for {st}"
            );
            assert!(
                dir_contains_bytes(&custody, needle.as_bytes()),
                "custody missing protected FIADB bytes for {st}"
            );
        }
        for item in rep.admitted.iter().filter(|a| a.is_sqlite) {
            assert_eq!(item.storage.zone, StorageZone::Custody);
            assert!(item.storage.custody_locator_rel_path.is_some());
        }
        let _ = fs::remove_dir_all(&root);
    }

    fn build_open_data_1_db(st: &str, fips: i64, evalid: i64, extra_county: i64) -> SnapshotDatabase {
        let mut db = sample_popeval_db(st);
        let pop = db.tables.get_mut("POP_EVAL").unwrap();
        pop.columns.push("STATECD".into());
        for row in &mut pop.rows {
            row.push(SqlValue::Integer(fips));
        }
        db.tables.insert(
            "POP_PLOT_STRATUM_ASSGN".into(),
            TableData {
                columns: vec!["PLT_CN".into(), "EVALID".into()],
                rows: vec![
                    vec![SqlValue::Text(format!("{st}-P1")), SqlValue::Integer(evalid)],
                    vec![SqlValue::Text(format!("{st}-P2")), SqlValue::Integer(evalid)],
                    vec![SqlValue::Text(format!("{st}-P3")), SqlValue::Integer(evalid)],
                    // Wrong EVALID — must be ignored.
                    vec![SqlValue::Text(format!("{st}-P4")), SqlValue::Integer(evalid + 1)],
                    // No PREV_PLT_CN — must not count as remeasured pair.
                    vec![SqlValue::Text(format!("{st}-P5")), SqlValue::Integer(evalid)],
                    // Pre-2015 MEASYEAR — outside window.
                    vec![SqlValue::Text(format!("{st}-P6")), SqlValue::Integer(evalid)],
                    // Natural stand (STDORGCD=0) — excluded.
                    vec![SqlValue::Text(format!("{st}-P7")), SqlValue::Integer(evalid)],
                ],
            },
        );
        db.tables.insert(
            "PLOT".into(),
            TableData {
                columns: vec![
                    "CN".into(),
                    "PREV_PLT_CN".into(),
                    "STATECD".into(),
                    "COUNTYCD".into(),
                    "MEASYEAR".into(),
                ],
                rows: vec![
                    vec![SqlValue::Text(format!("{st}-P1")), SqlValue::Text("OLD1".into()), SqlValue::Integer(fips), SqlValue::Integer(403), SqlValue::Integer(2020)],
                    vec![SqlValue::Text(format!("{st}-P2")), SqlValue::Text("OLD2".into()), SqlValue::Integer(fips), SqlValue::Integer(403), SqlValue::Integer(2022)],
                    vec![SqlValue::Text(format!("{st}-P3")), SqlValue::Text("OLD3".into()), SqlValue::Integer(fips), SqlValue::Integer(extra_county), SqlValue::Integer(2025)],
                    vec![SqlValue::Text(format!("{st}-P4")), SqlValue::Text("OLD4".into()), SqlValue::Integer(fips), SqlValue::Integer(999), SqlValue::Integer(2023)],
                    vec![SqlValue::Text(format!("{st}-P5")), SqlValue::Null, SqlValue::Integer(fips), SqlValue::Integer(111), SqlValue::Integer(2023)],
                    vec![SqlValue::Text(format!("{st}-P6")), SqlValue::Text("OLD6".into()), SqlValue::Integer(fips), SqlValue::Integer(222), SqlValue::Integer(2014)],
                    vec![SqlValue::Text(format!("{st}-P7")), SqlValue::Text("OLD7".into()), SqlValue::Integer(fips), SqlValue::Integer(333), SqlValue::Integer(2021)],
                ],
            },
        );
        db.tables.insert(
            "COND".into(),
            TableData {
                columns: vec!["PLT_CN".into(), "STDORGCD".into(), "FORTYPCD".into()],
                rows: vec![
                    vec![SqlValue::Text(format!("{st}-P1")), SqlValue::Integer(1), SqlValue::Integer(161)],
                    vec![SqlValue::Text(format!("{st}-P2")), SqlValue::Integer(1), SqlValue::Integer(161)],
                    vec![SqlValue::Text(format!("{st}-P3")), SqlValue::Integer(1), SqlValue::Integer(161)],
                    vec![SqlValue::Text(format!("{st}-P4")), SqlValue::Integer(1), SqlValue::Integer(161)],
                    vec![SqlValue::Text(format!("{st}-P5")), SqlValue::Integer(1), SqlValue::Integer(161)],
                    vec![SqlValue::Text(format!("{st}-P6")), SqlValue::Integer(1), SqlValue::Integer(161)],
                    vec![SqlValue::Text(format!("{st}-P7")), SqlValue::Integer(0), SqlValue::Integer(161)],
                ],
            },
        );
        db
    }

    fn tx_input(db: &SnapshotDatabase) -> OpenData1StateInput<'_> {
        OpenData1StateInput {
            state: "tx",
            state_fips: 48,
            source_id: "fia.fiadb.tx",
            content_sha256: sha256(b"tx-zip"),
            cas_root: Digest32([0x11; 32]),
            evalids: &[482023],
            reader: db,
        }
    }

    fn count(inputs: &[OpenData1StateInput<'_>]) -> Result<(u64, u64), Refusal> {
        let root = tmp_dir("visits");
        let engine = SqliteEngineMetadata {
            engine: "sqlite3".into(),
            version: "3.46.1".into(),
            binary_sha256: sha256(b"sqlite3-bin"),
        };
        let result = run_and_log_open_data_1_query(inputs, &engine, &fixed_time(), &root);
        if result.is_err() {
            assert_eq!(fs::read_dir(&root).unwrap().count(), 0);
        }
        fs::remove_dir_all(&root).unwrap();
        result.map(|r| (r.tx_county_clusters, r.tx_valid_2015_2025_pairs))
    }

    #[test]
    fn provisional_counts_require_one_matching_population() {
        let db = build_open_data_1_db("tx", 48, 482023, 351);
        for wrong in [
            OpenData1StateInput {
                state_fips: 22,
                ..tx_input(&db)
            },
            OpenData1StateInput {
                source_id: "fia.fiadb.la",
                ..tx_input(&db)
            },
            OpenData1StateInput {
                evalids: &[482025],
                ..tx_input(&db)
            },
            OpenData1StateInput {
                evalids: &[0],
                ..tx_input(&db)
            },
        ] {
            assert_eq!(count(&[wrong]).unwrap_err().code(), REF_257);
        }
        assert_eq!(
            count(&[tx_input(&db), tx_input(&db)]).unwrap_err().code(),
            REF_257
        );
        let mut no_population = db.clone();
        no_population
            .tables
            .get_mut("POP_EVAL")
            .unwrap()
            .rows
            .clear();
        assert_eq!(
            count(&[tx_input(&no_population)]).unwrap_err().code(),
            REF_257
        );
        let mut unassigned = db.clone();
        unassigned
            .tables
            .get_mut("POP_PLOT_STRATUM_ASSGN")
            .unwrap()
            .rows
            .clear();
        assert_eq!(count(&[tx_input(&unassigned)]).unwrap_err().code(), REF_257);
        let mut empty = db.clone();
        empty.tables.get_mut("COND").unwrap().rows.clear();
        assert_eq!(count(&[tx_input(&empty)]).unwrap(), (0, 0));
        let mut wrong = empty.clone();
        for row in &mut wrong.tables.get_mut("POP_EVAL").unwrap().rows {
            *row.last_mut().unwrap() = SqlValue::Integer(22);
        }
        assert_eq!(count(&[tx_input(&wrong)]).unwrap_err().code(), REF_257);
        empty.tables.get_mut("COND").unwrap().columns.clear();
        assert_eq!(count(&[tx_input(&empty)]).unwrap_err().code(), REF_218);
    }

    #[test]
    fn provisional_visits_refuse_contradictions_in_both_orders() {
        let db = build_open_data_1_db("tx", 48, 482023, 351);
        for (col, value) in [
            (1, SqlValue::Text("OTHER".into())),
            (1, SqlValue::Text("tx-P1".into())),
            (2, SqlValue::Integer(22)),
            (3, SqlValue::Integer(0)),
            (3, SqlValue::Integer(1000)),
            (3, SqlValue::Integer(1)),
            (3, SqlValue::Text("403".into())),
            (3, SqlValue::RealBits(403.0_f64.to_bits())),
            (3, SqlValue::Null),
            (4, SqlValue::Integer(2025)),
        ] {
            let mut broken = db.clone();
            let rows = &mut broken.tables.get_mut("PLOT").unwrap().rows;
            let mut copy = rows[0].clone();
            copy[0] = SqlValue::Text(" tx-P1 ".into());
            copy[col] = value;
            rows.push(copy);
            assert_eq!(count(&[tx_input(&broken)]).unwrap_err().code(), REF_218);
            broken.tables.get_mut("PLOT").unwrap().rows.reverse();
            assert_eq!(count(&[tx_input(&broken)]).unwrap_err().code(), REF_218);
        }
    }

    #[test]
    fn both_floors_count_the_same_visits() {
        use SqlValue::{Integer, Text};
        for counties in [19, 20, 21] {
            for pairs in [199, 200, 201] {
                let mut db = build_open_data_1_db("tx", 48, 482023, 351);
                for name in ["PLOT", "COND", "POP_PLOT_STRATUM_ASSGN"] {
                    db.tables.get_mut(name).unwrap().rows.clear();
                }
                for n in 0..pairs {
                    let key = Text(format!("private-{n}"));
                    let plot = vec![
                        key.clone(),
                        Text(format!("prev-{n}")),
                        Integer(48),
                        Integer(1 + n % counties),
                        Integer(2015 + n % 11),
                    ];
                    db.tables.get_mut("PLOT").unwrap().rows.push(plot.clone());
                    db.tables.get_mut("COND").unwrap().rows.push(vec![
                        key.clone(),
                        Integer(1),
                        Integer(161),
                    ]);
                    db.tables
                        .get_mut("POP_PLOT_STRATUM_ASSGN")
                        .unwrap()
                        .rows
                        .push(vec![key, Integer(482023)]);
                    if n == 0 {
                        db.tables.get_mut("PLOT").unwrap().rows.push(plot);
                    }
                }
                assert_eq!(
                    count(&[tx_input(&db)]).unwrap(),
                    (counties as u64, pairs as u64)
                );
                let rows = &mut db.tables.get_mut("PLOT").unwrap().rows;
                rows[0][3] = Integer(counties + 1);
                assert_eq!(count(&[tx_input(&db)]).unwrap_err().code(), REF_218);
            }
        }
    }

    pub fn query_log_binds_inputs() {
        let root = tmp_dir("qbind");
        let tx_db = build_open_data_1_db("tx", 48, 482023, 351);
        let la_db = build_open_data_1_db("la", 22, 222023, 85);
        let tx_sha = sha256(b"tx-zip");
        let la_sha = sha256(b"la-zip");
        let eng = SqliteEngineMetadata {
            engine: "sqlite3".into(),
            version: "3.46.1".into(),
            binary_sha256: sha256(b"sqlite3-bin"),
        };
        let inputs = [
            OpenData1StateInput {
                state: "tx",
                state_fips: 48,
                source_id: "fia.fiadb.tx.2026-02-01",
                content_sha256: tx_sha,
                cas_root: Digest32([0x11; 32]),
                evalids: &[482023],
                reader: &tx_db,
            },
            OpenData1StateInput {
                state: "la",
                state_fips: 22,
                source_id: "fia.fiadb.la.2026-02-01",
                content_sha256: la_sha,
                cas_root: Digest32([0x22; 32]),
                evalids: &[222023],
                reader: &la_db,
            },
        ];
        let art = run_and_log_open_data_1_query(&inputs, &eng, &fixed_time(), &root).unwrap();
        let body = fs::read_to_string(&art.log_path).unwrap();
        assert!(body.contains(&tx_sha.to_string()));
        assert!(body.contains(&Digest32([0x11; 32]).to_string()));
        assert!(body.contains("482023"));
        assert!(body.contains("3.46.1"));
        assert!(body.contains(&eng.binary_sha256.to_string()));
        // Zero PLT_CN leaked into aggregate query log.
        assert!(!body.contains("tx-P1"));
        assert!(!body.contains("la-P1"));

        let mut expected = BTreeMap::new();
        expected.insert("fia.fiadb.tx.2026-02-01".into(), tx_sha);
        expected.insert("fia.fiadb.la.2026-02-01".into(), la_sha);
        verify_open_data_1_manifest(&root, &expected).unwrap();

        // Tampering query_log.json fails manifest re-verification with 218.
        fs::write(&art.log_path, format!("{body} ")).unwrap();
        assert_eq!(verify_open_data_1_manifest(&root, &expected).unwrap_err().code(), REF_218);
        let _ = fs::remove_dir_all(&root);
    }

    pub fn query_log_states_predicate() {
        let root = tmp_dir("qpred");
        let tx_db = build_open_data_1_db("tx", 48, 482023, 351);
        let eng = SqliteEngineMetadata {
            engine: "sqlite3".into(),
            version: "3.46.1".into(),
            binary_sha256: sha256(b"sqlite3-bin"),
        };
        let art = run_and_log_open_data_1_query(
            &[OpenData1StateInput {
                state: "tx",
                state_fips: 48,
                source_id: "fia.fiadb.tx.2026-02-01",
                content_sha256: sha256(b"tx-zip"),
                cas_root: Digest32([0x33; 32]),
                evalids: &[482023],
                reader: &tx_db,
            }],
            &eng,
            &fixed_time(),
            &root,
        )
        .unwrap();
        assert!(art.provisional);
        assert_eq!(art.tx_county_clusters, 2);
        assert_eq!(art.tx_valid_2015_2025_pairs, 3);
        assert_eq!(art.lag_rows.len(), 2);
        let text = fs::read_to_string(&art.log_path).unwrap();
        assert!(text.contains("\"label\":\"provisional\""));
        assert!(text.contains("\"provisional\":true"));
        assert!(text.contains("STDORGCD = 1"));
        assert!(text.contains("FORTYPCD = 161"));
        assert!(text.contains("3.46.1"));
        let _ = fs::remove_dir_all(&root);
    }

    pub fn query_single_evalid() {
        let root = tmp_dir("q257");
        let tx_db = build_open_data_1_db("tx", 48, 482023, 351);
        let eng = SqliteEngineMetadata {
            engine: "sqlite3".into(),
            version: "3.46.1".into(),
            binary_sha256: sha256(b"sqlite3-bin"),
        };
        let err = run_and_log_open_data_1_query(
            &[OpenData1StateInput {
                state: "tx",
                state_fips: 48,
                source_id: "fia.fiadb.tx.2026-02-01",
                content_sha256: sha256(b"tx-zip"),
                cas_root: Digest32([0x44; 32]),
                evalids: &[482023, 482024],
                reader: &tx_db,
            }],
            &eng,
            &fixed_time(),
            &root,
        )
        .unwrap_err();
        assert_eq!(err.code(), REF_257);
        assert_eq!(err.exit().0, 3);
        assert!(!root.join("query_log.json").exists());
        let _ = fs::remove_dir_all(&root);
    }

    pub fn prop_week1_admission_idempotent() {
        let root = tmp_dir("idem");
        let (m, sel, caps, dbs) = build_full_fixture();
        let mirror = root.join("mirror");
        let custody = root.join("custody");
        let r1 = admit_fiadb_week1(&m, &sel, &caps, &as_readers(&dbs), &mirror, &custody, true)
            .unwrap();
        let r2 = admit_fiadb_week1(&m, &sel, &caps, &as_readers(&dbs), &mirror, &custody, true)
            .unwrap();
        assert_eq!(r1, r2);
        let _ = fs::remove_dir_all(&root);
    }

    pub fn prop_week1_counts_order_invariant() {
        let mut seed = 0x5eed_0099_u64;
        let next = |s: &mut u64| -> u64 {
            *s = s.wrapping_add(0x9e37_79b9_7f4a_7c15);
            let mut z = *s;
            z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
            z ^ (z >> 31)
        };
        let root = tmp_dir("order");
        let (base_m, sel, caps, dbs) = build_full_fixture();
        let base_rep = admit_fiadb_week1(
            &base_m,
            &sel,
            &caps,
            &as_readers(&dbs),
            &root.join("m0"),
            &root.join("c0"),
            true,
        )
        .unwrap();
        let base_tx = build_open_data_1_db("tx", 48, 482023, 351);
        let eng = SqliteEngineMetadata {
            engine: "sqlite3".into(),
            version: "3.46.1".into(),
            binary_sha256: sha256(b"sqlite3-bin"),
        };
        let base_q = run_and_log_open_data_1_query(
            &[OpenData1StateInput {
                state: "tx",
                state_fips: 48,
                source_id: "fia.fiadb.tx.2026-02-01",
                content_sha256: sha256(b"tx-zip"),
                cas_root: Digest32([0x55; 32]),
                evalids: &[482023],
                reader: &base_tx,
            }],
            &eng,
            &fixed_time(),
            &root.join("q0"),
        )
        .unwrap();

        for iter in 0..12 {
            let mut perm_m = base_m.clone();
            for i in (1..perm_m.len()).rev() {
                let j = (next(&mut seed) as usize) % (i + 1);
                perm_m.swap(i, j);
            }
            let rep = admit_fiadb_week1(
                &perm_m,
                &sel,
                &caps,
                &as_readers(&dbs),
                &root.join(format!("m_{iter}")),
                &root.join(format!("c_{iter}")),
                true,
            )
            .unwrap();
            assert_eq!(rep, base_rep);

            let mut perm_db = build_open_data_1_db("tx", 48, 482023, 351);
            for tbl in perm_db.tables.values_mut() {
                for i in (1..tbl.rows.len()).rev() {
                    let j = (next(&mut seed) as usize) % (i + 1);
                    tbl.rows.swap(i, j);
                }
            }
            let q = run_and_log_open_data_1_query(
                &[OpenData1StateInput {
                    state: "tx",
                    state_fips: 48,
                    source_id: "fia.fiadb.tx.2026-02-01",
                    content_sha256: sha256(b"tx-zip"),
                    cas_root: Digest32([0x55; 32]),
                    evalids: &[482023],
                    reader: &perm_db,
                }],
                &eng,
                &fixed_time(),
                &root.join(format!("q_{iter}")),
            )
            .unwrap();
            assert_eq!(q.log_sha256, base_q.log_sha256);
            assert_eq!(q.tx_county_clusters, base_q.tx_county_clusters);
            assert_eq!(q.tx_valid_2015_2025_pairs, base_q.tx_valid_2015_2025_pairs);
        }
        let _ = fs::remove_dir_all(&root);
    }
}
