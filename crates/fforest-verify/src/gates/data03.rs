//! §33.10 `GATE-DATA-03` M1 MVC-0 corpus gate evaluator, oracle-lane `Landbase` check,
//! `require_certifiable` certification-hold contract, `FMT-COVMASK-1` binding check, run-slot
//! registration guard (`B3D-WP-00F-2`, `-00F-a`), and M1 unarmed `KILL-DATA-03` `KillAssessment`
//! builder (`BD-111`, layer T under `t-layer`, `B3D-WP-03-19`, `-47`, `-50`, `-51`,
//! `B3D-WP-04-44`, `B3D-WP-10-07`).
//!
//! Pending upstream wiring disclosed explicitly:
//! - `crates/fforest-landbase/src/manifest.rs` (`BD-130`, `B3D-WP-04-44`) does not exist yet in
//!   the repository. This module defines the exact frozen [`Producer`] enum, [`LandbaseManifest`]
//!   slice, and [`require_certifiable`] check returning `FFOREST-REF-259` (exit 8) naming the
//!   `LandbaseId` and `"Transferred oracle-lane Landbase"` for [`Producer::ExternalOracle`], and
//!   `Ok(())` for [`Producer::FforestGeo`]. Once `BD-130` lands, swap to or delegate to
//!   `fforest_landbase::manifest::require_certifiable` without changing behaviour.
//!
//! Confinement invariants:
//! - Layer T pure evaluator: zero `fforest-ledger` dependency (`B3D-WP-08-94`), zero filesystem
//!   I/O, zero OS subprocess spawning (`INV-CX-1`), zero clocks, zero floating-point arithmetic.
//! - Never files a canonical `docs/delivery/gates/GATE-DATA-03/` or `docs/delivery/kills/KILL-DATA-03/`
//!   record while live M1 inputs (`BD-149` oracle Landbase, later `FMT-CORPUS-1` MVC-0 manifest,
//!   and `BD-189` `GATE-GROW-ORACLE-01` record) remain pending.

use std::collections::{BTreeMap, BTreeSet};

use fforest_core::assurance::{ClaimType, FMT_GATEREC_DOMAIN, GateDef, Verdict};
use fforest_core::canonical::{self, Canonical, Value, obj};
use fforest_core::cas;
use fforest_core::data_contract::{
    CoverageMask, DataSourceRecord, LicenceTier, MvcTier, QuarantineReport, TombstoneLine,
    ValidationCorpusManifest, verify_tombstone_journal,
};
use fforest_core::evidence_outcome::{EvidenceOutcome, KILL_ASSESSMENT_DOMAIN, KillAssessment};
use fforest_core::ids::{Digest32, GateRecordId, KillId, LandbaseId, Sha256};
use fforest_core::refusal::{
    REF_218, REF_240, REF_251, REF_254, REF_257, REF_259, REF_261, REF_266, REF_267, REF_271,
    REF_553, Refusal,
};
use fforest_core::time::CivilDate;
use fforest_core::units::EvidenceClass;

pub use super::data01::{RegisterOutcome, register_run_slot_in_memory};

/// Canonical gate identifier in `registries/gates.toml`.
pub const GATE_DATA_03_ID: &str = "GATE-DATA-03";
/// Registered kill assessed as unarmed at M1 (`B3D-WP-10-07`).
pub const KILL_DATA_03_ID: &str = "KILL-DATA-03";
/// Default M1 run-slot scope string proposed under `B3D-LEAD-09 (3)`.
pub const M1_DEFAULT_SCOPE: &str = "GATE-DATA-03 M1 mvc0 admission";
/// Verbatim §33.10 fallback text recorded on Fail (and certification hold text).
pub const TRIAL_REPLAY_FALLBACK_TEXT: &str =
    "Use Landbase for trial replay; certification remains held (259).";
/// Required phrase naming a `Transferred` oracle-lane Landbase (`B3D-WP-04-44`).
pub const TRANSFERRED_ORACLE_LABEL: &str = "Transferred oracle-lane Landbase";

/// Verbatim MVC-0 required source keys checked by [`evaluate_gate_data_03`] (§33.8 MVC-0 row).
pub const REQUIRED_MVC0_SOURCE_KEYS: &[&str] = &[
    "fia.fiadb.tx",
    "fia.fiadb.la",
    "fia.fiadb.ms",
    "fia.fiadb.al",
    "usfs.rda",
    "usfs.treemap.2023",
    "usgs.3dep.dem",
    "usfs.ecomap.2007",
    "nrcs.ssurgo.forprod",
    "landfire.2025.conus",
    "usfs.lcms.2025_11",
    "census.tiger.roads",
    "usfs.edw.roads",
    "tx.ttpt",
    "ldaf.quarterly",
    "usfs.tpo",
    "epa.frs_echo_ghgrp",
    "eia.63c",
    "census.cbp",
    "doe.bt23",
    "usfs.treesearch",
    "bls.qcew_oews",
    "eia.padd3.diesel",
    "wa.dnr.auction",
    "bc.bcts.auction",
    "bc.iam.2026",
    "ornl.daymet.v4r1",
    "prism.800m",
    "bls.wpu0811",
    "census.nrc",
    "usfs.fpa_fod",
    "usfs.ownership.2017",
    "tfs.harvest_trends",
    "tx.la.tax_tables",
    "usfs.fvs_sn.oracle",
];

/// Source key prefixes requiring a mandatory `FMT-COVMASK-1` `coverage_mask_ref` (INV-DATA-4).
pub const MANDATORY_MASK_PREFIXES: &[&str] = &[
    "usfs.ids",
    "nasa.gedi",
    "nrcs.ssurgo",
    "usda.naip",
];

fn r218(loc: &str) -> Refusal {
    Refusal::at(REF_218, loc).expect("built-in refusal 218")
}

fn r240(loc: &str) -> Refusal {
    Refusal::at(REF_240, loc).expect("built-in refusal 240")
}

fn cas_root_of(bytes: &[u8]) -> Result<Digest32, Refusal> {
    let mut b = cas::Builder::new();
    for chunk in bytes.chunks(cas::CHUNK_SIZE) {
        b.push_leaf(chunk)
            .map_err(|_| r218("gates.data03.cas_push_leaf"))?;
    }
    let plan = b.finish().map_err(|_| r218("gates.data03.cas_finish"))?;
    Ok(plan.object.root)
}

/// Returns `true` if `source_key` belongs to the banned MVC-0 lidar / CHM / 1 m DEM class
/// (ADR-DATA-07; deferred to MVC-1 at M2).
pub fn is_chm_or_lidar_key(source_key: &str) -> bool {
    let lower = source_key.to_ascii_lowercase();
    lower.contains("lidar")
        || lower.contains(".chm")
        || lower.ends_with("chm")
        || lower.contains("1m_dem")
        || lower.contains("dem_1m")
}

/// Returns `true` if `source_key` requires a mandatory `FMT-COVMASK-1` coverage mask.
pub fn requires_coverage_mask(source_key: &str) -> bool {
    MANDATORY_MASK_PREFIXES
        .iter()
        .any(|prefix| source_key == *prefix || source_key.starts_with(&format!("{prefix}.")))
}

/// Frozen `FMT-LB-1` producer contract (§13, `B3D-WP-04-44`; matches `BD-130`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Producer {
    FforestGeo { version: String },
    ExternalOracle { tool: String, version: String },
}

impl Producer {
    fn to_p8_value(&self) -> Value {
        match self {
            Self::FforestGeo { version } => obj([
                ("kind", Value::str("FforestGeo")),
                ("version", Value::str(version)),
            ]),
            Self::ExternalOracle { tool, version } => obj([
                ("kind", Value::str("ExternalOracle")),
                ("tool", Value::str(tool)),
                ("version", Value::str(version)),
            ]),
        }
    }
}

/// Source-input provenance line inside an oracle-lane Landbase manifest.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LandbaseInputRef {
    pub source_id: String,
    pub sha256: Sha256,
    pub licence: LicenceTier,
    pub vintage: String,
}

/// Per-area evidence-class summary on a Landbase manifest (INV-LB-8).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LandbaseAreaClass {
    pub area_id: String,
    pub evidence_class: EvidenceClass,
}

/// Contract slice of `LandbaseManifest` consumed by `GATE-DATA-03` until `BD-130` lands.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LandbaseManifest {
    pub id: LandbaseId,
    pub root_verified: bool,
    pub promoted_with_receipt: bool,
    pub producer: Producer,
    pub evidence_class: EvidenceClass,
    pub areas: Vec<LandbaseAreaClass>,
    pub inputs: Vec<LandbaseInputRef>,
}

/// Pure `B3D-WP-04-44` certification guard matching `fforest_landbase::manifest::require_certifiable`.
///
/// Looks strictly at `m.producer`:
/// - `Producer::ExternalOracle { .. }` refuses `FFOREST-REF-259` (exit 8) naming `m.id` in
///   `where_` and referencing `Transferred` oracle-lane Landbase in `what`.
/// - `Producer::FforestGeo { .. }` returns `Ok(())`.
pub fn require_certifiable(m: &LandbaseManifest) -> Result<(), Refusal> {
    match &m.producer {
        Producer::ExternalOracle { .. } => {
            let loc = format!("landbase.require_certifiable.{}", m.id.0);
            Err(Refusal::at(REF_259, loc).expect("built-in refusal 259 with hex landbase id"))
        }
        Producer::FforestGeo { .. } => Ok(()),
    }
}

/// Recorded certification-hold evidence attached to a `GATE-DATA-03` evaluation (`B3D-WP-04-44`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CertificationHold {
    pub landbase_id: LandbaseId,
    pub code: u16,
    pub exit: u8,
    pub locator: String,
    pub detail: String,
    pub refusal: Refusal,
}

impl CertificationHold {
    fn to_p8_value(&self) -> Value {
        obj([
            ("code", Value::Int(i128::from(self.code))),
            ("detail", Value::str(&self.detail)),
            ("exit", Value::Int(i128::from(self.exit))),
            ("landbase_id", self.landbase_id.0.to_value()),
            ("locator", Value::str(&self.locator)),
        ])
    }
}

/// Pinned external oracle recipe tool/version and decision-log receipt (`BD-131` / `BD-149`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LandbaseLegInput {
    pub manifest: LandbaseManifest,
    pub pinned_tool: String,
    pub pinned_version: String,
    /// First witnessed date of the decision-log entry recording the oracle Landbase.
    pub decision_log_date: CivilDate,
    /// End of Month 3 deadline (`B3D-WP-03-50`, lead ruling E5).
    pub month3_deadline: CivilDate,
    /// True iff an unresolved `FFOREST-REF-553` preprocessor conversion failure remains open.
    pub outstanding_553: bool,
    /// Optional fallback note if `KILL-DATA-01` fired (e.g. pooled Gulf South `Transferred`).
    pub fallback_provenance_note: Option<String>,
}

/// EVALID and vintage isolation audit observations from `fforest data corpus audit --check-evalid`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EvalidVintageAudit {
    /// Refusal codes encountered on FIADB EVALID checks (e.g. `257` missing/mixed EVALID).
    pub evalid_refusal_codes: Vec<u16>,
    /// Refusal codes encountered on vintage pin checks (e.g. `258` missing pin).
    pub vintage_refusal_codes: Vec<u16>,
    /// Conflicting revisions logged separately under `270` while preserving original score.
    pub logged_revisions_270: u64,
    /// Refusal codes for mixed NSVB/CRM volume editions (`113`).
    pub edition_mix_codes: Vec<u16>,
    /// Number of FIADB queries audited, each pinning exactly one EVALID.
    pub pinned_evalid_queries: u64,
}

impl EvalidVintageAudit {
    pub fn is_clean(&self) -> bool {
        self.pinned_evalid_queries > 0
            && self.evalid_refusal_codes.is_empty()
            && self.vintage_refusal_codes.is_empty()
            && self.edition_mix_codes.is_empty()
    }
}

/// Known-answer test summary for `mill_universe_2county` (§33.8 step 6).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MillKatEvidence {
    pub verified_millu_root: Digest32,
    pub closed_mill_dropped: bool,
    /// Exact integer allocation in thousand tonnes/yr before perturbation (`[500, 500, 600]`).
    pub pre_perturbation_kt: Vec<u64>,
    pub suppressed_county_passed: bool,
    pub state_cap_breach_code: u16,
    pub removed_nonzero_row_code: u16,
    pub aliases_promoted: u64,
    pub planted_real_name_code: u16,
}

impl MillKatEvidence {
    pub fn is_passing(&self) -> bool {
        self.closed_mill_dropped
            && self.pre_perturbation_kt == [500, 500, 600]
            && self.suppressed_county_passed
            && self.state_cap_breach_code == REF_271.0
            && self.removed_nonzero_row_code == REF_271.0
            && self.aliases_promoted == 3
            && self.planted_real_name_code == REF_266.0
    }
}

/// Content and terms hash verification summary (`fforest data verify --corpus <id>`).
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct VerifyHashesSummary {
    pub verified_members: u64,
    pub mismatch_218_count: u64,
    pub missing_267_count: u64,
}

impl VerifyHashesSummary {
    pub const fn is_clean(&self) -> bool {
        self.verified_members > 0 && self.mismatch_218_count == 0 && self.missing_267_count == 0
    }
}

/// Independent reference to §14 `GATE-GROW-ORACLE-01` record (`BD-156` / `BD-189`).
/// `GATE-DATA-03` references it without re-running or re-judging growth parity (ADR-DATA-08).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FvsParityReference {
    pub gate_record_id: GateRecordId,
    pub verdict: Verdict,
}

/// Per-source summed quarantine counts emitted in `GATE-DATA-03` measurements.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct SourceQuarantineTotals {
    pub rows_read: u64,
    pub rows_emitted: u64,
    pub rows_redacted: u64,
    pub rows_not_observable: u64,
    pub rows_dropped: u64,
}

/// Per-mask verified `FMT-COVMASK-1` measurement (`B3D-WP-03-19`, `-51`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MaskMeasurement {
    pub source_id: String,
    pub root: Digest32,
    pub product_id: Option<String>,
    pub crs: String,
    pub polygon_count: u64,
}

/// Complete input bundle for evaluating `GATE-DATA-03` at M1.
#[derive(Clone, Debug)]
pub struct GateData03Input {
    pub landbase: LandbaseLegInput,
    /// Canonical P-8 bytes of the later promoted `FMT-CORPUS-1` MVC-0 manifest (`B3D-WP-03-47`).
    pub corpus_manifest_p8: Vec<u8>,
    /// True iff promoted under `fforest-mirror` via `fforest data exchange promote FMT-CORPUS-1`.
    pub corpus_promoted_by_mirror: bool,
    /// Optional list of required source keys; defaults to [`REQUIRED_MVC0_SOURCE_KEYS`].
    pub required_source_keys: Vec<String>,
    /// Optional minimum USFS RDA trial count (`>= 2` per §33.8).
    pub rda_trial_count: u64,
    /// Quarantine reports across all corpus tables.
    pub quarantine_reports: Vec<QuarantineReport>,
    /// Raw canonical P-8 `FMT-COVMASK-1` JSON payloads keyed by their `FMT-CAS-1` root.
    pub coverage_masks: BTreeMap<Digest32, Vec<u8>>,
    /// Any observed zero-coercion violations (`254`).
    pub zero_coercion_254_count: u64,
    pub evalid_vintage: EvalidVintageAudit,
    pub mill_kat: MillKatEvidence,
    pub verify_hashes: VerifyHashesSummary,
    /// Independent `GATE-GROW-ORACLE-01` reference (`None` fails the reference leg).
    pub fvs_parity_ref: Option<FvsParityReference>,
    /// Command argv stored in the gate record's `command` field (never in `GateDef`).
    pub command: Vec<String>,
}

/// Complete deterministic output of evaluating `GATE-DATA-03`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GateData03Evaluation {
    pub verdict: Verdict,
    pub landbase_id: LandbaseId,
    pub corpus_root: Digest32,
    pub landbase_timely: bool,
    pub decision_log_date: CivilDate,
    pub month3_deadline: CivilDate,
    pub landbase_leg_ok: bool,
    pub mvc0_leg_ok: bool,
    pub fvs_ref_ok: bool,
    pub missing_required_sources: Vec<String>,
    pub t4_source_count: u64,
    pub chm_lidar_source_count: u64,
    pub quarantine_totals_by_source: BTreeMap<String, SourceQuarantineTotals>,
    pub grand_rows_read: u64,
    pub grand_rows_emitted: u64,
    pub grand_rows_redacted: u64,
    pub grand_rows_not_observable: u64,
    pub grand_rows_dropped: u64,
    pub mask_measurements: Vec<MaskMeasurement>,
    pub certification_hold: Option<CertificationHold>,
    pub dispositions: Vec<String>,
    pub refusal_codes: Vec<u16>,
    pub failures: Vec<String>,
    pub command: Vec<String>,
    pub measurements_p8: Vec<u8>,
    pub measurements_digest: Digest32,
}

fn check_manifest_sources(
    manifest: &ValidationCorpusManifest,
    required_keys: &[String],
    rda_trial_count: u64,
    missing_out: &mut Vec<String>,
    failures: &mut Vec<String>,
    codes: &mut BTreeSet<u16>,
) -> (u64, u64) {
    let mut present: BTreeSet<String> = BTreeSet::new();
    let mut t4_count = 0u64;
    let mut chm_count = 0u64;
    for src in &manifest.sources {
        let key = src.unversioned_key().to_owned();
        if matches!(src.licence, LicenceTier::T4Banned { .. }) {
            t4_count += 1;
            codes.insert(REF_251.0);
            failures.push(format!("mvc0: T4 source prohibited: {}", src.source_id));
        }
        if is_chm_or_lidar_key(&key) || is_chm_or_lidar_key(&src.source_id) {
            chm_count += 1;
            codes.insert(REF_218.0);
            failures.push(format!("mvc0: CHM/lidar prohibited: {}", src.source_id));
        }
        present.insert(key);
    }
    for req in required_keys {
        if !present.contains(req) {
            missing_out.push(req.clone());
            failures.push(format!("mvc0: missing required source {req}"));
        }
    }
    if rda_trial_count < 2 {
        failures.push(format!(
            "mvc0: USFS RDA trials {rda_trial_count} < required 2"
        ));
    }
    (t4_count, chm_count)
}

fn verify_covmask_bytes(
    src: &DataSourceRecord,
    root: Digest32,
    raw: &[u8],
) -> Result<MaskMeasurement, String> {
    let computed = cas_root_of(raw).map_err(|_| format!("mask: cas error for {}", src.source_id))?;
    if computed != root {
        return Err(format!("mask: CAS root mismatch for {}", src.source_id));
    }
    let decoded: CoverageMask = canonical::from_bytes(raw)
        .map_err(|_| format!("mask: FMT-COVMASK-1 decode error for {}", src.source_id))?;
    decoded
        .validate()
        .map_err(|_| format!("mask: validation error for {}", src.source_id))?;
    let reencoded = canonical::to_bytes(&decoded)
        .map_err(|_| format!("mask: canonical re-encode error for {}", src.source_id))?;
    if reencoded.as_slice() != raw {
        return Err(format!("mask: non-canonical P-8 for {}", src.source_id));
    }
    if decoded.source_id != src.source_id && decoded.source_id != src.unversioned_key() {
        return Err(format!(
            "mask: source_id mismatch ({} vs {})",
            decoded.source_id, src.source_id
        ));
    }
    if src.unversioned_key() == "nrcs.ssurgo.forprod"
        && decoded.product_id.as_deref() != Some("forprod")
    {
        return Err(format!(
            "mask: SSURGO forprod missing product_id='forprod' on {}",
            src.source_id
        ));
    }
    Ok(MaskMeasurement {
        source_id: src.source_id.clone(),
        root,
        product_id: decoded.product_id,
        crs: decoded.crs,
        polygon_count: decoded.covered.len() as u64,
    })
}

/// Evaluate `GATE-DATA-03` deterministically on its Landbase, MVC-0, and FVS-reference legs.
///
/// A `synthetic == true` corpus manifest immediately refuses `FFOREST-REF-259` (exit 8) per
/// INV-DATA-4 / `G-DATA-SYNTH`. Non-canonical `FMT-CORPUS-1` bytes refuse `FFOREST-REF-218`.
pub fn evaluate_gate_data_03(input: &GateData03Input) -> Result<GateData03Evaluation, Refusal> {
    let corpus_root = cas_root_of(&input.corpus_manifest_p8)?;
    let manifest: ValidationCorpusManifest = canonical::from_bytes(&input.corpus_manifest_p8)
        .map_err(|_| r218("gates.data03.corpus.decode"))?;
    manifest.validate()?;
    let reencoded =
        canonical::to_bytes(&manifest).map_err(|_| r218("gates.data03.corpus.reencode"))?;
    if reencoded != input.corpus_manifest_p8 {
        return Err(r218("gates.data03.corpus.noncanonical"));
    }
    if manifest.synthetic {
        return Err(Refusal::at(REF_259, "gates.data03.corpus.synthetic").expect("refusal 259"));
    }

    let mut failures = Vec::new();
    let mut codes: BTreeSet<u16> = BTreeSet::new();

    // Leg 1: Oracle-lane Landbase.
    let lb_start = failures.len();
    let lb = &input.landbase.manifest;
    if !lb.root_verified {
        codes.insert(130);
        failures.push("landbase: FMT-LB-1 root verification failed (130)".to_owned());
    }
    if !lb.promoted_with_receipt {
        failures.push("landbase: missing PromoteReceipt under exchange/FMT-LB-1/".to_owned());
    }
    match &lb.producer {
        Producer::ExternalOracle { tool, version } => {
            if tool != &input.landbase.pinned_tool || version != &input.landbase.pinned_version {
                failures.push(format!(
                    "landbase: oracle tool/version mismatch ({tool}:{version} != {}:{})",
                    input.landbase.pinned_tool, input.landbase.pinned_version
                ));
            }
        }
        Producer::FforestGeo { version } => {
            failures.push(format!(
                "landbase: expected ExternalOracle producer, got FforestGeo({version})"
            ));
        }
    }
    if !matches!(lb.evidence_class, EvidenceClass::Transferred { .. }) {
        failures.push("landbase: manifest evidence_class must be Transferred (INV-LB-8)".to_owned());
    }
    if lb.areas.is_empty() {
        failures.push("landbase: area class table is empty".to_owned());
    }
    for area in &lb.areas {
        if !matches!(area.evidence_class, EvidenceClass::Transferred { .. }) {
            failures.push(format!(
                "landbase: area {} is not Transferred (INV-LB-8)",
                area.area_id
            ));
        }
    }
    for inp in &lb.inputs {
        if matches!(inp.licence, LicenceTier::T4Banned { .. }) {
            codes.insert(REF_251.0);
            failures.push(format!("landbase: T4 input prohibited: {}", inp.source_id));
        }
        if is_chm_or_lidar_key(&inp.source_id) {
            codes.insert(REF_218.0);
            failures.push(format!(
                "landbase: CHM/lidar input prohibited: {}",
                inp.source_id
            ));
        }
    }
    if input.landbase.outstanding_553 {
        codes.insert(REF_553.0);
        failures.push("landbase: unresolved FFOREST-REF-553 preprocessor failure".to_owned());
    }
    let landbase_timely = input.landbase.decision_log_date <= input.landbase.month3_deadline;
    if !landbase_timely {
        failures.push(format!(
            "landbase: decision_log_date {} exceeds month-3 deadline {}",
            input.landbase.decision_log_date, input.landbase.month3_deadline
        ));
    }
    let certification_hold = match require_certifiable(lb) {
        Err(refusal) => Some(CertificationHold {
            landbase_id: lb.id,
            code: refusal.code().0,
            exit: refusal.exit().0,
            locator: refusal.where_().as_str().to_owned(),
            detail: format!("{TRANSFERRED_ORACLE_LABEL}: {}", lb.id.0),
            refusal,
        }),
        Ok(()) => None,
    };
    let landbase_leg_ok = failures.len() == lb_start;

    // Leg 2: Later MVC-0 corpus manifest.
    let mvc_start = failures.len();
    if manifest.tier != MvcTier::Mvc0Wedge {
        codes.insert(REF_218.0);
        failures.push("mvc0: manifest tier is not Mvc0Wedge".to_owned());
    }
    if !input.corpus_promoted_by_mirror {
        failures.push("mvc0: manifest not promoted by fforest-mirror role".to_owned());
    }
    if !manifest.compiled_landbase_digests.contains(&lb.id.0) {
        failures.push(format!(
            "mvc0: compiled_landbase_digests does not bind pinned LandbaseId {}",
            lb.id.0
        ));
    }

    let req_keys: Vec<String> = if input.required_source_keys.is_empty() {
        REQUIRED_MVC0_SOURCE_KEYS
            .iter()
            .map(|s| (*s).to_owned())
            .collect()
    } else {
        input.required_source_keys.clone()
    };
    let mut missing_required_sources = Vec::new();
    let (t4_source_count, chm_lidar_source_count) = check_manifest_sources(
        &manifest,
        &req_keys,
        input.rda_trial_count,
        &mut missing_required_sources,
        &mut failures,
        &mut codes,
    );

    // Zero-drop quarantine conservation across every table (INV-DATA-8, REF-261).
    let mut quarantine_totals_by_source: BTreeMap<String, SourceQuarantineTotals> = BTreeMap::new();
    let (mut grand_read, mut grand_emit, mut grand_red, mut grand_no, mut grand_drop) =
        (0u64, 0u64, 0u64, 0u64, 0u64);
    for qr in &input.quarantine_reports {
        let sum = qr
            .rows_emitted
            .checked_add(qr.rows_redacted)
            .and_then(|s| s.checked_add(qr.rows_not_observable))
            .and_then(|s| s.checked_add(qr.rows_dropped));
        if qr.rows_dropped != 0 || sum != Some(qr.rows_read) {
            codes.insert(REF_261.0);
            failures.push(format!(
                "quarantine: conservation or drop violation on {} (dropped={}, read={})",
                qr.source_id, qr.rows_dropped, qr.rows_read
            ));
        }
        let ent = quarantine_totals_by_source
            .entry(qr.source_id.clone())
            .or_default();
        ent.rows_read = ent.rows_read.saturating_add(qr.rows_read);
        ent.rows_emitted = ent.rows_emitted.saturating_add(qr.rows_emitted);
        ent.rows_redacted = ent.rows_redacted.saturating_add(qr.rows_redacted);
        ent.rows_not_observable = ent.rows_not_observable.saturating_add(qr.rows_not_observable);
        ent.rows_dropped = ent.rows_dropped.saturating_add(qr.rows_dropped);
        grand_read = grand_read.saturating_add(qr.rows_read);
        grand_emit = grand_emit.saturating_add(qr.rows_emitted);
        grand_red = grand_red.saturating_add(qr.rows_redacted);
        grand_no = grand_no.saturating_add(qr.rows_not_observable);
        grand_drop = grand_drop.saturating_add(qr.rows_dropped);
    }

    // EVALID and vintage isolation (257, 258, 270, 113).
    if input.evalid_vintage.pinned_evalid_queries == 0 {
        codes.insert(REF_257.0);
        failures.push("evalid: zero pinned EVALID queries audited".to_owned());
    }
    for &c in &input.evalid_vintage.evalid_refusal_codes {
        codes.insert(c);
        failures.push(format!("evalid: audit refusal {c}"));
    }
    for &c in &input.evalid_vintage.vintage_refusal_codes {
        codes.insert(c);
        failures.push(format!("vintage: audit refusal {c}"));
    }
    for &c in &input.evalid_vintage.edition_mix_codes {
        codes.insert(c);
        failures.push(format!("edition: mixed volume edition refusal {c}"));
    }

    // Mill KAT (`mill_universe_2county`, 271/266).
    if !input.mill_kat.is_passing() {
        codes.insert(REF_271.0);
        failures.push("mill_kat: mill_universe_2county known-answer checks failed".to_owned());
    }
    if manifest.analog_mill_universe != Some(input.mill_kat.verified_millu_root) {
        failures.push("mill_kat: manifest analog_mill_universe does not equal KAT root".to_owned());
    }

    // Mandatory `FMT-COVMASK-1` coverage masks (`B3D-WP-03-19`).
    let mut mask_measurements = Vec::new();
    let mut sorted_sources: Vec<&DataSourceRecord> = manifest.sources.iter().collect();
    sorted_sources.sort_by(|a, b| a.source_id.cmp(&b.source_id));
    for src in sorted_sources {
        let mandatory = requires_coverage_mask(src.unversioned_key());
        match src.coverage_mask_ref {
            None if mandatory => {
                codes.insert(REF_254.0);
                failures.push(format!(
                    "mask: missing mandatory coverage_mask_ref for {}",
                    src.source_id
                ));
            }
            Some(mask_root) => {
                if let Some(raw) = input.coverage_masks.get(&mask_root) {
                    match verify_covmask_bytes(src, mask_root, raw) {
                        Ok(m) => mask_measurements.push(m),
                        Err(msg) => {
                            codes.insert(REF_218.0);
                            failures.push(msg);
                        }
                    }
                } else {
                    codes.insert(REF_267.0);
                    failures.push(format!(
                        "mask: absent FMT-COVMASK-1 object {} for {}",
                        mask_root, src.source_id
                    ));
                }
            }
            None => {}
        }
    }
    if input.zero_coercion_254_count > 0 {
        codes.insert(REF_254.0);
        failures.push(format!(
            "mask: {} zero-coercion (254) violations",
            input.zero_coercion_254_count
        ));
    }

    // Content & terms hash check (`fforest data verify`).
    if input.verify_hashes.mismatch_218_count > 0 {
        codes.insert(REF_218.0);
        failures.push(format!(
            "verify: {} content/terms hash mismatches (218)",
            input.verify_hashes.mismatch_218_count
        ));
    }
    if input.verify_hashes.missing_267_count > 0 {
        codes.insert(REF_267.0);
        failures.push(format!(
            "verify: {} absent corpus members (267)",
            input.verify_hashes.missing_267_count
        ));
    }
    if input.verify_hashes.verified_members == 0 {
        failures.push("verify: zero verified corpus members".to_owned());
    }
    let mvc0_leg_ok = failures.len() == mvc_start;

    // Leg 3: Independent §14 FVS parity reference (`GATE-GROW-ORACLE-01`).
    let fvs_ref_ok = input.fvs_parity_ref.is_some();
    if !fvs_ref_ok {
        failures.push("fvs_parity: missing GATE-GROW-ORACLE-01 GateRecordId reference".to_owned());
    }

    let verdict = if landbase_leg_ok && mvc0_leg_ok && fvs_ref_ok {
        Verdict::Pass
    } else {
        Verdict::Fail
    };

    let mut dispositions = Vec::new();
    if verdict == Verdict::Fail {
        dispositions.push(TRIAL_REPLAY_FALLBACK_TEXT.to_owned());
    }
    if let Some(hold) = &certification_hold {
        dispositions.push(format!(
            "certification_held:FFOREST-REF-259:{}",
            hold.landbase_id.0
        ));
    }
    if let Some(note) = &input.landbase.fallback_provenance_note {
        dispositions.push(note.clone());
    }

    let refusal_codes: Vec<u16> = codes.into_iter().collect();

    // Canonical P-8 measurements (`mill_kat` and `mask_coverage` recorded under Discipline claim,
    // `B3D-WP-03-51`).
    let totals_val = Value::Array(
        quarantine_totals_by_source
            .iter()
            .map(|(sid, t)| {
                obj([
                    ("rows_dropped", Value::Int(i128::from(t.rows_dropped))),
                    ("rows_emitted", Value::Int(i128::from(t.rows_emitted))),
                    (
                        "rows_not_observable",
                        Value::Int(i128::from(t.rows_not_observable)),
                    ),
                    ("rows_read", Value::Int(i128::from(t.rows_read))),
                    ("rows_redacted", Value::Int(i128::from(t.rows_redacted))),
                    ("source_id", Value::str(sid)),
                ])
            })
            .collect(),
    );
    let masks_val = Value::Array(
        mask_measurements
            .iter()
            .map(|m| {
                obj([
                    ("crs", Value::str(&m.crs)),
                    ("polygon_count", Value::Int(i128::from(m.polygon_count))),
                    ("product_id", m.product_id.to_value()),
                    ("root", m.root.to_value()),
                    ("source_id", Value::str(&m.source_id)),
                ])
            })
            .collect(),
    );
    let fvs_val = match &input.fvs_parity_ref {
        Some(r) => obj([
            ("gate_record_id", r.gate_record_id.to_value()),
            ("verdict", r.verdict.to_value()),
        ]),
        None => Value::Null,
    };
    let measurements_val = obj([
        (
            "certification_hold",
            match &certification_hold {
                Some(h) => h.to_p8_value(),
                None => Value::Null,
            },
        ),
        (
            "chm_lidar_source_count",
            Value::Int(i128::from(chm_lidar_source_count)),
        ),
        ("command", input.command.to_value()),
        ("corpus_root", corpus_root.to_value()),
        (
            "decision_log_date",
            Value::str(input.landbase.decision_log_date.to_string()),
        ),
        ("dispositions", dispositions.to_value()),
        ("fvs_parity_ref", fvs_val),
        ("gate", Value::str(GATE_DATA_03_ID)),
        ("grand_rows_dropped", Value::Int(i128::from(grand_drop))),
        ("grand_rows_emitted", Value::Int(i128::from(grand_emit))),
        (
            "grand_rows_not_observable",
            Value::Int(i128::from(grand_no)),
        ),
        ("grand_rows_read", Value::Int(i128::from(grand_read))),
        ("grand_rows_redacted", Value::Int(i128::from(grand_red))),
        ("landbase_class", lb.evidence_class.to_value()),
        ("landbase_id", lb.id.0.to_value()),
        ("landbase_producer", lb.producer.to_p8_value()),
        ("landbase_timely", Value::Bool(landbase_timely)),
        ("mask_coverage", masks_val),
        (
            "mill_kat",
            obj([
                (
                    "aliases_promoted",
                    Value::Int(i128::from(input.mill_kat.aliases_promoted)),
                ),
                ("passed", Value::Bool(input.mill_kat.is_passing())),
                (
                    "pre_perturbation_kt",
                    input.mill_kat.pre_perturbation_kt.to_value(),
                ),
                (
                    "root",
                    input.mill_kat.verified_millu_root.to_value(),
                ),
            ]),
        ),
        (
            "missing_required_sources",
            missing_required_sources.to_value(),
        ),
        (
            "month3_deadline",
            Value::str(input.landbase.month3_deadline.to_string()),
        ),
        (
            "pinned_evalid_queries",
            Value::Int(i128::from(input.evalid_vintage.pinned_evalid_queries)),
        ),
        ("quarantine_totals", totals_val),
        (
            "refusal_codes",
            Value::Array(
                refusal_codes
                    .iter()
                    .map(|&c| Value::Int(i128::from(c)))
                    .collect(),
            ),
        ),
        ("t4_source_count", Value::Int(i128::from(t4_source_count))),
        ("verdict", verdict.to_value()),
    ]);
    let measurements_p8 =
        canonical::encode(&measurements_val).map_err(|_| r218("gates.data03.measurements_p8"))?;
    let measurements_digest = Digest32::derive(FMT_GATEREC_DOMAIN, &measurements_p8);

    Ok(GateData03Evaluation {
        verdict,
        landbase_id: lb.id,
        corpus_root,
        landbase_timely,
        decision_log_date: input.landbase.decision_log_date,
        month3_deadline: input.landbase.month3_deadline,
        landbase_leg_ok,
        mvc0_leg_ok,
        fvs_ref_ok,
        missing_required_sources,
        t4_source_count,
        chm_lidar_source_count,
        quarantine_totals_by_source,
        grand_rows_read: grand_read,
        grand_rows_emitted: grand_emit,
        grand_rows_redacted: grand_red,
        grand_rows_not_observable: grand_no,
        grand_rows_dropped: grand_drop,
        mask_measurements,
        certification_hold,
        dispositions,
        refusal_codes,
        failures,
        command: input.command.clone(),
        measurements_p8,
        measurements_digest,
    })
}

/// Last CI receipt `GATE-DATA-01` summary folded into M1 unarmed `KILL-DATA-03` support
/// (`B3D-WP-10-07`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GateData01CiSummary {
    pub ci_receipt_digest: Digest32,
    pub verdict: Verdict,
    pub controls_passed: u64,
    pub controls_total: u64,
    pub admitted_t4: u64,
    pub protected_text_hits: u64,
}

impl GateData01CiSummary {
    fn to_p8_value(&self) -> Value {
        obj([
            ("admitted_t4", Value::Int(i128::from(self.admitted_t4))),
            ("ci_receipt_digest", self.ci_receipt_digest.to_value()),
            (
                "controls_passed",
                Value::Int(i128::from(self.controls_passed)),
            ),
            ("controls_total", Value::Int(i128::from(self.controls_total))),
            (
                "protected_text_hits",
                Value::Int(i128::from(self.protected_text_hits)),
            ),
            ("verdict", self.verdict.to_value()),
        ])
    }
}

/// Exported M1 unarmed `KILL-DATA-03` `KillAssessment` artifact (`B3D-WP-10-07`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct M1KillData03Assessment {
    pub assessment: KillAssessment,
    pub assessment_p8: Vec<u8>,
    pub assessment_digest: Digest32,
    pub export_relpath: String,
    pub support_p8: Vec<u8>,
    pub journal_head: Option<Digest32>,
    pub appended_since_m0: Vec<TombstoneLine>,
}

/// Build the §36.1 M1 unarmed `KILL-DATA-03` `KillAssessment` (`B3D-WP-10-07`).
///
/// - Verifies `tombstones_ndjson` with S0 [`verify_tombstone_journal`].
/// - `lines_since_m0` are lines with `line.seq > m0_freeze_seq`.
/// - `support` is the **`FMT-CAS-1` root** of the canonical P-8 evidence object holding
///   `{journal_head, last_ci_gate_data_01, lines_since_m0, m0_freeze_seq}`.
/// - `outcome` is `ConfirmedUseful` iff `lines_since_m0.is_empty()`, else `ConfirmedHarmful`.
/// - Export path is `docs/delivery/kills/KILL-DATA-03/<digest>.json`.
pub fn build_m1_kill_data_03_assessment(
    tombstones_ndjson: &[u8],
    m0_freeze_seq: u64,
    last_ci_gate_data_01: &GateData01CiSummary,
    disposition_root: Digest32,
) -> Result<M1KillData03Assessment, Refusal> {
    let lines = verify_tombstone_journal(tombstones_ndjson)?;
    let last_seq = lines.last().map_or(0, |l| l.seq);
    if m0_freeze_seq > last_seq {
        return Err(r218("gates.data03.kd03.freeze_seq_ahead_of_journal"));
    }
    let journal_head = match lines.last() {
        Some(last) => Some(TombstoneLine::chain_digest(&last.to_p8()?)),
        None => None,
    };
    let appended_since_m0: Vec<TombstoneLine> = lines
        .into_iter()
        .filter(|l| l.seq > m0_freeze_seq)
        .collect();

    let support_val = obj([
        ("journal_head", journal_head.to_value()),
        ("last_ci_gate_data_01", last_ci_gate_data_01.to_p8_value()),
        ("lines_since_m0", appended_since_m0.to_value()),
        ("m0_freeze_seq", Value::Int(i128::from(m0_freeze_seq))),
    ]);
    let support_p8 =
        canonical::encode(&support_val).map_err(|_| r218("gates.data03.kd03.support_p8"))?;
    let support = cas_root_of(&support_p8)?;

    let outcome = if appended_since_m0.is_empty() {
        EvidenceOutcome::ConfirmedUseful
    } else {
        EvidenceOutcome::ConfirmedHarmful
    };

    let assessment = KillAssessment {
        kill: KillId::new(KILL_DATA_03_ID).expect("valid KillId"),
        outcome,
        support,
        material_band: None,
        additional_evidence_cost: None,
        research_option_value: None,
        disposition: disposition_root,
        reentry: None,
    };
    let assessment_p8 =
        canonical::to_bytes(&assessment).map_err(|_| r218("gates.data03.kd03.assessment_p8"))?;
    let assessment_digest = Digest32::derive(KILL_ASSESSMENT_DOMAIN, &assessment_p8);
    let export_relpath = format!("docs/delivery/kills/{KILL_DATA_03_ID}/{assessment_digest}.json");

    Ok(M1KillData03Assessment {
        assessment,
        assessment_p8,
        assessment_digest,
        export_relpath,
        support_p8,
        journal_head,
        appended_since_m0,
    })
}

/// Validate that the seeded `GATE-DATA-03` row matches `B3D-WP-03-51` / `B3D-WP-00F-2`.
pub fn check_seeded_data03_row(row: &GateDef) -> Result<(), Refusal> {
    if row.id.as_str() != GATE_DATA_03_ID
        || row.claim != ClaimType::Discipline
        || row.owner.as_str() != "33.10"
        || !row.arms.is_empty()
        || row.alias_of.is_some()
        || row.alpha.is_some()
        || !row.operating_curve.is_empty()
    {
        return Err(r240("gates.data03.seeded_row_mismatch"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use fforest_core::assurance::parse_gates_toml;
    use fforest_core::authz::Label;
    use fforest_core::data_contract::{LicenceSet, TombstoneCause, TombstoneTarget};
    use fforest_core::ids::{AoaId, Milestone};
    use fforest_core::sha256::sha256;
    use fforest_core::time::{ForestTime, RecordTime, TimeEvidence, TimeSource};

    use super::*;

    fn record_time() -> RecordTime {
        let t = ForestTime::from_micros(1_800_000_000_000_000);
        RecordTime::new(
            t,
            t,
            TimeEvidence {
                source: TimeSource::Mirror,
                receipt: None,
            },
        )
        .expect("valid bounds")
    }

    fn make_mask(source_id: &str, product_id: Option<&str>) -> (Digest32, Vec<u8>) {
        let m = CoverageMask {
            source_id: source_id.to_owned(),
            product_id: product_id.map(str::to_owned),
            crs: "EPSG:4326".to_owned(),
            covered: vec!["POLYGON((0 0,1 0,1 1,0 1,0 0))".to_owned()],
        };
        let bytes = canonical::to_bytes(&m).expect("mask p8");
        let root = cas_root_of(&bytes).expect("mask cas root");
        (root, bytes)
    }

    fn make_source(key: &str, mask_root: Option<Digest32>) -> DataSourceRecord {
        DataSourceRecord {
            source_id: format!("{key}.2026q1"),
            canonical_url: format!("https://example.gov/{key}"),
            retrieved: record_time(),
            content_sha256: sha256(key.as_bytes()),
            terms_url: format!("https://example.gov/{key}/terms"),
            terms_sha256: sha256(format!("{key}-terms").as_bytes()),
            vintage_tag: "2026q1".to_owned(),
            products: Vec::new(),
            coverage_mask_ref: mask_root,
            licence: LicenceTier::T1PublicDomain,
            confidentiality: Label::public(),
            mvc_tier: MvcTier::Mvc0Wedge,
            dialect_id: format!("{key}.v1"),
        }
    }

    fn make_qr(source_id: &str, emit: u64, red: u64, no: u64, drop: u64) -> QuarantineReport {
        QuarantineReport {
            source_id: source_id.to_owned(),
            dialect_id: format!("{source_id}.v1"),
            vendor: "public".to_owned(),
            version: "2026q1".to_owned(),
            input_sha256: sha256(source_id.as_bytes()),
            max_bytes: 10_000_000,
            max_rows: 100_000,
            rows_read: emit + red + no + drop,
            rows_emitted: emit,
            rows_redacted: red,
            rows_not_observable: no,
            rows_dropped: drop,
            notices: Vec::new(),
            pii_tokens_detected: 0,
            cas_digest: Digest32([0x11; 32]),
            stderr_digest: None,
            transferred: false,
        }
    }

    fn passing_fixture() -> (GateData03Input, ValidationCorpusManifest) {
        let lb_id = LandbaseId(Digest32([0xAB; 32]));
        let mill_root = Digest32([0xCD; 32]);
        let (ssurgo_mask_root, ssurgo_mask_bytes) =
            make_mask("nrcs.ssurgo.forprod.2026q1", Some("forprod"));
        let mut coverage_masks = BTreeMap::new();
        coverage_masks.insert(ssurgo_mask_root, ssurgo_mask_bytes);

        let sources: Vec<DataSourceRecord> = REQUIRED_MVC0_SOURCE_KEYS
            .iter()
            .map(|&k| {
                let mref = if k == "nrcs.ssurgo.forprod" {
                    Some(ssurgo_mask_root)
                } else {
                    None
                };
                make_source(k, mref)
            })
            .collect();

        let manifest = ValidationCorpusManifest {
            corpus_id: "mvc0-2027-03-15".to_owned(),
            tier: MvcTier::Mvc0Wedge,
            synthetic: false,
            sources,
            licences: LicenceSet::empty(),
            notice_bundle_sha256: None,
            compiled_landbase_digests: vec![lb_id.0],
            analog_mill_universe: Some(mill_root),
            terrain_thresholds: None,
            pair_corpora: Vec::new(),
        };
        let corpus_manifest_p8 = canonical::to_bytes(&manifest).expect("manifest p8");

        let input = GateData03Input {
            landbase: LandbaseLegInput {
                manifest: LandbaseManifest {
                    id: lb_id,
                    root_verified: true,
                    promoted_with_receipt: true,
                    producer: Producer::ExternalOracle {
                        tool: "gdal".to_owned(),
                        version: "3.9.2".to_owned(),
                    },
                    evidence_class: EvidenceClass::Transferred {
                        aoa: AoaId(Digest32([0x0A; 32])),
                    },
                    areas: vec![
                        LandbaseAreaClass {
                            area_id: "sabine-east-01".to_owned(),
                            evidence_class: EvidenceClass::Transferred {
                                aoa: AoaId(Digest32([0x0A; 32])),
                            },
                        },
                        LandbaseAreaClass {
                            area_id: "sabine-west-02".to_owned(),
                            evidence_class: EvidenceClass::Transferred {
                                aoa: AoaId(Digest32([0x0A; 32])),
                            },
                        },
                    ],
                    inputs: vec![LandbaseInputRef {
                        source_id: "fia.fiadb.tx.2026q1".to_owned(),
                        sha256: sha256(b"tx"),
                        licence: LicenceTier::T1PublicDomain,
                        vintage: "2026q1".to_owned(),
                    }],
                },
                pinned_tool: "gdal".to_owned(),
                pinned_version: "3.9.2".to_owned(),
                decision_log_date: CivilDate::new(2027, 2, 28).unwrap(),
                month3_deadline: CivilDate::new(2027, 3, 31).unwrap(),
                outstanding_553: false,
                fallback_provenance_note: None,
            },
            corpus_manifest_p8,
            corpus_promoted_by_mirror: true,
            required_source_keys: Vec::new(),
            rda_trial_count: 2,
            quarantine_reports: vec![
                make_qr("fia.fiadb.tx.2026q1", 100, 5, 10, 0),
                make_qr("tx.ttpt.2026q1", 40, 8, 2, 0),
            ],
            coverage_masks,
            zero_coercion_254_count: 0,
            evalid_vintage: EvalidVintageAudit {
                evalid_refusal_codes: Vec::new(),
                vintage_refusal_codes: Vec::new(),
                logged_revisions_270: 1,
                edition_mix_codes: Vec::new(),
                pinned_evalid_queries: 4,
            },
            mill_kat: MillKatEvidence {
                verified_millu_root: mill_root,
                closed_mill_dropped: true,
                pre_perturbation_kt: vec![500, 500, 600],
                suppressed_county_passed: true,
                state_cap_breach_code: 271,
                removed_nonzero_row_code: 271,
                aliases_promoted: 3,
                planted_real_name_code: 266,
            },
            verify_hashes: VerifyHashesSummary {
                verified_members: REQUIRED_MVC0_SOURCE_KEYS.len() as u64,
                mismatch_218_count: 0,
                missing_267_count: 0,
            },
            fvs_parity_ref: Some(FvsParityReference {
                gate_record_id: Digest32([0xEF; 32]),
                verdict: Verdict::Pass,
            }),
            command: vec!["bash".to_owned(), "e2e/data_gate03.sh".to_owned()],
        };
        (input, manifest)
    }

    #[test]
    fn landbase_must_be_external_oracle() {
        let (mut input, _) = passing_fixture();
        assert_eq!(evaluate_gate_data_03(&input).unwrap().verdict, Verdict::Pass);

        input.landbase.manifest.producer = Producer::FforestGeo {
            version: "0.1.0".to_owned(),
        };
        let eval = evaluate_gate_data_03(&input).unwrap();
        assert_eq!(eval.verdict, Verdict::Fail);
        assert!(!eval.landbase_leg_ok);
    }

    #[test]
    fn landbase_must_be_transferred() {
        let (mut input, _) = passing_fixture();
        input.landbase.manifest.areas[1].evidence_class = EvidenceClass::Measured;
        let eval = evaluate_gate_data_03(&input).unwrap();
        assert_eq!(eval.verdict, Verdict::Fail);
        assert!(!eval.landbase_leg_ok);
    }

    #[test]
    fn outstanding_553_fails_leg() {
        let (mut input, _) = passing_fixture();
        input.landbase.outstanding_553 = true;
        let eval = evaluate_gate_data_03(&input).unwrap();
        assert_eq!(eval.verdict, Verdict::Fail);
        assert!(!eval.landbase_leg_ok);
        assert!(eval.refusal_codes.contains(&553));
    }

    #[test]
    fn late_landbase_not_timely() {
        let (mut input, _) = passing_fixture();
        // Exact last day of month 3 passes (B3D-WP-03-50).
        input.landbase.decision_log_date = input.landbase.month3_deadline;
        let on_time = evaluate_gate_data_03(&input).unwrap();
        assert!(on_time.landbase_timely);
        assert_eq!(on_time.verdict, Verdict::Pass);

        // One day late fails.
        input.landbase.decision_log_date = CivilDate::new(2027, 4, 1).unwrap();
        let late = evaluate_gate_data_03(&input).unwrap();
        assert!(!late.landbase_timely);
        assert_eq!(late.verdict, Verdict::Fail);
    }

    #[test]
    fn certification_held_via_require_certifiable() {
        let (input, _) = passing_fixture();
        let eval = evaluate_gate_data_03(&input).unwrap();
        let hold = eval.certification_hold.expect("oracle landbase holds 259");
        assert_eq!(hold.code, 259);
        assert_eq!(hold.exit, 8);
        assert_eq!(hold.refusal.code(), REF_259);
        assert!(hold.locator.contains(&input.landbase.manifest.id.0.to_string()));
        assert!(hold.detail.contains(TRANSFERRED_ORACLE_LABEL));

        let mut geo_lb = input.landbase.manifest.clone();
        geo_lb.producer = Producer::FforestGeo {
            version: "0.2.0".to_owned(),
        };
        assert!(require_certifiable(&geo_lb).is_ok());
    }

    #[test]
    fn later_manifest_binds_landbase() {
        let (mut input, mut m0_manifest) = passing_fixture();
        let m1_eval = evaluate_gate_data_03(&input).unwrap();
        assert_eq!(m1_eval.verdict, Verdict::Pass);

        m0_manifest.compiled_landbase_digests.clear();
        input.corpus_manifest_p8 = canonical::to_bytes(&m0_manifest).unwrap();
        let m0_eval = evaluate_gate_data_03(&input).unwrap();
        assert_eq!(m0_eval.verdict, Verdict::Fail);
        assert!(!m0_eval.mvc0_leg_ok);
        assert_ne!(m0_eval.corpus_root, m1_eval.corpus_root);
    }

    #[test]
    fn mask_root_decodes_covmask() {
        let (mut input, _) = passing_fixture();
        let ok = evaluate_gate_data_03(&input).unwrap();
        assert_eq!(ok.mask_measurements.len(), 1);
        assert_eq!(ok.mask_measurements[0].product_id.as_deref(), Some("forprod"));

        // Non-canonical whitespace mask fails (even if root matches tampered bytes).
        let non_canon = b"{ \"covered\": [], \"crs\": \"EPSG:4326\", \"product_id\": \"forprod\", \"source_id\": \"nrcs.ssurgo.forprod.2026q1\" }".to_vec();
        let bad_root = cas_root_of(&non_canon).unwrap();
        let mut m: ValidationCorpusManifest =
            canonical::from_bytes(&input.corpus_manifest_p8).unwrap();
        for s in &mut m.sources {
            if s.unversioned_key() == "nrcs.ssurgo.forprod" {
                s.coverage_mask_ref = Some(bad_root);
            }
        }
        input.corpus_manifest_p8 = canonical::to_bytes(&m).unwrap();
        input.coverage_masks.insert(bad_root, non_canon);
        let bad = evaluate_gate_data_03(&input).unwrap();
        assert_eq!(bad.verdict, Verdict::Fail);
        assert!(bad.refusal_codes.contains(&218));
    }

    #[test]
    fn register_run_slot() {
        let gates_toml = include_bytes!("../../../../registries/gates.toml");
        let mut rows = parse_gates_toml("registries/gates.toml", gates_toml).unwrap();
        let seeded = rows
            .iter()
            .find(|g| g.id.as_str() == GATE_DATA_03_ID)
            .expect("GATE-DATA-03 seeded row")
            .clone();
        check_seeded_data03_row(&seeded).unwrap();
        assert_eq!(seeded.claim, ClaimType::Discipline);
        assert!(seeded.arms.is_empty());
        assert!(seeded.runs.is_empty());

        let m1_row = format!(
            "[[gate]]\nid = \"GATE-DATA-03\"\nclaim = \"Discipline\"\nowner = \"33.10\"\nthreshold = \"{}\"\narms = []\noperating_curve = []\n[[gate.runs]]\nmilestone = \"M1\"\nscope = \"{M1_DEFAULT_SCOPE}\"\n",
            seeded.threshold
        );
        let outcome =
            register_run_slot_in_memory(&mut rows, GATE_DATA_03_ID, m1_row.as_bytes(), false)
                .unwrap();
        match outcome {
            RegisterOutcome::RunsAppended(added) => {
                assert_eq!(added.len(), 1);
                assert_eq!(added[0].milestone, Milestone::M1);
                assert_eq!(added[0].scope, M1_DEFAULT_SCOPE);
            }
            RegisterOutcome::Inserted => panic!("expected RunsAppended"),
        }

        // Duplicate refuses 240/8.
        let dup =
            register_run_slot_in_memory(&mut rows, GATE_DATA_03_ID, m1_row.as_bytes(), false)
                .unwrap_err();
        assert_eq!(dup.code(), REF_240);
        assert_eq!(dup.exit().0, 8);

        // `argv` key forbidden -> 240/8.
        let with_argv = format!(
            "[[gate]]\nid = \"GATE-DATA-03\"\nclaim = \"Discipline\"\nowner = \"33.10\"\nthreshold = \"{}\"\narms = []\noperating_curve = []\nargv = [\"bash\"]\n[[gate.runs]]\nmilestone = \"M1\"\nscope = \"{M1_DEFAULT_SCOPE}\"\n",
            seeded.threshold
        );
        let bad_argv =
            register_run_slot_in_memory(&mut rows, GATE_DATA_03_ID, with_argv.as_bytes(), false)
                .unwrap_err();
        assert_eq!(bad_argv.code(), REF_240);
        assert_eq!(bad_argv.exit().0, 8);

        // Changed threshold after first export refuses 240/8.
        let changed = m1_row.replace(&seeded.threshold, "weakened threshold");
        let bad_thr =
            register_run_slot_in_memory(&mut rows, GATE_DATA_03_ID, changed.as_bytes(), true)
                .unwrap_err();
        assert_eq!(bad_thr.code(), REF_240);
        assert_eq!(bad_thr.exit().0, 8);

        // Record's command holds argv, and measurements carry mill_kat + mask_coverage.
        let (input, _) = passing_fixture();
        let eval = evaluate_gate_data_03(&input).unwrap();
        assert_eq!(eval.command, vec!["bash", "e2e/data_gate03.sh"]);
        let meas_str = std::str::from_utf8(&eval.measurements_p8).unwrap();
        assert!(meas_str.contains("\"mill_kat\":"));
        assert!(meas_str.contains("\"mask_coverage\":"));
    }

    #[test]
    fn missing_required_source_named() {
        let (mut input, mut manifest) = passing_fixture();
        manifest
            .sources
            .retain(|s| s.unversioned_key() != "tx.ttpt");
        input.corpus_manifest_p8 = canonical::to_bytes(&manifest).unwrap();
        let eval = evaluate_gate_data_03(&input).unwrap();
        assert_eq!(eval.verdict, Verdict::Fail);
        assert_eq!(eval.missing_required_sources, vec!["tx.ttpt".to_owned()]);
    }

    #[test]
    fn row_loss_fails() {
        let (mut input, _) = passing_fixture();
        input.quarantine_reports[0].rows_dropped = 1;
        input.quarantine_reports[0].rows_read += 1;
        let eval = evaluate_gate_data_03(&input).unwrap();
        assert_eq!(eval.verdict, Verdict::Fail);
        assert!(eval.refusal_codes.contains(&261));
    }

    #[test]
    fn mixed_evalid_fails() {
        let (mut input, _) = passing_fixture();
        input.evalid_vintage.evalid_refusal_codes.push(257);
        let eval = evaluate_gate_data_03(&input).unwrap();
        assert_eq!(eval.verdict, Verdict::Fail);
        assert!(eval.refusal_codes.contains(&257));
    }

    #[test]
    fn mill_kat_digest_bound() {
        let (mut input, _) = passing_fixture();
        input.mill_kat.verified_millu_root = Digest32([0x99; 32]);
        let eval = evaluate_gate_data_03(&input).unwrap();
        assert_eq!(eval.verdict, Verdict::Fail);
        assert!(!eval.mvc0_leg_ok);
    }

    #[test]
    fn synthetic_manifest_is_259() {
        let (mut input, mut manifest) = passing_fixture();
        manifest.synthetic = true;
        input.corpus_manifest_p8 = canonical::to_bytes(&manifest).unwrap();
        let err = evaluate_gate_data_03(&input).unwrap_err();
        assert_eq!(err.code(), REF_259);
        assert_eq!(err.exit().0, 8);
    }

    #[test]
    fn fvs_parity_reference_required() {
        let (mut input, _) = passing_fixture();
        input.fvs_parity_ref = None;
        let eval = evaluate_gate_data_03(&input).unwrap();
        assert_eq!(eval.verdict, Verdict::Fail);
        assert!(!eval.fvs_ref_ok);
    }

    #[test]
    fn kill_data_03_m1_assessment() {
        let ci = GateData01CiSummary {
            ci_receipt_digest: Digest32([0x44; 32]),
            verdict: Verdict::Pass,
            controls_passed: 24,
            controls_total: 24,
            admitted_t4: 0,
            protected_text_hits: 0,
        };
        let disp = Digest32([0x55; 32]);

        // No tombstone lines since M0 freeze -> ConfirmedUseful.
        let clean = build_m1_kill_data_03_assessment(b"", 0, &ci, disp).unwrap();
        assert_eq!(clean.assessment.outcome, EvidenceOutcome::ConfirmedUseful);
        assert_eq!(clean.assessment.support, cas_root_of(&clean.support_p8).unwrap());
        assert_eq!(
            clean.export_relpath,
            format!("docs/delivery/kills/KILL-DATA-03/{}.json", clean.assessment_digest)
        );

        // One planted line appended after M0 freeze -> ConfirmedHarmful.
        let line1 = TombstoneLine {
            seq: 1,
            prev: None,
            target: TombstoneTarget::Source("tx.ttpt".to_owned()),
            cause: TombstoneCause::ExcludedTerms,
            evidence_sha256: sha256(b"counsel-terms-record"),
            at: "2027-05-01T00:00:00Z".to_owned(),
        };
        let mut ndjson = line1.to_p8().unwrap();
        ndjson.push(b'\n');
        let fired = build_m1_kill_data_03_assessment(&ndjson, 0, &ci, disp).unwrap();
        assert_eq!(fired.assessment.outcome, EvidenceOutcome::ConfirmedHarmful);
        assert_eq!(fired.appended_since_m0.len(), 1);
        assert_eq!(fired.assessment.support, cas_root_of(&fired.support_p8).unwrap());
        assert_eq!(
            fired.export_relpath,
            format!("docs/delivery/kills/KILL-DATA-03/{}.json", fired.assessment_digest)
        );
    }

    #[test]
    fn fail_records_trial_replay_fallback() {
        let (mut input, _) = passing_fixture();
        input.fvs_parity_ref = None;
        let eval = evaluate_gate_data_03(&input).unwrap();
        assert_eq!(eval.verdict, Verdict::Fail);
        assert!(
            eval.dispositions
                .iter()
                .any(|d| d == TRIAL_REPLAY_FALLBACK_TEXT)
        );
        assert_eq!(eval.certification_hold.unwrap().code, 259);
    }

    #[test]
    fn prop_quarantine_conservation() {
        let (mut input, _) = passing_fixture();
        for seed in 1u64..=12 {
            input.quarantine_reports = vec![
                make_qr("fia.fiadb.tx.2026q1", seed * 10, seed * 2, seed, 0),
                make_qr("tx.ttpt.2026q1", seed * 5, seed, seed * 3, 0),
            ];
            let eval = evaluate_gate_data_03(&input).unwrap();
            assert_eq!(eval.grand_rows_dropped, 0);
            assert_eq!(
                eval.grand_rows_read,
                eval.grand_rows_emitted
                    + eval.grand_rows_redacted
                    + eval.grand_rows_not_observable
                    + eval.grand_rows_dropped
            );
        }
    }

    #[test]
    fn prop_idempotent_measurements() {
        let (input, _) = passing_fixture();
        let a = evaluate_gate_data_03(&input).unwrap();
        let b = evaluate_gate_data_03(&input).unwrap();
        assert_eq!(a.measurements_p8, b.measurements_p8);
        assert_eq!(a.measurements_digest, b.measurements_digest);
    }

    #[test]
    fn prop_monotonic_required_sources() {
        let (base_input, base_manifest) = passing_fixture();
        for &req in REQUIRED_MVC0_SOURCE_KEYS {
            let mut m = base_manifest.clone();
            m.sources.retain(|s| s.unversioned_key() != req);
            let mut inp = base_input.clone();
            inp.corpus_manifest_p8 = canonical::to_bytes(&m).unwrap();
            let eval = evaluate_gate_data_03(&inp).unwrap();
            assert_eq!(eval.verdict, Verdict::Fail, "removing {req} must fail");
            assert!(eval.missing_required_sources.contains(&req.to_owned()));
        }
    }
}
