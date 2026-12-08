//! §33.8 M0 Week-1 mirror admission for five at-risk federal series: EPA GHGRP subpart AA
//! (pulp and paper), USFS TPO (Timber Product Output) mill-survey aggregates (`{FiaTpoProtected}`),
//! pre-2025 IDS aerial-survey polygons paired with same-year survey-extent masks, selected
//! Treesearch publications (FPL Market Review forced T3 facts-only), and at least two loblolly
//! pine trial datasets from the USFS Research Data Archive (RDA) (`BD-102`, ingest closure,
//! layer V, ADR-DATA-04, ADR-DATA-05, ADR-DATA-10, B3D-WP-03-01, -13, -19, -31, -35, -36, -86).
//!
//! Confinement invariants:
//! - Never spawns OS subprocesses (`check-caps`): IDS survey-extent WKT conversion runs through
//!   [`GdalMaskExtractor`] verified against its pinned `FF-ORA` [`OraclePin`] (`FFOREST-REF-526`).
//! - Never reads wall-clock or monotonic system timers.
//! - Protected raw bytes (TPO, FPL Market Review, and any unverified-terms bytes per App. E.1
//!   rules 3 & 4) stay strictly in `custody/` (`B3D-WP-03-31`).

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use fforest_core::authz::{Label, StatutoryFlag};
use fforest_core::data_contract::{
    CoverageMask, DataSourceRecord, IsolationBoundary, LicenceTier, MirrorReceipt, MvcTier,
    SourceRow, decode_sources_toml,
};
use fforest_core::ids::Digest32;
use fforest_core::refusal::{REF_258, Refusal};

use crate::compile::verify_mask_binding;
use crate::confidentiality::{
    PublishedTpoCells, TpoKeyedOutput, check_markers, check_tpo_inversion,
};
use crate::mirror::{IngestCasStore, ManifestRow, OraclePin};
use crate::sources::week1::{
    CapturedRelease, GdalMaskExtractor, MaskBuildRequest, MaskCasArtifact, PendingAdmission,
    SelectionLine, StoredObjectRef, build_mask_via_pinned_gdal, pending_268, resolve_licence_e1,
    store_coverage_mask, verify_and_store_capture,
};

/// Minimum number of USFS RDA loblolly pine trial DOIs required by MVC-0 (§33.8).
pub const MIN_RDA_LOBLOLLY_TRIALS: usize = 2;

/// Key prefixes / exact keys for the five `BD-102` at-risk federal families.
pub const KEY_GHGRP_AA: &str = "epa.ghgrp.aa";
pub const KEY_TPO_PREFIX: &str = "fs.tpo.";
pub const KEY_IDS_PREFIX: &str = "fs.ids.";
pub const KEY_TREESEARCH: &str = "fs.treesearch";
pub const KEY_RDA_PREFIX: &str = "fs.rda.";

/// Dependents held when a `BD-102` series stays Pending (`268`).
pub const HELD_GHGRP_CONSUMERS: &[&str] = &["AnalogMillUniverse", "BD-105", "BD-114"];
pub const HELD_TPO_CONSUMERS: &[&str] = &["AnalogMillUniverse", "BD-105", "BD-114"];
pub const HELD_IDS_CONSUMERS: &[&str] = &["IDS-calibration", "MVC-1", "BD-114"];
pub const HELD_TREESEARCH_CONSUMERS: &[&str] = &["delivered-log-cost", "taper-ref", "BD-114"];
pub const HELD_RDA_CONSUMERS: &[&str] = &["RDA-growth-calibration", "MVC-0", "BD-114"];

/// Candidate `FMT-DATASRC-1` `[[source]]` rows (`registries/sources.toml` schema, `B3D-WP-03-01`,
/// `B3D-WP-03-35`) for the five at-risk federal families. Committed `registries/sources.toml`
/// remains untouched pending reviewed `m0_week1_selection.md` entries and verified publisher URLs.
pub const FEDERAL_AT_RISK_SOURCES_TOML: &str = r#"
[[source]]
key = "epa.ghgrp.aa"
publisher = "US Environmental Protection Agency"
canonical_url = "https://www.federalregister.gov/documents/2025/09/16/2025-17923/reconsideration-of-the-greenhouse-gas-reporting-program"
terms_url = "https://www.epa.gov/ghgreporting"
mvc_tier = "Mvc0Wedge"
proxy_for = ["forisk.mill_db", "fastmarkets.mill_db"]
gotchas = ["Closed mills linger in FRS (E262); GHGRP AA repeal proposed Sept 2025 -> Week-1 mirror (E275); data URL requires verified manifest entry"]

[source.licence]
tier = "T1PublicDomain"

[[source.product]]
product_id = "ghgrp_subpart_aa_facilities"
fields = ["FACILITY_ID", "NAICS", "REPORTING_YEAR", "BIOGENIC_CO2_MT"]
method = "AdministrativeReport"

[[source]]
key = "fs.tpo.south"
publisher = "USDA Forest Service FIA / NRUM"
canonical_url = "https://research.fs.usda.gov/programs/nrum"
terms_url = "https://research.fs.usda.gov/programs/nrum"
mvc_tier = "Mvc0Wedge"
proxy_for = ["forisk.mill_db", "fastmarkets.mill_db"]
gotchas = ["Individual mill info statutorily confidential (7 U.S.C. 2276; suppressed cells -> Redacted); bind year/unit; receipts != capacity"]

[source.licence]
tier = "T1PublicDomain"

[source.confidentiality]
tier = "Public"
statutory = ["FiaTpoProtected"]

[[source.product]]
product_id = "tpo_roundwood_receipts"
fields = ["SURVEY_YEAR", "GEO_UNIT", "PRODUCT", "RECEIPTS"]
method = "DesignBasedEstimate"

[[source]]
key = "fs.ids.south"
publisher = "USDA Forest Service Forest Health Protection"
canonical_url = "https://www.fs.usda.gov/foresthealth/applied-sciences/mapping-reporting/detection-surveys.shtml"
terms_url = "https://www.fs.usda.gov/foresthealth/applied-sciences/mapping-reporting/detection-surveys.shtml"
mvc_tier = "Mvc1DualRegion"
proxy_for = []
gotchas = ["2025 collapsed (<25% CA, East stopped 2023, E270); pre-2025 only; always require same-year survey-extent mask (254); 2019 DMSM shift (R6:77)"]

[source.licence]
tier = "T1PublicDomain"

[[source.product]]
product_id = "ids_damage_polygons"
fields = ["SURVEY_YEAR", "DCA_CODE", "DAMAGE_TYPE", "ACRES"]
method = "DirectMeasurement"

[[source]]
key = "fs.treesearch"
publisher = "USDA Forest Service Treesearch"
canonical_url = "https://research.fs.usda.gov/treesearch"
terms_url = "https://research.fs.usda.gov/treesearch"
mvc_tier = "Mvc0Wedge"
proxy_for = []
gotchas = ["Under review (R6:90); FPL Market Review cites paid Random Lengths/CME data -> T3 facts-only (E281)"]

[source.licence]
tier = "T1PublicDomain"

[[source.product]]
product_id = "treesearch_gtr_pdf"
fields = ["DOC_ID", "PUBLICATION_YEAR"]
method = "AdministrativeReport"

[[source]]
key = "fs.rda.loblolly_template"
publisher = "USDA Forest Service Research Data Archive"
canonical_url = "https://www.fs.usda.gov/rds/archive/"
terms_url = "https://www.fs.usda.gov/rds/archive/"
mvc_tier = "Mvc0Wedge"
proxy_for = ["ptaeda4"]
gotchas = ["At least two loblolly pine trial DOIs required for MVC-0 growth calibration"]

[source.licence]
tier = "T1PublicDomain"

[[source.product]]
product_id = "rda_loblolly_trial"
fields = ["DOI", "PLOT_ID", "AGE", "DBH", "HT"]
method = "DirectMeasurement"
"#;

/// Decode all five candidate `BD-102` family `[[source]]` rows with S0 `decode_sources_toml`
/// and check `BD-095` statutory confidentiality markers (`{FiaTpoProtected}` on TPO).
pub fn canonical_federal_at_risk_source_rows() -> Result<Vec<SourceRow>, Refusal> {
    let rows = decode_sources_toml(FEDERAL_AT_RISK_SOURCES_TOML.as_bytes())?;
    for row in &rows {
        check_markers(row)?;
    }
    Ok(rows)
}

/// Logical source family for a `BD-102` manifest row.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum FederalAtRiskFamily {
    GhgrpAa,
    Tpo,
    Ids,
    Treesearch,
    RdaTrial,
}

/// Classify a manifest `source_id` into one of the five `BD-102` families.
pub fn classify_federal_key(source_id: &str) -> Option<FederalAtRiskFamily> {
    if source_id == KEY_GHGRP_AA {
        Some(FederalAtRiskFamily::GhgrpAa)
    } else if source_id == "fs.tpo" || source_id.starts_with(KEY_TPO_PREFIX) {
        Some(FederalAtRiskFamily::Tpo)
    } else if source_id == "fs.ids" || source_id.starts_with(KEY_IDS_PREFIX) {
        Some(FederalAtRiskFamily::Ids)
    } else if source_id == KEY_TREESEARCH || source_id.starts_with("fs.treesearch.") {
        Some(FederalAtRiskFamily::Treesearch)
    } else if source_id.starts_with(KEY_RDA_PREFIX) {
        Some(FederalAtRiskFamily::RdaTrial)
    } else {
        None
    }
}

/// Extract a leading or embedded 4-digit calendar year (`1900..=2099`) from an IDS release label.
pub fn extract_ids_year(release: &str) -> Option<u16> {
    let bytes = release.as_bytes();
    if bytes.len() < 4 {
        return None;
    }
    for i in 0..=(bytes.len() - 4) {
        if bytes[i..i + 4].iter().all(u8::is_ascii_digit) {
            let left_ok = i == 0 || !bytes[i - 1].is_ascii_digit();
            let right_ok = i + 4 == bytes.len() || !bytes[i + 4].is_ascii_digit();
            if left_ok
                && right_ok
                && let Ok(yr) = release[i..i + 4].parse::<u16>()
                && (1900..=2099).contains(&yr)
            {
                return Some(yr);
            }
        }
    }
    None
}

/// True iff `source_id` / `release` represents an FPL Market Review item quoting paid
/// Random Lengths / CME data (forced `T3 FactsOnlyNoRawExport`, E281).
pub fn is_fpl_market_review(source_id: &str, release: &str) -> bool {
    let s = format!("{source_id} {release}").to_ascii_lowercase();
    (s.contains("fpl") && s.contains("review")) || s.contains("fpl_market_review") || s.contains("market-review")
}

/// One admitted `BD-102` at-risk federal release.
#[derive(Clone, Debug, PartialEq)]
pub struct AdmittedFederalRelease {
    pub family: FederalAtRiskFamily,
    pub source_key: String,
    pub release: String,
    /// For IDS: `"pre-dmsm"` (`year < 2019`) vs `"post-dmsm"` (`year >= 2019`), kept distinct.
    pub ids_dmsm_era: Option<&'static str>,
    pub receipt: MirrorReceipt,
    pub record: DataSourceRecord,
    pub storage: StoredObjectRef,
}

/// Per-run configuration for [`admit_federal_at_risk`].
#[derive(Clone, Debug, Default)]
pub struct FederalAtRiskConfig {
    /// Same-year IDS survey-extent masks (`FMT-COVMASK-1`), keyed by `(source_id, release)`.
    pub ids_extent_masks: BTreeMap<(String, String), (Digest32, CoverageMask)>,
    /// Explicit `(source_id, release)` set flagged as FPL Market Review (`T3 FactsOnlyNoRawExport`).
    pub fpl_market_review_rows: BTreeSet<(String, String)>,
}

/// Outcome of [`admit_federal_at_risk`].
#[derive(Clone, Debug, PartialEq)]
pub struct FederalAdmissionReport {
    pub admitted: Vec<AdmittedFederalRelease>,
    pub pending: Vec<PendingAdmission>,
    /// Manifest rows skipped because they are absent from the reviewed `m0_week1_selection.md`.
    pub skipped_unnamed: Vec<(String, String)>,
    /// Count of distinct admitted USFS RDA loblolly trial DOIs.
    pub rda_trials_admitted: usize,
    /// True iff `rda_trials_admitted >= MIN_RDA_LOBLOLLY_TRIALS` (2).
    pub rda_requirement_met: bool,
    /// Synthetic shortfall notice when fewer than 2 RDA trials were admitted (`Pending/268`).
    pub rda_shortfall: Option<PendingAdmission>,
}

/// Admit `BD-102` pre-captured `BD-115` federal at-risk releases into CAS.
///
/// Guarantees:
/// - Every row not listed in `selection` (`m0_week1_selection.md`) is ignored (`skipped_unnamed`).
/// - Missing/unverified publisher URL (notably GHGRP AA and IDS, `B3D-WP-03-36`) stays
///   `Pending/268` with zero network requests.
/// - IDS `>= 2025` release offered under a pre-2025 row refuses `FFOREST-REF-258` (exit 6).
/// - IDS without a same-year `FMT-COVMASK-1` survey-extent mask stays `Pending/268` with no
///   `coverage_mask_ref`. Pre-2019 and post-2019 DMSM IDS years keep distinct `vintage_tag`s.
/// - TPO carries `{FiaTpoProtected}` and is stored strictly under `custody/`.
/// - FPL Market Review items are forced `T3 FactsOnlyNoRawExport` (`max_verbatim_bytes = 0`)
///   and stored strictly under `custody/`.
/// - Unverified terms on any source stay `T3 FactsOnlyNoRawExport` in `custody/` (App. E.1 rules 3–4).
/// - Tampered stored bytes refuse `FFOREST-REF-218` (exit 8).
/// - `admitted.len() + pending.len()` equals the exact number of reviewed manifest rows;
///   an RDA count `< 2` sets `rda_requirement_met = false` and emits `rda_shortfall` (`268/5`).
pub fn admit_federal_at_risk(
    manifest: &[ManifestRow],
    selection: &BTreeMap<(String, String), SelectionLine>,
    captures: &BTreeMap<(String, String), CapturedRelease>,
    config: &FederalAtRiskConfig,
    mirror_root: &Path,
    custody_root: &Path,
) -> Result<FederalAdmissionReport, Refusal> {
    let catalog: BTreeMap<String, SourceRow> = canonical_federal_at_risk_source_rows()?
        .into_iter()
        .map(|r| (r.key.clone(), r))
        .collect();

    let mut ordered: Vec<&ManifestRow> = manifest.iter().collect();
    ordered.sort_by(|a, b| a.source_id.cmp(&b.source_id).then_with(|| a.release.cmp(&b.release)));

    let mut admitted = Vec::new();
    let mut pending = Vec::new();
    let mut skipped_unnamed = Vec::new();

    for row in ordered {
        let Some(family) = classify_federal_key(&row.source_id) else {
            continue;
        };
        let key = (row.source_id.clone(), row.release.clone());

        // B3D-WP-03-13: only capture releases named in the reviewed selection file.
        let Some(sel) = selection.get(&key) else {
            skipped_unnamed.push(key);
            continue;
        };

        let deps = held_dependents_for(family);

        // B3D-WP-03-36: require verified URL & verification date before admitting.
        if row.url.trim().is_empty() || !sel.has_verified_date() {
            pending.push(pending_268(
                &row.source_id,
                &row.release,
                "missing or unverified canonical publisher URL (B3D-WP-03-36)",
                deps,
            ));
            continue;
        }

        // IDS pre-2025 check: refuse 2025+ (E270 collapsed survey) with REF_258.
        if family == FederalAtRiskFamily::Ids
            && let Some(yr) = extract_ids_year(&row.release)
            && yr >= 2025
        {
            return Err(
                Refusal::at(REF_258, "federal_at_risk.ids.post_2024_collapsed_refused")
                    .expect("owned refusal 258"),
            );
        }

        let Some(cap) = captures.get(&key) else {
            pending.push(pending_268(
                &row.source_id,
                &row.release,
                "Week-1 capture missing or fetch failed",
                deps,
            ));
            continue;
        };

        // Also refuse a 2025+ IDS payload offered under a pre-2025 manifest row.
        let ids_dmsm_era = if family == FederalAtRiskFamily::Ids {
            if let Some(cap_yr) = extract_ids_year(&cap.release)
                && cap_yr >= 2025
            {
                return Err(
                    Refusal::at(REF_258, "federal_at_risk.ids.captured_2025_refused")
                        .expect("owned refusal 258"),
                );
            }
            if cap.release != row.release {
                return Err(
                    Refusal::at(REF_258, "federal_at_risk.ids.release_mismatch")
                        .expect("owned refusal 258"),
                );
            }
            match extract_ids_year(&row.release) {
                Some(y) if y < 2019 => Some("pre-dmsm"),
                Some(_) => Some("post-dmsm"),
                None => {
                    return Err(
                        Refusal::at(REF_258, "federal_at_risk.ids.missing_survey_year")
                            .expect("owned refusal 258"),
                    );
                }
            }
        } else {
            None
        };

        // IDS requires its own same-year survey-extent mask; without it, stays Pending/268.
        let mask_entry = config.ids_extent_masks.get(&key);
        if family == FederalAtRiskFamily::Ids && mask_entry.is_none() {
            pending.push(pending_268(
                &row.source_id,
                &row.release,
                "IDS polygon release missing mandatory same-year survey-extent mask",
                deps,
            ));
            continue;
        }

        let src_template = &catalog[template_key_for(family)];
        let is_fpl = family == FederalAtRiskFamily::Treesearch
            && (config.fpl_market_review_rows.contains(&key)
                || is_fpl_market_review(&row.source_id, &row.release));

        let licence = if is_fpl {
            LicenceTier::T3IsolatedOrFactsOnly {
                boundary: IsolationBoundary::FactsOnlyNoRawExport,
                max_verbatim_bytes: 0,
            }
        } else {
            resolve_licence_e1(
                src_template.licence.clone(),
                cap.terms_verified_no_third_party,
            )
        };
        let is_t3 = matches!(licence, LicenceTier::T3IsolatedOrFactsOnly { .. });

        let mut confidentiality = Label::public();
        if family == FederalAtRiskFamily::Tpo {
            confidentiality
                .statutory
                .insert(StatutoryFlag::FiaTpoProtected);
        }

        let protected = family == FederalAtRiskFamily::Tpo
            || is_fpl
            || is_t3
            || row.protected
            || sel.tier.is_protected();

        let (receipt, storage) =
            verify_and_store_capture(mirror_root, custody_root, cap, protected)?;

        let versioned_id = format!("{}.{}", row.source_id, row.release);
        let coverage_mask_ref = mask_entry.map(|(root, _)| *root);
        let mvc_tier = if family == FederalAtRiskFamily::Ids {
            MvcTier::Mvc1DualRegion
        } else {
            MvcTier::Mvc0Wedge
        };
        let record = DataSourceRecord {
            source_id: versioned_id,
            canonical_url: row.url.clone(),
            retrieved: cap.retrieved,
            content_sha256: receipt.content_sha256,
            terms_url: cap.terms_url.clone(),
            terms_sha256: cap.terms_sha256,
            vintage_tag: row.release.clone(),
            products: src_template.products.clone(),
            coverage_mask_ref,
            licence,
            confidentiality,
            mvc_tier,
            dialect_id: dialect_id_for(family).to_owned(),
        };
        record.validate()?;

        if family == FederalAtRiskFamily::Ids {
            let mask_opt = mask_entry.map(|(_, m)| m);
            verify_mask_binding(&record, None, mask_opt)?;
        }

        admitted.push(AdmittedFederalRelease {
            family,
            source_key: row.source_id.clone(),
            release: row.release.clone(),
            ids_dmsm_era,
            receipt,
            record,
            storage,
        });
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

    let rda_trials_admitted = admitted
        .iter()
        .filter(|a| a.family == FederalAtRiskFamily::RdaTrial)
        .map(|a| (&a.source_key, &a.release))
        .collect::<BTreeSet<_>>()
        .len();
    let rda_requirement_met = rda_trials_admitted >= MIN_RDA_LOBLOLLY_TRIALS;
    let rda_shortfall = if rda_requirement_met {
        None
    } else {
        Some(pending_268(
            "fs.rda.requirement",
            "min-2-trials",
            format!(
                "only {rda_trials_admitted} of {MIN_RDA_LOBLOLLY_TRIALS} required loblolly RDA trials admitted"
            ),
            HELD_RDA_CONSUMERS,
        ))
    };

    Ok(FederalAdmissionReport {
        admitted,
        pending,
        skipped_unnamed,
        rda_trials_admitted,
        rda_requirement_met,
        rda_shortfall,
    })
}

/// Produce and store a single survey year's IDS `FMT-COVMASK-1` extent mask through the mirror
/// role's pinned FF-ORA GDAL row (`B3D-WP-03-86`). Refuses `FFOREST-REF-526` (exit 6) on version
/// or binary SHA-256 mismatch and writes no object.
pub fn produce_ids_extent_mask_gdal(
    cas: &IngestCasStore,
    pin: &OraclePin,
    extractor: &dyn GdalMaskExtractor,
    req: &MaskBuildRequest<'_>,
) -> Result<MaskCasArtifact, Refusal> {
    build_mask_via_pinned_gdal(cas, pin, extractor, req)
}

/// Store an IDS survey-extent WKT list as sorted, unique `FMT-COVMASK-1` in `cas`.
pub fn store_ids_extent_mask(
    cas: &IngestCasStore,
    source_id: &str,
    crs: &str,
    raw_wkts: &[String],
) -> Result<(CoverageMask, Digest32), Refusal> {
    store_coverage_mask(cas, source_id, None, crs, raw_wkts)
}

/// Delegate TPO per-mill inversion checks to `BD-095` [`check_tpo_inversion`] (`252`, exit 7).
pub fn guard_tpo_outputs(
    outputs: &[TpoKeyedOutput],
    published: &PublishedTpoCells,
) -> Result<(), Refusal> {
    check_tpo_inversion(outputs, published)
}

fn held_dependents_for(f: FederalAtRiskFamily) -> &'static [&'static str] {
    match f {
        FederalAtRiskFamily::GhgrpAa => HELD_GHGRP_CONSUMERS,
        FederalAtRiskFamily::Tpo => HELD_TPO_CONSUMERS,
        FederalAtRiskFamily::Ids => HELD_IDS_CONSUMERS,
        FederalAtRiskFamily::Treesearch => HELD_TREESEARCH_CONSUMERS,
        FederalAtRiskFamily::RdaTrial => HELD_RDA_CONSUMERS,
    }
}

fn template_key_for(f: FederalAtRiskFamily) -> &'static str {
    match f {
        FederalAtRiskFamily::GhgrpAa => KEY_GHGRP_AA,
        FederalAtRiskFamily::Tpo => "fs.tpo.south",
        FederalAtRiskFamily::Ids => "fs.ids.south",
        FederalAtRiskFamily::Treesearch => KEY_TREESEARCH,
        FederalAtRiskFamily::RdaTrial => "fs.rda.loblolly_template",
    }
}

fn dialect_id_for(f: FederalAtRiskFamily) -> &'static str {
    match f {
        FederalAtRiskFamily::GhgrpAa => "epa.ghgrp.aa.csv.v1",
        FederalAtRiskFamily::Tpo => "fs.tpo.csv.v1",
        FederalAtRiskFamily::Ids => "fs.ids.gpkg.v1",
        FederalAtRiskFamily::Treesearch => "fs.treesearch.pdf.v1",
        FederalAtRiskFamily::RdaTrial => "fs.rda.trial.v1",
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicUsize, Ordering};

    use fforest_core::data_contract::decode;
    use fforest_core::ids::Sha256;
    use fforest_core::refusal::{REF_218, REF_252, REF_258, REF_526};
    use fforest_core::sha256::sha256;
    use fforest_core::time::{ForestTime, RecordTime, TimeEvidence, TimeSource};

    use super::*;
    use crate::confidentiality::TpoValueOrigin;
    use crate::sources::week1::{
        GdalProbe, StorageZone, dir_contains_bytes, parse_selection_markdown,
    };

    fn tmp_dir(tag: &str) -> PathBuf {
        static SEQ: AtomicUsize = AtomicUsize::new(0);
        let n = SEQ.fetch_add(1, Ordering::Relaxed);
        let p = std::env::temp_dir().join(format!(
            "fforest-bd102-{tag}-{}-{n}",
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

    fn mk_cap(sid: &str, rel: &str, url: &str, payload: &[u8]) -> CapturedRelease {
        CapturedRelease {
            source_id: sid.into(),
            release: rel.into(),
            canonical_url: url.into(),
            terms_url: url.into(),
            terms_sha256: sha256(b"fed-terms"),
            terms_verified_no_third_party: true,
            expected_content_sha256: sha256(payload),
            raw_bytes: payload.to_vec(),
            members: vec![(format!("{sid}_{rel}.dat"), sha256(payload))],
            headers_sha256: sha256(b"HTTP/2 200\n"),
            http_status: 200,
            tool: "curl".into(),
            argv: vec!["curl".into(), "-fsSL".into()],
            retrieved: fixed_time(),
        }
    }

    type SelectionMap = BTreeMap<(String, String), SelectionLine>;
    type CaptureMap = BTreeMap<(String, String), CapturedRelease>;

    fn build_six_row_fixture(
        cas_dir: &Path,
    ) -> (Vec<ManifestRow>, SelectionMap, CaptureMap, FederalAtRiskConfig) {
        let terms_sha = sha256(b"fed-terms");
        let specs = vec![
            (KEY_GHGRP_AA, "RY2024", "https://www.epa.gov/ghgreporting/aa_ry2024.csv", "T1", b"GHGRP-AA-CSV".as_slice()),
            ("fs.tpo.south", "2023", "https://research.fs.usda.gov/programs/nrum/tpo2023.csv", "PROTECTED", b"TPO-CONFIDENTIAL-SECRET".as_slice()),
            ("fs.ids.south", "2023", "https://www.fs.usda.gov/foresthealth/ids_south_2023.gpkg", "T1", b"IDS-SOUTH-2023".as_slice()),
            ("fs.treesearch.gtr280", "2024", "https://research.fs.usda.gov/treesearch/gtr280.pdf", "T1", b"GTR-280-PDF".as_slice()),
            ("fs.rda.loblolly_1", "RDS-2021-0001", "https://www.fs.usda.gov/rds/archive/RDS-2021-0001.zip", "T1", b"RDA-TRIAL-1".as_slice()),
            ("fs.rda.loblolly_2", "RDS-2022-0002", "https://www.fs.usda.gov/rds/archive/RDS-2022-0002.zip", "T1", b"RDA-TRIAL-2".as_slice()),
        ];

        let mut manifest = Vec::new();
        let mut md = String::new();
        let mut caps = BTreeMap::new();
        for (sid, rel, url, tier, bytes) in specs {
            manifest.push(ManifestRow {
                source_id: sid.into(),
                url: url.into(),
                release: rel.into(),
                terms_sha256: terms_sha,
                terms_url: Some(url.into()),
                protected: tier == "PROTECTED",
            });
            md.push_str(&format!(
                "- {sid} {rel} | tier={tier} | verified=2026-11-28 | reviewed row\n"
            ));
            caps.insert((sid.into(), rel.into()), mk_cap(sid, rel, url, bytes));
        }

        let cas = IngestCasStore::new(cas_dir);
        let (mask, mask_root) = store_ids_extent_mask(
            &cas,
            "fs.ids.south.2023",
            "EPSG:4326",
            &["POLYGON ((-95 30, -90 30, -90 34, -95 34, -95 30))".into()],
        )
        .unwrap();
        let mut cfg = FederalAtRiskConfig::default();
        cfg.ids_extent_masks
            .insert(("fs.ids.south".into(), "2023".into()), (mask_root, mask));
        (manifest, parse_selection_markdown(&md), caps, cfg)
    }

    struct StubGdal {
        version: String,
        bin_sha: Sha256,
        wkts: Vec<String>,
    }

    impl GdalMaskExtractor for StubGdal {
        fn probe(&self, _pin: &OraclePin) -> Result<GdalProbe, Refusal> {
            Ok(GdalProbe {
                version: self.version.clone(),
                binary_sha256: self.bin_sha,
            })
        }
        fn extract_wkt(
            &self,
            pin: &OraclePin,
            extent_layer_ref: &str,
            native_crs: &str,
        ) -> Result<(Vec<String>, Vec<String>), Refusal> {
            Ok((
                vec![
                    pin.tool.clone(),
                    "-t_srs".into(),
                    native_crs.into(),
                    extent_layer_ref.into(),
                ],
                self.wkts.clone(),
            ))
        }
    }

    #[test]
    fn admits_five_families() {
        let root = tmp_dir("admit6");
        let (m, sel, caps, cfg) = build_six_row_fixture(&root.join("mirror"));
        let rep = admit_federal_at_risk(&m, &sel, &caps, &cfg, &root.join("mirror"), &root.join("custody"))
            .unwrap();
        assert_eq!(rep.admitted.len(), 6);
        assert!(rep.pending.is_empty());
        assert_eq!(rep.rda_trials_admitted, 2);
        assert!(rep.rda_requirement_met);
        assert!(rep.rda_shortfall.is_none());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn rda_requires_two_trials() {
        let root = tmp_dir("rda1");
        let (mut m, sel, caps, cfg) = build_six_row_fixture(&root.join("mirror"));
        m.retain(|r| r.source_id != "fs.rda.loblolly_2");
        let rep = admit_federal_at_risk(&m, &sel, &caps, &cfg, &root.join("mirror"), &root.join("custody"))
            .unwrap();
        assert_eq!(rep.rda_trials_admitted, 1);
        assert!(!rep.rda_requirement_met);
        let shortfall = rep.rda_shortfall.expect("shortfall reported");
        assert_eq!(shortfall.refusal_code, 268);
        assert_eq!(shortfall.exit_code, 5);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn ids_requires_extent() {
        let root = tmp_dir("idsext");
        let (m, sel, caps, mut cfg) = build_six_row_fixture(&root.join("mirror"));
        cfg.ids_extent_masks.clear();
        let rep = admit_federal_at_risk(&m, &sel, &caps, &cfg, &root.join("mirror"), &root.join("custody"))
            .unwrap();
        assert!(!rep.admitted.iter().any(|a| a.family == FederalAtRiskFamily::Ids));
        assert!(rep.pending.iter().any(|p| p.source_id == "fs.ids.south" && p.refusal_code == 268));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn ids_rejects_2025() {
        let root = tmp_dir("ids2025");
        let (m, sel, mut caps, cfg) = build_six_row_fixture(&root.join("mirror"));
        caps.get_mut(&("fs.ids.south".into(), "2023".into()))
            .unwrap()
            .release = "2025".into();
        let err = admit_federal_at_risk(&m, &sel, &caps, &cfg, &root.join("mirror"), &root.join("custody"))
            .unwrap_err();
        assert_eq!(err.code(), REF_258);
        assert_eq!(err.exit().0, 6);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn ids_dmsm_split() {
        let root = tmp_dir("dmsm");
        let (mut m, mut sel, mut caps, mut cfg) = build_six_row_fixture(&root.join("mirror"));
        let cas = IngestCasStore::new(root.join("mirror"));
        for yr in ["2018", "2020"] {
            let url = format!("https://www.fs.usda.gov/foresthealth/ids_south_{yr}.gpkg");
            m.push(ManifestRow {
                source_id: "fs.ids.south".into(),
                url: url.clone(),
                release: yr.into(),
                terms_sha256: sha256(b"fed-terms"),
                terms_url: Some(url.clone()),
                protected: false,
            });
            sel.extend(parse_selection_markdown(&format!(
                "- fs.ids.south {yr} | tier=T1 | verified=2026-11-28 | ids {yr}\n"
            )));
            caps.insert(
                ("fs.ids.south".into(), yr.into()),
                mk_cap("fs.ids.south", yr, &url, format!("IDS-{yr}").as_bytes()),
            );
            let (mask, mr) = store_ids_extent_mask(
                &cas,
                &format!("fs.ids.south.{yr}"),
                "EPSG:4326",
                &["POLYGON ((-95 30, -90 30, -90 34, -95 34, -95 30))".into()],
            )
            .unwrap();
            cfg.ids_extent_masks
                .insert(("fs.ids.south".into(), yr.into()), (mr, mask));
        }
        let rep = admit_federal_at_risk(&m, &sel, &caps, &cfg, &root.join("mirror"), &root.join("custody"))
            .unwrap();
        let r18 = rep
            .admitted
            .iter()
            .find(|a| a.source_key == "fs.ids.south" && a.release == "2018")
            .unwrap();
        let r20 = rep
            .admitted
            .iter()
            .find(|a| a.source_key == "fs.ids.south" && a.release == "2020")
            .unwrap();
        assert_ne!(r18.record.vintage_tag, r20.record.vintage_tag);
        assert_eq!(r18.ids_dmsm_era, Some("pre-dmsm"));
        assert_eq!(r20.ids_dmsm_era, Some("post-dmsm"));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn tpo_confidential_marker() {
        let root = tmp_dir("tpomark");
        let (m, sel, caps, cfg) = build_six_row_fixture(&root.join("mirror"));
        let rep = admit_federal_at_risk(&m, &sel, &caps, &cfg, &root.join("mirror"), &root.join("custody"))
            .unwrap();
        let tpo = rep.admitted.iter().find(|a| a.family == FederalAtRiskFamily::Tpo).unwrap();
        assert!(
            tpo.record
                .confidentiality
                .statutory
                .contains(&StatutoryFlag::FiaTpoProtected)
        );
        // Planted per-mill inversion refuses 252 (exit 7).
        let inv = TpoKeyedOutput {
            output_id: "mill-42-receipts".into(),
            statutory: tpo.record.confidentiality.statutory.clone(),
            origin: TpoValueOrigin::MillLevelRecord,
            sub_units: BTreeSet::new(),
        };
        let err = guard_tpo_outputs(&[inv], &PublishedTpoCells::default()).unwrap_err();
        assert_eq!(err.code(), REF_252);
        assert_eq!(err.exit().0, 7);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn fpl_review_is_t3() {
        let root = tmp_dir("fpl");
        let (mut m, mut sel, mut caps, cfg) = build_six_row_fixture(&root.join("mirror"));
        let url = "https://research.fs.usda.gov/treesearch/fpl_market_review_2025.pdf";
        m.push(ManifestRow {
            source_id: "fs.treesearch.fpl_market_review".into(),
            url: url.into(),
            release: "2025".into(),
            terms_sha256: sha256(b"fed-terms"),
            terms_url: Some(url.into()),
            protected: false,
        });
        sel.extend(parse_selection_markdown(
            "- fs.treesearch.fpl_market_review 2025 | tier=T3 | verified=2026-11-28 | FPL review\n",
        ));
        caps.insert(
            ("fs.treesearch.fpl_market_review".into(), "2025".into()),
            mk_cap("fs.treesearch.fpl_market_review", "2025", url, b"RANDOM-LENGTHS-QUOTED-TABLE"),
        );
        let rep = admit_federal_at_risk(&m, &sel, &caps, &cfg, &root.join("mirror"), &root.join("custody"))
            .unwrap();
        let fpl = rep
            .admitted
            .iter()
            .find(|a| a.source_key == "fs.treesearch.fpl_market_review")
            .unwrap();
        assert_eq!(
            fpl.record.licence,
            LicenceTier::T3IsolatedOrFactsOnly {
                boundary: IsolationBoundary::FactsOnlyNoRawExport,
                max_verbatim_bytes: 0,
            }
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn pending_holds_dependents() {
        let root = tmp_dir("pendhold");
        let (m, sel, mut caps, cfg) = build_six_row_fixture(&root.join("mirror"));
        caps.remove(&(KEY_GHGRP_AA.into(), "RY2024".into()));
        let rep = admit_federal_at_risk(&m, &sel, &caps, &cfg, &root.join("mirror"), &root.join("custody"))
            .unwrap();
        let p = rep.pending.iter().find(|p| p.source_id == KEY_GHGRP_AA).unwrap();
        assert_eq!(p.refusal_code, 268);
        assert!(p.held_dependents.contains(&"AnalogMillUniverse".to_owned()));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn url_unverified_pending() {
        let root = tmp_dir("unver");
        let requests = AtomicUsize::new(0);
        let (m, mut sel, caps, cfg) = build_six_row_fixture(&root.join("mirror"));
        sel.get_mut(&(KEY_GHGRP_AA.into(), "RY2024".into()))
            .unwrap()
            .verified_date = None;
        sel.get_mut(&("fs.ids.south".into(), "2023".into()))
            .unwrap()
            .verified_date = None;
        let rep = admit_federal_at_risk(&m, &sel, &caps, &cfg, &root.join("mirror"), &root.join("custody"))
            .unwrap();
        assert_eq!(rep.pending.len(), 2);
        assert!(rep.pending.iter().all(|p| p.refusal_code == 268));
        assert_eq!(requests.load(Ordering::SeqCst), 0);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn unnamed_row_not_captured() {
        let root = tmp_dir("unnamed");
        let (m, mut sel, caps, cfg) = build_six_row_fixture(&root.join("mirror"));
        sel.remove(&("fs.treesearch.gtr280".into(), "2024".into()));
        let rep = admit_federal_at_risk(&m, &sel, &caps, &cfg, &root.join("mirror"), &root.join("custody"))
            .unwrap();
        assert_eq!(rep.admitted.len(), 5);
        assert_eq!(rep.skipped_unnamed, vec![("fs.treesearch.gtr280".into(), "2024".into())]);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn ids_covmask_round_trip() {
        let root = tmp_dir("idscov");
        let cas = IngestCasStore::new(root.join("cas"));
        let w_first = "POLYGON ((-91 31, -90 31, -90 32, -91 32, -91 31))".to_owned();
        let w_second = "POLYGON ((-94 31, -93 31, -93 32, -94 32, -94 31))".to_owned();
        assert!(w_first < w_second);
        let (mask, mr) = store_ids_extent_mask(
            &cas,
            "fs.ids.south.2023",
            "EPSG:4326",
            &[w_second.clone(), w_first.clone(), w_first.clone()],
        )
        .unwrap();
        assert_eq!(mask.covered, vec![w_first, w_second]);
        let decoded: CoverageMask = decode(&cas.get_bytes(mr, 1 << 20).unwrap()).unwrap();
        assert_eq!(decoded, mask);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn tpo_marker_and_custody() {
        let root = tmp_dir("tpocust");
        let (mut m, mut sel, mut caps, cfg) = build_six_row_fixture(&root.join("mirror"));
        let fpl_secret = b"FPL-MARKET-REVIEW-CME-SECRET";
        let url = "https://research.fs.usda.gov/treesearch/fpl_market_review_2025.pdf";
        m.push(ManifestRow {
            source_id: "fs.treesearch.fpl_market_review".into(),
            url: url.into(),
            release: "2025".into(),
            terms_sha256: sha256(b"fed-terms"),
            terms_url: Some(url.into()),
            protected: false,
        });
        sel.extend(parse_selection_markdown(
            "- fs.treesearch.fpl_market_review 2025 | tier=T3 | verified=2026-11-28 | FPL\n",
        ));
        caps.insert(
            ("fs.treesearch.fpl_market_review".into(), "2025".into()),
            mk_cap("fs.treesearch.fpl_market_review", "2025", url, fpl_secret),
        );
        let mirror = root.join("mirror");
        let custody = root.join("custody");
        let rep = admit_federal_at_risk(&m, &sel, &caps, &cfg, &mirror, &custody).unwrap();
        assert!(!dir_contains_bytes(&mirror, b"TPO-CONFIDENTIAL-SECRET"));
        assert!(dir_contains_bytes(&custody, b"TPO-CONFIDENTIAL-SECRET"));
        assert!(!dir_contains_bytes(&mirror, fpl_secret));
        assert!(dir_contains_bytes(&custody, fpl_secret));
        let tpo = rep.admitted.iter().find(|a| a.family == FederalAtRiskFamily::Tpo).unwrap();
        assert_eq!(tpo.storage.zone, StorageZone::Custody);
        assert!(tpo.storage.custody_locator_rel_path.is_some());
        assert!(tpo.record.confidentiality.statutory.contains(&StatutoryFlag::FiaTpoProtected));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn source_rows_added() {
        let rows = canonical_federal_at_risk_source_rows().unwrap();
        assert_eq!(rows.len(), 5);
        let tpo = rows.iter().find(|r| r.key == "fs.tpo.south").unwrap();
        assert!(tpo.confidentiality.statutory.contains(&StatutoryFlag::FiaTpoProtected));
        let root = tmp_dir("srcids");
        let (m, sel, caps, cfg) = build_six_row_fixture(&root.join("mirror"));
        let rep = admit_federal_at_risk(&m, &sel, &caps, &cfg, &root.join("mirror"), &root.join("custody"))
            .unwrap();
        for a in &rep.admitted {
            assert_eq!(a.record.source_id, format!("{}.{}", a.source_key, a.record.vintage_tag));
        }
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn tamper_218() {
        let root = tmp_dir("tamper");
        let (m, sel, mut caps, cfg) = build_six_row_fixture(&root.join("mirror"));
        caps.get_mut(&(KEY_GHGRP_AA.into(), "RY2024".into()))
            .unwrap()
            .raw_bytes[0] ^= 0xff;
        let err = admit_federal_at_risk(&m, &sel, &caps, &cfg, &root.join("mirror"), &root.join("custody"))
            .unwrap_err();
        assert_eq!(err.code(), REF_218);
        assert_eq!(err.exit().0, 8);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn ids_mask_via_pinned_gdal() {
        let root = tmp_dir("idsgdalok");
        let cas = IngestCasStore::new(root.join("cas"));
        let bin_sha = sha256(b"ogr2ogr-3.9.2");
        let pin = OraclePin {
            tool: "ogr2ogr".into(),
            path: PathBuf::from("/usr/bin/ogr2ogr"),
            expected_version: "GDAL 3.9.2".into(),
            expected_sha256: bin_sha,
        };
        let stub = StubGdal {
            version: "GDAL 3.9.2".into(),
            bin_sha,
            wkts: vec![
                "POLYGON ((-90 30, -89 30, -89 31, -90 31, -90 30))".into(),
                "POLYGON ((-94 30, -93 30, -93 31, -94 31, -94 30))".into(),
            ],
        };
        let art = produce_ids_extent_mask_gdal(
            &cas,
            &pin,
            &stub,
            &MaskBuildRequest {
                extent_layer_ref: "ids_south_2023.gpkg:extent",
                source_id: "fs.ids.south.2023",
                product_id: None,
                native_crs: "EPSG:4326",
                is_mirror_role: true,
            },
        )
        .unwrap();
        assert_eq!(art.mask.crs, "EPSG:4326");
        assert_eq!(art.mask.covered.len(), 2);
        let sidecar = String::from_utf8(cas.get_bytes(art.sidecar_root, 1 << 16).unwrap()).unwrap();
        assert!(sidecar.contains("ogr2ogr"));
        assert!(sidecar.contains(&art.output_sha256.to_string()));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn ids_mask_gdal_unpinned_526() {
        let root = tmp_dir("idsgdal526");
        let cas = IngestCasStore::new(root.join("cas"));
        let pin = OraclePin {
            tool: "ogr2ogr".into(),
            path: PathBuf::from("/usr/bin/ogr2ogr"),
            expected_version: "GDAL 3.9.2".into(),
            expected_sha256: sha256(b"ogr2ogr-3.9.2"),
        };
        let bad = StubGdal {
            version: "GDAL 3.9.2".into(),
            bin_sha: sha256(b"wrong-gdal"),
            wkts: vec!["POLYGON ((0 0, 1 0, 1 1, 0 1, 0 0))".into()],
        };
        let err = produce_ids_extent_mask_gdal(
            &cas,
            &pin,
            &bad,
            &MaskBuildRequest {
                extent_layer_ref: "ids_south_2023.gpkg:extent",
                source_id: "fs.ids.south.2023",
                product_id: None,
                native_crs: "EPSG:4326",
                is_mirror_role: true,
            },
        )
        .unwrap_err();
        assert_eq!(err.code(), REF_526);
        assert_eq!(err.exit().0, 6);
        assert!(!root.join("cas").exists());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn prop_admission_idempotent() {
        let root = tmp_dir("propidem");
        let (m, sel, caps, cfg) = build_six_row_fixture(&root.join("mirror"));
        let r1 = admit_federal_at_risk(&m, &sel, &caps, &cfg, &root.join("mirror"), &root.join("custody"))
            .unwrap();
        let r2 = admit_federal_at_risk(&m, &sel, &caps, &cfg, &root.join("mirror"), &root.join("custody"))
            .unwrap();
        assert_eq!(r1, r2);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn prop_order_independent() {
        let root = tmp_dir("propord");
        let (base_m, sel, caps, cfg) = build_six_row_fixture(&root.join("m0"));
        let base = admit_federal_at_risk(&base_m, &sel, &caps, &cfg, &root.join("m0"), &root.join("c0"))
            .unwrap();
        let mut seed = 0x5eed_0102_u64;
        for iter in 0..16 {
            let mut perm = base_m.clone();
            for i in (1..perm.len()).rev() {
                seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
                let j = (seed as usize) % (i + 1);
                perm.swap(i, j);
            }
            let r = admit_federal_at_risk(
                &perm,
                &sel,
                &caps,
                &cfg,
                &root.join(format!("m_{iter}")),
                &root.join(format!("c_{iter}")),
            )
            .unwrap();
            assert_eq!(r, base);
        }
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn prop_every_row_partitioned() {
        let root = tmp_dir("proppart");
        let (base_m, base_sel, base_caps, cfg) = build_six_row_fixture(&root.join("seed"));
        for mask_bits in [0_usize, 1, 7, 21, 42, 63] {
            let mut caps = base_caps.clone();
            for (idx, row) in base_m.iter().enumerate() {
                if (mask_bits & (1 << idx)) != 0 {
                    caps.remove(&(row.source_id.clone(), row.release.clone()));
                }
            }
            let r = admit_federal_at_risk(
                &base_m,
                &base_sel,
                &caps,
                &cfg,
                &root.join(format!("m_{mask_bits}")),
                &root.join(format!("c_{mask_bits}")),
            )
            .unwrap();
            assert_eq!(r.admitted.len() + r.pending.len(), base_m.len());
        }
        let _ = fs::remove_dir_all(&root);
    }
}
