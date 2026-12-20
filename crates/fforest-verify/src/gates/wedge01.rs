//! §5.2 `GATE-WEDGE-01` M0 wedge data-sufficiency gate evaluator, §14.1/§14.4 pair-count
//! predicate, TTPT suppression-share calculator, unseeded `FMT-GATE-1` row registration guard,
//! canonical P-8 `WedgeScopeDoc`, `KILL-DATA-01` `KillAssessment` delegation, and `BET-5` ADR
//! renderer (`BD-331`, layer T under `t-layer`, `B3D-WP-00F-a`, `B3D-WP-03-14`, `-37`, `-58`,
//! `B3D-WP-04-40`, `B3D-WP-08-11`, `B3D-WP-10-40`, `-41`, `-42`, `-43`).
//!
//! Evaluates the wedge predicates in memory. A live M0 exit still requires independent
//! receipts and a gate record. Delegates `KILL-DATA-01` branch evaluation directly to
//! [`super::kill_data::evaluate_kd01`] and `FMT-GATE-1` registration to
//! [`super::data01::register_run_slot_in_memory`].
//!
//! Confinement invariants:
//! - Layer T pure evaluator: zero `unsafe`, zero `fforest-ledger`, zero filesystem I/O, zero OS
//!   subprocess spawning, zero wall-clock reads, zero floating-point arithmetic.
//! - Counts-only egress (`INV-DATA-2`, `FFOREST-REF-252`): no `PLT_CN`, `PREV_PLT_CN`, `CN`, or
//!   coordinate column ever leaves ingest or appears in the serialized gate measurements.
//! - Zero LDAF swap (`ADR-DATA-02`): `ldaf.quarterly` stays strictly `ValidationOnly` on every
//!   branch.
//! - Never files a canonical `docs/delivery/gates/GATE-WEDGE-01/` record or `docs/adr/BET-5.md`
//!   while live `BD-114` FIADB/TTPT snapshots, `BD-179` fact receipts, and owner `OPEN-DATA-1`
//!   W. LA thresholds remain pending.

pub mod evidence;
mod fia;
mod growth;
pub use growth::PinnedGrowthReport;

use std::collections::{BTreeMap, BTreeSet};

use fforest_core::assurance::{ClaimType, FMT_GATEREC_DOMAIN, GateDef, Verdict};
use fforest_core::canonical::{self, Canonical, Value, obj};
use fforest_core::evidence_outcome::EvidenceOutcome;
use fforest_core::ids::{Digest32, GateRecordId, Milestone, Sha256, SnapshotId};
use fforest_core::refusal::{
    REF_218, REF_240, REF_252, REF_254, REF_257, REF_258, REF_259, Refusal,
};
use fforest_core::units::EvidenceClass;

pub use super::data01::{RegisterOutcome, register_run_slot_in_memory};
pub use super::kill_data::{
    KILL_DATA_01_ID, Kd01Evaluation, Kd01Input, KillAssessmentArtifact, LaBranchStatus,
    LaThresholds, LdafRole, OpenData1QueryLog, PriceSourcePolicy, TX_MIN_COUNTIES, TX_MIN_PAIRS,
    TtptIssue, TtptIssueStatus, TtptRedactedShare, evaluate_kd01,
};

/// Canonical gate identifier (unseeded at commit 1; registered by `BD-331`, `B3D-WP-10-43`).
pub const GATE_WEDGE_01_ID: &str = "GATE-WEDGE-01";
/// Section owner reference (`§2`, `B3D-WP-10-43`).
pub const GATE_WEDGE_01_OWNER: &str = "2";
/// M0 run slot scope (`B3D-WP-10-43`).
pub const GATE_WEDGE_01_SCOPE: &str = "wedge";
/// Verbatim §36 register line threshold text.
pub const GATE_WEDGE_01_THRESHOLD: &str = "Pinned EVALID: ≥ 20 TX counties, ≥ 200 §14 pairs; TTPT not suspended and ≤ 50% Redacted in at least 1 of the last 2 expected issues (M0)";
/// Minimum inclusive `MEASYEAR` under the §14.1/§14.4 predicate (`B3D-WP-10-41`).
pub const PAIR_MIN_MEASYEAR: u16 = 2015;
/// Maximum inclusive `MEASYEAR` under the §14.1/§14.4 predicate (`B3D-WP-10-41`).
pub const PAIR_MAX_MEASYEAR: u16 = 2025;
/// Planted-stand `STDORGCD` filter (`B3D-WP-10-41`).
pub const PLANTED_STDORGCD: u8 = 1;
/// Loblolly pine `FORTYPCD` filter (`B3D-WP-10-41`).
pub const LOBLOLLY_FORTYPCD: u16 = 161;
/// TX FIPS state code (`STATECD`).
pub const STATECD_TX: u16 = 48;
/// LA FIPS state code (`STATECD`).
pub const STATECD_LA: u16 = 22;

fn r218(loc: &str) -> Refusal {
    Refusal::at(REF_218, loc).expect("built-in refusal 218")
}

fn r240(loc: &str) -> Refusal {
    Refusal::at(REF_240, loc).expect("built-in refusal 240")
}

fn r252(loc: &str) -> Refusal {
    Refusal::at(REF_252, loc).expect("built-in refusal 252")
}

fn r254(loc: &str) -> Refusal {
    Refusal::at(REF_254, loc).expect("built-in refusal 254")
}

fn r257(loc: &str) -> Refusal {
    Refusal::at(REF_257, loc).expect("built-in refusal 257")
}

fn r258(loc: &str) -> Refusal {
    Refusal::at(REF_258, loc).expect("built-in refusal 258")
}

fn r259(loc: &str) -> Refusal {
    Refusal::at(REF_259, loc).expect("built-in refusal 259")
}

/// One current-visit FIADB condition row evaluated inside the ingest/gate pair counter
/// (`B3D-WP-10-41`). Plot identifiers (`plt_cn`, `prev_plt_cn`) are consumed **only** for exact
/// pair deduplication and never emitted in any output struct.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FiaConditionRow {
    pub state_cd: u16,
    /// Canonical postal abbreviation for the numeric state ("TX" or "LA").
    pub state: String,
    pub county_cd: u16,
    pub is_east_tx: bool,
    pub is_w_la: bool,
    pub evalid: String,
    pub plt_cn: String,
    pub prev_plt_cn: String,
    pub stdorgcd: u8,
    pub fortypcd: u16,
    /// `REMPER` in exact integer thousandths of a year (strictly `> 0` required; zero `f64`).
    pub remper_thousandths: i64,
    pub measyear: u16,
}

/// Aggregate-only FIA pair and county-cluster counts emitted by [`count_fia_pairs`].
/// Carries zero `PLT_CN`, `CN`, or coordinate fields (`INV-DATA-2`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FiaCountSummary {
    pub pinned_evalid: String,
    /// TX statewide county clusters (`(48, COUNTYCD)` with `>= 1` valid pair).
    pub tx_counties: u64,
    /// TX statewide deduplicated valid pairs `(state, PLT_CN, PREV_PLT_CN)`.
    pub tx_valid_pairs: u64,
    /// Sorted 5-digit integer FIPS codes (`state_cd * 1000 + county_cd`) with valid pairs.
    pub tx_county_fips: Vec<String>,
    /// Separate East TX subtotal.
    pub east_tx_counties: u64,
    pub east_tx_valid_pairs: u64,
    pub east_tx_county_fips: Vec<String>,
    /// Separate W. LA subtotal (`B3D-WP-03-58 (1)`).
    pub w_la_counties: u64,
    pub w_la_valid_pairs: u64,
    pub w_la_county_fips: Vec<String>,
}

fn format_fips(state_cd: u16, county_cd: u16) -> String {
    format!("{state_cd:02}{county_cd:03}")
}

/// Verify that a query result table mixes zero `EVALID`s; any distinct `EVALID != pinned_evalid`
/// refuses `FFOREST-REF-257` (exit 3).
pub fn check_single_evalid(pinned_evalid: &str, observed_evalids: &[&str]) -> Result<(), Refusal> {
    if pinned_evalid.trim().is_empty() || observed_evalids.is_empty() {
        return Err(r257("gates.wedge01.evalid.missing"));
    }
    for &ev in observed_evalids {
        if ev != pinned_evalid {
            return Err(r257("gates.wedge01.evalid.mixed"));
        }
    }
    Ok(())
}

/// Apply the exact §14.1/§14.4 pair predicate (`B3D-WP-10-41`):
/// - plot belongs to `pinned_evalid` (other rows excluded; use [`check_single_evalid`] when a
///   query claims to return a single EVALID);
/// - at least one current-visit condition has `STDORGCD == 1`, `FORTYPCD == 161`,
///   `REMPER > 0`, `MEASYEAR` in `[2015, 2025]`, non-empty `plt_cn` and `prev_plt_cn`;
/// - deduplicated once per `(state, plt_cn, prev_plt_cn)`. Qualifying conditions must agree
///   on the current visit's predecessor, year and geography or the count refuses 218.
///   A plot cannot be its own predecessor and each county has one regional classification;
/// - county cluster `(state_cd, county_cd)` counted only when it contains `>= 1` valid pair;
/// - TX counts are statewide, with East TX and W. LA reported as separate subtotals.
pub fn count_fia_pairs(
    pinned_evalid: &str,
    rows: &[FiaConditionRow],
) -> Result<FiaCountSummary, Refusal> {
    if pinned_evalid.trim().is_empty() {
        return Err(r257("gates.wedge01.evalid.empty"));
    }
    let mut visits = BTreeMap::new();
    let mut regions = BTreeMap::new();
    let mut tx_pairs = 0;
    let mut tx_fips: BTreeSet<String> = BTreeSet::new();
    let mut east_tx_pairs = 0;
    let mut east_tx_fips: BTreeSet<String> = BTreeSet::new();
    let mut w_la_pairs = 0;
    let mut w_la_fips: BTreeSet<String> = BTreeSet::new();

    for row in rows {
        let qualifies = row.evalid == pinned_evalid
            && row.stdorgcd == PLANTED_STDORGCD
            && row.fortypcd == LOBLOLLY_FORTYPCD
            && row.remper_thousandths > 0
            && (PAIR_MIN_MEASYEAR..=PAIR_MAX_MEASYEAR).contains(&row.measyear)
            && !row.plt_cn.trim().is_empty()
            && !row.prev_plt_cn.trim().is_empty();
        if !qualifies {
            continue;
        }
        let state = match row.state_cd {
            STATECD_TX => "TX",
            STATECD_LA => "LA",
            _ => continue,
        };
        if row.state != state || (row.is_east_tx && state != "TX") || (row.is_w_la && state != "LA")
        {
            return Err(r218("gates.wedge01.inconsistent_state"));
        }
        // Count counties and pairs from the same visits. A second condition on the
        // same visit cannot introduce a new cluster, predecessor or region.
        let key = (row.state_cd, row.plt_cn.trim());
        if key.1 == row.prev_plt_cn.trim() || !(1..=999).contains(&row.county_cd) {
            return Err(r218("gates.wedge01.invalid_visit"));
        }
        let region = (row.is_east_tx, row.is_w_la);
        let county = (row.state_cd, row.county_cd);
        if *regions.entry(county).or_insert(region) != region {
            return Err(r218("gates.wedge01.conflicting_region"));
        }
        let visit = (row.prev_plt_cn.trim(), row.measyear, row.county_cd);
        if let Some(previous) = visits.insert(key, visit) {
            if previous != visit {
                return Err(r218("gates.wedge01.conflicting_visit"));
            }
            continue;
        }
        let fips = format_fips(row.state_cd, row.county_cd);
        if row.state_cd == STATECD_TX {
            tx_pairs += 1;
            tx_fips.insert(fips.clone());
            if row.is_east_tx {
                east_tx_pairs += 1;
                east_tx_fips.insert(fips);
            }
        } else if row.is_w_la {
            w_la_pairs += 1;
            w_la_fips.insert(fips);
        }
    }

    Ok(FiaCountSummary {
        pinned_evalid: pinned_evalid.to_owned(),
        tx_counties: tx_fips.len() as u64,
        tx_valid_pairs: tx_pairs,
        tx_county_fips: tx_fips.into_iter().collect(),
        east_tx_counties: east_tx_fips.len() as u64,
        east_tx_valid_pairs: east_tx_pairs,
        east_tx_county_fips: east_tx_fips.into_iter().collect(),
        w_la_counties: w_la_fips.len() as u64,
        w_la_valid_pairs: w_la_pairs,
        w_la_county_fips: w_la_fips.into_iter().collect(),
    })
}

/// Quarantine classification for one TTPT qty cell (`B3D-WP-10-42`).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TtptCellClass {
    Emitted,
    Redacted,
    NotObservable,
}

/// One quarantined TTPT qty cell inspected by [`compute_ttpt_issue_share`].
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TtptCellRow {
    /// True iff this cell belongs to the registered TTPT dialect's `product × region` table rows.
    pub in_registered_product_region: bool,
    pub raw_token: String,
    pub class: TtptCellClass,
    /// True if a caller/parser attempted to coerce a suppressed or absent token to numeric `0`.
    pub coerced_to_zero: bool,
}

/// Compute exact TTPT suppression share (`Redacted ÷ (Emitted + Redacted + NotObservable)`)
/// over **only** registered `product × region` qty cells (`B3D-WP-10-42`).
///
/// Any suppressed token (e.g. `"*"`) not classified as `Redacted`, or any `coerced_to_zero == true`,
/// refuses `FFOREST-REF-254` (exit 3).
pub fn compute_ttpt_issue_share(
    rows: &[TtptCellRow],
    suppressed_tokens: &[&str],
) -> Result<TtptRedactedShare, Refusal> {
    let mut emitted = 0u64;
    let mut redacted = 0u64;
    let mut not_observable = 0u64;
    for row in rows {
        if !row.in_registered_product_region {
            continue;
        }
        let is_suppressed = suppressed_tokens.contains(&row.raw_token.as_str());
        if row.coerced_to_zero || (is_suppressed && row.class != TtptCellClass::Redacted) {
            return Err(r254("gates.wedge01.ttpt.suppressed_coerced_to_zero"));
        }
        match row.class {
            TtptCellClass::Emitted => emitted += 1,
            TtptCellClass::Redacted => redacted += 1,
            TtptCellClass::NotObservable => not_observable += 1,
        }
    }
    Ok(TtptRedactedShare::new(redacted, emitted, not_observable))
}

/// Snapshot pin verification record for a `BD-114` snapshot (`FFOREST-REF-258`, exit 6).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SnapshotPinCheck {
    pub source_id: String,
    pub expected_sha256: Sha256,
    pub observed_sha256: Option<Sha256>,
    pub expected_volume_edition: Option<String>,
    pub observed_volume_edition: Option<String>,
    pub manifest_release: String,
    pub vintage_tag: String,
}

/// Check that a required `BD-114` snapshot is present, has matching volume edition, and has
/// `vintage_tag == manifest_release` (else `FFOREST-REF-258`, exit 6), and matches content SHA-256
/// (else `FFOREST-REF-218`, exit 8).
pub fn check_snapshot_pin(pin: &SnapshotPinCheck) -> Result<(), Refusal> {
    let Some(obs_sha) = pin.observed_sha256 else {
        return Err(r258("gates.wedge01.snapshot.missing"));
    };
    if pin.vintage_tag != pin.manifest_release {
        return Err(r258("gates.wedge01.snapshot.vintage_mismatch"));
    }
    if pin.expected_volume_edition != pin.observed_volume_edition {
        return Err(r258("gates.wedge01.snapshot.volume_edition_mismatch"));
    }
    if obs_sha != pin.expected_sha256 {
        return Err(r218("gates.wedge01.snapshot.sha256_mismatch"));
    }
    Ok(())
}

/// Verify that serialized gate outputs carry counts only and zero plot/coordinate tokens
/// (`INV-DATA-2`, `FFOREST-REF-252`, exit 7).
pub fn check_counts_only_hygiene(serialized: &[u8]) -> Result<(), Refusal> {
    let text = std::str::from_utf8(serialized)
        .map_err(|_| r218("gates.wedge01.hygiene.utf8"))?
        .to_ascii_lowercase();
    for forbidden in [
        "\"plt_cn\"",
        "\"prev_plt_cn\"",
        "\"prev_tre_cn\"",
        "\"cn\"",
        "\"lat\"",
        "\"lon\"",
        "\"latitude\"",
        "\"longitude\"",
    ] {
        if text.contains(forbidden) {
            return Err(r252("gates.wedge01.hygiene.plot_or_coord_leaked"));
        }
    }
    Ok(())
}

/// Frozen wedge geography selected by `GATE-WEDGE-01` (`B3D-WP-10-43`).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FiaGeography {
    EastTxWLa,
    EastTxOnly,
    PooledGulfSouth,
}

impl FiaGeography {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::EastTxWLa => "EastTxWLa",
            Self::EastTxOnly => "EastTxOnly",
            Self::PooledGulfSouth => "PooledGulfSouth",
        }
    }
}

/// Frozen Southern stumpage price mode (`B3D-WP-10-43`). Never swaps to LDAF (`ADR-DATA-02`).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PriceMode {
    Current,
    FrozenReplay,
}

impl PriceMode {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Current => "Current",
            Self::FrozenReplay => "FrozenReplay",
        }
    }
}

/// Canonical P-8 wedge scope document embedded in `GATE-WEDGE-01` `measurements`
/// (`B3D-WP-10-43`, consumed by `BD-332`, `BD-335`, `BD-330`, `BD-349`, and `BD-131`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WedgeScopeDoc {
    pub evalids: Vec<String>,
    pub volume_edition: String,
    pub effective_release: String,
    pub fia_geography: FiaGeography,
    pub counties: Vec<String>,
    pub ttpt_issues: Vec<(String, Sha256)>,
    pub price_mode: PriceMode,
    pub county_count: u64,
    pub pair_count: u64,
    pub kill_fired: bool,
}

impl Canonical for WedgeScopeDoc {
    fn to_value(&self) -> Value {
        let issues = Value::Array(
            self.ttpt_issues
                .iter()
                .map(|(rel, sha)| Value::Array(vec![Value::str(rel), sha.to_value()]))
                .collect(),
        );
        obj([
            ("counties", self.counties.to_value()),
            ("county_count", Value::Int(i128::from(self.county_count))),
            ("effective_release", Value::str(&self.effective_release)),
            ("evalids", self.evalids.to_value()),
            ("fia_geography", Value::str(self.fia_geography.as_str())),
            ("kill_fired", Value::Bool(self.kill_fired)),
            ("pair_count", Value::Int(i128::from(self.pair_count))),
            ("price_mode", Value::str(self.price_mode.as_str())),
            ("ttpt_issues", issues),
            ("volume_edition", Value::str(&self.volume_edition)),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, canonical::Error> {
        canonical::require_fields(
            value,
            &[
                "counties",
                "county_count",
                "effective_release",
                "evalids",
                "fia_geography",
                "kill_fired",
                "pair_count",
                "price_mode",
                "ttpt_issues",
                "volume_edition",
            ],
        )?;
        let fia_s = String::from_value(value.get("fia_geography").expect("validated"))?;
        let fia_geography = match fia_s.as_str() {
            "EastTxWLa" => FiaGeography::EastTxWLa,
            "EastTxOnly" => FiaGeography::EastTxOnly,
            "PooledGulfSouth" => FiaGeography::PooledGulfSouth,
            _ => return Err(canonical::Error::new(0, "invalid fia_geography")),
        };
        let pm_s = String::from_value(value.get("price_mode").expect("validated"))?;
        let price_mode = match pm_s.as_str() {
            "Current" => PriceMode::Current,
            "FrozenReplay" => PriceMode::FrozenReplay,
            _ => return Err(canonical::Error::new(0, "invalid price_mode")),
        };
        let Value::Array(raw_issues) = value.get("ttpt_issues").expect("validated") else {
            return Err(canonical::Error::new(0, "ttpt_issues must be array"));
        };
        let mut ttpt_issues = Vec::with_capacity(raw_issues.len());
        for entry in raw_issues {
            let Value::Array(pair) = entry else {
                return Err(canonical::Error::new(0, "ttpt_issue entry must be array"));
            };
            if pair.len() != 2 {
                return Err(canonical::Error::new(0, "ttpt_issue entry len != 2"));
            }
            ttpt_issues.push((String::from_value(&pair[0])?, Sha256::from_value(&pair[1])?));
        }
        Ok(Self {
            evalids: Vec::<String>::from_value(value.get("evalids").expect("validated"))?,
            volume_edition: String::from_value(value.get("volume_edition").expect("validated"))?,
            effective_release: String::from_value(
                value.get("effective_release").expect("validated"),
            )?,
            fia_geography,
            counties: Vec::<String>::from_value(value.get("counties").expect("validated"))?,
            ttpt_issues,
            price_mode,
            county_count: u64::from_value(value.get("county_count").expect("validated"))?,
            pair_count: u64::from_value(value.get("pair_count").expect("validated"))?,
            kill_fired: bool::from_value(value.get("kill_fired").expect("validated"))?,
        })
    }
}

/// Complete input bundle for evaluating `GATE-WEDGE-01` (`BD-331`, M0).
#[derive(Clone, Debug)]
pub struct GateWedge01Input {
    /// Synthetic inputs refuse `FFOREST-REF-259` (exit 8) because claim is `Reconciliation`.
    pub synthetic: bool,
    /// `BD-099` provisional `OPEN-DATA-1` query log SHA-256 cited in inputs (`B3D-WP-03-14`).
    pub provisional_log_sha256: Sha256,
    /// Must be `true` (proving counts were recomputed under §14.1/§14.4, not copied verbatim).
    pub counts_recomputed_under_s14: bool,
    /// Recomputed `BD-331` FIA counts from [`count_fia_pairs`].
    pub fia_counts: FiaCountSummary,
    /// Optional Data Lead W. LA thresholds (`None` leaves LA branch `Untested`).
    pub la_thresholds: Option<LaThresholds>,
    /// `BD-179` effective release & volume edition (e.g. `"NSVB-2023-09"`).
    pub volume_edition: String,
    pub effective_release: String,
    pub sqlite3_version: String,
    pub sqlite3_sha256: Sha256,
    pub query_sql_sha256: Sha256,
    /// BD-114 snapshot pins. Supply the selected state databases and a pin for
    /// each observed TTPT issue or publisher notice.
    pub snapshot_pins: Vec<SnapshotPinCheck>,
    /// True iff a required snapshot is currently `Pending` (missing -> `Verdict::Pending`).
    pub missing_required_snapshot_pending: bool,
    /// Last two (or more, chronological) expected bi-monthly TTPT issues.
    pub ttpt_issues: Vec<TtptIssue>,
    /// Ordered `(issue_id, sha256)` pairs for every non-pending calendar position.
    pub ttpt_issue_digests: Vec<(String, Sha256)>,
    pub frozen_ttpt_snapshot: SnapshotId,
    pub tx_sources: Vec<String>,
    pub la_sources: Vec<String>,
    pub gulf_south_sources: Vec<String>,
    /// Accepted §36.1 decision-entry digest for the fallback branch taken (`B3D-WP-08-11`).
    pub fallback_decision_entry: Option<Digest32>,
    /// Optional failed fixture digest preserved as a regression on Fail (§36.2).
    pub failed_fixture_digest: Option<Digest32>,
}

/// Complete deterministic output of evaluating `GATE-WEDGE-01`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GateWedge01Evaluation {
    pub verdict: Verdict,
    pub kd01: Kd01Evaluation,
    pub calibration_class: EvidenceClass,
    pub current_prices_indeterminate: bool,
    pub ldaf_role: LdafRole,
    pub la_branch_status: LaBranchStatus,
    pub scope_doc: WedgeScopeDoc,
    pub dispositions: Vec<String>,
    pub provisional_log_sha256: Sha256,
    pub preserved_regression_fixture: Option<Digest32>,
    pub measurements_p8: Vec<u8>,
    pub measurements_digest: Digest32,
}

/// Render the canonical unseeded `FMT-GATE-1` TOML row for `GATE-WEDGE-01` (`B3D-WP-10-43`).
pub fn render_wedge01_gate_toml() -> String {
    format!(
        "[[gate]]\nid = \"{GATE_WEDGE_01_ID}\"\nclaim = \"Reconciliation\"\nowner = \"{GATE_WEDGE_01_OWNER}\"\nthreshold = \"{GATE_WEDGE_01_THRESHOLD}\"\narms = [\"{KILL_DATA_01_ID}\"]\noperating_curve = []\n\n[[gate.runs]]\nmilestone = \"M0\"\nscope = \"{GATE_WEDGE_01_SCOPE}\"\n"
    )
}

/// Register the unseeded `GATE-WEDGE-01` row in memory using `data01::register_run_slot_in_memory`,
/// verifying `claim == Reconciliation`, `owner == "2"`, `arms == ["KILL-DATA-01"]`, no alpha,
/// empty curve, zero `argv`, and single M0 `"wedge"` run slot (`240/8` otherwise).
pub fn register_wedge01_row_in_memory(
    existing: &mut Vec<GateDef>,
    candidate_toml: &[u8],
    has_exported_record: bool,
) -> Result<RegisterOutcome, Refusal> {
    let outcome = register_run_slot_in_memory(
        existing,
        GATE_WEDGE_01_ID,
        candidate_toml,
        has_exported_record,
    )?;
    let row = existing
        .iter()
        .find(|g| g.id.as_str() == GATE_WEDGE_01_ID)
        .ok_or_else(|| r240("gates.wedge01.register.missing_after_insert"))?;
    if row.claim != ClaimType::Reconciliation
        || row.owner.as_str() != GATE_WEDGE_01_OWNER
        || row.arms.len() != 1
        || row.arms[0].as_str() != KILL_DATA_01_ID
        || row.alpha.is_some()
        || !row.operating_curve.is_empty()
    {
        return Err(r240("gates.wedge01.register.spec_mismatch"));
    }
    Ok(outcome)
}

/// Evaluate `GATE-WEDGE-01` deterministically by delegating `KILL-DATA-01` to [`evaluate_kd01`].
///
/// - `synthetic == true` immediately refuses `FFOREST-REF-259` (exit 8).
/// - `!counts_recomputed_under_s14` refuses `FFOREST-REF-218` (`B3D-WP-03-14`).
/// - Any failed `snapshot_pins` entry refuses `258` (exit 6) or `218` (exit 8).
/// - Never swaps `ldaf.quarterly` for TTPT (`ldaf_role` is structurally [`LdafRole::ValidationOnly`]).
pub fn evaluate_gate_wedge_01(input: &GateWedge01Input) -> Result<GateWedge01Evaluation, Refusal> {
    if input.synthetic {
        return Err(r259("gates.wedge01.synthetic_input"));
    }
    evaluate_arithmetic(input)
}

// Check every pin, then join by release, never by snapshot order. A correctly hashed LDAF report
// (or a TTPT issue from another period) cannot stand in for an observation. The
// expected calendar also contains pending positions that have no snapshot.
fn checked_ttpt_evidence(input: &GateWedge01Input) -> Result<Value, Refusal> {
    let publisher = if input.synthetic {
        "fixture.ttpt"
    } else {
        "tamu.ttpt"
    };
    let mut pins = BTreeMap::new();
    for pin in &input.snapshot_pins {
        check_snapshot_pin(pin)?;
        if pin.source_id != publisher {
            let Some(suffix) = pin
                .source_id
                .strip_prefix(publisher)
                .and_then(|s| s.strip_prefix('.'))
            else {
                continue;
            };
            if suffix != pin.manifest_release {
                return Err(r258("gates.wedge01.ttpt.wrong_release"));
            }
        }
        if pin.expected_sha256 == Sha256::default()
            || !fforest_core::ids::valid_key(&pin.manifest_release)
        {
            return Err(r258("gates.wedge01.ttpt.unpinned"));
        }
        if pins
            .insert(pin.manifest_release.as_str(), pin.expected_sha256)
            .is_some()
        {
            return Err(r218("gates.wedge01.ttpt.duplicate_pin"));
        }
    }
    let mut seen = BTreeSet::new();
    let mut scope = input.ttpt_issue_digests.iter();
    let mut calendar = Vec::with_capacity(input.ttpt_issues.len());
    for issue in &input.ttpt_issues {
        let id = issue.issue_id.as_str();
        if !fforest_core::ids::valid_key(id) || !seen.insert(id) {
            return Err(r218("gates.wedge01.invalid_issue_identity"));
        }
        let mut row = vec![("issue_id", Value::str(id))];
        let release = match &issue.status {
            TtptIssueStatus::Pending268 => {
                row.push(("status", Value::str("Pending268")));
                calendar.push(obj(row));
                continue;
            }
            TtptIssueStatus::Observed { share, archived } => {
                row.extend([
                    ("status", Value::str("Observed")),
                    ("archived", Value::Bool(*archived)),
                    ("redacted_qty", share.redacted_qty.to_value()),
                    ("emitted_qty", share.emitted_qty.to_value()),
                    ("not_observable_qty", share.not_observable_qty.to_value()),
                    ("denominator", share.denominator().to_value()),
                ]);
                id
            }
            TtptIssueStatus::Suspended { notice_snapshot } => {
                if notice_snapshot.source().as_str() != publisher
                    || notice_snapshot.vintage().tag != notice_snapshot.release().as_str()
                    || pins.get(notice_snapshot.release().as_str())
                        != Some(&notice_snapshot.sha256())
                {
                    return Err(r218("gates.wedge01.ttpt.notice"));
                }
                row.extend([
                    ("status", Value::str("Suspended")),
                    (
                        "notice_release",
                        Value::str(notice_snapshot.release().as_str()),
                    ),
                    ("notice_snapshot", notice_snapshot.id().to_value()),
                ]);
                notice_snapshot.release().as_str()
            }
        };
        let Some(digest) = pins.remove(release) else {
            return Err(r258("gates.wedge01.ttpt.missing_pin"));
        };
        if !matches!(scope.next(), Some((key, sha)) if key == id && *sha == digest) {
            return Err(r218("gates.wedge01.ttpt.scope"));
        }
        row.push(("sha256", digest.to_value()));
        calendar.push(obj(row));
    }
    if scope.next().is_some() || !pins.is_empty() {
        return Err(r218("gates.wedge01.ttpt.unmatched_evidence"));
    }
    Ok(Value::Array(calendar))
}

// Kept private so the synthetic path can return only a fixture diagnostic.
fn evaluate_arithmetic(input: &GateWedge01Input) -> Result<GateWedge01Evaluation, Refusal> {
    if !input.counts_recomputed_under_s14 {
        return Err(r218("gates.wedge01.provisional_counts_not_recomputed"));
    }
    if input.volume_edition.trim().is_empty() || input.effective_release.trim().is_empty() {
        return Err(r258("gates.wedge01.missing_bd179_receipt_fields"));
    }
    let ttpt_evidence = checked_ttpt_evidence(input)?;
    let fia_evidence = fia::checked_evidence(input)?;

    // No TTPT kill is insufficient for a positive BD-331 result. The caller
    // supplies the expected calendar, including positions still Pending/268.
    let has_usable_issue = input.ttpt_issues.len() >= 2
        && input.ttpt_issues.iter().rev().take(2).any(|issue| {
            matches!(&issue.status, TtptIssueStatus::Observed { share, .. }
                if share.denominator() > 0 && !share.exceeds_half())
        });

    let query_log = OpenData1QueryLog {
        evalid: input.fia_counts.pinned_evalid.clone(),
        sqlite3_version: input.sqlite3_version.clone(),
        sqlite3_sha256: input.sqlite3_sha256,
        query_sql_sha256: input.query_sql_sha256,
        provisional: true, // matches OpenData1QueryLog schema while recomputed flag holds above
        tx_counties: input.fia_counts.tx_counties,
        tx_valid_pairs: input.fia_counts.tx_valid_pairs,
        w_la_counties: input.fia_counts.w_la_counties,
        w_la_valid_pairs: input.fia_counts.w_la_valid_pairs,
        la_thresholds: input.la_thresholds,
    };
    let kd01_in = Kd01Input {
        milestone: Milestone::M0,
        query_log,
        ttpt_issues: input.ttpt_issues.clone(),
        frozen_ttpt_snapshot: input.frozen_ttpt_snapshot,
        tx_sources: input.tx_sources.clone(),
        la_sources: input.la_sources.clone(),
        gulf_south_sources: input.gulf_south_sources.clone(),
    };
    let kd01 = evaluate_kd01(&kd01_in, input.synthetic)?;

    let fia_geography = if kd01.fallback.pooled_gulf_south {
        FiaGeography::PooledGulfSouth
    } else if kd01.fallback.east_tx_only {
        FiaGeography::EastTxOnly
    } else {
        FiaGeography::EastTxWLa
    };
    let (price_mode, current_prices_indeterminate, ldaf_role, frozen_ttpt_snapshot) = match &kd01
        .fallback
        .price_policy
    {
        PriceSourcePolicy::LiveTtpt { ldaf_role } => (PriceMode::Current, false, *ldaf_role, None),
        PriceSourcePolicy::FrozenTtptReplay {
            snapshot_id,
            current_prices_indeterminate,
            ldaf_role,
        } => {
            if snapshot_id.0 == Digest32::default() {
                return Err(r258("gates.wedge01.ttpt.unpinned_replay"));
            }
            (
                PriceMode::FrozenReplay,
                *current_prices_indeterminate,
                *ldaf_role,
                Some(*snapshot_id),
            )
        }
    };

    let mut counties: BTreeSet<String> = BTreeSet::new();
    match fia_geography {
        FiaGeography::EastTxWLa => {
            counties.extend(input.fia_counts.tx_county_fips.iter().cloned());
            counties.extend(input.fia_counts.w_la_county_fips.iter().cloned());
        }
        FiaGeography::EastTxOnly => {
            counties.extend(input.fia_counts.east_tx_county_fips.iter().cloned());
        }
        FiaGeography::PooledGulfSouth => {
            counties.extend(input.fia_counts.tx_county_fips.iter().cloned());
            counties.extend(input.fia_counts.w_la_county_fips.iter().cloned());
        }
    }

    let verdict = if input.missing_required_snapshot_pending {
        Verdict::Pending
    } else if kd01.fired {
        Verdict::Fail
    } else if !has_usable_issue {
        Verdict::Pending
    } else {
        Verdict::Pass
    };

    let mut dispositions = Vec::new();
    if kd01.fired {
        dispositions.push(format!(
            "kill:{KILL_DATA_01_ID}:outcome:BlockedByData:geography:{}:price_mode:{}",
            fia_geography.as_str(),
            price_mode.as_str()
        ));
        if let Some(dec) = input.fallback_decision_entry {
            dispositions.push(format!("decision_entry:{dec}"));
        }
    } else if input.missing_required_snapshot_pending {
        dispositions.push("pending:missing_required_bd114_snapshot".to_owned());
    } else if !has_usable_issue {
        dispositions.push("pending:insufficient_ttpt_evidence".to_owned());
    } else {
        dispositions.push(format!("kill:{KILL_DATA_01_ID}:not_fired"));
    }

    let scope_doc = WedgeScopeDoc {
        evalids: vec![input.fia_counts.pinned_evalid.clone()],
        volume_edition: input.volume_edition.clone(),
        effective_release: input.effective_release.clone(),
        fia_geography,
        counties: counties.into_iter().collect(),
        ttpt_issues: input.ttpt_issue_digests.clone(),
        price_mode,
        county_count: input.fia_counts.tx_counties,
        pair_count: input.fia_counts.tx_valid_pairs,
        kill_fired: kd01.fired,
    };

    let preserved_regression_fixture = if verdict == Verdict::Fail {
        input.failed_fixture_digest
    } else {
        None
    };

    let meas_val = obj([
        ("alpha_run", Value::Null),
        (
            "calibration_class",
            kd01.fallback.calibration_class.to_value(),
        ),
        (
            "current_prices_indeterminate",
            Value::Bool(current_prices_indeterminate),
        ),
        ("dispositions", dispositions.to_value()),
        (
            "east_tx_subtotal",
            obj([
                (
                    "counties",
                    Value::Int(i128::from(input.fia_counts.east_tx_counties)),
                ),
                (
                    "valid_pairs",
                    Value::Int(i128::from(input.fia_counts.east_tx_valid_pairs)),
                ),
            ]),
        ),
        ("fia_evidence", fia_evidence),
        ("frozen_ttpt_snapshot", frozen_ttpt_snapshot.to_value()),
        ("gate", Value::str(GATE_WEDGE_01_ID)),
        (
            "kill_outcome",
            match kd01.outcome {
                Some(EvidenceOutcome::BlockedByData) => Value::str("BlockedByData"),
                Some(other) => other.to_value(),
                None => Value::Null,
            },
        ),
        (
            "la_branch_status",
            Value::str(match kd01.la_status {
                LaBranchStatus::Untested => "Untested",
                LaBranchStatus::Passed => "Passed",
                LaBranchStatus::Failed => "Failed",
            }),
        ),
        ("ldaf_role", Value::str("ValidationOnly")),
        ("n", Value::Int(i128::from(input.fia_counts.tx_valid_pairs))),
        (
            "preserved_regression_fixture",
            preserved_regression_fixture.to_value(),
        ),
        (
            "provisional_log_sha256",
            input.provisional_log_sha256.to_value(),
        ),
        ("recomputed_under_s14", Value::Bool(true)),
        ("synthetic", Value::Bool(input.synthetic)),
        ("ttpt_evidence", ttpt_evidence),
        ("verdict", verdict.to_value()),
        (
            "w_la_subtotal",
            obj([
                (
                    "counties",
                    Value::Int(i128::from(input.fia_counts.w_la_counties)),
                ),
                (
                    "valid_pairs",
                    Value::Int(i128::from(input.fia_counts.w_la_valid_pairs)),
                ),
            ]),
        ),
        ("wedge_scope", scope_doc.to_value()),
    ]);
    let measurements_p8 =
        canonical::encode(&meas_val).map_err(|_| r218("gates.wedge01.measurements_p8"))?;
    check_counts_only_hygiene(&measurements_p8)?;
    let measurements_digest = Digest32::derive(FMT_GATEREC_DOMAIN, &measurements_p8);

    Ok(GateWedge01Evaluation {
        verdict,
        calibration_class: kd01.fallback.calibration_class.clone(),
        la_branch_status: kd01.la_status,
        kd01,
        current_prices_indeterminate,
        ldaf_role,
        scope_doc,
        dispositions,
        provisional_log_sha256: input.provisional_log_sha256,
        preserved_regression_fixture,
        measurements_p8,
        measurements_digest,
    })
}

/// Render the §36.1 bet-form Markdown for `docs/adr/BET-5.md` citing the canonical
/// `GATE-WEDGE-01` [`GateRecordId`] (`B3D-WP-10-43`).
pub fn render_bet5_adr_markdown(
    gate_record_id: GateRecordId,
    eval: &GateWedge01Evaluation,
) -> String {
    let status = match eval.verdict {
        Verdict::Pass => "Confirmed (M0)",
        Verdict::Fail => "Falsified — KILL-DATA-01 fallback active",
        Verdict::Pending => "Pending",
        Verdict::Indeterminate => "Indeterminate",
        Verdict::NotApplicable => "NotApplicable",
    };
    format!(
        "# BET-5: East TX / W. LA loblolly wedge data sufficiency\n\n\
         - Gate: `GATE-WEDGE-01` (`BD-331`, M0, scope `wedge`)\n\
         - GateRecordId: `{gate_record_id}`\n\
         - Status: {status}\n\
         - Geography: `{}`\n\
         - Price mode: `{}` (LDAF role: `ValidationOnly`)\n\
         - TX statewide counties: {}\n\
         - TX statewide §14 pairs: {}\n\
         - KILL-DATA-01 fired: {}\n\
         - Provisional BD-099 query log SHA-256: `{}`\n",
        eval.scope_doc.fia_geography.as_str(),
        eval.scope_doc.price_mode.as_str(),
        eval.scope_doc.county_count,
        eval.scope_doc.pair_count,
        eval.scope_doc.kill_fired,
        eval.provisional_log_sha256,
    )
}

#[cfg(test)]
mod tests {
    mod ttpt_binding;

    use fforest_core::assurance::parse_gates_toml;
    use fforest_core::ids::{PersonId, Principal, ReleaseId, RoleId, SourceId};
    use fforest_core::sha256::sha256;
    use fforest_core::snapshot::Snapshot;
    use fforest_core::time::{
        CivilDate, ForestTime, TimeBounds, TimeEvidence, TimeSource, VintageRef,
    };

    use super::*;

    fn notice_snapshot(source_str: &str, release_str: &str, body: &[u8]) -> Snapshot {
        let source = SourceId::new(source_str).unwrap();
        let vintage = VintageRef {
            source: source.clone(),
            tag: release_str.to_owned(),
        };
        let release = ReleaseId::new(release_str).unwrap();
        let t = ForestTime::from_civil(CivilDate::new(2026, 3, 15).unwrap(), 0).unwrap();
        let bounds = TimeBounds::new(
            t,
            t,
            TimeEvidence {
                source: TimeSource::Mirror,
                receipt: None,
            },
        )
        .unwrap();
        let mirror = Principal::Human {
            person: PersonId::new("mirror-role").unwrap(),
            role: RoleId::new("fforest-mirror").unwrap(),
        };
        Snapshot::new(
            source,
            vintage,
            release,
            bounds,
            sha256(body),
            t,
            sha256(b"terms"),
            mirror,
        )
        .unwrap()
    }

    fn counts(tx_c: u64, tx_p: u64, la_c: u64, la_p: u64) -> FiaCountSummary {
        let tx_fips: Vec<String> = (1..=tx_c).map(|i| format!("48{i:03}")).collect();
        let la_fips: Vec<String> = (1..=la_c).map(|i| format!("22{i:03}")).collect();
        FiaCountSummary {
            pinned_evalid: "482025".to_owned(),
            tx_counties: tx_c,
            tx_valid_pairs: tx_p,
            east_tx_counties: tx_c,
            east_tx_valid_pairs: tx_p,
            east_tx_county_fips: tx_fips.clone(),
            tx_county_fips: tx_fips,
            w_la_counties: la_c,
            w_la_valid_pairs: la_p,
            w_la_county_fips: la_fips,
        }
    }

    fn price_pin(release: &str, digest: Sha256) -> SnapshotPinCheck {
        SnapshotPinCheck {
            source_id: "tamu.ttpt".into(),
            expected_sha256: digest,
            observed_sha256: Some(digest),
            expected_volume_edition: None,
            observed_volume_edition: None,
            manifest_release: release.into(),
            vintage_tag: release.into(),
        }
    }

    fn forest_pin(state: &str) -> SnapshotPinCheck {
        let digest = sha256(state.as_bytes());
        SnapshotPinCheck {
            source_id: format!("fia.fiadb.{state}"),
            expected_sha256: digest,
            observed_sha256: Some(digest),
            expected_volume_edition: Some("NSVB-2023-09".into()),
            observed_volume_edition: Some("NSVB-2023-09".into()),
            manifest_release: "2026-02-01".into(),
            vintage_tag: "2026-02-01".into(),
        }
    }

    fn omit_unavailable_fixtures(input: &mut GateWedge01Input) {
        let available = |key: &str| {
            input
                .ttpt_issues
                .iter()
                .any(|i| i.issue_id == key && !matches!(i.status, TtptIssueStatus::Pending268))
        };
        input.ttpt_issue_digests.retain(|(k, _)| available(k));
        input
            .snapshot_pins
            .retain(|p| p.source_id.starts_with("fia.fiadb.") || available(&p.manifest_release));
    }

    fn base_input(tx_c: u64, tx_p: u64) -> GateWedge01Input {
        GateWedge01Input {
            synthetic: false,
            provisional_log_sha256: sha256(b"bd099-provisional-open-data-1-log"),
            counts_recomputed_under_s14: true,
            fia_counts: counts(tx_c, tx_p, 8, 90),
            la_thresholds: None,
            volume_edition: "NSVB-2023-09".to_owned(),
            effective_release: "2026-02-01".to_owned(),
            sqlite3_version: "3.49.1".to_owned(),
            sqlite3_sha256: sha256(b"sqlite3-3.49.1"),
            query_sql_sha256: sha256(b"SELECT ..."),
            snapshot_pins: vec![
                price_pin("2026-01", sha256(b"ttpt-2026-01")),
                price_pin("2026-03", sha256(b"ttpt-2026-03")),
                forest_pin("tx"),
                forest_pin("la"),
            ],
            missing_required_snapshot_pending: false,
            ttpt_issues: vec![
                TtptIssue {
                    issue_id: "2026-01".to_owned(),
                    status: TtptIssueStatus::Observed {
                        share: TtptRedactedShare::new(40, 60, 0),
                        archived: true,
                    },
                },
                TtptIssue {
                    issue_id: "2026-03".to_owned(),
                    status: TtptIssueStatus::Observed {
                        share: TtptRedactedShare::new(30, 70, 0),
                        archived: false,
                    },
                },
            ],
            ttpt_issue_digests: vec![
                ("2026-01".to_owned(), sha256(b"ttpt-2026-01")),
                ("2026-03".to_owned(), sha256(b"ttpt-2026-03")),
            ],
            frozen_ttpt_snapshot: SnapshotId(Digest32([0x55; 32])),
            tx_sources: vec!["fia.fiadb.tx.2026-02-01".to_owned()],
            la_sources: vec!["fia.fiadb.la.2026-02-01".to_owned()],
            gulf_south_sources: vec![
                "fia.fiadb.tx.2026-02-01".to_owned(),
                "fia.fiadb.la.2026-02-01".to_owned(),
                "fia.fiadb.ms.2026-02-01".to_owned(),
                "fia.fiadb.al.2026-02-01".to_owned(),
            ],
            fallback_decision_entry: Some(Digest32([0x77; 32])),
            failed_fixture_digest: Some(Digest32([0x88; 32])),
        }
    }

    fn cond_row(
        state_cd: u16,
        county_cd: u16,
        plt: &str,
        prev: &str,
        evalid: &str,
        remper_th: i64,
        measyear: u16,
    ) -> FiaConditionRow {
        FiaConditionRow {
            state_cd,
            state: if state_cd == STATECD_TX {
                "TX".to_owned()
            } else {
                "LA".to_owned()
            },
            county_cd,
            is_east_tx: state_cd == STATECD_TX && county_cd <= 403,
            is_w_la: state_cd == STATECD_LA && county_cd <= 115,
            evalid: evalid.to_owned(),
            plt_cn: plt.to_owned(),
            prev_plt_cn: prev.to_owned(),
            stdorgcd: 1,
            fortypcd: 161,
            remper_thousandths: remper_th,
            measyear,
        }
    }

    #[test]
    fn wedge01_fia_rejects_inconsistent_county_support() {
        for change in 0..6 {
            let mut input = base_input(20, 200);
            let counts = &mut input.fia_counts;
            match change {
                0 => counts.tx_county_fips.truncate(19),
                1 => counts.tx_county_fips[0] = "48002".into(),
                2 => counts.east_tx_county_fips[19] = "48999".into(),
                3 => counts.east_tx_valid_pairs = 199,
                4 => counts.w_la_valid_pairs = 7,
                _ => counts.w_la_county_fips[0] = "22000".into(),
            }
            let result = evaluate_gate_wedge_01(&input).map(|ev| ev.verdict);
            assert_eq!(
                result.map_err(|err| err.code()),
                Err(REF_218),
                "case {change}"
            );
        }
    }

    #[test]
    fn wedge01_fia_requires_the_selected_state_release() {
        for change in 0..6 {
            let mut input = base_input(20, 200);
            let tx = &mut input.snapshot_pins[2];
            match change {
                0 => input.snapshot_pins.truncate(2),
                1 => tx.source_id = "fia.popeval.tx".into(),
                2 => tx.source_id = "fia.fiadb.tx.2025-01-01".into(),
                3 => input.volume_edition = "CRM".into(),
                4 => input.effective_release = "2026-01-31".into(),
                _ => input.snapshot_pins.truncate(3),
            }
            let result = evaluate_gate_wedge_01(&input).map(|ev| ev.verdict);
            assert_eq!(
                result.map_err(|err| err.code()),
                Err(REF_258),
                "case {change}"
            );
        }
    }

    #[test]
    fn wedge01_fia_measurements_identify_the_checked_bytes() {
        let mut input = base_input(20, 200);
        let original = evaluate_gate_wedge_01(&input).unwrap();
        let changed = sha256(b"revised state snapshot");
        input.snapshot_pins[2].expected_sha256 = changed;
        input.snapshot_pins[2].observed_sha256 = Some(changed);
        let revised = evaluate_gate_wedge_01(&input).unwrap();
        assert_ne!(original.measurements_digest, revised.measurements_digest);
    }

    #[test]
    fn wedge01_fia_support_from_the_pair_counter() {
        let mut input = base_input(20, 200);
        let mut rows = Vec::new();
        for i in 0..200 {
            let mut row = cond_row(48, i % 20 + 1, &format!("p{i}"), "prev", "482025", 1, 2019);
            row.is_east_tx = row.county_cd <= 15;
            rows.extend([row.clone(), row]);
        }
        input.fia_counts = count_fia_pairs("482025", &rows).unwrap();
        assert_eq!(input.fia_counts.east_tx_valid_pairs, 150);
        let full = evaluate_gate_wedge_01(&input).unwrap();
        assert_eq!(full.verdict, Verdict::Pass);
        for impossible in [196, 200, u64::MAX] {
            input.fia_counts.east_tx_valid_pairs = impossible;
            assert_eq!(evaluate_gate_wedge_01(&input).unwrap_err().code(), REF_218);
        }
        input.fia_counts = count_fia_pairs("482025", &[]).unwrap();
        assert_eq!(
            evaluate_gate_wedge_01(&input).unwrap().verdict,
            Verdict::Fail
        );
        input.fia_counts.tx_valid_pairs = 1;
        assert_eq!(evaluate_gate_wedge_01(&input).unwrap_err().code(), REF_218);
    }

    #[test]
    fn wedge01_fia_order_aliases_pending_and_conflicts() {
        let input = base_input(20, 200);
        let full = evaluate_gate_wedge_01(&input).unwrap();
        let mut reordered = input.clone();
        reordered.snapshot_pins[2].source_id = input.tx_sources[0].clone();
        reordered.snapshot_pins.reverse();
        assert_eq!(evaluate_gate_wedge_01(&reordered).unwrap(), full);
        reordered.snapshot_pins.push(forest_pin("tx"));
        assert_eq!(
            evaluate_gate_wedge_01(&reordered).unwrap_err().code(),
            REF_218
        );

        let mut pending = input.clone();
        pending.snapshot_pins.truncate(2);
        pending.missing_required_snapshot_pending = true;
        assert_eq!(
            evaluate_gate_wedge_01(&pending).unwrap().verdict,
            Verdict::Pending
        );
        let mut stale = forest_pin("tx");
        stale.observed_sha256 = Some(sha256(b"other bytes"));
        pending.snapshot_pins.push(stale);
        assert_eq!(
            evaluate_gate_wedge_01(&pending).unwrap_err().code(),
            REF_218
        );

        let mut tx_only = input.clone();
        tx_only.la_sources.clear();
        tx_only.snapshot_pins.truncate(3);
        tx_only.fia_counts = counts(20, 200, 0, 0);
        assert_eq!(
            evaluate_gate_wedge_01(&tx_only).unwrap().verdict,
            Verdict::Pass
        );
        tx_only.la_thresholds = Some(LaThresholds {
            min_counties: 1,
            min_valid_pairs: 1,
        });
        assert_eq!(
            evaluate_gate_wedge_01(&tx_only).unwrap_err().code(),
            REF_258
        );
        let mut wrong = input.clone();
        wrong.tx_sources = input.la_sources.clone();
        assert_eq!(evaluate_gate_wedge_01(&wrong).unwrap_err().code(), REF_258);
    }

    #[test]
    fn wedge01_fia_pass_at_threshold() {
        assert_eq!(
            evaluate_gate_wedge_01(&base_input(20, 200))
                .unwrap()
                .verdict,
            Verdict::Pass
        );
        assert_eq!(
            evaluate_gate_wedge_01(&base_input(19, 200))
                .unwrap()
                .verdict,
            Verdict::Fail
        );
        assert_eq!(
            evaluate_gate_wedge_01(&base_input(20, 199))
                .unwrap()
                .verdict,
            Verdict::Fail
        );
    }

    // Captured stdout from the county-support command on generated state DBs.
    // The Louisiana input has ten missing periods in one western county.
    const TX_GROWTH: &[u8] = include_bytes!("../../tests/fixtures/growth_tx.json");
    const LA_GROWTH: &[u8] = include_bytes!("../../tests/fixtures/growth_la.json");

    fn member_pin(state: &str, digest: &str) -> SnapshotPinCheck {
        let sha = Sha256::from_hex_full(digest).unwrap();
        SnapshotPinCheck {
            expected_sha256: sha,
            observed_sha256: Some(sha),
            ..forest_pin(state)
        }
    }

    fn tx_report(snapshot: &SnapshotPinCheck) -> PinnedGrowthReport<'_> {
        PinnedGrowthReport {
            bytes: TX_GROWTH,
            snapshot,
            report_sha256: Sha256::from_hex_full(
                "b5e8a29960c28d82e7efa741fc124d8305f96c8197d1b18fc08acc49ee1d1eb1",
            )
            .unwrap(),
            selection_sha256: Sha256::from_hex_full(
                "b088634af06a164b6849d1ec89772e01d08d9acc43fa32d199aa174d1fc31660",
            )
            .unwrap(),
        }
    }

    #[test]
    fn wedge01_growth_uses_qualifying_counties_from_both_sqlite_reports() {
        let mut input = base_input(20, 200);
        input.snapshot_pins[2] = member_pin(
            "tx",
            "75622fc5c2351f69489a87a9016f76909871c75a434ed5baed95e458dad91545",
        );
        input.snapshot_pins[3] = member_pin(
            "la",
            "017e2a493e7f45ac650443169322f2145700f6f356bf86d162985456e6fb85b5",
        );
        let tx = tx_report(&input.snapshot_pins[2]);
        let la = PinnedGrowthReport {
            bytes: LA_GROWTH,
            snapshot: &input.snapshot_pins[3],
            report_sha256: Sha256::from_hex_full(
                "27dd6f661d623bd13e488a728c01e23c26a338fd6104633fac7f9ac887e2146a",
            )
            .unwrap(),
            selection_sha256: Sha256::from_hex_full(
                "32c3e06ac77956644129b06c6cf048fca24627bd2105ea292b102cb7911bfed6",
            )
            .unwrap(),
        };
        input.fia_counts = FiaCountSummary::from_growth_reports(tx, Some(la)).unwrap();
        let c = &input.fia_counts;
        assert_eq!(c.pinned_evalid, "482023");
        assert_eq!((c.tx_counties, c.tx_valid_pairs), (20, 200));
        assert_eq!((c.east_tx_counties, c.east_tx_valid_pairs), (15, 150));
        assert_eq!((c.w_la_counties, c.w_la_valid_pairs), (4, 40));
        assert_eq!(c.w_la_county_fips, ["22001", "22002", "22004", "22005"]);
        assert_eq!(
            evaluate_gate_wedge_01(&input).unwrap().verdict,
            Verdict::Pass
        );
        input.la_thresholds = Some(LaThresholds {
            min_counties: 5,
            min_valid_pairs: 40,
        });
        let ev = evaluate_gate_wedge_01(&input).unwrap();
        assert_eq!(ev.scope_doc.fia_geography, FiaGeography::EastTxOnly);
        assert_eq!(ev.scope_doc.counties, input.fia_counts.east_tx_county_fips);
    }

    #[test]
    fn wedge01_growth_report_refuses_substitution() {
        let pin = member_pin(
            "tx",
            "75622fc5c2351f69489a87a9016f76909871c75a434ed5baed95e458dad91545",
        );
        let import = |tx| FiaCountSummary::from_growth_reports(tx, None);
        assert_eq!(import(tx_report(&pin)).unwrap().w_la_counties, 0);
        let mut tx = tx_report(&pin);
        tx.selection_sha256 = sha256(b"other counties");
        assert_eq!(import(tx).unwrap_err().code(), REF_258);
        let wrong = forest_pin("tx");
        assert_eq!(import(tx_report(&wrong)).unwrap_err().code(), REF_258);
        let mut other = pin.clone();
        other.source_id = "fia.fiadb.la".into();
        assert_eq!(import(tx_report(&other)).unwrap_err().code(), REF_258);
        let changed = std::str::from_utf8(TX_GROWTH)
            .unwrap()
            .replace("48020", "48019");
        let mut tx = tx_report(&pin);
        tx.bytes = changed.as_bytes();
        assert_eq!(import(tx).unwrap_err().code(), REF_218);
        let mut tx = tx_report(&pin);
        tx.bytes = changed.as_bytes();
        tx.report_sha256 = sha256(tx.bytes);
        assert_eq!(import(tx).unwrap_err().code(), REF_218);
    }

    #[test]
    fn wedge01_tx_fail_selects_pooled_gulf_south() {
        let ev = evaluate_gate_wedge_01(&base_input(19, 250)).unwrap();
        assert_eq!(ev.verdict, Verdict::Fail);
        assert_eq!(ev.scope_doc.fia_geography, FiaGeography::PooledGulfSouth);
        assert!(matches!(
            ev.calibration_class,
            EvidenceClass::Transferred { .. }
        ));
    }

    #[test]
    fn wedge01_la_only_fail_keeps_east_tx() {
        let mut inp = base_input(24, 300);
        inp.la_thresholds = Some(LaThresholds {
            min_counties: 10,
            min_valid_pairs: 100,
        });
        let ev = evaluate_gate_wedge_01(&inp).unwrap();
        assert_eq!(ev.verdict, Verdict::Fail);
        assert_eq!(ev.la_branch_status, LaBranchStatus::Failed);
        assert_eq!(ev.scope_doc.fia_geography, FiaGeography::EastTxOnly);
    }

    #[test]
    fn wedge01_ttpt_both_over_half_freezes_replay() {
        let mut inp = base_input(24, 300);
        inp.ttpt_issues = vec![
            TtptIssue {
                issue_id: "2026-01".to_owned(),
                status: TtptIssueStatus::Observed {
                    share: TtptRedactedShare::new(51, 49, 0),
                    archived: false,
                },
            },
            TtptIssue {
                issue_id: "2026-03".to_owned(),
                status: TtptIssueStatus::Observed {
                    share: TtptRedactedShare::new(51, 49, 0),
                    archived: false,
                },
            },
        ];
        let ev = evaluate_gate_wedge_01(&inp).unwrap();
        assert_eq!(ev.verdict, Verdict::Fail);
        assert_eq!(ev.scope_doc.price_mode, PriceMode::FrozenReplay);
        assert!(ev.current_prices_indeterminate);
    }

    #[test]
    fn wedge01_ttpt_mixed_issue_case() {
        for (a, b, expected) in [
            (60u64, 40u64, Verdict::Pass),
            (50, 51, Verdict::Pass),
            (51, 51, Verdict::Fail),
        ] {
            let mut inp = base_input(24, 300);
            inp.ttpt_issues = vec![
                TtptIssue {
                    issue_id: "2026-01".to_owned(),
                    status: TtptIssueStatus::Observed {
                        share: TtptRedactedShare::new(a, 100 - a, 0),
                        archived: false,
                    },
                },
                TtptIssue {
                    issue_id: "2026-03".to_owned(),
                    status: TtptIssueStatus::Observed {
                        share: TtptRedactedShare::new(b, 100 - b, 0),
                        archived: false,
                    },
                },
            ];
            let ev = evaluate_gate_wedge_01(&inp).unwrap();
            assert_eq!(ev.verdict, expected, "shares ({a}, {b})");
            assert_eq!(ev.kd01.ttpt_failed, expected == Verdict::Fail);
        }
    }

    #[test]
    fn wedge01_observed_issue_digests_follow_the_expected_calendar() {
        let mut good = base_input(20, 200);
        good.snapshot_pins[1].source_id = "tamu.ttpt.2026-03".into();
        good.snapshot_pins.swap(0, 1);
        let eval = evaluate_gate_wedge_01(&good).unwrap();
        assert_eq!(eval.verdict, Verdict::Pass);
        assert_eq!(eval.scope_doc.ttpt_issues, good.ttpt_issue_digests);
        for change in 0..10 {
            let mut input = good.clone();
            match change {
                0 => input.snapshot_pins.clear(),
                1 => input.snapshot_pins[0].source_id = "ldaf.quarterly".into(),
                2 => input.snapshot_pins[0].source_id = "fixture.ttpt".into(),
                3 => input.snapshot_pins[0].source_id = "tamu.ttpt.2026-01".into(),
                4 => input.snapshot_pins.push(good.snapshot_pins[0].clone()),
                5 => input.ttpt_issue_digests.reverse(),
                6 => input.ttpt_issue_digests[1].1 = good.ttpt_issue_digests[0].1,
                7 => input.ttpt_issue_digests.truncate(1),
                8 => input
                    .ttpt_issue_digests
                    .push(good.ttpt_issue_digests[0].clone()),
                _ => input.ttpt_issues[0].status = TtptIssueStatus::Pending268,
            }
            let err = evaluate_gate_wedge_01(&input).unwrap_err();
            assert_eq!(err.code(), if change < 4 { REF_258 } else { REF_218 });
        }
        good.ttpt_issues[0].status = TtptIssueStatus::Pending268;
        omit_unavailable_fixtures(&mut good);
        let eval = evaluate_gate_wedge_01(&good).unwrap();
        assert_eq!(eval.verdict, Verdict::Pass);
        assert_eq!(eval.scope_doc.ttpt_issues.len(), 1);
        assert_eq!(eval.scope_doc.ttpt_issues[0].0, "2026-03");
    }

    #[test]
    fn wedge01_rehearsal_keeps_missing_issues_out_of_scope() {
        let mut input = base_input(20, 200);
        input.synthetic = true;
        input.snapshot_pins.truncate(2);
        for pin in &mut input.snapshot_pins {
            pin.source_id = "fixture.ttpt".into();
        }
        input.ttpt_issues[0].status = TtptIssueStatus::Pending268;
        input.ttpt_issues[1].status = TtptIssueStatus::Pending268;
        omit_unavailable_fixtures(&mut input);
        let empty = evaluate_arithmetic(&input).unwrap();
        assert_eq!(empty.verdict, Verdict::Pending);
        assert!(empty.scope_doc.ttpt_issues.is_empty());

        let notice = notice_snapshot("fixture.ttpt", "2026-03", b"suspended");
        let mut pin = price_pin("2026-03", notice.sha256());
        pin.source_id = "fixture.ttpt".into();
        input.snapshot_pins.push(pin);
        input
            .ttpt_issue_digests
            .push(("2026-03".into(), notice.sha256()));
        input.ttpt_issues[1].status = TtptIssueStatus::Suspended {
            notice_snapshot: Box::new(notice),
        };
        let frozen = evaluate_arithmetic(&input).unwrap();
        assert_eq!(frozen.verdict, Verdict::Fail);
        assert_eq!(frozen.scope_doc.ttpt_issues, input.ttpt_issue_digests);
        assert_eq!(evaluate_gate_wedge_01(&input).unwrap_err().code(), REF_259);
    }

    #[test]
    fn wedge01_ttpt_suspended_counts_as_fail() {
        let mut inp = base_input(24, 300);
        let notice = notice_snapshot("tamu.ttpt", "2026-03-notice", b"TTPT temporarily suspended");
        inp.snapshot_pins[1] = price_pin("2026-03-notice", notice.sha256());
        inp.ttpt_issue_digests[1].1 = notice.sha256();
        inp.ttpt_issues[1] = TtptIssue {
            issue_id: "2026-03".to_owned(),
            status: TtptIssueStatus::Suspended {
                notice_snapshot: Box::new(notice),
            },
        };
        let ev = evaluate_gate_wedge_01(&inp).unwrap();
        assert_eq!(ev.verdict, Verdict::Fail);
        assert!(ev.kd01.ttpt_suspended);
        assert_eq!(ev.scope_doc.price_mode, PriceMode::FrozenReplay);
        for (source, release, body) in [
            (
                "ldaf.quarterly",
                "2026-03-notice",
                "TTPT temporarily suspended",
            ),
            ("tamu.ttpt", "2026-01-notice", "TTPT temporarily suspended"),
            ("tamu.ttpt", "2026-03-notice", "another notice"),
        ] {
            inp.ttpt_issues[1].status = TtptIssueStatus::Suspended {
                notice_snapshot: Box::new(notice_snapshot(source, release, body.as_bytes())),
            };
            assert_eq!(evaluate_gate_wedge_01(&inp).unwrap_err().code(), REF_218);
        }
    }

    #[test]
    fn wedge01_pending_issue_neither() {
        let mut inp = base_input(24, 300);
        inp.ttpt_issues = vec![
            TtptIssue {
                issue_id: "2026-01".to_owned(),
                status: TtptIssueStatus::Observed {
                    share: TtptRedactedShare::new(80, 20, 0),
                    archived: false,
                },
            },
            TtptIssue {
                issue_id: "2026-03".to_owned(),
                status: TtptIssueStatus::Pending268,
            },
        ];
        omit_unavailable_fixtures(&mut inp);
        let ev = evaluate_gate_wedge_01(&inp).unwrap();
        assert_eq!(ev.verdict, Verdict::Pending);
        assert_eq!(ev.dispositions, ["pending:insufficient_ttpt_evidence"]);
        assert_eq!(ev.scope_doc.price_mode, PriceMode::Current);
        assert!(!ev.kd01.ttpt_suspended);
        assert!(!ev.kd01.ttpt_two_consecutive_over_half);
    }

    #[test]
    fn wedge01_positive_evidence_matrix() {
        use Verdict::{Fail, Pass, Pending};
        let observed = |r, e, n| TtptIssueStatus::Observed {
            share: TtptRedactedShare::new(r, e, n),
            archived: true,
        };
        let states = [
            observed(u64::MAX, u64::MAX - 1, 1),
            observed(51, 49, 0),
            TtptIssueStatus::Pending268,
            observed(0, 0, 0),
        ];
        let expected = [
            [Pass, Pass, Pass, Pass],
            [Pass, Fail, Pending, Pending],
            [Pass, Pending, Pending, Pending],
            [Pass, Pending, Pending, Pending],
        ];
        for (i, left) in states.iter().enumerate() {
            for (j, right) in states.iter().enumerate() {
                let mut input = base_input(20, 200);
                input.ttpt_issues[0].status = left.clone();
                input.ttpt_issues[1].status = right.clone();
                omit_unavailable_fixtures(&mut input);
                let ev = evaluate_gate_wedge_01(&input).unwrap();
                assert_eq!(ev.verdict, expected[i][j], "cell {i},{j}");
                assert_eq!(ev.kd01.fired, ev.verdict == Fail);
                assert_eq!(
                    ev.scope_doc.price_mode == PriceMode::FrozenReplay,
                    ev.kd01.fired
                );
                if ev.verdict == Pending {
                    assert_eq!(ev.dispositions, ["pending:insufficient_ttpt_evidence"]);
                }
                input.fia_counts = counts(19, 200, 8, 90);
                assert_eq!(evaluate_gate_wedge_01(&input).unwrap().verdict, Fail);
                input.missing_required_snapshot_pending = true;
                let missing = evaluate_gate_wedge_01(&input).unwrap();
                assert_eq!(missing.verdict, Pending);
                assert!(missing.kd01.fired);
            }
        }
    }

    #[test]
    fn wedge01_expected_issue_window() {
        let mut input = base_input(20, 200);
        input.ttpt_issues[1].status = TtptIssueStatus::Pending268;
        input.ttpt_issues.push(TtptIssue {
            issue_id: "2026-05".to_owned(),
            status: TtptIssueStatus::Pending268,
        });
        omit_unavailable_fixtures(&mut input);
        assert_eq!(
            evaluate_gate_wedge_01(&input).unwrap().verdict,
            Verdict::Pending
        );
        for id in ["2026-01", " 2026-03 ", " "] {
            input.ttpt_issues[2].issue_id = id.to_owned();
            assert_eq!(evaluate_gate_wedge_01(&input).unwrap_err().code(), REF_218);
        }
        for n in [1, 0] {
            input.ttpt_issues.truncate(n);
            omit_unavailable_fixtures(&mut input);
            assert_eq!(
                evaluate_gate_wedge_01(&input).unwrap().verdict,
                Verdict::Pending
            );
        }
    }

    #[test]
    fn wedge01_la_thresholds_unset_untested() {
        let ev = evaluate_gate_wedge_01(&base_input(20, 200)).unwrap();
        assert_eq!(ev.la_branch_status, LaBranchStatus::Untested);
        assert_eq!(ev.verdict, Verdict::Pass);
        assert_eq!(
            evaluate_gate_wedge_01(&base_input(19, 200))
                .unwrap()
                .verdict,
            Verdict::Fail
        );
    }

    #[test]
    fn wedge01_fire_records_blocked_by_data() {
        let ev = evaluate_gate_wedge_01(&base_input(18, 150)).unwrap();
        assert_eq!(ev.kd01.outcome, Some(EvidenceOutcome::BlockedByData));
        assert_eq!(
            ev.kd01.assessment.as_ref().unwrap().assessment.outcome,
            EvidenceOutcome::BlockedByData
        );
    }

    #[test]
    fn wedge01_no_ldaf_swap() {
        for inp in [base_input(24, 300), base_input(15, 100)] {
            let ev = evaluate_gate_wedge_01(&inp).unwrap();
            assert_eq!(ev.ldaf_role, LdafRole::ValidationOnly);
            assert!(
                !std::str::from_utf8(&ev.measurements_p8)
                    .unwrap()
                    .contains("ldaf.quarterly")
            );
        }
    }

    #[test]
    fn wedge01_suppressed_token_is_redacted() {
        let ok = compute_ttpt_issue_share(
            &[TtptCellRow {
                in_registered_product_region: true,
                raw_token: "*".to_owned(),
                class: TtptCellClass::Redacted,
                coerced_to_zero: false,
            }],
            &["*"],
        )
        .unwrap();
        assert_eq!(ok.redacted_qty, 1);

        let coerced = compute_ttpt_issue_share(
            &[TtptCellRow {
                in_registered_product_region: true,
                raw_token: "*".to_owned(),
                class: TtptCellClass::Emitted,
                coerced_to_zero: true,
            }],
            &["*"],
        )
        .unwrap_err();
        assert_eq!(coerced.code(), REF_254);
        assert_eq!(coerced.exit().0, 3);
    }

    #[test]
    fn wedge01_share_denominator() {
        let rows = vec![
            TtptCellRow {
                in_registered_product_region: true,
                raw_token: "*".to_owned(),
                class: TtptCellClass::Redacted,
                coerced_to_zero: false,
            },
            TtptCellRow {
                in_registered_product_region: true,
                raw_token: "*".to_owned(),
                class: TtptCellClass::Redacted,
                coerced_to_zero: false,
            },
            TtptCellRow {
                in_registered_product_region: true,
                raw_token: "32.50".to_owned(),
                class: TtptCellClass::Emitted,
                coerced_to_zero: false,
            },
            TtptCellRow {
                in_registered_product_region: true,
                raw_token: "NA".to_owned(),
                class: TtptCellClass::NotObservable,
                coerced_to_zero: false,
            },
            // Outside product x region -> excluded from denominator!
            TtptCellRow {
                in_registered_product_region: false,
                raw_token: "*".to_owned(),
                class: TtptCellClass::Redacted,
                coerced_to_zero: false,
            },
        ];
        let s = compute_ttpt_issue_share(&rows, &["*"]).unwrap();
        assert_eq!(
            (s.redacted_qty, s.emitted_qty, s.not_observable_qty),
            (2, 1, 1)
        );
        assert!(!s.exceeds_half()); // 2 / 4 == 1/2, not strictly > 1/2
    }

    #[test]
    fn wedge01_pair_predicate() {
        let rows = vec![
            // Two qualifying current-visit conditions on same (TX, p1, p0) -> counts ONCE.
            cond_row(48, 403, "p1", "p0", "482025", 5000, 2015),
            cond_row(48, 403, "p1", "p0", "482025", 5000, 2015),
            // Boundary MEASYEAR 2025 counts.
            cond_row(48, 403, "p2", "p1", "482025", 1, 2025),
            // Excluded: REMPER == 0, MEASYEAR 2014, MEASYEAR 2026, wrong EVALID.
            cond_row(48, 403, "p3", "p0", "482025", 0, 2020),
            cond_row(48, 403, "p4", "p0", "482025", 5000, 2014),
            cond_row(48, 403, "p5", "p0", "482025", 5000, 2026),
            cond_row(48, 403, "p6", "p0", "482024", 5000, 2020),
        ];
        let sum = count_fia_pairs("482025", &rows).unwrap();
        assert_eq!(sum.tx_valid_pairs, 2);
        assert_eq!(sum.tx_counties, 1);
    }

    #[test]
    fn wedge01_impossible_visit_cannot_supply_the_last_pair() {
        for (state, county) in [(48, 101), (22, 85)] {
            let first = cond_row(state, county, "first", "old", "482025", 5000, 2020);
            let next = cond_row(state, county, "next", "first", "482025", 5000, 2025);
            for change in 0..4 {
                let mut bad = next.clone();
                match change {
                    0 => bad.prev_plt_cn = " \tnext\n".to_owned(),
                    1 => bad.county_cd = 0,
                    2 => bad.county_cd = 1000,
                    _ => {
                        bad.is_east_tx = false;
                        bad.is_w_la = false;
                    }
                }
                let mut rows = [first.clone(), bad];
                for _ in 0..2 {
                    let err = count_fia_pairs("482025", &rows).unwrap_err();
                    assert_eq!((err.code(), err.exit().0), (REF_218, 8));
                    rows.reverse();
                }
                rows[1].remper_thousandths = 0;
                let counts = count_fia_pairs("482025", &rows).unwrap();
                assert_eq!(counts.tx_valid_pairs + counts.w_la_valid_pairs, 1);
            }
        }
    }

    #[test]
    fn wedge01_conflicting_visits_cannot_add_a_county() {
        let row = cond_row(48, 101, "current", "prev", "482025", 1, 2020);
        for change in 0..6 {
            let mut other = row.clone();
            match change {
                0 => other.county_cd = 103,
                1 => other.measyear += 1,
                2 => other.is_east_tx = false,
                3 => other.state = "LA".to_owned(),
                4 => other.prev_plt_cn = "different".to_owned(),
                _ => other.is_w_la = true,
            }
            let mut rows = [row.clone(), other];
            for _ in 0..2 {
                let err = count_fia_pairs("482025", &rows).unwrap_err();
                assert_eq!((err.code(), err.exit().0), (REF_218, 8));
                rows.reverse();
            }
        }
        let mut excluded = row.clone();
        excluded.county_cd = 103;
        excluded.stdorgcd = 0;
        let mut duplicate = row.clone();
        duplicate.plt_cn = " current ".to_owned();
        let rows = [
            row,
            excluded,
            duplicate,
            cond_row(48, 101, "next", "prev", "482025", 1, 2020),
            cond_row(48, 103, " ", "prev", "482025", 1, 2020),
            cond_row(22, 85, "current", "prev", "482025", 1, 2020),
        ];
        let counts = count_fia_pairs("482025", &rows).unwrap();
        assert_eq!((counts.tx_counties, counts.tx_valid_pairs), (1, 2));
        assert_eq!(
            (counts.east_tx_counties, counts.east_tx_valid_pairs),
            (1, 2)
        );
        assert_eq!((counts.w_la_counties, counts.w_la_valid_pairs), (1, 1));
    }

    #[test]
    fn wedge01_cluster_needs_valid_pair() {
        let rows = vec![
            cond_row(48, 101, "p1", "p0", "482025", 0, 2020), // invalid REMPER
            cond_row(48, 103, "p2", "p0", "482025", 4500, 2022), // valid
        ];
        let sum = count_fia_pairs("482025", &rows).unwrap();
        assert_eq!(sum.tx_counties, 1);
        assert_eq!(sum.tx_county_fips, vec!["48103".to_owned()]);
    }

    #[test]
    fn wedge01_statewide_with_subtotals() {
        let rows = vec![
            cond_row(48, 403, "p1", "p0", "482025", 5000, 2020), // East TX
            cond_row(48, 453, "p2", "p0", "482025", 5000, 2021), // Non-East TX
            cond_row(22, 85, "p3", "p0", "482025", 5000, 2022),  // W. LA (Sabine Parish)
        ];
        let sum = count_fia_pairs("482025", &rows).unwrap();
        assert_eq!((sum.tx_counties, sum.tx_valid_pairs), (2, 2));
        assert_eq!((sum.east_tx_counties, sum.east_tx_valid_pairs), (1, 1));
        assert_eq!((sum.w_la_counties, sum.w_la_valid_pairs), (1, 1));
    }

    #[test]
    fn wedge01_register_row_before_run() {
        let gates_toml = include_bytes!("../../../../registries/gates.toml");
        let mut rows = parse_gates_toml("registries/gates.toml", gates_toml).unwrap();
        assert!(rows.iter().all(|g| g.id.as_str() != GATE_WEDGE_01_ID));

        let cand = render_wedge01_gate_toml();
        assert!(cand.contains(
            "TTPT not suspended and ≤ 50% Redacted in at least 1 of the last 2 expected issues"
        ));
        let out = register_wedge01_row_in_memory(&mut rows, cand.as_bytes(), false).unwrap();
        assert_eq!(out, RegisterOutcome::Inserted);

        // Duplicate -> 240/8.
        let dup = register_wedge01_row_in_memory(&mut rows, cand.as_bytes(), false).unwrap_err();
        assert_eq!((dup.code(), dup.exit().0), (REF_240, 8));

        // `argv` forbidden -> 240/8.
        let with_argv = cand.replace(
            "operating_curve = []",
            "operating_curve = []\nargv = [\"bash\"]",
        );
        let bad_argv =
            register_wedge01_row_in_memory(&mut rows, with_argv.as_bytes(), false).unwrap_err();
        assert_eq!((bad_argv.code(), bad_argv.exit().0), (REF_240, 8));

        // Insert after export -> 240/8.
        let mut fresh = parse_gates_toml("registries/gates.toml", gates_toml).unwrap();
        let after = register_wedge01_row_in_memory(&mut fresh, cand.as_bytes(), true).unwrap_err();
        assert_eq!((after.code(), after.exit().0), (REF_240, 8));
    }

    #[test]
    fn wedge01_scope_document_fields() {
        let ev = evaluate_gate_wedge_01(&base_input(22, 240)).unwrap();
        let bytes = canonical::to_bytes(&ev.scope_doc).unwrap();
        let decoded: WedgeScopeDoc = canonical::from_bytes(&bytes).unwrap();
        assert_eq!(decoded, ev.scope_doc);
        assert_eq!(decoded.fia_geography, FiaGeography::EastTxWLa);
        assert_eq!(decoded.price_mode, PriceMode::Current);
        assert!(!decoded.kill_fired);
        let adr = render_bet5_adr_markdown(Digest32([0xFE; 32]), &ev);
        assert!(adr.contains(&Digest32([0xFE; 32]).to_string()));
    }

    #[test]
    fn wedge01_synthetic_input_refused() {
        let mut inp = base_input(22, 240);
        inp.synthetic = true;
        let err = evaluate_gate_wedge_01(&inp).unwrap_err();
        assert_eq!((err.code(), err.exit().0), (REF_259, 8));
    }

    #[test]
    fn wedge01_fia_counts_from_pinned_evalid() {
        let mut inp = base_input(20, 200);
        let sha = sha256(b"fiadb-tx-snapshot-bytes");
        inp.snapshot_pins[2].source_id = inp.tx_sources[0].clone();
        inp.snapshot_pins[2].expected_sha256 = sha;
        inp.snapshot_pins[2].observed_sha256 = Some(sha);
        assert_eq!(evaluate_gate_wedge_01(&inp).unwrap().verdict, Verdict::Pass);
    }

    #[test]
    fn wedge01_evalid_mix_refused() {
        let err = check_single_evalid("482025", &["482025", "482024"]).unwrap_err();
        assert_eq!((err.code(), err.exit().0), (REF_257, 3));
    }

    #[test]
    fn wedge01_missing_snapshot_258() {
        let sha = sha256(b"snap");
        let missing = SnapshotPinCheck {
            source_id: "fia.fiadb.tx".to_owned(),
            expected_sha256: sha,
            observed_sha256: None,
            expected_volume_edition: Some("NSVB".to_owned()),
            observed_volume_edition: Some("NSVB".to_owned()),
            manifest_release: "2026-02-01".to_owned(),
            vintage_tag: "2026-02-01".to_owned(),
        };
        assert_eq!(check_snapshot_pin(&missing).unwrap_err().code(), REF_258);

        let wrong_ed = SnapshotPinCheck {
            observed_sha256: Some(sha),
            observed_volume_edition: Some("CRM".to_owned()),
            ..missing.clone()
        };
        assert_eq!(check_snapshot_pin(&wrong_ed).unwrap_err().code(), REF_258);

        let wrong_vint = SnapshotPinCheck {
            observed_sha256: Some(sha),
            vintage_tag: "2025-11-01".to_owned(),
            ..missing
        };
        assert_eq!(check_snapshot_pin(&wrong_vint).unwrap_err().code(), REF_258);
    }

    #[test]
    fn wedge01_counts_only_leave_ingest() {
        let ev = evaluate_gate_wedge_01(&base_input(22, 240)).unwrap();
        check_counts_only_hygiene(&ev.measurements_p8).unwrap();
        let leaked = check_counts_only_hygiene(br#"{"PLT_CN":"12345"}"#).unwrap_err();
        assert_eq!((leaked.code(), leaked.exit().0), (REF_252, 7));
    }

    #[test]
    fn wedge01_recomputes_provisional_counts() {
        let mut inp = base_input(22, 240);
        inp.counts_recomputed_under_s14 = false;
        assert_eq!(evaluate_gate_wedge_01(&inp).unwrap_err().code(), REF_218);
    }

    #[test]
    fn wedge01_dedupe_invariant() {
        let rows = vec![
            cond_row(48, 1, "p1", "p0", "482025", 4000, 2018),
            cond_row(48, 2, "p2", "p0", "482025", 5000, 2021),
            cond_row(22, 10, "p3", "p0", "482025", 6000, 2024),
        ];
        let mut doubled = rows.clone();
        doubled.extend(rows.iter().cloned());
        assert_eq!(
            count_fia_pairs("482025", &rows).unwrap(),
            count_fia_pairs("482025", &doubled).unwrap()
        );
    }

    #[test]
    fn wedge01_monotone_thresholds() {
        for c in 20u64..=30 {
            for p in [200u64, 201, 250, 500] {
                let a = evaluate_gate_wedge_01(&base_input(c, p)).unwrap();
                let b = evaluate_gate_wedge_01(&base_input(c, p + 1)).unwrap();
                assert_eq!(a.verdict, Verdict::Pass);
                assert_eq!(b.verdict, Verdict::Pass);
            }
        }
    }

    #[test]
    fn wedge01_failed_fixture_preserved() {
        let inp = base_input(19, 199);
        let ev1 = evaluate_gate_wedge_01(&inp).unwrap();
        let ev2 = evaluate_gate_wedge_01(&inp).unwrap();
        assert_eq!(ev1.verdict, Verdict::Fail);
        assert_eq!(ev1.preserved_regression_fixture, Some(Digest32([0x88; 32])));
        assert_eq!(ev1.measurements_p8, ev2.measurements_p8);
    }
}
