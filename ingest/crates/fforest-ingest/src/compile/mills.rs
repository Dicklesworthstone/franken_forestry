//! Six-step `AnalogMillUniverse` (`FMT-MILLU-1`) builder (§33.8, `BD-105`,
//! B3D-WP-03-06, -07, -41, -42, -45, -63, -70, -72, -89, B3D-WP-03F-10).
//!
//! Produces one synthetic, conservation-checked, identity-scanned mill demand frame per
//! `(wedge, as_of)` without paid mill databases, without leaking real facility identities,
//! and without ever treating throughput receipts as nameplate capacity (`receipts != capacity`).
//!
//! Note: `OPEN-B3 B3D-WP-03-43` (K2 haul-network reachability predicate) and `B3D-WP-03-71`
//! (sealer haul-cell generation rule) remain open at M0; fixture/caller inputs supply explicit
//! `reachable` booleans and `MillRankKey.haul_cells` from `custody/millkey/<scope_digest>.json`.

use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use fforest_core::authz::{Label, StatutoryFlag};
use fforest_core::canonical::{self, Canonical, Value};
use fforest_core::data_contract::{
    AnalogFringe, AnalogMillEvent, AnalogMillNode, AnalogMillUniverse, LicenceSet, MillEventKind,
    MillEventRevision, MillJurisdiction, MillRankKey, encode, join_sets,
};
use fforest_core::ids::{CellId, Digest32, Sha256};
use fforest_core::lift::philox::philox4x32_10;
use fforest_core::rand::PhiloxKey;
use fforest_core::refusal::{
    REF_110, REF_218, REF_265, REF_266, REF_267, REF_271, Refusal, RefusalCode,
};
use fforest_core::time::ForestTime;
use fforest_core::units::{EvidenceClass, ExactQty, MeasUnit, ProductClass};

use crate::compile::mill_events::{MillEventRow, MirroredDocIndex, resolve_event};
use crate::confidentiality::{
    self, Dictionary, PublishedTpoCells, ScanResult, TpoKeyedOutput, TpoValueOrigin,
};
use crate::mirror::{current_euid, mirror_role_check_uids};

/// BLAKE3 derive-key context for `[wedge, as_of]` scope digest (matches `fforest-gym::millkey`).
pub const SCOPE_DOMAIN: &str = "FMT-MILLKEY-1/scope";
/// BLAKE3 derive-key context for 12-byte `rank_key` derivation (matches `fforest-gym::millkey`).
pub const RANK_DOMAIN: &str = "FMT-MILLKEY-1/rank";
/// Default selection ceiling in step 5 (§33.8: select five reachable mills).
pub const MAX_SELECTED_MILLS: usize = 5;

fn ref_at(code: RefusalCode, loc: &str) -> Refusal {
    Refusal::at(code, loc).expect("owned refusal code with valid locator")
}

/// Deterministic ordering key for S0 [`ProductClass`] (which does not derive `Ord`).
pub const fn product_rank(kind: ProductClass) -> u8 {
    match kind {
        ProductClass::Sawlog => 0,
        ProductClass::ChipNSaw => 1,
        ProductClass::Panelwood => 2,
        ProductClass::Pulpwood => 3,
        ProductClass::Pelletwood => 4,
        ProductClass::Biomass => 5,
    }
}

/// Canonical suffix label used for multi-class facility aliases (`<alias>-<Class>`).
pub const fn product_label(kind: ProductClass) -> &'static str {
    match kind {
        ProductClass::Sawlog => "Sawlog",
        ProductClass::ChipNSaw => "ChipNSaw",
        ProductClass::Panelwood => "Panelwood",
        ProductClass::Pulpwood => "Pulpwood",
        ProductClass::Pelletwood => "Pelletwood",
        ProductClass::Biomass => "Biomass",
    }
}

const fn is_pulp_or_pellet(kind: ProductClass) -> bool {
    matches!(kind, ProductClass::Pulpwood | ProductClass::Pelletwood)
}

/// Canonical P-8 scope bytes for `[wedge, as_of]` (`B3D-WP-03-89`, matches `fforest-gym::millkey`).
pub fn scope_p8_bytes(wedge: &str, as_of: ForestTime) -> Result<Vec<u8>, Refusal> {
    if wedge.trim().is_empty() {
        return Err(ref_at(REF_110, "mills.scope.wedge"));
    }
    let val = Value::Array(vec![Value::str(wedge), as_of.to_value()]);
    canonical::encode(&val).map_err(|_| ref_at(REF_218, "mills.scope.encode"))
}

/// Compute `derive_key("FMT-MILLKEY-1/scope", p8([wedge, as_of]))` (`B3D-WP-03-89`).
pub fn scope_digest(wedge: &str, as_of: ForestTime) -> Result<Digest32, Refusal> {
    Ok(Digest32::derive(SCOPE_DOMAIN, &scope_p8_bytes(wedge, as_of)?))
}

/// Exact custody key file path `<custody_root>/millkey/<scope_digest_hex>.json` (`B3D-WP-03-89`).
pub fn mill_key_path(
    custody_root: &Path,
    wedge: &str,
    as_of: ForestTime,
) -> Result<PathBuf, Refusal> {
    let sd = scope_digest(wedge, as_of)?;
    Ok(custody_root.join("millkey").join(format!("{sd}.json")))
}

/// Encode [`MillRankKey`] to canonical P-8 JSON bytes (`FMT-MILLKEY-1`, byte-matching `BD-080`).
pub fn encode_mill_rank_key(key: &MillRankKey) -> Result<Vec<u8>, Refusal> {
    let cells = Value::Array(key.haul_cells.iter().map(Canonical::to_value).collect());
    let rk = canonical::obj([
        ("kernel", Value::Int(i128::from(key.rank_key.kernel))),
        ("seed", Value::Int(i128::from(key.rank_key.seed))),
        ("tile", Value::Int(i128::from(key.rank_key.tile))),
    ]);
    let root = canonical::obj([("haul_cells", cells), ("rank_key", rk)]);
    canonical::encode(&root).map_err(|_| ref_at(REF_218, "mills.millkey.encode"))
}

/// Decode [`MillRankKey`] from canonical P-8 JSON bytes (`FMT-MILLKEY-1`, byte-matching `BD-080`).
pub fn decode_mill_rank_key(bytes: &[u8]) -> Result<MillRankKey, Refusal> {
    let val = canonical::decode(bytes).map_err(|_| ref_at(REF_218, "mills.millkey.decode"))?;
    canonical::require_fields(&val, &["haul_cells", "rank_key"])
        .map_err(|_| ref_at(REF_218, "mills.millkey.fields"))?;
    let rk_val = val.get("rank_key").expect("checked");
    canonical::require_fields(rk_val, &["kernel", "seed", "tile"])
        .map_err(|_| ref_at(REF_218, "mills.millkey.rank_key"))?;
    let seed = match rk_val.get("seed").expect("checked") {
        Value::Int(v) => u64::try_from(*v).map_err(|_| ref_at(REF_218, "mills.millkey.seed"))?,
        _ => return Err(ref_at(REF_218, "mills.millkey.seed")),
    };
    let kernel = match rk_val.get("kernel").expect("checked") {
        Value::Int(v) => u32::try_from(*v).map_err(|_| ref_at(REF_218, "mills.millkey.kernel"))?,
        _ => return Err(ref_at(REF_218, "mills.millkey.kernel")),
    };
    let tile = match rk_val.get("tile").expect("checked") {
        Value::Int(v) => u32::try_from(*v).map_err(|_| ref_at(REF_218, "mills.millkey.tile"))?,
        _ => return Err(ref_at(REF_218, "mills.millkey.tile")),
    };
    let Value::Array(raw_cells) = val.get("haul_cells").expect("checked") else {
        return Err(ref_at(REF_218, "mills.millkey.haul_cells"));
    };
    let mut haul_cells = Vec::with_capacity(raw_cells.len());
    for item in raw_cells {
        haul_cells
            .push(CellId::from_value(item).map_err(|_| ref_at(REF_218, "mills.millkey.cell"))?);
    }
    let key = MillRankKey {
        rank_key: PhiloxKey { seed, kernel, tile },
        haul_cells,
    };
    if encode_mill_rank_key(&key)? != bytes {
        return Err(ref_at(REF_218, "mills.millkey.noncanonical"));
    }
    Ok(key)
}

/// Role-checked reader opening ONLY `<custody_root>/millkey/<scope_digest_hex>.json`
/// (`B3D-WP-03-07`, `-72`, `-89`). Refuses `330` BEFORE opening any file when UIDs mismatch.
pub fn read_mill_key_from(
    custody_root: &Path,
    wedge: &str,
    as_of: ForestTime,
    actual_euid: Option<u32>,
    expected_uid: u32,
) -> Result<MillRankKey, Refusal> {
    mirror_role_check_uids(actual_euid, expected_uid)?;
    let path = mill_key_path(custody_root, wedge, as_of)?;
    let bytes = fs::read(&path).map_err(|_| ref_at(REF_267, "mills.millkey.missing"))?;
    decode_mill_rank_key(&bytes)
}

/// Convenience hook reading `custody/millkey/<scope_digest_hex>.json` under `fforest-mirror` euid.
pub fn read_mill_key(
    wedge: &str,
    as_of: ForestTime,
    expected_uid: u32,
) -> Result<MillRankKey, Refusal> {
    read_mill_key_from(Path::new("custody"), wedge, as_of, current_euid(), expected_uid)
}

/// Step 1: map NAICS 2022 + EIA-63C / woody co-gen flags to `(ProductClass, assumed_class)`.
///
/// - `321113` -> `Sawlog` (+ `ChipNSaw` when state TPO splits pine chip-n-saw, else `Sawlog` `Assumed`).
/// - `321212` / `321219` -> `Panelwood`.
/// - `3221` (or 5–6 digit `3221xx` pulp/paper mill code) -> `Pulpwood`.
/// - `is_eia_63c` -> `Pelletwood`.
/// - `is_woody_cogen` -> `Biomass`.
pub fn map_naics_2022(
    naics_codes: &[String],
    tpo_splits_chip_n_saw: bool,
    is_eia_63c: bool,
    is_woody_cogen: bool,
) -> Vec<(ProductClass, bool)> {
    let mut classes: BTreeMap<u8, (ProductClass, bool)> = BTreeMap::new();
    let mut insert = |kind: ProductClass, assumed: bool| {
        classes
            .entry(product_rank(kind))
            .and_modify(|e| e.1 = e.1 && assumed)
            .or_insert((kind, assumed));
    };
    for raw in naics_codes {
        let code = raw.trim();
        if code == "321113" {
            if tpo_splits_chip_n_saw {
                insert(ProductClass::Sawlog, false);
                insert(ProductClass::ChipNSaw, false);
            } else {
                insert(ProductClass::Sawlog, true);
            }
        } else if code == "321212" || code == "321219" {
            insert(ProductClass::Panelwood, false);
        } else if code == "3221" || (code.starts_with("3221") && code.len() <= 6) {
            insert(ProductClass::Pulpwood, false);
        }
    }
    if is_eia_63c {
        insert(ProductClass::Pelletwood, false);
    }
    if is_woody_cogen {
        insert(ProductClass::Biomass, false);
    }
    classes.into_values().collect()
}

/// Verified nameplate/equipment capacity disclosure (ONLY source permitted to populate `capacity`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct VerifiedCapacity {
    pub qty: ExactQty,
    pub class: EvidenceClass,
}

/// One raw facility record from FRS/ECHO, EIA-63C, or woody co-gen (private, ingest-only).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FacilityRecord {
    /// Raw source facility ID (canonicalized via `crosswalk` to private `facility_key`).
    pub raw_id: String,
    pub jurisdiction: MillJurisdiction,
    /// Five-digit county FIPS (e.g. `"48005"`).
    pub county_fips: String,
    pub naics_codes: Vec<String>,
    pub is_eia_63c: bool,
    pub is_woody_cogen: bool,
    /// Explicit reachability flag (`OPEN-B3 B3D-WP-03-43` K2 network predicate remains open).
    pub reachable: bool,
    /// True for BC/BBER records requiring matched regional receipt year & unit.
    pub is_regional_bc_bber: bool,
    /// Optional positive same-year EIA-63C / GHGRP AA allocation weight keyed by `(product_rank, year)`.
    pub weights: Vec<(ProductClass, u16, u64)>,
    /// Optional verified equipment/disclosure capacities per `ProductClass`.
    pub verified_capacities: Vec<(ProductClass, VerifiedCapacity)>,
    /// Private downstream residue recipient `facility_key`s (mapped to retained S0 aliases only).
    pub residue_outlet_keys: Vec<String>,
    /// Optional override alias for negative identity-scan tests (never used in normal builds).
    pub alias_override: Option<String>,
    /// Optional pre-seeded TPO origin override (default: `PublishedCells` with non-TPO weight).
    pub tpo_origin_override: Option<TpoValueOrigin>,
    /// Optional explicit sub-units for `BD-095` rule (b) differencing check.
    pub tpo_sub_units: BTreeSet<String>,
}

/// State/province × product mill receipt total (excludes residues & origin-side production).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StateReceiptTotal {
    pub jurisdiction: MillJurisdiction,
    pub kind: ProductClass,
    pub year: u16,
    pub total: ExactQty,
    /// Published non-Redacted TPO cell id backing this total (for `BD-095` rule (a)/(b) checks).
    pub tpo_cell_id: Option<String>,
    /// True when this row is residues or origin-side production (excluded by §33.8 step 3).
    pub is_residue_or_origin: bool,
    /// External SHA-256 of the mirrored source table.
    pub source_sha256: Sha256,
}

/// County CBP establishment count record (aligned year / NAICS / support).
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CountyCbpCap {
    Published(u32),
    RedactedOrAbsent { upper_bound: Option<u32> },
}

/// State-level fallback CBP count cap used when a county count is `RedactedOrAbsent { upper_bound: None }`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum StateCbpCap {
    Published(u32),
    Unavailable,
}

/// Aligned CBP establishment count cap table for one `(jurisdiction, product, year)` group.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CbpCountTable {
    pub jurisdiction: MillJurisdiction,
    pub kind: ProductClass,
    pub year: u16,
    pub counties: BTreeMap<String, CountyCbpCap>,
    pub state_cap: StateCbpCap,
    pub source_sha256: Sha256,
}

/// Builder specification identifying wedge, universe id, custody root, and expected mirror UID.
#[derive(Clone, Debug)]
pub struct UniverseSpec {
    pub id: String,
    pub wedge: String,
    pub custody_root: PathBuf,
    pub expected_mirror_uid: u32,
    pub actual_euid: Option<u32>,
    pub tpo_splits_chip_n_saw: bool,
    /// Optional path to `custody/dictionary.toml` (when `None`, uses `inputs.dictionary`).
    pub alias_prefix: String,
    /// Optional fault hook for testing step-4 removal of a nonzero allocated row (`REF_271`).
    pub drop_allocated_for_test: Option<String>,
    /// Optional fault hook for testing step-5 dropping of fringe rows (`REF_271`).
    pub drop_fringe_for_test: bool,
}

impl UniverseSpec {
    pub fn new(
        id: impl Into<String>,
        wedge: impl Into<String>,
        custody_root: impl Into<PathBuf>,
        expected_mirror_uid: u32,
    ) -> Self {
        Self {
            id: id.into(),
            wedge: wedge.into(),
            custody_root: custody_root.into(),
            expected_mirror_uid,
            actual_euid: current_euid(),
            tpo_splits_chip_n_saw: false,
            alias_prefix: "Analog-Mill".into(),
            drop_allocated_for_test: None,
            drop_fringe_for_test: false,
        }
    }
}

/// All ingest-side inputs consumed by [`build_universe`].
#[derive(Clone, Debug, Default)]
pub struct MillInputs {
    pub facilities: Vec<FacilityRecord>,
    /// Protected raw-id -> canonical private `facility_key` deduplication map.
    pub crosswalk: BTreeMap<String, String>,
    pub receipts: Vec<StateReceiptTotal>,
    pub cbp_tables: Vec<CbpCountTable>,
    pub events: Vec<MillEventRow>,
    pub mirrored_docs: MirroredDocIndex,
    pub licences: Vec<LicenceSet>,
    pub labels: Vec<Label>,
    pub published_tpo: PublishedTpoCells,
    /// Optional pre-loaded `custody/dictionary.toml` for identity scanning (`BD-095`).
    pub dictionary: Option<Dictionary>,
    /// True if any input is drawn from TPO receipts (sets `StatutoryFlag::FiaTpoProtected`).
    pub uses_tpo: bool,
}

/// Verification state of CBP establishment count caps in a private audit group.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CountCapState {
    Verified,
    Unknown,
    Breached,
}

/// Private ingest-only conservation audit row keyed by `(jurisdiction, product, year)`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MillAuditGroup {
    pub jurisdiction: MillJurisdiction,
    pub kind: ProductClass,
    pub year: u16,
    pub observed: ExactQty,
    pub allocated: ExactQty,
    pub weighted_by_coverage: bool,
    pub missing_county_fips: Vec<String>,
    pub source_sha256s: Vec<Sha256>,
    pub count_cap_state: CountCapState,
}

/// Pre-perturbation node allocation captured strictly in the private audit (never crosses to main).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PrePerturbAllocation {
    pub alias: String,
    pub kind: ProductClass,
    pub receipts: ExactQty,
    pub multiplier_ppm: u64,
}

/// Pre-perturbation fringe summary captured strictly in the private audit.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PrePerturbFringe {
    pub kind: ProductClass,
    pub haul_cell: CellId,
    pub remainder: ExactQty,
    pub facilities: u32,
    pub cap: ExactQty,
}

/// Staging disposition after `BD-095` residual identity scan (agent-visible: counts & row IDs only).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum StagingDisposition {
    Clean,
    HeldUncertain,
}

/// Agent-visible summary extracted from [`MillAudit`] containing zero protected tokens or keys.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AgentAuditSummary {
    pub disposition: StagingDisposition,
    pub parcel_hits: u64,
    pub entity_hits: u64,
    pub uncertain_hits: u64,
    pub redacted_row_ids: Vec<u64>,
}

/// Private ingest-only audit produced on BOTH success and conservation refusal (`271`).
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct MillAudit {
    pub scope: String,
    pub conserved: bool,
    pub reasons: Vec<String>,
    pub groups: Vec<MillAuditGroup>,
    pub pre_perturb_nodes: Vec<PrePerturbAllocation>,
    pub pre_perturb_fringe: Vec<PrePerturbFringe>,
    pub pre_perturb_out_of_radius: Vec<(ProductClass, ExactQty)>,
    pub scan: ScanResult,
    pub disposition: Option<StagingDisposition>,
}

impl MillAudit {
    /// Extract the agent-visible audit summary (hit counts and numeric row ids only; zero tokens).
    pub fn agent_summary(&self) -> AgentAuditSummary {
        AgentAuditSummary {
            disposition: self.disposition.unwrap_or(StagingDisposition::HeldUncertain),
            parcel_hits: self.scan.parcel_hits,
            entity_hits: self.scan.entity_hits,
            uncertain_hits: self.scan.uncertain_hits,
            redacted_row_ids: self.scan.redacted_row_ids.clone(),
        }
    }
}

/// Private deterministic tie-breaker hash from `(rank_key, facility_key, product_rank)`.
fn private_tie_hash(rank_key: PhiloxKey, facility_key: &str, pr: u8) -> [u8; 32] {
    let mut buf = Vec::with_capacity(17 + facility_key.len());
    buf.extend_from_slice(&rank_key.key12());
    buf.extend_from_slice(&rank_key.kernel.to_le_bytes());
    buf.push(pr);
    buf.extend_from_slice(facility_key.as_bytes());
    Digest32::derive("FMT-MILLU-1/tie", &buf).0
}

/// Draw one multiplier uniformly on the equal-arm split band `[0.85, 0.98] ∪ [1.02, 1.15]`.
///
/// Exact population mean `E[u] = 0.5 * 0.915 + 0.5 * 1.085 = 1.0`, zero mass inside `(0.98, 1.02)`.
pub fn draw_split_band(rank_key: PhiloxKey, counter: u64) -> f64 {
    let ctr = [
        counter as u32,
        (counter >> 32) as u32,
        rank_key.kernel,
        rank_key.tile,
    ];
    let key = [rank_key.seed as u32, (rank_key.seed >> 32) as u32];
    let blk = philox4x32_10(ctr, key);
    let upper_arm = (blk[0] & 1) == 1;
    let raw53 = ((u64::from(blk[1]) << 32) | u64::from(blk[2])) >> 11;
    let frac = (raw53 as f64) / ((1u64 << 53) as f64);
    if upper_arm {
        1.02 + 0.13 * frac
    } else {
        0.85 + 0.13 * frac
    }
}

fn perturb_qty(qty: ExactQty, u: f64) -> ExactQty {
    if qty.mantissa == 0 {
        return qty;
    }
    let sign = qty.mantissa.signum();
    let mag = qty.mantissa.unsigned_abs();
    // Scale u in millionths of a billion (10^9) for clean deterministic integer rounding.
    let u_scaled = (u * 1_000_000_000.0).round() as u128;
    let num = mag.saturating_mul(u_scaled).saturating_add(500_000_000);
    let rounded = (num / 1_000_000_000) as i128;
    ExactQty::new(sign * rounded, qty.scale, qty.unit)
}

/// Allocate integer quanta `total >= 0` across `(id, weight)` items by largest remainder,
/// breaking remainder ties by ascending 32-byte private key hash.
pub fn allocate_largest_remainder(
    total: i128,
    items: &[(&str, u64, [u8; 32])],
) -> Result<Vec<i128>, Refusal> {
    if total < 0 {
        return Err(ref_at(REF_271, "mills.alloc.negative_total"));
    }
    if items.is_empty() {
        if total == 0 {
            return Ok(Vec::new());
        }
        return Err(ref_at(REF_271, "mills.alloc.empty_frame_positive_total"));
    }
    if total == 0 {
        return Ok(vec![0; items.len()]);
    }
    let w_sum: u128 = items.iter().map(|(_, w, _)| u128::from(*w)).sum();
    if w_sum == 0 {
        return Err(ref_at(REF_271, "mills.alloc.zero_weight_sum"));
    }
    let tot = total as u128;
    let mut floors = Vec::with_capacity(items.len());
    let mut rems = Vec::with_capacity(items.len());
    let mut assigned = 0u128;
    for (idx, &(_, w, tie)) in items.iter().enumerate() {
        let prod = tot
            .checked_mul(u128::from(w))
            .ok_or_else(|| ref_at(REF_271, "mills.alloc.overflow"))?;
        let q = prod / w_sum;
        let r = prod % w_sum;
        floors.push(q);
        rems.push((idx, r, tie));
        assigned += q;
    }
    let leftover = (tot - assigned) as usize;
    rems.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.2.cmp(&b.2)));
    for &(idx, _, _) in rems.iter().take(leftover) {
        floors[idx] += 1;
    }
    floors
        .into_iter()
        .map(|v| i128::try_from(v).map_err(|_| ref_at(REF_271, "mills.alloc.i128_overflow")))
        .collect()
}

/// Check exact mass conservation `|allocated - observed| <= 0.001 * observed` (zero at zero).
pub fn within_conservation_tolerance(observed: i128, allocated: i128) -> bool {
    if observed < 0 || allocated < 0 {
        return false;
    }
    if observed == 0 {
        return allocated == 0;
    }
    let diff = observed.abs_diff(allocated);
    diff.saturating_mul(1_000) <= (observed as u128)
}

/// Check pre-perturbation step-5 partition conservation: `retained + fringe + out_of_radius == frame`.
pub fn verify_partition_conservation(
    retained: &BTreeMap<u8, (i128, u8, MeasUnit)>,
    fringe: &BTreeMap<u8, (i128, u8, MeasUnit)>,
    out_of_radius: &BTreeMap<u8, (i128, u8, MeasUnit)>,
    allocated_frame: &BTreeMap<u8, (i128, u8, MeasUnit)>,
) -> Result<(), Refusal> {
    let mut all_keys: BTreeSet<u8> = BTreeSet::new();
    all_keys.extend(retained.keys().copied());
    all_keys.extend(fringe.keys().copied());
    all_keys.extend(out_of_radius.keys().copied());
    all_keys.extend(allocated_frame.keys().copied());
    for k in all_keys {
        let Some(&(exp_m, exp_s, exp_u)) = allocated_frame.get(&k) else {
            return Err(ref_at(REF_271, "mills.step5.unexpected_product"));
        };
        let mut sum = 0i128;
        for part in [retained, fringe, out_of_radius] {
            if let Some(&(m, s, u)) = part.get(&k) {
                if s != exp_s || u != exp_u {
                    return Err(ref_at(REF_271, "mills.step5.unit_scale_mismatch"));
                }
                sum = sum
                    .checked_add(m)
                    .ok_or_else(|| ref_at(REF_271, "mills.step5.sum_overflow"))?;
            }
        }
        if sum != exp_m {
            return Err(ref_at(REF_271, "mills.step5.partition_mass_lost"));
        }
    }
    Ok(())
}

/// Pure rational HHI bounds check matching `planning/repro/r6_P5_checks.py` (`§19.3` / `EC-23`).
///
/// Returns `(true_hhi, lower_bound, upper_bound, truncated_retained_only_hhi)` on the 0..=10,000 scale.
pub fn compute_hhi_bounds(retained: &[u64], fringe_total: u64, cap: u64, all_mills: &[u64]) -> (f64, f64, f64, f64) {
    let hhi_of = |vals: &[u64], denom: f64| -> f64 {
        if denom == 0.0 {
            return 0.0;
        }
        vals.iter()
            .map(|&v| {
                let s = 100.0 * (v as f64) / denom;
                s * s
            })
            .sum()
    };
    let total = (retained.iter().sum::<u64>() + fringe_total) as f64;
    let true_total = all_mills.iter().sum::<u64>() as f64;
    let true_hhi = hhi_of(all_mills, true_total);
    let lower = hhi_of(retained, total);
    let mut upper_vals = retained.to_vec();
    let mut rem = fringe_total;
    if cap > 0 {
        while rem > 0 {
            let chunk = rem.min(cap);
            upper_vals.push(chunk);
            rem -= chunk;
        }
    }
    let upper = hhi_of(&upper_vals, total);
    let ret_sum = retained.iter().sum::<u64>() as f64;
    let truncated = hhi_of(retained, ret_sum);
    (true_hhi, lower, upper, truncated)
}

#[derive(Clone, Debug)]
struct FrameEntry {
    facility_key: String,
    jurisdiction: MillJurisdiction,
    county_fips: String,
    kind: ProductClass,
    assumed_from_naics: bool,
    reachable: bool,
    weight_by_year: BTreeMap<u16, u64>,
    verified_cap: Option<VerifiedCapacity>,
    residue_outlet_keys: Vec<String>,
    alias_override: Option<String>,
    tpo_origin_override: Option<TpoValueOrigin>,
    tpo_sub_units: BTreeSet<String>,
}

#[derive(Clone, Debug)]
struct AllocatedEntry {
    facility_key: String,
    kind: ProductClass,
    reachable: bool,
    receipts: ExactQty,
    year: u16,
    receipt_class: EvidenceClass,
    verified_cap: Option<VerifiedCapacity>,
    residue_outlet_keys: Vec<String>,
    alias_override: Option<String>,
    tpo_cell_id: Option<String>,
    tpo_origin_override: Option<TpoValueOrigin>,
    tpo_sub_units: BTreeSet<String>,
}

/// Filter `events` by `available_utc <= as_of` BEFORE applying `at_utc` (`EC-07`), resolving
/// `supersedes` chains (dropping superseded rows and canceled rows).
fn active_visible_events(events: &[MillEventRow], as_of: ForestTime) -> Vec<&MillEventRow> {
    let visible: Vec<&MillEventRow> = events
        .iter()
        .filter(|e| e.available_utc() <= as_of)
        .collect();
    let superseded: BTreeSet<Sha256> = visible.iter().filter_map(|e| e.supersedes).collect();
    visible
        .into_iter()
        .filter(|e| {
            !superseded.contains(&e.receipt_sha256) && e.revision != MillEventRevision::Canceled
        })
        .collect()
}

/// Build the `AnalogMillUniverse`, always returning the private [`MillAudit`] even on failure
/// so callers preserve failed audits on `REF_271` per §33.8.
pub fn build_universe_with_audit(
    spec: &UniverseSpec,
    inputs: &MillInputs,
    as_of: ForestTime,
) -> (Result<AnalogMillUniverse, Refusal>, MillAudit) {
    let mut audit = MillAudit {
        scope: format!("{}@{}", spec.wedge, as_of.as_micros()),
        conserved: false,
        ..MillAudit::default()
    };

    // Role check BEFORE reading custody/millkey/<scope_digest>.json or any custody file (330).
    let mill_key = match read_mill_key_from(
        &spec.custody_root,
        &spec.wedge,
        as_of,
        spec.actual_euid,
        spec.expected_mirror_uid,
    ) {
        Ok(k) => k,
        Err(r) => {
            audit.reasons.push(format!("mill_key_refusal:{}", r.code().0));
            return (Err(r), audit);
        }
    };
    if mill_key.haul_cells.is_empty() {
        let r = ref_at(REF_218, "mills.millkey.empty_haul_cells");
        audit.reasons.push("empty haul_cells in MillRankKey".into());
        return (Err(r), audit);
    }

    // Step 1: Frame & deduplicate via protected crosswalk into canonical (facility_key, ProductClass).
    let mut deduped: BTreeMap<(String, u8), FrameEntry> = BTreeMap::new();
    let active_receipts: Vec<&StateReceiptTotal> = inputs
        .receipts
        .iter()
        .filter(|r| !r.is_residue_or_origin)
        .collect();

    for rec in &inputs.facilities {
        let fkey = inputs
            .crosswalk
            .get(&rec.raw_id)
            .cloned()
            .unwrap_or_else(|| rec.raw_id.clone());
        let mapped = map_naics_2022(
            &rec.naics_codes,
            spec.tpo_splits_chip_n_saw,
            rec.is_eia_63c,
            rec.is_woody_cogen,
        );
        for (kind, assumed) in mapped {
            if rec.is_regional_bc_bber {
                let matched = active_receipts
                    .iter()
                    .any(|rt| rt.jurisdiction == rec.jurisdiction && rt.kind == kind);
                if !matched {
                    let r = ref_at(REF_271, "mills.step1.unmatched_bc_bber_receipts");
                    audit.reasons.push("unmatched BC/BBER regional receipts".into());
                    return (Err(r), audit);
                }
            }
            let pr = product_rank(kind);
            let entry = deduped.entry((fkey.clone(), pr)).or_insert_with(|| FrameEntry {
                facility_key: fkey.clone(),
                jurisdiction: rec.jurisdiction,
                county_fips: rec.county_fips.clone(),
                kind,
                assumed_from_naics: assumed,
                reachable: rec.reachable,
                weight_by_year: BTreeMap::new(),
                verified_cap: None,
                residue_outlet_keys: Vec::new(),
                alias_override: rec.alias_override.clone(),
                tpo_origin_override: rec.tpo_origin_override.clone(),
                tpo_sub_units: BTreeSet::new(),
            });
            entry.reachable = entry.reachable || rec.reachable;
            entry.assumed_from_naics = entry.assumed_from_naics && assumed;
            for &(wk, wy, wv) in &rec.weights {
                if wk == kind {
                    entry.weight_by_year.insert(wy, wv);
                }
            }
            for (ck, vc) in &rec.verified_capacities {
                if *ck == kind {
                    entry.verified_cap = Some(vc.clone());
                }
            }
            for ro in &rec.residue_outlet_keys {
                let mapped_ro = inputs.crosswalk.get(ro).cloned().unwrap_or_else(|| ro.clone());
                if !entry.residue_outlet_keys.contains(&mapped_ro) {
                    entry.residue_outlet_keys.push(mapped_ro);
                }
            }
            entry.residue_outlet_keys.sort();
            entry.tpo_sub_units.extend(rec.tpo_sub_units.iter().cloned());
        }
    }

    // Step 2: Replay FMT-MILLEVT-1 events (`available <= as_of` BEFORE `at <= as_of`, EC-07).
    let visible = active_visible_events(&inputs.events, as_of);
    let mut effective_by_fac: BTreeMap<&str, Vec<&MillEventRow>> = BTreeMap::new();
    for ev in &visible {
        if ev.at_utc() <= as_of {
            effective_by_fac
                .entry(ev.facility_key.as_str())
                .or_default()
                .push(*ev);
        }
    }
    let mut closed_facilities: BTreeSet<String> = BTreeSet::new();
    for (fkey, mut list) in effective_by_fac {
        list.sort_by_key(|e| (e.at_utc(), e.available_utc(), e.receipt_sha256.0));
        if let Some(last) = list.last()
            && last.kind == MillEventKind::Close
        {
            closed_facilities.insert(fkey.to_owned());
        }
    }
    // Remove facilities closed at or before as_of, and remove any future-opening-only facility
    // (`B3D-WP-03-41`: no bound capacity card at M0 -> future opening keeps event, contributes no node).
    let future_open_facs: BTreeSet<String> = visible
        .iter()
        .filter(|e| e.kind == MillEventKind::Open && e.at_utc() > as_of)
        .map(|e| e.facility_key.clone())
        .collect();
    deduped.retain(|(fkey, _), _| {
        !closed_facilities.contains(fkey) && !future_open_facs.contains(fkey)
    });

    // Step 3: Allocate state × product receipts in native exact quanta (largest remainder).
    // Group receipt totals deterministically by (jurisdiction, product_rank, year).
    let mut receipt_groups: Vec<&StateReceiptTotal> = active_receipts;
    receipt_groups.sort_by_key(|r| (r.jurisdiction, product_rank(r.kind), r.year));

    let mut allocated: Vec<AllocatedEntry> = Vec::new();
    let mut cbp_index: BTreeMap<(MillJurisdiction, u8, u16), &CbpCountTable> = BTreeMap::new();
    for tbl in &inputs.cbp_tables {
        cbp_index.insert((tbl.jurisdiction, product_rank(tbl.kind), tbl.year), tbl);
    }

    for rt in &receipt_groups {
        let pr = product_rank(rt.kind);
        let group_entries: Vec<&FrameEntry> = deduped
            .values()
            .filter(|e| e.jurisdiction == rt.jurisdiction && product_rank(e.kind) == pr)
            .collect();

        if rt.total.mantissa > 0 && group_entries.is_empty() {
            let r = ref_at(REF_271, "mills.step4.empty_frame_for_positive_receipts");
            audit.reasons.push(format!(
                "positive receipts {:?} with empty active frame",
                rt.kind
            ));
            return (Err(r), audit);
        }

        // Complete positive same-year coverage?
        let has_complete_weights = !group_entries.is_empty()
            && group_entries
                .iter()
                .all(|e| e.weight_by_year.get(&rt.year).copied().unwrap_or(0) > 0);

        let weighted_items: Vec<(&str, u64, [u8; 32])> = group_entries
            .iter()
            .map(|e| {
                let w = if has_complete_weights {
                    e.weight_by_year[&rt.year]
                } else {
                    1
                };
                (
                    e.facility_key.as_str(),
                    w,
                    private_tie_hash(mill_key.rank_key, &e.facility_key, pr),
                )
            })
            .collect();

        let shares = match allocate_largest_remainder(rt.total.mantissa, &weighted_items) {
            Ok(s) => s,
            Err(r) => {
                audit.reasons.push("largest-remainder allocation failed".into());
                return (Err(r), audit);
            }
        };

        // Step 4: CBP establishment count cap check for this (jurisdiction, product, year) group.
        let mut missing_fips: BTreeSet<String> = BTreeSet::new();
        let mut cap_state = CountCapState::Verified;
        let mut lower_to_assumed = false;
        let mut src_shas: BTreeSet<Sha256> = BTreeSet::from([rt.source_sha256]);

        if let Some(cbp) = cbp_index.get(&(rt.jurisdiction, pr, rt.year)) {
            src_shas.insert(cbp.source_sha256);
            let mut by_county: BTreeMap<&str, u32> = BTreeMap::new();
            for e in &group_entries {
                *by_county.entry(e.county_fips.as_str()).or_insert(0) += 1;
            }
            let mut need_state_check = false;
            for (fips, count) in &by_county {
                match cbp.counties.get(*fips) {
                    Some(CountyCbpCap::Published(cap)) => {
                        if count > cap {
                            cap_state = CountCapState::Breached;
                            audit.reasons.push(format!(
                                "county {fips} frame count {count} exceeds CBP cap {cap}"
                            ));
                        }
                    }
                    Some(CountyCbpCap::RedactedOrAbsent {
                        upper_bound: Some(ub),
                    }) => {
                        if count > ub {
                            cap_state = CountCapState::Breached;
                            audit.reasons.push(format!(
                                "county {fips} frame count {count} exceeds published upper bound {ub}"
                            ));
                        }
                    }
                    Some(CountyCbpCap::RedactedOrAbsent { upper_bound: None }) | None => {
                        missing_fips.insert((*fips).to_owned());
                        need_state_check = true;
                    }
                }
            }
            if need_state_check && cap_state != CountCapState::Breached {
                let state_count = group_entries.len() as u32;
                match cbp.state_cap {
                    StateCbpCap::Published(scap) => {
                        if state_count > scap {
                            cap_state = CountCapState::Breached;
                            audit.reasons.push(format!(
                                "state frame count {state_count} exceeds CBP state cap {scap}"
                            ));
                        }
                    }
                    StateCbpCap::Unavailable => {
                        cap_state = CountCapState::Unknown;
                        lower_to_assumed = true;
                    }
                }
            }
        } else {
            cap_state = CountCapState::Unknown;
            for e in &group_entries {
                missing_fips.insert(e.county_fips.clone());
            }
        }

        let mut group_alloc_rows: Vec<AllocatedEntry> = Vec::with_capacity(group_entries.len());
        for (e, share) in group_entries.iter().zip(shares) {
            if spec
                .drop_allocated_for_test
                .as_deref()
                .is_some_and(|drop_k| drop_k == e.facility_key)
            {
                continue;
            }
            let rc = if !has_complete_weights || e.assumed_from_naics || lower_to_assumed {
                EvidenceClass::Assumed
            } else {
                EvidenceClass::Derived
            };
            group_alloc_rows.push(AllocatedEntry {
                facility_key: e.facility_key.clone(),
                kind: e.kind,
                reachable: e.reachable,
                receipts: ExactQty::new(share, rt.total.scale, rt.total.unit),
                year: rt.year,
                receipt_class: rc,
                verified_cap: e.verified_cap.clone(),
                residue_outlet_keys: e.residue_outlet_keys.clone(),
                alias_override: e.alias_override.clone(),
                tpo_cell_id: rt.tpo_cell_id.clone(),
                tpo_origin_override: e.tpo_origin_override.clone(),
                tpo_sub_units: e.tpo_sub_units.clone(),
            });
        }

        let allocated_sum: i128 = group_alloc_rows.iter().map(|a| a.receipts.mantissa).sum();
        let alloc_qty = ExactQty::new(allocated_sum, rt.total.scale, rt.total.unit);
        let group_ok = within_conservation_tolerance(rt.total.mantissa, allocated_sum);
        audit.groups.push(MillAuditGroup {
            jurisdiction: rt.jurisdiction,
            kind: rt.kind,
            year: rt.year,
            observed: rt.total,
            allocated: alloc_qty,
            weighted_by_coverage: has_complete_weights,
            missing_county_fips: missing_fips.into_iter().collect(),
            source_sha256s: src_shas.into_iter().collect(),
            count_cap_state: cap_state,
        });

        if !group_ok {
            audit.reasons.push(format!(
                "receipt conservation failed for {:?}: observed {}, allocated {}",
                rt.kind, rt.total.mantissa, allocated_sum
            ));
            return (Err(ref_at(REF_271, "mills.step4.receipt_residual")), audit);
        }
        if cap_state == CountCapState::Breached {
            return (Err(ref_at(REF_271, "mills.step4.cbp_count_cap")), audit);
        }

        allocated.extend(group_alloc_rows);
    }

    // Track total allocated frame per ProductClass (for step-5 partition conservation check).
    let mut frame_totals: BTreeMap<u8, (i128, u8, MeasUnit)> = BTreeMap::new();
    for a in &allocated {
        let pr = product_rank(a.kind);
        match frame_totals.get_mut(&pr) {
            Some((m, s, u)) => {
                if *s != a.receipts.scale || *u != a.receipts.unit {
                    audit.reasons.push("mixed scale/unit across same product".into());
                    return (Err(ref_at(REF_271, "mills.step4.mixed_unit_scale")), audit);
                }
                *m += a.receipts.mantissa;
            }
            None => {
                frame_totals.insert(pr, (a.receipts.mantissa, a.receipts.scale, a.receipts.unit));
            }
        }
    }

    // Step 5: Split reachable vs out-of-radius, select top 5 reachable facilities,
    // replace 5th with largest reachable pulp/pellet outlet when none is selected.
    let mut out_of_radius_map: BTreeMap<u8, (i128, u8, MeasUnit)> = BTreeMap::new();
    let mut reachable_by_fac: BTreeMap<String, Vec<AllocatedEntry>> = BTreeMap::new();
    for a in allocated {
        if a.reachable {
            reachable_by_fac
                .entry(a.facility_key.clone())
                .or_default()
                .push(a);
        } else {
            let pr = product_rank(a.kind);
            out_of_radius_map
                .entry(pr)
                .and_modify(|(m, _, _)| *m += a.receipts.mantissa)
                .or_insert((a.receipts.mantissa, a.receipts.scale, a.receipts.unit));
        }
    }

    let mut ranked_facs: Vec<(String, i128, [u8; 32], bool)> = reachable_by_fac
        .iter()
        .map(|(fk, entries)| {
            let total: i128 = entries.iter().map(|e| e.receipts.mantissa).sum();
            let tie = private_tie_hash(mill_key.rank_key, fk, 0xff);
            let has_pp = entries.iter().any(|e| is_pulp_or_pellet(e.kind));
            (fk.clone(), total, tie, has_pp)
        })
        .collect();
    ranked_facs.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.2.cmp(&b.2)));

    let mut selected_keys: Vec<String> = ranked_facs
        .iter()
        .take(MAX_SELECTED_MILLS)
        .map(|x| x.0.clone())
        .collect();

    if selected_keys.len() == MAX_SELECTED_MILLS {
        let has_pp_selected = selected_keys
            .iter()
            .any(|fk| ranked_facs.iter().find(|x| &x.0 == fk).is_some_and(|x| x.3));
        if !has_pp_selected
            && let Some(best_pp) = ranked_facs
                .iter()
                .skip(MAX_SELECTED_MILLS)
                .filter(|x| x.3)
                .max_by(|a, b| {
                    let pa: i128 = reachable_by_fac[&a.0]
                        .iter()
                        .filter(|e| is_pulp_or_pellet(e.kind))
                        .map(|e| e.receipts.mantissa)
                        .sum();
                    let pb: i128 = reachable_by_fac[&b.0]
                        .iter()
                        .filter(|e| is_pulp_or_pellet(e.kind))
                        .map(|e| e.receipts.mantissa)
                        .sum();
                    pa.cmp(&pb).then_with(|| b.2.cmp(&a.2))
                })
        {
            selected_keys[MAX_SELECTED_MILLS - 1] = best_pp.0.clone();
        }
    }
    let selected_set: BTreeSet<String> = selected_keys.iter().cloned().collect();

    // Assign deterministic sealed haul cell per facility using private_tie_hash.
    let assign_cell = |fkey: &str| -> CellId {
        let h = private_tie_hash(mill_key.rank_key, fkey, 0xee);
        let idx = (u64::from_le_bytes(h[0..8].try_into().expect("8")) as usize)
            % mill_key.haul_cells.len();
        mill_key.haul_cells[idx]
    };

    // Assign alias groups and S0 node IDs for retained facilities.
    let mut fac_group_alias: BTreeMap<String, String> = BTreeMap::new();
    let mut fac_primary_node_id: BTreeMap<String, String> = BTreeMap::new();
    for (rank, fk) in selected_keys.iter().enumerate() {
        let entries = &reachable_by_fac[fk];
        let default_group = format!("{}-{:02}", spec.alias_prefix, rank + 1);
        let group = entries
            .iter()
            .find_map(|e| e.alias_override.clone())
            .unwrap_or(default_group);
        fac_group_alias.insert(fk.clone(), group.clone());
        let first_kind = entries
            .iter()
            .min_by_key(|e| product_rank(e.kind))
            .map(|e| e.kind)
            .expect("nonempty entries");
        let primary_id = if entries.len() > 1 {
            format!("{group}-{}", product_label(first_kind))
        } else {
            group
        };
        fac_primary_node_id.insert(fk.clone(), primary_id);
    }

    // Collect pre-perturbation retained sums and smallest selected cap per product.
    let mut retained_totals: BTreeMap<u8, (i128, u8, MeasUnit)> = BTreeMap::new();
    let mut min_selected_by_product: BTreeMap<u8, ExactQty> = BTreeMap::new();
    let mut min_selected_overall: Option<i128> = None;

    for fk in &selected_keys {
        for e in &reachable_by_fac[fk] {
            let pr = product_rank(e.kind);
            retained_totals
                .entry(pr)
                .and_modify(|(m, _, _)| *m += e.receipts.mantissa)
                .or_insert((e.receipts.mantissa, e.receipts.scale, e.receipts.unit));
            min_selected_by_product
                .entry(pr)
                .and_modify(|cur| {
                    if e.receipts.mantissa < cur.mantissa {
                        *cur = e.receipts;
                    }
                })
                .or_insert(e.receipts);
            min_selected_overall = Some(match min_selected_overall {
                Some(prev) => prev.min(e.receipts.mantissa),
                None => e.receipts.mantissa,
            });
        }
    }

    // Group unselected reachable entries into one AnalogFringe per (product, haul_cell).
    struct FringeAcc {
        kind: ProductClass,
        rem: i128,
        scale: u8,
        unit: MeasUnit,
        count: u32,
    }
    let mut fringe_acc: BTreeMap<(u8, CellId), FringeAcc> = BTreeMap::new();
    if !spec.drop_fringe_for_test {
        for (fk, entries) in &reachable_by_fac {
            if selected_set.contains(fk) {
                continue;
            }
            let cell = assign_cell(fk);
            for e in entries {
                let pr = product_rank(e.kind);
                fringe_acc
                    .entry((pr, cell))
                    .and_modify(|acc| {
                        acc.rem += e.receipts.mantissa;
                        acc.count += 1;
                    })
                    .or_insert(FringeAcc {
                        kind: e.kind,
                        rem: e.receipts.mantissa,
                        scale: e.receipts.scale,
                        unit: e.receipts.unit,
                        count: 1,
                    });
            }
        }
    }

    let mut fringe_totals: BTreeMap<u8, (i128, u8, MeasUnit)> = BTreeMap::new();
    for (&(pr, _), acc) in &fringe_acc {
        fringe_totals
            .entry(pr)
            .and_modify(|(m, _, _)| *m += acc.rem)
            .or_insert((acc.rem, acc.scale, acc.unit));
    }

    // Verify exact pre-perturbation partition conservation (`retained + fringe + out_of_radius == frame`).
    if let Err(r) = verify_partition_conservation(
        &retained_totals,
        &fringe_totals,
        &out_of_radius_map,
        &frame_totals,
    ) {
        audit
            .reasons
            .push("step 5 partition conservation failed (retained + fringe + out_of_radius != frame)".into());
        return (Err(r), audit);
    }

    // Perturb retained nodes and fringe rows on `[0.85, 0.98] ∪ [1.02, 1.15]` using Philox rank_key.
    let mut draw_counter: u64 = 0;
    let mut nodes: Vec<AnalogMillNode> = Vec::new();
    let mut tpo_outputs: Vec<TpoKeyedOutput> = Vec::new();
    let mut base_label = Label::public();
    for lbl in &inputs.labels {
        match base_label.join(lbl) {
            Ok(joined) => base_label = joined,
            Err(_) => {
                let r = ref_at(REF_218, "mills.label_join");
                return (Err(r), audit);
            }
        }
    }
    base_label.statutory.insert(StatutoryFlag::RealEntityAnalog);
    if inputs.uses_tpo {
        base_label.statutory.insert(StatutoryFlag::FiaTpoProtected);
    }

    for fk in &selected_keys {
        let cell = assign_cell(fk);
        let group = fac_group_alias[fk].clone();
        let mut entries = reachable_by_fac[fk].clone();
        entries.sort_by_key(|e| product_rank(e.kind));
        let multi = entries.len() > 1;
        for e in entries {
            let node_id = if multi {
                format!("{group}-{}", product_label(e.kind))
            } else {
                group.clone()
            };
            let u = draw_split_band(mill_key.rank_key, draw_counter);
            draw_counter += 1;
            let perturbed = perturb_qty(e.receipts, u);
            audit.pre_perturb_nodes.push(PrePerturbAllocation {
                alias: node_id.clone(),
                kind: e.kind,
                receipts: e.receipts,
                multiplier_ppm: (u * 1_000_000.0).round() as u64,
            });
            let mut outlets: BTreeSet<String> = BTreeSet::new();
            for target_fk in &e.residue_outlet_keys {
                if let Some(target_alias) = fac_primary_node_id.get(target_fk) {
                    outlets.insert(target_alias.clone());
                }
            }
            let (capacity, capacity_class) = match e.verified_cap {
                Some(vc) => (Some(vc.qty), vc.class),
                None => (None, EvidenceClass::Assumed),
            };
            if base_label
                .statutory
                .contains(&StatutoryFlag::FiaTpoProtected)
            {
                let origin = e.tpo_origin_override.unwrap_or_else(|| {
                    let mut ids = BTreeSet::new();
                    if let Some(cid) = e.tpo_cell_id {
                        ids.insert(cid);
                    }
                    TpoValueOrigin::PublishedCells {
                        cell_ids: ids,
                        allocated_by_non_tpo_weight: true,
                    }
                });
                tpo_outputs.push(TpoKeyedOutput {
                    output_id: node_id.clone(),
                    statutory: base_label.statutory.clone(),
                    origin,
                    sub_units: e.tpo_sub_units,
                });
            }
            nodes.push(AnalogMillNode {
                id: node_id,
                kind: e.kind,
                haul_cell: cell,
                facility_group: group.clone(),
                receipts: perturbed,
                receipt_year: e.year,
                receipt_class: e.receipt_class,
                capacity,
                capacity_class,
                opened_at: None,
                residue_outlets: outlets.into_iter().collect(),
            });
        }
    }
    nodes.sort_by(|a, b| a.id.cmp(&b.id));

    let mut fringe: Vec<AnalogFringe> = Vec::with_capacity(fringe_acc.len());
    for ((pr, cell), acc) in fringe_acc {
        let cap_qty = min_selected_by_product.get(&pr).copied().unwrap_or_else(|| {
            ExactQty::new(min_selected_overall.unwrap_or(acc.rem), acc.scale, acc.unit)
        });
        let raw_rem = ExactQty::new(acc.rem, acc.scale, acc.unit);
        audit.pre_perturb_fringe.push(PrePerturbFringe {
            kind: acc.kind,
            haul_cell: cell,
            remainder: raw_rem,
            facilities: acc.count,
            cap: cap_qty,
        });
        let u = draw_split_band(mill_key.rank_key, draw_counter);
        draw_counter += 1;
        fringe.push(AnalogFringe {
            kind: acc.kind,
            haul_cell: cell,
            remainder: perturb_qty(raw_rem, u),
            facilities: acc.count,
            cap: cap_qty,
        });
    }

    let mut out_of_radius: Vec<(ProductClass, ExactQty)> = Vec::new();
    for (pr, (m, scale, unit)) in out_of_radius_map {
        let kind = match pr {
            0 => ProductClass::Sawlog,
            1 => ProductClass::ChipNSaw,
            2 => ProductClass::Panelwood,
            3 => ProductClass::Pulpwood,
            4 => ProductClass::Pelletwood,
            _ => ProductClass::Biomass,
        };
        let qty = ExactQty::new(m, scale, unit);
        audit.pre_perturb_out_of_radius.push((kind, qty));
        out_of_radius.push((kind, qty));
    }

    // Resolve visible events: retained aliases (historical or post-as_of) + future openings
    // (future openings keep event row and contribute NO node at M0, B3D-WP-03-41).
    let mut future_aliases: BTreeMap<String, String> = BTreeMap::new();
    for (idx, fk) in future_open_facs.iter().enumerate() {
        future_aliases.insert(fk.clone(), format!("{}-Future-{:02}", spec.alias_prefix, idx + 1));
    }
    let mut out_events: Vec<AnalogMillEvent> = Vec::new();
    for ev in visible {
        let target_alias = if let Some(a) = fac_primary_node_id.get(&ev.facility_key) {
            Some(a.clone())
        } else if ev.kind == MillEventKind::Open && ev.at_utc() > as_of {
            future_aliases.get(&ev.facility_key).cloned()
        } else {
            None
        };
        if let Some(alias) = target_alias {
            match resolve_event(ev, alias, &inputs.mirrored_docs) {
                Ok(resolved) => out_events.push(resolved),
                Err(r) => {
                    audit.reasons.push(format!("event_doc_missing:{}", r.code().0));
                    return (Err(r), audit);
                }
            }
        }
    }
    out_events.sort_by(|a, b| {
        a.at.cmp(&b.at)
            .then_with(|| a.node.cmp(&b.node))
            .then_with(|| a.kind.cmp(&b.kind))
            .then_with(|| a.evidence.0.cmp(&b.evidence.0))
    });

    // BD-095 TPO inversion check (B3D-WP-03F-10: rules (a) & (b), REF_252).
    if base_label
        .statutory
        .contains(&StatutoryFlag::FiaTpoProtected)
        && let Err(r) = confidentiality::check_tpo_inversion(&tpo_outputs, &inputs.published_tpo)
    {
        audit.reasons.push("tpo_inversion_refused_252".into());
        return (Err(r), audit);
    }

    // LicenceSet join (INV-DATA-1).
    let mut sources = LicenceSet::empty();
    for ls in &inputs.licences {
        match join_sets(&sources, ls) {
            Ok(joined) => sources = joined,
            Err(r) => {
                audit.reasons.push(format!("licence_join_failed:{}", r.code().0));
                return (Err(r), audit);
            }
        }
    }

    let universe = AnalogMillUniverse {
        version: 1,
        id: spec.id.clone(),
        wedge: spec.wedge.clone(),
        as_of,
        nodes,
        fringe,
        out_of_radius,
        events: out_events,
        sources,
        label: base_label,
    };

    if let Err(r) = universe.validate() {
        audit.reasons.push("universe_validate_failed_218".into());
        return (Err(r), audit);
    }

    // BD-095 residual identity scan against custody dictionary before emitting/staging.
    let dict_owned: Option<Dictionary> = if inputs.dictionary.is_some() {
        None
    } else {
        let p = spec.custody_root.join("dictionary.toml");
        if p.is_file() {
            match confidentiality::load_dictionary(&p) {
                Ok(d) => Some(d),
                Err(r) => {
                    audit.reasons.push("dictionary_load_failed".into());
                    return (Err(r), audit);
                }
            }
        } else {
            None
        }
    };
    let dict_ref = inputs.dictionary.as_ref().or(dict_owned.as_ref());
    if let Some(dict) = dict_ref {
        let mut texts: Vec<(u64, &str)> = Vec::new();
        let mut rid = 1u64;
        texts.push((rid, universe.id.as_str()));
        rid += 1;
        texts.push((rid, universe.wedge.as_str()));
        rid += 1;
        for n in &universe.nodes {
            texts.push((rid, n.id.as_str()));
            rid += 1;
            texts.push((rid, n.facility_group.as_str()));
            rid += 1;
            for o in &n.residue_outlets {
                texts.push((rid, o.as_str()));
                rid += 1;
            }
        }
        for e in &universe.events {
            texts.push((rid, e.node.as_str()));
            rid += 1;
        }
        let scan_res = confidentiality::scan(texts, dict);
        let parcel_hits = scan_res.parcel_hits;
        let entity_hits = scan_res.entity_hits;
        let uncertain_hits = scan_res.uncertain_hits;
        audit.scan = scan_res;
        if parcel_hits > 0 {
            audit.disposition = Some(StagingDisposition::HeldUncertain);
            return (
                Err(ref_at(
                    REF_265,
                    &format!("mills.identity_scan.parcel_hits_{parcel_hits}"),
                )),
                audit,
            );
        }
        if entity_hits > 0 {
            audit.disposition = Some(StagingDisposition::HeldUncertain);
            return (
                Err(ref_at(
                    REF_266,
                    &format!("mills.identity_scan.entity_hits_{entity_hits}"),
                )),
                audit,
            );
        }
        if uncertain_hits > 0 {
            audit.disposition = Some(StagingDisposition::HeldUncertain);
        } else {
            audit.disposition = Some(StagingDisposition::Clean);
        }
    } else {
        audit.disposition = Some(StagingDisposition::Clean);
    }

    audit.conserved = true;
    (Ok(universe), audit)
}

/// Primary `BD-105` builder entry point (`build_universe`).
pub fn build_universe(
    spec: &UniverseSpec,
    inputs: &MillInputs,
    as_of: ForestTime,
) -> Result<(AnalogMillUniverse, MillAudit), Refusal> {
    let (res, audit) = build_universe_with_audit(spec, inputs, as_of);
    res.map(|u| (u, audit))
}

/// Stage `universe` under `<staging_root>/staging/FMT-MILLU-1/<cas_root>/payload.json` ONLY when
/// `audit.disposition == Some(StagingDisposition::Clean)`. Returns `Ok(None)` when held uncertain.
pub fn stage_universe(
    staging_root: &Path,
    universe: &AnalogMillUniverse,
    audit: &MillAudit,
) -> Result<Option<Digest32>, Refusal> {
    if audit.disposition != Some(StagingDisposition::Clean) {
        return Ok(None);
    }
    let bytes = encode(universe)?;
    let cas = crate::mirror::CasStore::new(staging_root.join("cas"));
    let root = cas.put_bytes(&bytes)?;
    let dir = crate::bin_dispatch::staging_dir("FMT-MILLU-1", &root, staging_root)?;
    fs::create_dir_all(&dir).map_err(|_| ref_at(fforest_core::refusal::REF_553, "mills.stage.mkdir"))?;
    fs::write(dir.join("payload.json"), &bytes)
        .map_err(|_| ref_at(fforest_core::refusal::REF_553, "mills.stage.write"))?;
    Ok(Some(root))
}

/// Helper matching `fforest-gym::millkey::derive_rank_key` for golden derivation verification.
pub fn derive_rank_key_from_seed(seed_root: &[u8; 16], sd: Digest32) -> PhiloxKey {
    let mut mat = [0u8; 48];
    mat[..16].copy_from_slice(seed_root);
    mat[16..].copy_from_slice(&sd.0);
    let derived = Digest32::derive(RANK_DOMAIN, &mat);
    let seed = u64::from_le_bytes(derived.0[0..8].try_into().expect("8"));
    let tile = u32::from_le_bytes(derived.0[8..12].try_into().expect("4"));
    PhiloxKey {
        seed,
        kernel: 0,
        tile,
    }
}

/// Deterministic comparison helper ordering two `ExactQty` values sharing `(scale, unit)`.
pub fn cmp_same_basis(a: ExactQty, b: ExactQty) -> Option<Ordering> {
    if a.scale == b.scale && a.unit == b.unit {
        Some(a.mantissa.cmp(&b.mantissa))
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering as AtomOrd};

    use fforest_core::data_contract::{MirrorReceipt, decode};
    use fforest_core::ids::TileId;
    use fforest_core::refusal::{REF_252, REF_330};
    use fforest_core::sha256::sha256;
    use fforest_core::time::{CivilDate, RecordTime, TimeEvidence, TimeSource};

    use crate::compile::mill_events::decode_mill_events_toml;
    use crate::confidentiality::parse_dictionary;

    static SEQ: AtomicU64 = AtomicU64::new(0);

    const FIXTURE_SEED_ROOT: [u8; 16] = [
        0x10, 0x21, 0x32, 0x43, 0x54, 0x65, 0x76, 0x87, 0x98, 0xa9, 0xba, 0xcb, 0xdc, 0xed, 0xfe,
        0x0f,
    ];
    const TON: MeasUnit = MeasUnit(21);
    const AS_OF_2026: i64 = 1_796_083_200_000_000; // 2026-12-01T00:00:00Z

    fn temp_custody(tag: &str) -> PathBuf {
        let n = SEQ.fetch_add(1, AtomOrd::Relaxed);
        let dir = std::env::temp_dir().join(format!(
            "fforest-mills-{tag}-{}-{n}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn write_fixture_key(
        custody_root: &Path,
        wedge: &str,
        as_of: ForestTime,
        seed_root: &[u8; 16],
        cells: Vec<CellId>,
    ) -> (PathBuf, MillRankKey) {
        let sd = scope_digest(wedge, as_of).unwrap();
        let key = MillRankKey {
            rank_key: derive_rank_key_from_seed(seed_root, sd),
            haul_cells: cells,
        };
        let path = mill_key_path(custody_root, wedge, as_of).unwrap();
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, encode_mill_rank_key(&key).unwrap()).unwrap();
        (path, key)
    }

    fn default_cells() -> Vec<CellId> {
        vec![
            CellId {
                tile: TileId { y: 31, x: -94 },
                row: 12,
                col: 34,
            },
            CellId {
                tile: TileId { y: 31, x: -93 },
                row: 5,
                col: 7,
            },
        ]
    }

    fn mk_rcpt(doc: &[u8]) -> (MirrorReceipt, Digest32) {
        let s = sha256(doc);
        let r = crate::mirror::CasStore::compute_root(doc).unwrap();
        let rcpt = MirrorReceipt {
            source_id: "tx.twc.warn".into(),
            tool: "curl:8.9.1".into(),
            argv: vec!["curl".into()],
            http_status: 200,
            headers_sha256: sha256(b"hdr"),
            body_bytes: doc.len() as u64,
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
        (rcpt, r)
    }

    fn mk_fac(id: &str, fips: &str, naics: &[&str], reachable: bool) -> FacilityRecord {
        FacilityRecord {
            raw_id: id.into(),
            jurisdiction: MillJurisdiction::Us(*b"TX"),
            county_fips: fips.into(),
            naics_codes: naics.iter().map(|s| (*s).to_owned()).collect(),
            is_eia_63c: false,
            is_woody_cogen: false,
            reachable,
            is_regional_bc_bber: false,
            weights: Vec::new(),
            verified_capacities: Vec::new(),
            residue_outlet_keys: Vec::new(),
            alias_override: None,
            tpo_origin_override: None,
            tpo_sub_units: BTreeSet::new(),
        }
    }

    fn fixture_2county(custody: &Path, state_saw_cap: u32) -> (UniverseSpec, MillInputs, ForestTime) {
        let as_of = ForestTime::from_micros(AS_OF_2026);
        let wedge = "Analog-SabinePine-01";
        write_fixture_key(custody, wedge, as_of, &FIXTURE_SEED_ROOT, default_cells());

        let close_doc = b"WARN 2026-01-10 mill-closed permanent closure";
        let (close_rcpt, close_cas) = mk_rcpt(close_doc);
        let mut docs = MirroredDocIndex::new();
        docs.insert(&close_rcpt, close_cas);

        let ev_toml = format!(
            "[[event]]\nfacility_key = \"priv-saw-closed\"\nkind = \"close\"\neffective_date = \"2026-06-01\"\ndocument_date = \"2026-04-01\"\navailable_date = \"2026-04-02\"\nsource_kind = \"warn\"\nreceipt_sha256 = \"{}\"\n",
            close_rcpt.content_sha256
        );
        let events = decode_mill_events_toml(ev_toml.as_bytes()).unwrap();

        let mut pub_tpo = PublishedTpoCells::default();
        pub_tpo.non_redacted.insert(
            "TX.SAW.2025".into(),
            BTreeSet::from(["48005.saw".into(), "48347.saw".into()]),
        );
        pub_tpo.non_redacted.insert(
            "TX.PULP.2025".into(),
            BTreeSet::from(["48005.pulp".into(), "48347.pulp".into()]),
        );

        let mut f_s1 = mk_fac("raw-s1", "48005", &["321113"], true);
        f_s1.residue_outlet_keys.push("priv-pulp-1".into());
        let f_s2 = mk_fac("raw-s2", "48347", &["321113"], true);
        let f_sc = mk_fac("raw-s-closed", "48005", &["321113"], true);
        let f_p1 = mk_fac("raw-p1", "48005", &["3221"], true);

        let crosswalk = BTreeMap::from([
            ("raw-s1".into(), "priv-saw-1".into()),
            ("raw-s2".into(), "priv-saw-2".into()),
            ("raw-s-closed".into(), "priv-saw-closed".into()),
            ("raw-p1".into(), "priv-pulp-1".into()),
        ]);

        // 1.00 M t/yr sawlog + 0.60 M t/yr pulpwood -> 0.50 / 0.50 / 0.60 M t/yr (in tons, scale 0).
        let receipts = vec![
            StateReceiptTotal {
                jurisdiction: MillJurisdiction::Us(*b"TX"),
                kind: ProductClass::Sawlog,
                year: 2025,
                total: ExactQty::new(1_000_000, 0, TON),
                tpo_cell_id: Some("TX.SAW.2025".into()),
                is_residue_or_origin: false,
                source_sha256: sha256(b"tpo-tx-saw-2025"),
            },
            StateReceiptTotal {
                jurisdiction: MillJurisdiction::Us(*b"TX"),
                kind: ProductClass::Pulpwood,
                year: 2025,
                total: ExactQty::new(600_000, 0, TON),
                tpo_cell_id: Some("TX.PULP.2025".into()),
                is_residue_or_origin: false,
                source_sha256: sha256(b"tpo-tx-pulp-2025"),
            },
            // Residue total excluded by step 3.
            StateReceiptTotal {
                jurisdiction: MillJurisdiction::Us(*b"TX"),
                kind: ProductClass::Sawlog,
                year: 2025,
                total: ExactQty::new(999_999, 0, TON),
                tpo_cell_id: None,
                is_residue_or_origin: true,
                source_sha256: sha256(b"tpo-residues"),
            },
        ];

        // County 48347 is Redacted (suppressed), passing under valid state cap `state_saw_cap`.
        let cbp_tables = vec![
            CbpCountTable {
                jurisdiction: MillJurisdiction::Us(*b"TX"),
                kind: ProductClass::Sawlog,
                year: 2025,
                counties: BTreeMap::from([
                    ("48005".into(), CountyCbpCap::Published(1)),
                    (
                        "48347".into(),
                        CountyCbpCap::RedactedOrAbsent { upper_bound: None },
                    ),
                ]),
                state_cap: StateCbpCap::Published(state_saw_cap),
                source_sha256: sha256(b"cbp-tx-saw-2025"),
            },
            CbpCountTable {
                jurisdiction: MillJurisdiction::Us(*b"TX"),
                kind: ProductClass::Pulpwood,
                year: 2025,
                counties: BTreeMap::from([("48005".into(), CountyCbpCap::Published(2))]),
                state_cap: StateCbpCap::Published(5),
                source_sha256: sha256(b"cbp-tx-pulp-2025"),
            },
        ];

        let dict = parse_dictionary(
            "fixture/dictionary.toml",
            b"[[entry]]\ntext = \"Georgia Pacific Lufkin\"\nclass = \"entity\"\n\n[[entry]]\ntext = \"John Doe Tract\"\nclass = \"parcel\"\n",
        )
        .unwrap();

        let mut spec = UniverseSpec::new("mill_universe_2county", wedge, custody, 777);
        spec.actual_euid = Some(777);
        let inputs = MillInputs {
            facilities: vec![f_s1, f_s2, f_sc, f_p1],
            crosswalk,
            receipts,
            cbp_tables,
            events,
            mirrored_docs: docs,
            licences: vec![LicenceSet::empty()],
            labels: vec![Label::public()],
            published_tpo: pub_tpo,
            dictionary: Some(dict),
            uses_tpo: true,
        };
        (spec, inputs, as_of)
    }

    fn fixture_fringe(custody: &Path) -> (UniverseSpec, MillInputs, ForestTime) {
        let as_of = ForestTime::from_micros(AS_OF_2026);
        let wedge = "Analog-SabinePine-01";
        let single_cell = vec![CellId {
            tile: TileId { y: 31, x: -94 },
            row: 1,
            col: 1,
        }];
        write_fixture_key(custody, wedge, as_of, &FIXTURE_SEED_ROOT, single_cell);

        // 8 reachable sawmills: 5 x 100 kt + 3 x 50 kt = 650 kt (650_000 t).
        let mut facilities = Vec::new();
        for i in 1..=5 {
            let mut f = mk_fac(&format!("saw-big-{i}"), "48005", &["321113"], true);
            f.weights.push((ProductClass::Sawlog, 2025, 100));
            facilities.push(f);
        }
        for i in 1..=3 {
            let mut f = mk_fac(&format!("saw-small-{i}"), "48005", &["321113"], true);
            f.weights.push((ProductClass::Sawlog, 2025, 50));
            facilities.push(f);
        }
        let receipts = vec![StateReceiptTotal {
            jurisdiction: MillJurisdiction::Us(*b"TX"),
            kind: ProductClass::Sawlog,
            year: 2025,
            total: ExactQty::new(650_000, 0, TON),
            tpo_cell_id: None,
            is_residue_or_origin: false,
            source_sha256: sha256(b"fringe-receipts"),
        }];
        let mut spec = UniverseSpec::new("mill_universe_fringe", wedge, custody, 777);
        spec.actual_euid = Some(777);
        let inputs = MillInputs {
            facilities,
            receipts,
            ..MillInputs::default()
        };
        (spec, inputs, as_of)
    }

    #[test]
    fn naics_map() {
        // 321113 without TPO split -> Sawlog Assumed.
        assert_eq!(
            map_naics_2022(&["321113".into()], false, false, false),
            vec![(ProductClass::Sawlog, true)]
        );
        // 321113 with TPO chip-n-saw split -> Sawlog + ChipNSaw.
        assert_eq!(
            map_naics_2022(&["321113".into()], true, false, false),
            vec![(ProductClass::Sawlog, false), (ProductClass::ChipNSaw, false)]
        );
        assert_eq!(
            map_naics_2022(&["321212".into()], false, false, false),
            vec![(ProductClass::Panelwood, false)]
        );
        assert_eq!(
            map_naics_2022(&["321219".into()], false, false, false),
            vec![(ProductClass::Panelwood, false)]
        );
        assert_eq!(
            map_naics_2022(&["3221".into()], false, false, false),
            vec![(ProductClass::Pulpwood, false)]
        );
        assert_eq!(
            map_naics_2022(&[], false, true, false),
            vec![(ProductClass::Pelletwood, false)]
        );
        assert_eq!(
            map_naics_2022(&[], false, false, true),
            vec![(ProductClass::Biomass, false)]
        );
    }

    #[test]
    fn multiclass_split() {
        let custody = temp_custody("multiclass");
        let as_of = ForestTime::from_micros(AS_OF_2026);
        write_fixture_key(&custody, "Wedge-1", as_of, &FIXTURE_SEED_ROOT, default_cells());
        let f = mk_fac("fac-combo", "48005", &["321113", "3221"], true);
        let receipts = vec![
            StateReceiptTotal {
                jurisdiction: MillJurisdiction::Us(*b"TX"),
                kind: ProductClass::Sawlog,
                year: 2025,
                total: ExactQty::new(300_000, 0, TON),
                tpo_cell_id: None,
                is_residue_or_origin: false,
                source_sha256: sha256(b"s"),
            },
            StateReceiptTotal {
                jurisdiction: MillJurisdiction::Us(*b"TX"),
                kind: ProductClass::Pulpwood,
                year: 2025,
                total: ExactQty::new(200_000, 0, TON),
                tpo_cell_id: None,
                is_residue_or_origin: false,
                source_sha256: sha256(b"p"),
            },
        ];
        let mut spec = UniverseSpec::new("u-mc", "Wedge-1", &custody, 1);
        spec.actual_euid = Some(1);
        let (univ, _) = build_universe(
            &spec,
            &MillInputs {
                facilities: vec![f],
                receipts,
                ..MillInputs::default()
            },
            as_of,
        )
        .unwrap();
        assert_eq!(univ.nodes.len(), 2);
        assert_eq!(univ.nodes[0].id, "Analog-Mill-01-Pulpwood");
        assert_eq!(univ.nodes[1].id, "Analog-Mill-01-Sawlog");
        assert_eq!(univ.nodes[0].facility_group, "Analog-Mill-01");
        assert_eq!(univ.nodes[1].facility_group, "Analog-Mill-01");
        assert_eq!(univ.nodes[0].haul_cell, univ.nodes[1].haul_cell);
        let _ = fs::remove_dir_all(&custody);
    }

    #[test]
    fn mill_universe_2county() {
        let custody = temp_custody("2county");
        let (spec, inputs, as_of) = fixture_2county(&custody, 2);
        let (univ, audit) = build_universe(&spec, &inputs, as_of).unwrap();
        assert!(audit.conserved);
        // Closed mill dropped -> 3 aliases remain (2 sawlog @ 0.50 M + 1 pulpwood @ 0.60 M).
        assert_eq!(univ.nodes.len(), 3);
        let mut pre: Vec<i128> = audit.pre_perturb_nodes.iter().map(|n| n.receipts.mantissa).collect();
        pre.sort();
        assert_eq!(pre, vec![500_000, 500_000, 600_000]);
        // Suppressed county 48347 recorded in private audit and passed under valid state cap 2.
        let saw_grp = audit.groups.iter().find(|g| g.kind == ProductClass::Sawlog).unwrap();
        assert_eq!(saw_grp.missing_county_fips, vec!["48347"]);
        assert_eq!(saw_grp.count_cap_state, CountCapState::Verified);
        assert!(univ.label.statutory.contains(&StatutoryFlag::RealEntityAnalog));
        assert!(univ.label.statutory.contains(&StatutoryFlag::FiaTpoProtected));

        // State cap breach (cap = 1 < 2 active sawmills) -> 271 with failed audit preserved.
        let (spec_b, inputs_b, _) = fixture_2county(&custody, 1);
        let (res_b, audit_b) = build_universe_with_audit(&spec_b, &inputs_b, as_of);
        assert_eq!(res_b.unwrap_err().code(), REF_271);
        assert!(!audit_b.conserved);
        assert_eq!(audit_b.groups[0].count_cap_state, CountCapState::Breached);

        // Removing a nonzero allocated row before step 4 -> 271.
        let mut spec_drop = spec.clone();
        spec_drop.drop_allocated_for_test = Some("priv-saw-1".into());
        let (res_d, audit_d) = build_universe_with_audit(&spec_drop, &inputs, as_of);
        assert_eq!(res_d.unwrap_err().code(), REF_271);
        assert!(!audit_d.conserved);

        // Planted real company name -> 266 without leaking dictionary token.
        let mut inputs_real = inputs.clone();
        inputs_real.facilities[0].alias_override = Some("Georgia Pacific Lufkin".into());
        let err_266 = build_universe(&spec, &inputs_real, as_of).unwrap_err();
        assert_eq!(err_266.code(), REF_266);
        assert_eq!(err_266.exit().0, 7);
        let where_s = err_266.where_().as_str();
        assert!(!where_s.to_ascii_lowercase().contains("georgia"));
        assert!(!where_s.to_ascii_lowercase().contains("lufkin"));
        let _ = fs::remove_dir_all(&custody);
    }

    #[test]
    fn mill_universe_fringe() {
        let custody = temp_custody("fringe");
        let (spec, inputs, as_of) = fixture_fringe(&custody);
        let (univ, audit) = build_universe(&spec, &inputs, as_of).unwrap();
        assert_eq!(univ.nodes.len(), 5);
        assert_eq!(univ.fringe.len(), 1);
        assert_eq!(univ.fringe[0].facilities, 3);
        assert_eq!(univ.fringe[0].cap.mantissa, 100_000);
        assert_eq!(audit.pre_perturb_fringe[0].remainder.mantissa, 150_000);
        assert_eq!(audit.pre_perturb_fringe[0].facilities, 3);
        assert_eq!(audit.pre_perturb_fringe[0].cap.mantissa, 100_000);

        // Verify r6_P5_checks.py §19.3 HHI bounds on the unperturbed frame.
        let (true_hhi, lo, hi, trunc) =
            compute_hhi_bounds(&[100; 5], 150, 100, &[100, 100, 100, 100, 100, 50, 50, 50]);
        assert!((true_hhi - 1360.95).abs() < 0.01);
        assert!((lo - 1183.43).abs() < 0.01);
        assert!((hi - 1479.29).abs() < 0.01);
        assert!((trunc - 2000.0).abs() < 0.01);
        assert!(lo <= true_hhi && true_hhi <= hi);

        // Dropping fringe row -> 271.
        let mut spec_drop = spec;
        spec_drop.drop_fringe_for_test = true;
        let (res, bad_audit) = build_universe_with_audit(&spec_drop, &inputs, as_of);
        assert_eq!(res.unwrap_err().code(), REF_271);
        assert!(!bad_audit.conserved);
        let _ = fs::remove_dir_all(&custody);
    }

    #[test]
    fn receipts_not_capacity() {
        let custody = temp_custody("rnc");
        let as_of = ForestTime::from_micros(AS_OF_2026);
        write_fixture_key(&custody, "Wedge-RNC", as_of, &FIXTURE_SEED_ROOT, default_cells());

        let build_one = |cap: Option<i128>| -> (AnalogMillUniverse, Digest32) {
            let mut f = mk_fac("fac-1", "48005", &["321113"], true);
            if let Some(c) = cap {
                f.verified_capacities.push((
                    ProductClass::Sawlog,
                    VerifiedCapacity {
                        qty: ExactQty::new(c, 2, TON),
                        class: EvidenceClass::Measured,
                    },
                ));
            }
            let mut spec = UniverseSpec::new("receipts_not_capacity", "Wedge-RNC", &custody, 1);
            spec.actual_euid = Some(1);
            let inputs = MillInputs {
                facilities: vec![f],
                receipts: vec![StateReceiptTotal {
                    jurisdiction: MillJurisdiction::Us(*b"TX"),
                    kind: ProductClass::Sawlog,
                    year: 2025,
                    // 100.00 kt (scale 2).
                    total: ExactQty::new(10_000, 2, TON),
                    tpo_cell_id: None,
                    is_residue_or_origin: false,
                    source_sha256: sha256(b"rnc"),
                }],
                ..MillInputs::default()
            };
            let (u, _) = build_universe(&spec, &inputs, as_of).unwrap();
            let d = crate::mirror::CasStore::compute_root(&encode(&u).unwrap()).unwrap();
            (u, d)
        };

        let (u50, d50) = build_one(Some(20_000)); // 200.00 kt (50% util)
        let (u95, d95) = build_one(Some(10_526)); // 105.26 kt (95% util)
        let (unone, dnone) = build_one(None);

        assert_ne!(d50, d95);
        assert_ne!(d50, dnone);
        assert_ne!(d95, dnone);
        assert_eq!(u50.nodes[0].capacity, Some(ExactQty::new(20_000, 2, TON)));
        assert_eq!(u95.nodes[0].capacity, Some(ExactQty::new(10_526, 2, TON)));
        assert_eq!(unone.nodes[0].capacity, None);
        let _ = fs::remove_dir_all(&custody);
    }

    #[test]
    fn largest_remainder_ties_by_private_key() {
        let k1 = PhiloxKey { seed: 1, kernel: 0, tile: 0 };
        let k2 = PhiloxKey { seed: 99, kernel: 0, tile: 7 };
        let items1 = [
            ("a", 1u64, private_tie_hash(k1, "a", 0)),
            ("b", 1u64, private_tie_hash(k1, "b", 0)),
            ("c", 1u64, private_tie_hash(k1, "c", 0)),
        ];
        let alloc1 = allocate_largest_remainder(10, &items1).unwrap();
        assert_eq!(alloc1.iter().sum::<i128>(), 10);
        assert_eq!(alloc1.iter().filter(|&&v| v == 4).count(), 1);
        assert_eq!(alloc1.iter().filter(|&&v| v == 3).count(), 2);

        // Permuting input order gives the same facility the extra quantum.
        let items1_rev = [items1[2], items1[0], items1[1]];
        let alloc1_rev = allocate_largest_remainder(10, &items1_rev).unwrap();
        assert_eq!(alloc1_rev, vec![alloc1[2], alloc1[0], alloc1[1]]);

        // Check sum exactness on another key.
        let items2 = [
            ("a", 1u64, private_tie_hash(k2, "a", 0)),
            ("b", 1u64, private_tie_hash(k2, "b", 0)),
            ("c", 1u64, private_tie_hash(k2, "c", 0)),
        ];
        assert_eq!(allocate_largest_remainder(10, &items2).unwrap().iter().sum::<i128>(), 10);
    }

    #[test]
    fn equal_weights_assumed() {
        let custody = temp_custody("eq-wt");
        let as_of = ForestTime::from_micros(AS_OF_2026);
        write_fixture_key(&custody, "W", as_of, &FIXTURE_SEED_ROOT, default_cells());
        let mut f1 = mk_fac("f1", "48005", &["3221"], true);
        f1.weights.push((ProductClass::Pulpwood, 2025, 900));
        let f2 = mk_fac("f2", "48005", &["3221"], true); // missing 2025 weight -> incomplete coverage!
        let mut spec = UniverseSpec::new("u", "W", &custody, 1);
        spec.actual_euid = Some(1);
        let (univ, audit) = build_universe(
            &spec,
            &MillInputs {
                facilities: vec![f1, f2],
                receipts: vec![StateReceiptTotal {
                    jurisdiction: MillJurisdiction::Us(*b"TX"),
                    kind: ProductClass::Pulpwood,
                    year: 2025,
                    total: ExactQty::new(400_000, 0, TON),
                    tpo_cell_id: None,
                    is_residue_or_origin: false,
                    source_sha256: sha256(b"p"),
                }],
                ..MillInputs::default()
            },
            as_of,
        )
        .unwrap();
        assert!(!audit.groups[0].weighted_by_coverage);
        assert!(univ.nodes.iter().all(|n| n.receipt_class == EvidenceClass::Assumed));
        assert!(audit.pre_perturb_nodes.iter().all(|n| n.receipts.mantissa == 200_000));
        let _ = fs::remove_dir_all(&custody);
    }

    #[test]
    fn pulp_pellet_replacement() {
        let custody = temp_custody("pp-replace");
        let as_of = ForestTime::from_micros(AS_OF_2026);
        write_fixture_key(&custody, "W", as_of, &FIXTURE_SEED_ROOT, default_cells());
        let mut facs = Vec::new();
        for i in 1..=5 {
            let mut f = mk_fac(&format!("saw-{i}"), "48005", &["321113"], true);
            f.weights.push((ProductClass::Sawlog, 2025, 100 + i));
            facs.push(f);
        }
        let mut p_small = mk_fac("pulp-small", "48005", &["3221"], true);
        p_small.weights.push((ProductClass::Pulpwood, 2025, 10));
        let mut p_big = mk_fac("pellet-big", "48005", &[], true);
        p_big.is_eia_63c = true;
        p_big.weights.push((ProductClass::Pelletwood, 2025, 40));
        facs.push(p_small);
        facs.push(p_big);

        let mut spec = UniverseSpec::new("u", "W", &custody, 1);
        spec.actual_euid = Some(1);
        let (univ, audit) = build_universe(
            &spec,
            &MillInputs {
                facilities: facs,
                receipts: vec![
                    StateReceiptTotal {
                        jurisdiction: MillJurisdiction::Us(*b"TX"),
                        kind: ProductClass::Sawlog,
                        year: 2025,
                        total: ExactQty::new(515_000, 0, TON),
                        tpo_cell_id: None,
                        is_residue_or_origin: false,
                        source_sha256: sha256(b"saw"),
                    },
                    StateReceiptTotal {
                        jurisdiction: MillJurisdiction::Us(*b"TX"),
                        kind: ProductClass::Pulpwood,
                        year: 2025,
                        total: ExactQty::new(10_000, 0, TON),
                        tpo_cell_id: None,
                        is_residue_or_origin: false,
                        source_sha256: sha256(b"pulp"),
                    },
                    StateReceiptTotal {
                        jurisdiction: MillJurisdiction::Us(*b"TX"),
                        kind: ProductClass::Pelletwood,
                        year: 2025,
                        total: ExactQty::new(40_000, 0, TON),
                        tpo_cell_id: None,
                        is_residue_or_origin: false,
                        source_sha256: sha256(b"pellet"),
                    },
                ],
                ..MillInputs::default()
            },
            as_of,
        )
        .unwrap();
        assert!(audit.conserved);
        assert_eq!(univ.nodes.len(), 5);
        assert_eq!(
            univ.nodes.iter().filter(|n| n.kind == ProductClass::Sawlog).count(),
            4
        );
        assert_eq!(
            univ.nodes.iter().filter(|n| n.kind == ProductClass::Pelletwood).count(),
            1
        );
        let _ = fs::remove_dir_all(&custody);
    }

    #[test]
    fn split_band_draws() {
        let rk = PhiloxKey { seed: 42, kernel: 0, tile: 7 };
        for i in 0..2_000 {
            let u = draw_split_band(rk, i);
            let ok = (0.85..=0.98).contains(&u) || (1.02..=1.15).contains(&u);
            assert!(ok, "draw {u} outside split band at {i}");
        }
    }

    #[test]
    fn no_private_fields_cross() {
        let custody = temp_custody("no-priv");
        let (spec, inputs, as_of) = fixture_2county(&custody, 2);
        let (univ, audit) = build_universe(&spec, &inputs, as_of).unwrap();
        let json = String::from_utf8(encode(&univ).unwrap()).unwrap();
        for secret in [
            "raw-s1",
            "raw-s2",
            "raw-s-closed",
            "raw-p1",
            "priv-saw-1",
            "priv-saw-2",
            "priv-saw-closed",
            "priv-pulp-1",
            "48005",
            "48347",
            "Georgia",
            "Lufkin",
        ] {
            assert!(!json.contains(secret), "private token {secret} leaked in {json}");
        }
        for pre in &audit.pre_perturb_nodes {
            let emitted = univ.nodes.iter().find(|n| n.id == pre.alias).unwrap();
            assert_ne!(emitted.receipts.mantissa, pre.receipts.mantissa);
        }
        let _ = fs::remove_dir_all(&custody);
    }

    #[test]
    fn receipt_projection_contract() {
        let custody = temp_custody("proj");
        let (spec, inputs, as_of) = fixture_2county(&custody, 2);
        let (univ, _) = build_universe(&spec, &inputs, as_of).unwrap();
        let valid_ids: BTreeSet<&str> = univ.nodes.iter().map(|n| n.id.as_str()).collect();
        for n in &univ.nodes {
            assert_eq!(n.receipts.unit, TON);
            assert_eq!(n.receipts.scale, 0);
            assert_eq!(n.capacity, None);
            for outlet in &n.residue_outlets {
                assert!(valid_ids.contains(outlet.as_str()));
                assert!(outlet.starts_with("Analog-Mill-"));
            }
        }
        assert!(univ.nodes.iter().any(|n| !n.residue_outlets.is_empty()));
        let _ = fs::remove_dir_all(&custody);
    }

    #[test]
    fn future_opening_no_node() {
        let custody = temp_custody("future-open");
        let (spec, mut inputs, as_of) = fixture_2county(&custody, 2);
        let open_doc = b"SEC 8-K announcing new sawmill opening 2027-06-01";
        let (rcpt, cas) = mk_rcpt(open_doc);
        inputs.mirrored_docs.insert(&rcpt, cas);
        let ev_toml = format!(
            "[[event]]\nfacility_key = \"priv-future-1\"\nkind = \"open\"\neffective_date = \"2027-06-01\"\ndocument_date = \"2026-10-01\"\navailable_date = \"2026-10-02\"\nsource_kind = \"sec_8k\"\nreceipt_sha256 = \"{}\"\n",
            rcpt.content_sha256
        );
        inputs.events.extend(decode_mill_events_toml(ev_toml.as_bytes()).unwrap());
        inputs.facilities.push(mk_fac("priv-future-1", "48005", &["321113"], true));

        let (univ, _) = build_universe(&spec, &inputs, as_of).unwrap();
        // Still only 3 nodes (future opening adds NO node at M0, B3D-WP-03-41).
        assert_eq!(univ.nodes.len(), 3);
        // Event row IS retained with CAS root evidence.
        assert_eq!(univ.events.len(), 1);
        assert_eq!(univ.events[0].kind, MillEventKind::Open);
        assert_eq!(univ.events[0].evidence, cas);
        assert_eq!(univ.events[0].document, CivilDate::new(2026, 10, 1).unwrap());
        let _ = fs::remove_dir_all(&custody);
    }

    #[test]
    fn millkey_decode_golden() {
        // Matches fforest-gym::millkey::tests::{rank_key_golden, p8_golden} byte-for-byte (BD-080).
        let custody = temp_custody("mk-golden");
        let as_of = ForestTime::from_micros(AS_OF_2026);
        let wedge = "Analog-SabinePine-01";
        let p8 = scope_p8_bytes(wedge, as_of).unwrap();
        assert_eq!(
            std::str::from_utf8(&p8).unwrap(),
            "[\"Analog-SabinePine-01\",1796083200000000]"
        );
        let sd = scope_digest(wedge, as_of).unwrap();
        assert_eq!(sd, Digest32::derive("FMT-MILLKEY-1/scope", &p8));

        let (path, expected) =
            write_fixture_key(&custody, wedge, as_of, &FIXTURE_SEED_ROOT, default_cells());
        let decoy = custody.join("millkey").join("0000000000000000000000000000000000000000000000000000000000000000.json");
        fs::write(&decoy, b"not-json").unwrap();

        let loaded = read_mill_key_from(&custody, wedge, as_of, Some(42), 42).unwrap();
        assert_eq!(loaded, expected);
        assert_eq!(loaded.rank_key.kernel, 0);
        let raw = fs::read(&path).unwrap();
        assert!(
            std::str::from_utf8(&raw)
                .unwrap()
                .starts_with("{\"haul_cells\":[{\"col\":34,\"row\":12,\"tile\":{\"x\":-94,\"y\":31}},{\"col\":7,\"row\":5,\"tile\":{\"x\":-93,\"y\":31}}],\"rank_key\":{\"kernel\":0,\"seed\":")
        );
        let _ = fs::remove_dir_all(&custody);
    }

    #[test]
    fn millkey_scope_independent_of_manifest() {
        let custody = temp_custody("mk-scope");
        let as_of = ForestTime::from_micros(AS_OF_2026);
        let wedge = "Analog-SabinePine-01";
        let (p1, k1) = write_fixture_key(&custody, wedge, as_of, &FIXTURE_SEED_ROOT, default_cells());
        let p2 = mill_key_path(&custody, wedge, as_of).unwrap();
        assert_eq!(p1, p2);
        // Manifest analog_mill_universe binding is NOT part of scope_digest (B3D-WP-03-89).
        let r1 = read_mill_key_from(&custody, wedge, as_of, Some(7), 7).unwrap();
        let r2 = read_mill_key_from(&custody, wedge, as_of, Some(7), 7).unwrap();
        assert_eq!(r1, k1);
        assert_eq!(r2, k1);
        let _ = fs::remove_dir_all(&custody);
    }

    #[test]
    fn keyed_step_mirror_only_330() {
        let custody = temp_custody("role-330");
        let (mut spec, inputs, as_of) = fixture_2county(&custody, 2);
        spec.expected_mirror_uid = 9999;
        spec.actual_euid = Some(1000);
        // Remove key file to prove 330 fires BEFORE any file read (never 267!).
        let _ = fs::remove_dir_all(&custody);
        let err = build_universe(&spec, &inputs, as_of).unwrap_err();
        assert_eq!(err.code(), REF_330);
        assert_eq!(err.exit().0, 7);
    }

    #[test]
    fn identity_scan_before_staging() {
        let custody = temp_custody("id-scan");
        let (spec, mut inputs, as_of) = fixture_2county(&custody, 2);

        // 1. Exact entity hit -> 266 before staging.
        inputs.facilities[0].alias_override = Some("Georgia Pacific Lufkin".into());
        assert_eq!(build_universe(&spec, &inputs, as_of).unwrap_err().code(), REF_266);

        // 2. Exact parcel hit -> 265 before staging.
        inputs.facilities[0].alias_override = Some("John Doe Tract".into());
        assert_eq!(build_universe(&spec, &inputs, as_of).unwrap_err().code(), REF_265);

        // 3. Proper 2-token sub-run of 3-token entry -> held uncertain (stage_universe writes nothing).
        inputs.facilities[0].alias_override = Some("Georgia Pacific".into());
        let (univ, audit) = build_universe(&spec, &inputs, as_of).unwrap();
        assert_eq!(audit.disposition, Some(StagingDisposition::HeldUncertain));
        let summary = audit.agent_summary();
        assert_eq!(summary.entity_hits, 0);
        assert!(summary.uncertain_hits > 0);
        assert!(!summary.redacted_row_ids.is_empty());
        let stage_dir = custody.join("stage_probe");
        assert_eq!(stage_universe(&stage_dir, &univ, &audit).unwrap(), None);
        assert!(!stage_dir.join("staging").exists());
        let _ = fs::remove_dir_all(&custody);
    }

    #[test]
    fn tpo_inversion_252() {
        let custody = temp_custody("tpo-252");
        let (spec, mut inputs, as_of) = fixture_2county(&custody, 2);

        // Rule (a): planted node computed from one mill's TPO record -> 252.
        inputs.facilities[0].tpo_origin_override = Some(TpoValueOrigin::MillLevelRecord);
        let e1 = build_universe(&spec, &inputs, as_of).unwrap_err();
        assert_eq!(e1.code(), REF_252);
        assert_eq!(e1.exit().0, 7);

        // Rule (b): two overlapping aggregates differencing to less than one published cell -> 252.
        let (spec2, mut inputs2, _) = fixture_2county(&custody, 2);
        inputs2.facilities[0].tpo_sub_units =
            BTreeSet::from(["48005.saw".into(), "48347.saw".into()]);
        inputs2.facilities[1].tpo_sub_units = BTreeSet::from(["48005.saw".into()]);
        let e2 = build_universe(&spec2, &inputs2, as_of).unwrap_err();
        assert_eq!(e2.code(), REF_252);
        let _ = fs::remove_dir_all(&custody);
    }

    #[test]
    fn allocated_share_passes_tpo() {
        let custody = temp_custody("tpo-ok");
        let (spec, inputs, as_of) = fixture_2county(&custody, 2);
        let (univ, audit) = build_universe(&spec, &inputs, as_of).unwrap();
        assert!(audit.conserved);
        assert!(univ.label.statutory.contains(&StatutoryFlag::FiaTpoProtected));
        let _ = fs::remove_dir_all(&custody);
    }

    #[test]
    fn prop_conservation() {
        let custody = temp_custody("prop-cons");
        let as_of = ForestTime::from_micros(AS_OF_2026);
        write_fixture_key(&custody, "W-PROP", as_of, &FIXTURE_SEED_ROOT, default_cells());
        let key = [0x105u32, 0xc0a5u32];
        for case in 0u32..40 {
            let blk = philox4x32_10([case, 0, 0, 0], key);
            let n_fac = 1 + (blk[0] % 12) as usize;
            let total = 10_000 + i128::from(blk[1] % 2_000_000);
            let mut facs = Vec::with_capacity(n_fac);
            for i in 0..n_fac {
                let fb = philox4x32_10([case, i as u32 + 1, 0, 0], key);
                let reachable = !fb[0].is_multiple_of(4);
                let mut f = mk_fac(&format!("fac-{case}-{i}"), "48005", &["321113"], reachable);
                f.weights.push((ProductClass::Sawlog, 2025, 1 + u64::from(fb[1] % 500)));
                facs.push(f);
            }
            let mut spec = UniverseSpec::new("u", "W-PROP", &custody, 1);
            spec.actual_euid = Some(1);
            let (_, audit) = build_universe(
                &spec,
                &MillInputs {
                    facilities: facs,
                    receipts: vec![StateReceiptTotal {
                        jurisdiction: MillJurisdiction::Us(*b"TX"),
                        kind: ProductClass::Sawlog,
                        year: 2025,
                        total: ExactQty::new(total, 0, TON),
                        tpo_cell_id: None,
                        is_residue_or_origin: false,
                        source_sha256: sha256(b"p"),
                    }],
                    ..MillInputs::default()
                },
                as_of,
            )
            .unwrap();
            let ret: i128 = audit.pre_perturb_nodes.iter().map(|n| n.receipts.mantissa).sum();
            let frg: i128 = audit.pre_perturb_fringe.iter().map(|f| f.remainder.mantissa).sum();
            let oor: i128 = audit.pre_perturb_out_of_radius.iter().map(|(_, q)| q.mantissa).sum();
            assert_eq!(ret + frg + oor, total);
            assert!(within_conservation_tolerance(total, audit.groups[0].allocated.mantissa));
        }
        let _ = fs::remove_dir_all(&custody);
    }

    #[test]
    fn prop_split_band_mean() {
        let rk = PhiloxKey {
            seed: 0xfeed_face_cafe_beef,
            kernel: 0,
            tile: 105,
        };
        let n = 100_000u64;
        let mut sum = 0.0f64;
        for i in 0..n {
            let u = draw_split_band(rk, i);
            assert!(u <= 0.98 || u >= 1.02, "draw {u} fell inside (0.98, 1.02)");
            assert!((0.85..=1.15).contains(&u), "draw {u} out of bounds");
            sum += u;
        }
        let mean = sum / (n as f64);
        assert!((mean - 1.0).abs() <= 0.001, "sample mean {mean} drifted > 0.001 from 1.0");
    }

    #[test]
    fn prop_input_order_invariant() {
        let custody = temp_custody("prop-order");
        let (spec, inputs, as_of) = fixture_2county(&custody, 2);
        let (base, _) = build_universe(&spec, &inputs, as_of).unwrap();
        let base_bytes = encode(&base).unwrap();

        let perms = [
            [3, 2, 1, 0],
            [1, 3, 0, 2],
            [2, 0, 3, 1],
            [0, 3, 2, 1],
            [2, 3, 1, 0],
        ];
        for perm in perms {
            let mut shuffled = inputs.clone();
            shuffled.facilities = perm.iter().map(|&i| inputs.facilities[i].clone()).collect();
            shuffled.receipts.reverse();
            let (u, _) = build_universe(&spec, &shuffled, as_of).unwrap();
            assert_eq!(encode(&u).unwrap(), base_bytes);
        }
        let _ = fs::remove_dir_all(&custody);
    }

    #[test]
    fn prop_seed_replay() {
        let c1 = temp_custody("prop-seed-1");
        let c2 = temp_custody("prop-seed-2");
        let (s1, i1, as_of) = fixture_2county(&c1, 2);
        let (u1a, _) = build_universe(&s1, &i1, as_of).unwrap();
        let (u1b, _) = build_universe(&s1, &i1, as_of).unwrap();
        assert_eq!(encode(&u1a).unwrap(), encode(&u1b).unwrap());

        let (s2, i2, _) = fixture_2county(&c2, 2);
        let alt_seed = [0xffu8; 16];
        write_fixture_key(&c2, &s2.wedge, as_of, &alt_seed, default_cells());
        let (u2, audit2) = build_universe(&s2, &i2, as_of).unwrap();
        assert!(audit2.conserved);
        assert_ne!(encode(&u1a).unwrap(), encode(&u2).unwrap());
        // Canonical decode round-trip of emitted artifact.
        let back: AnalogMillUniverse = decode(&encode(&u2).unwrap()).unwrap();
        assert_eq!(back, u2);
        let _ = fs::remove_dir_all(&c1);
        let _ = fs::remove_dir_all(&c2);
    }

    #[test]
    fn golden_fixtures_deterministic_and_verified() {
        let custody = temp_custody("goldens");
        let (s2, i2, as_of) = fixture_2county(&custody, 2);
        let (u2, _) = build_universe(&s2, &i2, as_of).unwrap();
        let b2 = encode(&u2).unwrap();
        let d2 = crate::mirror::CasStore::compute_root(&b2).unwrap();

        let (sf, if_, _) = fixture_fringe(&custody);
        let (uf, _) = build_universe(&sf, &if_, as_of).unwrap();
        let bf = encode(&uf).unwrap();
        let df = crate::mirror::CasStore::compute_root(&bf).unwrap();

        // Also build receipts_not_capacity fixtures (50% util = 200.00 kt, 95% util = 105.26 kt, None).
        let c_rnc = temp_custody("goldens-rnc");
        write_fixture_key(&c_rnc, "Wedge-RNC", as_of, &FIXTURE_SEED_ROOT, default_cells());
        let rnc_one = |cap: Option<i128>| -> (Vec<u8>, Digest32) {
            let mut f = mk_fac("fac-1", "48005", &["321113"], true);
            if let Some(c) = cap {
                f.verified_capacities.push((
                    ProductClass::Sawlog,
                    VerifiedCapacity {
                        qty: ExactQty::new(c, 2, TON),
                        class: EvidenceClass::Measured,
                    },
                ));
            }
            let mut spec = UniverseSpec::new("receipts_not_capacity", "Wedge-RNC", &c_rnc, 777);
            spec.actual_euid = Some(777);
            let inputs = MillInputs {
                facilities: vec![f],
                receipts: vec![StateReceiptTotal {
                    jurisdiction: MillJurisdiction::Us(*b"TX"),
                    kind: ProductClass::Sawlog,
                    year: 2025,
                    total: ExactQty::new(10_000, 2, TON),
                    tpo_cell_id: None,
                    is_residue_or_origin: false,
                    source_sha256: sha256(b"rnc"),
                }],
                ..MillInputs::default()
            };
            let (u, _) = build_universe(&spec, &inputs, as_of).unwrap();
            let b = encode(&u).unwrap();
            let d = crate::mirror::CasStore::compute_root(&b).unwrap();
            (b, d)
        };
        let (br50, dr50) = rnc_one(Some(20_000));
        let (br95, dr95) = rnc_one(Some(10_526));
        let (brn, drn) = rnc_one(None);

        assert_eq!(decode::<AnalogMillUniverse>(&b2).unwrap(), u2);
        assert_eq!(decode::<AnalogMillUniverse>(&bf).unwrap(), uf);
        assert_ne!(d2, df);
        assert_ne!(dr50, dr95);
        assert_ne!(dr50, drn);
        assert_eq!(
            b2.as_slice(),
            include_bytes!("../../tests/golden/mill_universe/mill_universe_2county.json")
        );
        assert_eq!(
            d2.to_string(),
            "06a0aa692e3c195cb7cf93aa9d8595703b9aae3d740ad54f4e4704489b7a3ff6"
        );
        assert_eq!(
            bf.as_slice(),
            include_bytes!("../../tests/golden/mill_universe/mill_universe_fringe.json")
        );
        assert_eq!(
            df.to_string(),
            "e4914779061abfdb42ef97fef0b08af223018433b8231d8a8f7e3cea880cb2f1"
        );
        assert_eq!(
            br50.as_slice(),
            include_bytes!("../../tests/golden/mill_universe/receipts_not_capacity_50.json")
        );
        assert_eq!(
            dr50.to_string(),
            "798a12d280fc28f2dd2d53d0492635bfc34322da4717945c25f6aee1daae856f"
        );
        assert_eq!(
            br95.as_slice(),
            include_bytes!("../../tests/golden/mill_universe/receipts_not_capacity_95.json")
        );
        assert_eq!(
            dr95.to_string(),
            "4c2309a52b3bff027028b0f3970e2382db9bf01d16fff6866e7a96411150597a"
        );
        assert_eq!(
            brn.as_slice(),
            include_bytes!("../../tests/golden/mill_universe/receipts_not_capacity_none.json")
        );
        assert_eq!(
            drn.to_string(),
            "ab38e3d3586230a844faf36d7cd36be7178f95ba5e364e5fe7a53513f5733d62"
        );
        let _ = fs::remove_dir_all(&c_rnc);
        let _ = fs::remove_dir_all(&custody);
    }
}
