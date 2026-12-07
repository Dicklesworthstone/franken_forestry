//! §33.10 data-lane kill-switch predicates and structured drills for `KILL-DATA-01` and
//! `KILL-DATA-02` (`BD-112`, layer T under `t-layer`, B3D-WP-03-14, -58, -79, B3D-WP-10-42).
//!
//! Pure deterministic predicates over S0 types (`CivilDate`, `Ratio`, `Milestone`,
//! `EvidenceClass`, `EvidenceOutcome`, `KillAssessment`, `Snapshot`): zero filesystem I/O,
//! zero clocks, zero subprocess calls, zero floating-point arithmetic, and zero `fforest-ledger`
//! dependency. Every strict inequality is exact integer arithmetic.

use std::collections::BTreeMap;

use fforest_core::canonical::{self, Canonical, Error as CanonicalError, Value, obj, require_fields};
use fforest_core::evidence_outcome::{
    EvidenceOutcome, KILL_ASSESSMENT_DOMAIN, KillAssessment, SUPPORT_DOMAIN,
};
use fforest_core::ids::{AoaId, Digest32, KillId, Milestone, Sha256, SnapshotId};
use fforest_core::refusal::{REF_218, Refusal};
use fforest_core::snapshot::Snapshot;
use fforest_core::time::CivilDate;
use fforest_core::units::{EvidenceClass, Ratio};

/// Registered kill identifier for the dated wedge kill (§33.10, §37).
pub const KILL_DATA_01_ID: &str = "KILL-DATA-01";
/// Registered kill identifier for the FIADB erosion kill (§33.10, §37).
pub const KILL_DATA_02_ID: &str = "KILL-DATA-02";

/// Minimum East TX county cluster count before `KILL-DATA-01` TX FIA triggers (`C < 20`).
pub const TX_MIN_COUNTIES: u64 = 20;
/// Minimum East TX valid 2015–2025 remeasured plot-pair count before `KILL-DATA-01` triggers (`P < 200`).
pub const TX_MIN_PAIRS: u64 = 200;
/// Registered pooled Gulf South FIA states under the `KILL-DATA-01` TX fallback (§33.10).
pub const GULF_SOUTH_FIA_POOL: [&str; 4] = ["TX", "LA", "MS", "AL"];
/// Registered mirrored FIA states evaluated by `KILL-DATA-02` (`BD-434`).
pub const REGISTERED_FIA_STATES: [&str; 7] = ["TX", "LA", "AL", "MS", "GA", "OR", "WA"];
/// Strict calendar-month staleness threshold for `KILL-DATA-02` (`age > 24`; B3D-WP-03-79).
pub const KD02_MAX_AGE_MONTHS: i64 = 24;
/// Minimum count of stale registered FIA states required to trigger `KILL-DATA-02` (`>= 3`).
pub const KD02_MIN_STALE_STATES: usize = 3;

fn r218(locator: &str) -> Refusal {
    Refusal::at(REF_218, locator).expect("built-in refusal 218")
}

/// Canonical P-8 `KillAssessment` paired with its `FMT-GATEREC-1/kill-assessment` digest and
/// `FMT-GATEREC-1/support` payload. Drill records set `synthetic = true` and never close a real
/// gate run (§36.1, `BD-112`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct KillAssessmentArtifact {
    pub assessment: KillAssessment,
    pub assessment_p8: Vec<u8>,
    pub assessment_digest: Digest32,
    pub support_p8: Vec<u8>,
    pub disposition_p8: Vec<u8>,
    pub synthetic: bool,
}

fn build_blocked_by_data_assessment(
    kill_id: &str,
    support_val: Value,
    disposition_val: Value,
    synthetic: bool,
) -> Result<KillAssessmentArtifact, Refusal> {
    let support_p8 =
        canonical::encode(&support_val).map_err(|_| r218("gates.kill_data.support_p8"))?;
    let support = Digest32::derive(SUPPORT_DOMAIN, &support_p8);

    let disposition_p8 =
        canonical::encode(&disposition_val).map_err(|_| r218("gates.kill_data.disposition_p8"))?;
    let disposition = Digest32::derive(SUPPORT_DOMAIN, &disposition_p8);

    let assessment = KillAssessment {
        kill: KillId::new(kill_id).expect("valid KillId"),
        outcome: EvidenceOutcome::BlockedByData,
        support,
        material_band: None,
        additional_evidence_cost: None,
        research_option_value: None,
        disposition,
        reentry: None,
    };
    let assessment_p8 =
        canonical::to_bytes(&assessment).map_err(|_| r218("gates.kill_data.assessment_p8"))?;
    let assessment_digest = Digest32::derive(KILL_ASSESSMENT_DOMAIN, &assessment_p8);
    Ok(KillAssessmentArtifact {
        assessment,
        assessment_p8,
        assessment_digest,
        support_p8,
        disposition_p8,
        synthetic,
    })
}

// ----------------------------------------------------------------------------- KILL-DATA-01

/// Owner-supplied Data Lead thresholds for W. LA planted-loblolly adequacy (`OPEN-DATA-1`,
/// B3D-WP-03-58). Remains `None` until the Data Lead sets both values in the query log.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct LaThresholds {
    pub min_counties: u64,
    pub min_valid_pairs: u64,
}

impl Canonical for LaThresholds {
    fn to_value(&self) -> Value {
        obj([
            ("min_counties", Value::Int(i128::from(self.min_counties))),
            (
                "min_valid_pairs",
                Value::Int(i128::from(self.min_valid_pairs)),
            ),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        require_fields(value, &["min_counties", "min_valid_pairs"])?;
        Ok(Self {
            min_counties: u64::from_value(value.get("min_counties").expect("validated"))?,
            min_valid_pairs: u64::from_value(value.get("min_valid_pairs").expect("validated"))?,
        })
    }
}

/// Executed `OPEN-DATA-1` pinned-EVALID SQLite query log (`BD-099`, B3D-WP-03-14, -58).
///
/// At M0, counts are provisional (`provisional == true`) and record the `sqlite3` CLI version
/// and SHA-256 used to execute the query. `BD-179` and `BD-331` recompute them under §14's pair
/// predicate later.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OpenData1QueryLog {
    pub evalid: String,
    pub sqlite3_version: String,
    pub sqlite3_sha256: Sha256,
    pub query_sql_sha256: Sha256,
    pub provisional: bool,
    pub tx_counties: u64,
    pub tx_valid_pairs: u64,
    pub w_la_counties: u64,
    pub w_la_valid_pairs: u64,
    pub la_thresholds: Option<LaThresholds>,
}

impl OpenData1QueryLog {
    /// Validate required provenance metadata (non-empty EVALID, `sqlite3` version, and provisional
    /// label per B3D-WP-03-14).
    pub fn validate(&self) -> Result<(), Refusal> {
        if self.evalid.trim().is_empty() {
            return Err(r218("gates.kill_data.open_data_1.empty_evalid"));
        }
        if self.sqlite3_version.trim().is_empty() {
            return Err(r218("gates.kill_data.open_data_1.empty_sqlite3_version"));
        }
        if !self.provisional {
            return Err(r218("gates.kill_data.open_data_1.not_labelled_provisional"));
        }
        Ok(())
    }

    pub fn to_p8(&self) -> Result<Vec<u8>, Refusal> {
        self.validate()?;
        canonical::to_bytes(self).map_err(|_| r218("gates.kill_data.open_data_1.encode"))
    }

    pub fn from_p8(bytes: &[u8]) -> Result<Self, Refusal> {
        let log: Self =
            canonical::from_bytes(bytes).map_err(|_| r218("gates.kill_data.open_data_1.decode"))?;
        log.validate()?;
        let reencoded = canonical::to_bytes(&log)
            .map_err(|_| r218("gates.kill_data.open_data_1.reencode"))?;
        if reencoded.as_slice() != bytes {
            return Err(r218("gates.kill_data.open_data_1.noncanonical"));
        }
        Ok(log)
    }
}

impl Canonical for OpenData1QueryLog {
    fn to_value(&self) -> Value {
        let la_thresh = match self.la_thresholds {
            Some(t) => t.to_value(),
            None => Value::Null,
        };
        obj([
            ("evalid", self.evalid.to_value()),
            ("la_thresholds", la_thresh),
            ("provisional", Value::Bool(self.provisional)),
            ("query_sql_sha256", self.query_sql_sha256.to_value()),
            ("sqlite3_sha256", self.sqlite3_sha256.to_value()),
            ("sqlite3_version", self.sqlite3_version.to_value()),
            ("tx_counties", Value::Int(i128::from(self.tx_counties))),
            ("tx_valid_pairs", Value::Int(i128::from(self.tx_valid_pairs))),
            ("w_la_counties", Value::Int(i128::from(self.w_la_counties))),
            (
                "w_la_valid_pairs",
                Value::Int(i128::from(self.w_la_valid_pairs)),
            ),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        require_fields(
            value,
            &[
                "evalid",
                "la_thresholds",
                "provisional",
                "query_sql_sha256",
                "sqlite3_sha256",
                "sqlite3_version",
                "tx_counties",
                "tx_valid_pairs",
                "w_la_counties",
                "w_la_valid_pairs",
            ],
        )?;
        let la_thresholds = match value.get("la_thresholds").expect("validated") {
            Value::Null => None,
            other => Some(LaThresholds::from_value(other)?),
        };
        let provisional = match value.get("provisional").expect("validated") {
            Value::Bool(b) => *b,
            _ => return Err(CanonicalError::new(0, "expected boolean provisional")),
        };
        Ok(Self {
            evalid: String::from_value(value.get("evalid").expect("validated"))?,
            sqlite3_version: String::from_value(value.get("sqlite3_version").expect("validated"))?,
            sqlite3_sha256: Sha256::from_value(value.get("sqlite3_sha256").expect("validated"))?,
            query_sql_sha256: Sha256::from_value(
                value.get("query_sql_sha256").expect("validated"),
            )?,
            provisional,
            tx_counties: u64::from_value(value.get("tx_counties").expect("validated"))?,
            tx_valid_pairs: u64::from_value(value.get("tx_valid_pairs").expect("validated"))?,
            w_la_counties: u64::from_value(value.get("w_la_counties").expect("validated"))?,
            w_la_valid_pairs: u64::from_value(value.get("w_la_valid_pairs").expect("validated"))?,
            la_thresholds,
        })
    }
}

/// Quarantine classification of one TTPT dialect cell (B3D-WP-10-42).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TtptCellState {
    Emitted,
    Redacted,
    /// A cell holding a dialect-registered suppressed token counts as `Redacted` (B3D-WP-10-42).
    SuppressedToken,
    NotObservable,
}

/// Observed cell fed into [`TtptRedactedShare::from_cells`].
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TtptObservedCell {
    /// True iff the cell belongs to a registered TTPT dialect `product × region` row.
    pub in_registered_product_region: bool,
    /// True iff the cell column has role `qty` (non-qty metadata/label cells are excluded).
    pub is_qty_cell: bool,
    pub state: TtptCellState,
}

/// Exact TTPT Redacted share numerator/denominator (`Redacted ÷ (Emitted + Redacted + NotObservable)`
/// over `qty` cells of registered `product × region` rows; B3D-WP-10-42).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TtptRedactedShare {
    pub redacted_qty: u64,
    pub emitted_qty: u64,
    pub not_observable_qty: u64,
}

impl TtptRedactedShare {
    pub const fn new(redacted_qty: u64, emitted_qty: u64, not_observable_qty: u64) -> Self {
        Self {
            redacted_qty,
            emitted_qty,
            not_observable_qty,
        }
    }

    /// Aggregate exact cell counts per `B3D-WP-10-42`, counting `SuppressedToken` as `Redacted`
    /// and excluding non-qty columns and rows outside registered `product × region` scope.
    pub fn from_cells(cells: &[TtptObservedCell]) -> Self {
        let mut redacted_qty = 0u64;
        let mut emitted_qty = 0u64;
        let mut not_observable_qty = 0u64;
        for cell in cells {
            if !cell.in_registered_product_region || !cell.is_qty_cell {
                continue;
            }
            match cell.state {
                TtptCellState::Emitted => emitted_qty = emitted_qty.saturating_add(1),
                TtptCellState::Redacted | TtptCellState::SuppressedToken => {
                    redacted_qty = redacted_qty.saturating_add(1);
                }
                TtptCellState::NotObservable => {
                    not_observable_qty = not_observable_qty.saturating_add(1);
                }
            }
        }
        Self {
            redacted_qty,
            emitted_qty,
            not_observable_qty,
        }
    }

    /// Exact denominator `Emitted + Redacted + NotObservable` (widened to `u128` to avoid overflow).
    pub const fn denominator(self) -> u128 {
        self.redacted_qty as u128 + self.emitted_qty as u128 + self.not_observable_qty as u128
    }

    /// Exact reduced [`Ratio`] (`None` when the denominator is zero or exceeds `i64` range).
    pub fn ratio(self) -> Option<Ratio> {
        let num = i64::try_from(self.redacted_qty).ok()?;
        let den = i64::try_from(self.denominator()).ok()?;
        if den == 0 {
            return None;
        }
        Ratio::new(num, den).ok()
    }

    /// Strict inequality `redacted_share > 1/2` (`2 * redacted > denominator`, zero rounding).
    /// Returns `false` when the denominator is zero or when `redacted_share == 1/2`.
    pub const fn exceeds_half(self) -> bool {
        let den = self.denominator();
        den > 0 && (self.redacted_qty as u128) * 2 > den
    }
}

/// Capture state of one expected bimonthly TTPT issue.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum TtptIssueStatus {
    /// Quarantined issue with exact [`TtptRedactedShare`]. Archived releases are accepted at M0.
    Observed {
        share: TtptRedactedShare,
        archived: bool,
    },
    /// Officially suspended series backed by a mirrored `FMT-SNAP-1` publisher notice snapshot
    /// (B3D-WP-03-58).
    Suspended { notice_snapshot: Box<Snapshot> },
    /// Unfetched / transient `Pending/268` issue: counts as **neither** suspended **nor** Redacted
    /// (B3D-WP-03-58 (2)).
    Pending268,
}

/// One expected TTPT issue in release order (oldest → newest).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TtptIssue {
    pub issue_id: String,
    pub status: TtptIssueStatus,
}

/// Status of the W. LA `KILL-DATA-01` branch (B3D-WP-03-58).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LaBranchStatus {
    /// Owner has not yet populated W. LA thresholds in `OPEN-DATA-1`'s query log.
    Untested,
    Passed,
    Failed,
}

/// Enforced ADR-DATA-02 role of LDAF series: structurally always validation-only (no swap!).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LdafRole {
    ValidationOnly,
}

/// Active Southern price-anchor policy returned by [`evaluate_kd01`].
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PriceSourcePolicy {
    LiveTtpt {
        ldaf_role: LdafRole,
    },
    FrozenTtptReplay {
        snapshot_id: SnapshotId,
        current_prices_indeterminate: bool,
        ldaf_role: LdafRole,
    },
}

/// Registered `KILL-DATA-01` fallback selection and bound provenance (§33.7, §33.10).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WedgeFallbackPlan {
    pub east_tx_only: bool,
    pub pooled_gulf_south: bool,
    pub active_fia_states: Vec<String>,
    pub calibration_class: EvidenceClass,
    pub price_policy: PriceSourcePolicy,
    pub provenance_sources: Vec<String>,
}

/// Inputs to one `KILL-DATA-01` evaluation ("M0 M1; on release").
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Kd01Input {
    pub milestone: Milestone,
    pub query_log: OpenData1QueryLog,
    /// Expected consecutive TTPT issues in chronological order (oldest first, newest last).
    pub ttpt_issues: Vec<TtptIssue>,
    /// Pinned Replay snapshot id used if TTPT triggers the fallback (never swapped to LDAF).
    pub frozen_ttpt_snapshot: SnapshotId,
    pub tx_sources: Vec<String>,
    pub la_sources: Vec<String>,
    pub gulf_south_sources: Vec<String>,
}

/// Structured evaluation of `KILL-DATA-01`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Kd01Evaluation {
    pub tx_fia_failed: bool,
    pub la_status: LaBranchStatus,
    pub ttpt_suspended: bool,
    pub ttpt_two_consecutive_over_half: bool,
    pub ttpt_failed: bool,
    pub archived_issues_used: usize,
    pub fired: bool,
    pub outcome: Option<EvidenceOutcome>,
    pub fallback: WedgeFallbackPlan,
    pub assessment: Option<KillAssessmentArtifact>,
}

/// Validate a `Snapshot` canonically before trusting it as a mirrored publisher/agency notice.
fn verify_notice_snapshot(snap: &Snapshot, locator: &str) -> Result<SnapshotId, Refusal> {
    let bytes = snap.p8_bytes();
    let decoded = Snapshot::from_p8(&bytes).map_err(|_| r218(locator))?;
    if decoded != *snap {
        return Err(r218(locator));
    }
    Ok(snap.id())
}

/// Evaluate `KILL-DATA-01` using exact strict inequalities (`C < 20 || P < 200`, W. LA below
/// Data Lead thresholds when supplied else `Untested`, TTPT suspended with mirrored notice or
/// `redacted_share > 1/2` in **each** of the last two expected consecutive issues; `Pending/268`
/// counts as neither; archived issues accepted at `M0`).
pub fn evaluate_kd01(input: &Kd01Input, synthetic: bool) -> Result<Kd01Evaluation, Refusal> {
    input.query_log.validate()?;

    let tx_fia_failed = input.query_log.tx_counties < TX_MIN_COUNTIES
        || input.query_log.tx_valid_pairs < TX_MIN_PAIRS;

    let la_status = match input.query_log.la_thresholds {
        None => LaBranchStatus::Untested,
        Some(t) => {
            if input.query_log.w_la_counties < t.min_counties
                || input.query_log.w_la_valid_pairs < t.min_valid_pairs
            {
                LaBranchStatus::Failed
            } else {
                LaBranchStatus::Passed
            }
        }
    };

    let mut ttpt_suspended = false;
    for issue in &input.ttpt_issues {
        if let TtptIssueStatus::Suspended { notice_snapshot } = &issue.status {
            verify_notice_snapshot(notice_snapshot, "gates.kill_data.kd01.ttpt_notice")?;
            ttpt_suspended = true;
        }
    }

    let mut archived_issues_used = 0usize;
    let ttpt_two_consecutive_over_half = if input.ttpt_issues.len() >= 2 {
        let last_two = &input.ttpt_issues[input.ttpt_issues.len() - 2..];
        let mut both_over = true;
        for issue in last_two {
            match &issue.status {
                TtptIssueStatus::Observed { share, archived } => {
                    if *archived {
                        if input.milestone == Milestone::M0 {
                            archived_issues_used += 1;
                        } else {
                            both_over = false;
                            continue;
                        }
                    }
                    if !share.exceeds_half() {
                        both_over = false;
                    }
                }
                TtptIssueStatus::Pending268 | TtptIssueStatus::Suspended { .. } => {
                    both_over = false;
                }
            }
        }
        both_over
    } else {
        false
    };

    let ttpt_failed = ttpt_suspended || ttpt_two_consecutive_over_half;
    let la_only_failed = !tx_fia_failed && la_status == LaBranchStatus::Failed;
    let fired = tx_fia_failed || la_only_failed || ttpt_failed;

    let (active_fia_states, calibration_class, mut provenance_sources) = if tx_fia_failed {
        (
            GULF_SOUTH_FIA_POOL.iter().map(|s| (*s).to_owned()).collect(),
            EvidenceClass::Transferred {
                aoa: AoaId(Digest32::derive(
                    SUPPORT_DOMAIN,
                    b"KILL-DATA-01:gulf-south-fia-pool",
                )),
            },
            input.gulf_south_sources.clone(),
        )
    } else if la_only_failed {
        // East TX fallback: drop W. LA strata and bind only actual TX provenance (§33.7).
        (
            vec!["TX".to_owned()],
            EvidenceClass::ModelledCalibrated,
            input.tx_sources.clone(),
        )
    } else {
        let mut combined = input.tx_sources.clone();
        combined.extend(input.la_sources.iter().cloned());
        (
            vec!["TX".to_owned(), "LA".to_owned()],
            EvidenceClass::ModelledCalibrated,
            combined,
        )
    };
    provenance_sources.sort();
    provenance_sources.dedup();

    let price_policy = if ttpt_failed {
        PriceSourcePolicy::FrozenTtptReplay {
            snapshot_id: input.frozen_ttpt_snapshot,
            current_prices_indeterminate: true,
            ldaf_role: LdafRole::ValidationOnly,
        }
    } else {
        PriceSourcePolicy::LiveTtpt {
            ldaf_role: LdafRole::ValidationOnly,
        }
    };

    let fallback = WedgeFallbackPlan {
        east_tx_only: la_only_failed,
        pooled_gulf_south: tx_fia_failed,
        active_fia_states,
        calibration_class,
        price_policy,
        provenance_sources,
    };

    let (outcome, assessment) = if fired {
        let support_val = obj([
            ("evalid", input.query_log.evalid.to_value()),
            ("kill", Value::str(KILL_DATA_01_ID)),
            ("la_only_failed", Value::Bool(la_only_failed)),
            ("milestone", Value::str(input.milestone.as_str())),
            ("provisional", Value::Bool(input.query_log.provisional)),
            ("sqlite3_sha256", input.query_log.sqlite3_sha256.to_value()),
            (
                "sqlite3_version",
                input.query_log.sqlite3_version.to_value(),
            ),
            ("synthetic", Value::Bool(synthetic)),
            ("ttpt_failed", Value::Bool(ttpt_failed)),
            ("ttpt_suspended", Value::Bool(ttpt_suspended)),
            (
                "tx_counties",
                Value::Int(i128::from(input.query_log.tx_counties)),
            ),
            ("tx_fia_failed", Value::Bool(tx_fia_failed)),
            (
                "tx_valid_pairs",
                Value::Int(i128::from(input.query_log.tx_valid_pairs)),
            ),
        ]);
        let disp_val = obj([
            ("east_tx_only", Value::Bool(fallback.east_tx_only)),
            ("kill", Value::str(KILL_DATA_01_ID)),
            ("ldaf_swap", Value::Bool(false)),
            ("pooled_gulf_south", Value::Bool(fallback.pooled_gulf_south)),
            ("synthetic", Value::Bool(synthetic)),
            ("ttpt_frozen_replay", Value::Bool(ttpt_failed)),
        ]);
        let art = build_blocked_by_data_assessment(
            KILL_DATA_01_ID,
            support_val,
            disp_val,
            synthetic,
        )?;
        (Some(EvidenceOutcome::BlockedByData), Some(art))
    } else {
        (None, None)
    };

    Ok(Kd01Evaluation {
        tx_fia_failed,
        la_status,
        ttpt_suspended,
        ttpt_two_consecutive_over_half,
        ttpt_failed,
        archived_issues_used,
        fired,
        outcome,
        fallback,
        assessment,
    })
}

/// Evaluate `KILL-DATA-01` once per release in `releases` ("on release", §33.10).
pub fn evaluate_kd01_on_releases(
    releases: &[Kd01Input],
    synthetic: bool,
) -> Result<Vec<Kd01Evaluation>, Refusal> {
    let mut out = Vec::with_capacity(releases.len());
    for release in releases {
        out.push(evaluate_kd01(release, synthetic)?);
    }
    Ok(out)
}

// ----------------------------------------------------------------------------- KILL-DATA-02

/// Exact calendar-month difference on [`CivilDate`], ignoring day of month (`B3D-WP-03-79`):
/// `12 * (assessment.year - published.year) + (assessment.month - published.month)`.
///
/// Examples:
/// - `2024-01-31 -> 2026-01-30` is `24` (does not fire `> 24`).
/// - `2024-01-31 -> 2026-02-01` is `25` (fires `> 24`).
pub fn calendar_month_age(published: CivilDate, assessment: CivilDate) -> i64 {
    12 * (i64::from(assessment.year()) - i64::from(published.year()))
        + (i64::from(assessment.month()) - i64::from(published.month()))
}

/// Last required publication date for one registered FIA state.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StatePublicationStatus {
    pub state: String,
    pub last_required_publication: CivilDate,
}

/// Official agency/publisher halt claim. Fires **only** when backed by an `FMT-SNAP-1` notice
/// snapshot (`B3D-WP-03-58`); a bare boolean flag without a snapshot does not fire.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct OfficialHaltClaim {
    pub flagged: bool,
    pub notice_snapshot: Option<Snapshot>,
}

/// Temporal resolution rule enforced when `KILL-DATA-02` freezes a vintage.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ResolutionMode {
    Standard,
    AvailabilityTimeOnly,
}

/// Registered `KILL-DATA-02` fallback state (§33.10).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Kd02FallbackPlan {
    pub frozen_vintage: Option<String>,
    pub resolution_mode: ResolutionMode,
    pub post_freeze_claim_class: EvidenceClass,
}

impl Kd02FallbackPlan {
    /// Cap any claim whose reference date lies beyond the frozen vintage to
    /// `EvidenceClass::ModelledUncalibrated` (§33.10).
    pub fn classify_claim(&self, beyond_frozen_vintage: bool, proposed: EvidenceClass) -> EvidenceClass {
        if self.frozen_vintage.is_some() && beyond_frozen_vintage {
            EvidenceClass::ModelledUncalibrated
        } else {
            proposed
        }
    }
}

/// Inputs to `KILL-DATA-02` evaluation (predicate exercised at M0/M1; operational trigger from M2).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Kd02Input {
    pub milestone: Milestone,
    pub assessment_date: CivilDate,
    pub states: Vec<StatePublicationStatus>,
    pub official_halt: OfficialHaltClaim,
    pub last_pinned_vintage: String,
}

/// Structured evaluation of `KILL-DATA-02`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Kd02Evaluation {
    pub state_ages_months: BTreeMap<String, i64>,
    pub stale_states: Vec<String>,
    pub halt_substantiated: bool,
    /// Raw predicate value (exercised at all milestones including M0/M1 drills).
    pub predicate_fired: bool,
    /// True iff `milestone >= Milestone::M2` (`KILL-DATA-02` operational start).
    pub operational_armed: bool,
    /// True iff `operational_armed && predicate_fired`. Always `false` at M0 and M1.
    pub operational_fired: bool,
    pub outcome: Option<EvidenceOutcome>,
    pub fallback: Kd02FallbackPlan,
    pub assessment: Option<KillAssessmentArtifact>,
}

/// Evaluate `KILL-DATA-02`: official halt (only with canonical `FMT-SNAP-1` notice snapshot) or
/// strict `calendar_month_age > 24` in `>= 3` registered FIA states (`B3D-WP-03-58`, `-79`).
///
/// Rejects duplicate state codes or empty `last_pinned_vintage` with `REF_218`. Before
/// `Milestone::M2`, the predicate result and drill fallback are reported while
/// `operational_fired` stays `false`.
pub fn evaluate_kd02(input: &Kd02Input, synthetic: bool) -> Result<Kd02Evaluation, Refusal> {
    if input.last_pinned_vintage.trim().is_empty() {
        return Err(r218("gates.kill_data.kd02.empty_vintage"));
    }

    let mut state_ages_months = BTreeMap::new();
    let mut stale_states = Vec::new();
    for entry in &input.states {
        if !REGISTERED_FIA_STATES.contains(&entry.state.as_str()) {
            return Err(r218("gates.kill_data.kd02.unregistered_state"));
        }
        let age = calendar_month_age(entry.last_required_publication, input.assessment_date);
        if state_ages_months.insert(entry.state.clone(), age).is_some() {
            return Err(r218("gates.kill_data.kd02.duplicate_state"));
        }
        if age > KD02_MAX_AGE_MONTHS {
            stale_states.push(entry.state.clone());
        }
    }
    stale_states.sort();

    let halt_snapshot_id = match (&input.official_halt.flagged, &input.official_halt.notice_snapshot)
    {
        (true, Some(snap)) => Some(verify_notice_snapshot(
            snap,
            "gates.kill_data.kd02.halt_notice",
        )?),
        _ => None,
    };
    let halt_substantiated = halt_snapshot_id.is_some();

    let predicate_fired = halt_substantiated || stale_states.len() >= KD02_MIN_STALE_STATES;
    let operational_armed = input.milestone >= Milestone::M2;
    let operational_fired = operational_armed && predicate_fired;

    let fallback = if predicate_fired {
        Kd02FallbackPlan {
            frozen_vintage: Some(input.last_pinned_vintage.clone()),
            resolution_mode: ResolutionMode::AvailabilityTimeOnly,
            post_freeze_claim_class: EvidenceClass::ModelledUncalibrated,
        }
    } else {
        Kd02FallbackPlan {
            frozen_vintage: None,
            resolution_mode: ResolutionMode::Standard,
            post_freeze_claim_class: EvidenceClass::ModelledCalibrated,
        }
    };

    let (outcome, assessment) = if predicate_fired {
        let stale_vals: Vec<Value> = stale_states.iter().map(Value::str).collect();
        let snap_val = match halt_snapshot_id {
            Some(id) => id.0.to_value(),
            None => Value::Null,
        };
        let support_val = obj([
            (
                "assessment_date",
                Value::str(input.assessment_date.to_string()),
            ),
            ("halt_notice_snapshot", snap_val),
            ("halt_substantiated", Value::Bool(halt_substantiated)),
            ("kill", Value::str(KILL_DATA_02_ID)),
            ("milestone", Value::str(input.milestone.as_str())),
            ("operational_armed", Value::Bool(operational_armed)),
            ("operational_fired", Value::Bool(operational_fired)),
            ("stale_states", Value::Array(stale_vals)),
            ("synthetic", Value::Bool(synthetic)),
        ]);
        let disp_val = obj([
            ("frozen_vintage", input.last_pinned_vintage.to_value()),
            ("kill", Value::str(KILL_DATA_02_ID)),
            ("post_freeze_class", Value::str("ModelledUncalibrated")),
            ("resolution_mode", Value::str("AvailabilityTimeOnly")),
            ("synthetic", Value::Bool(synthetic)),
        ]);
        let art = build_blocked_by_data_assessment(
            KILL_DATA_02_ID,
            support_val,
            disp_val,
            synthetic,
        )?;
        (Some(EvidenceOutcome::BlockedByData), Some(art))
    } else {
        (None, None)
    };

    Ok(Kd02Evaluation {
        state_ages_months,
        stale_states,
        halt_substantiated,
        predicate_fired,
        operational_armed,
        operational_fired,
        outcome,
        fallback,
        assessment,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use fforest_core::ids::{PersonId, Principal, ReleaseId, RoleId, SourceId};
    use fforest_core::sha256::sha256;
    use fforest_core::time::{ForestTime, TimeBounds, TimeEvidence, TimeSource, VintageRef};

    fn d(y: i32, m: u8, day: u8) -> CivilDate {
        CivilDate::new(y, m, day).expect("valid civil date")
    }

    fn sample_snapshot(source_str: &str, release_str: &str, body: &[u8]) -> Snapshot {
        let source = SourceId::new(source_str).expect("source id");
        let vintage = VintageRef {
            source: source.clone(),
            tag: release_str.to_owned(),
        };
        let release = ReleaseId::new(release_str).expect("release id");
        let t = ForestTime::from_civil(d(2026, 3, 15), 0).expect("time");
        let bounds = TimeBounds::new(
            t,
            t,
            TimeEvidence {
                source: TimeSource::Mirror,
                receipt: None,
            },
        )
        .expect("bounds");
        let mirror = Principal::Human {
            person: PersonId::new("mirror-role").expect("person"),
            role: RoleId::new("fforest-mirror").expect("role"),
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
        .expect("valid FMT-SNAP-1 snapshot")
    }

    fn base_log(c: u64, p: u64) -> OpenData1QueryLog {
        OpenData1QueryLog {
            evalid: "482025".to_owned(),
            sqlite3_version: "3.46.1".to_owned(),
            sqlite3_sha256: sha256(b"sqlite3-binary-fixture"),
            query_sql_sha256: sha256(b"SELECT COUNT(DISTINCT COUNTYCD), COUNT(*) FROM PLOT"),
            provisional: true,
            tx_counties: c,
            tx_valid_pairs: p,
            w_la_counties: 12,
            w_la_valid_pairs: 120,
            la_thresholds: None,
        }
    }

    fn obs_issue(id: &str, redacted: u64, total: u64, archived: bool) -> TtptIssue {
        assert!(redacted <= total);
        TtptIssue {
            issue_id: id.to_owned(),
            status: TtptIssueStatus::Observed {
                share: TtptRedactedShare::new(redacted, total - redacted, 0),
                archived,
            },
        }
    }

    fn base_kd01(c: u64, p: u64, ttpt_issues: Vec<TtptIssue>) -> Kd01Input {
        let frozen_snap = sample_snapshot("tfs.ttpt", "2025-b6", b"ttpt-frozen-replay").id();
        Kd01Input {
            milestone: Milestone::M0,
            query_log: base_log(c, p),
            ttpt_issues,
            frozen_ttpt_snapshot: frozen_snap,
            tx_sources: vec!["usfs.fia.tx".to_owned(), "tfs.ttpt".to_owned()],
            la_sources: vec!["usfs.fia.la".to_owned()],
            gulf_south_sources: vec![
                "usfs.fia.tx".to_owned(),
                "usfs.fia.la".to_owned(),
                "usfs.fia.ms".to_owned(),
                "usfs.fia.al".to_owned(),
            ],
        }
    }

    fn clean_ttpt() -> Vec<TtptIssue> {
        vec![
            obs_issue("2025-b5", 2, 10, false),
            obs_issue("2025-b6", 3, 10, false),
        ]
    }

    #[test]
    fn kd01_tx_boundaries() {
        let pass = evaluate_kd01(&base_kd01(20, 200, clean_ttpt()), true).expect("eval");
        assert!(!pass.tx_fia_failed);
        assert!(!pass.fired);
        assert_eq!(pass.outcome, None);
        assert!(!pass.fallback.pooled_gulf_south);

        let fail_c = evaluate_kd01(&base_kd01(19, 500, clean_ttpt()), true).expect("eval");
        assert!(fail_c.tx_fia_failed);
        assert!(fail_c.fired);
        assert!(fail_c.fallback.pooled_gulf_south);

        let fail_p = evaluate_kd01(&base_kd01(30, 199, clean_ttpt()), true).expect("eval");
        assert!(fail_p.tx_fia_failed);
        assert!(fail_p.fired);
        assert!(fail_p.fallback.pooled_gulf_south);
    }

    #[test]
    fn kd01_ttpt_two_consecutive_strict() {
        // 1/2 and 1/2: strict "> 50%" does NOT fire.
        let half = evaluate_kd01(
            &base_kd01(
                20,
                200,
                vec![
                    obs_issue("2025-b5", 1, 2, false),
                    obs_issue("2025-b6", 1, 2, false),
                ],
            ),
            true,
        )
        .expect("half");
        assert!(!half.ttpt_failed);
        assert!(!half.fired);

        // 51/100 and 51/100: fires TTPT branch.
        let over = evaluate_kd01(
            &base_kd01(
                20,
                200,
                vec![
                    obs_issue("2025-b5", 51, 100, false),
                    obs_issue("2025-b6", 51, 100, false),
                ],
            ),
            true,
        )
        .expect("over");
        assert!(over.ttpt_two_consecutive_over_half);
        assert!(over.ttpt_failed);
        assert!(over.fired);

        // 51/100 then 49/100: NOT fired.
        let mixed = evaluate_kd01(
            &base_kd01(
                20,
                200,
                vec![
                    obs_issue("2025-b5", 51, 100, false),
                    obs_issue("2025-b6", 49, 100, false),
                ],
            ),
            true,
        )
        .expect("mixed");
        assert!(!mixed.ttpt_failed);
        assert!(!mixed.fired);

        // One suspended issue backed by a mirrored notice snapshot: fired.
        let notice = sample_snapshot("tfs.ttpt", "2026-b1-halt", b"TTPT suspended notice");
        let susp = evaluate_kd01(
            &base_kd01(
                20,
                200,
                vec![
                    obs_issue("2025-b6", 0, 10, false),
                    TtptIssue {
                        issue_id: "2026-b1".to_owned(),
                        status: TtptIssueStatus::Suspended {
                            notice_snapshot: Box::new(notice),
                        },
                    },
                ],
            ),
            true,
        )
        .expect("suspended");
        assert!(susp.ttpt_suspended);
        assert!(susp.ttpt_failed);
        assert!(susp.fired);
    }

    #[test]
    fn kd01_archived_issue_accepted_at_m0() {
        let issues = vec![
            obs_issue("2024-b5-archive", 51, 100, true),
            obs_issue("2024-b6-archive", 51, 100, true),
        ];
        let m0 = evaluate_kd01(&base_kd01(25, 250, issues), true).expect("m0");
        assert_eq!(m0.archived_issues_used, 2);
        assert!(m0.ttpt_failed);
        assert!(m0.fired);

        // Clean archived releases also accepted at M0 without firing.
        let clean_archived = vec![
            obs_issue("2024-b5-archive", 1, 2, true),
            obs_issue("2024-b6-archive", 4, 10, true),
        ];
        let m0_ok = evaluate_kd01(&base_kd01(25, 250, clean_archived), true).expect("m0 ok");
        assert_eq!(m0_ok.archived_issues_used, 2);
        assert!(!m0_ok.fired);
    }

    #[test]
    fn kd01_gulf_south_is_transferred() {
        let res = evaluate_kd01(&base_kd01(19, 250, clean_ttpt()), true).expect("gulf south");
        assert!(res.fallback.pooled_gulf_south);
        assert_eq!(res.fallback.active_fia_states, vec!["TX", "LA", "MS", "AL"]);
        assert!(matches!(
            res.fallback.calibration_class,
            EvidenceClass::Transferred { .. }
        ));
    }

    #[test]
    fn kd01_ttpt_share_qty_cells() {
        // 6 Redacted (2 of them suppressed-token cells), 3 Emitted, 1 NotObservable in registered
        // product x region qty cells => exact share 6/10 = 3/5.
        let mut cells = Vec::new();
        for _ in 0..4 {
            cells.push(TtptObservedCell {
                in_registered_product_region: true,
                is_qty_cell: true,
                state: TtptCellState::Redacted,
            });
        }
        for _ in 0..2 {
            cells.push(TtptObservedCell {
                in_registered_product_region: true,
                is_qty_cell: true,
                state: TtptCellState::SuppressedToken,
            });
        }
        for _ in 0..3 {
            cells.push(TtptObservedCell {
                in_registered_product_region: true,
                is_qty_cell: true,
                state: TtptCellState::Emitted,
            });
        }
        cells.push(TtptObservedCell {
            in_registered_product_region: true,
            is_qty_cell: true,
            state: TtptCellState::NotObservable,
        });
        // Non-qty cells and rows outside registered product x region MUST be ignored.
        for _ in 0..10 {
            cells.push(TtptObservedCell {
                in_registered_product_region: true,
                is_qty_cell: false,
                state: TtptCellState::Emitted,
            });
            cells.push(TtptObservedCell {
                in_registered_product_region: false,
                is_qty_cell: true,
                state: TtptCellState::Emitted,
            });
        }

        let share = TtptRedactedShare::from_cells(&cells);
        assert_eq!(share.redacted_qty, 6);
        assert_eq!(share.emitted_qty, 3);
        assert_eq!(share.not_observable_qty, 1);
        assert_eq!(share.denominator(), 10);
        assert_eq!(share.ratio(), Some(Ratio::new(6, 10).expect("6/10")));
        assert!(share.exceeds_half());
    }

    #[test]
    fn kd01_ttpt_no_ldaf_swap() {
        let input = base_kd01(
            25,
            250,
            vec![
                obs_issue("2025-b5", 51, 100, false),
                obs_issue("2025-b6", 51, 100, false),
            ],
        );
        let expected_snap = input.frozen_ttpt_snapshot;
        let res = evaluate_kd01(&input, true).expect("ttpt fail");
        assert_eq!(
            res.fallback.price_policy,
            PriceSourcePolicy::FrozenTtptReplay {
                snapshot_id: expected_snap,
                current_prices_indeterminate: true,
                ldaf_role: LdafRole::ValidationOnly,
            }
        );
        assert!(
            res.fallback
                .provenance_sources
                .iter()
                .all(|s| !s.contains("ldaf"))
        );
    }

    #[test]
    fn kd01_la_only_owner_thresholds() {
        // Without owner thresholds, W. LA branch is Untested and does NOT fire.
        let untested = evaluate_kd01(&base_kd01(22, 220, clean_ttpt()), true).expect("untested");
        assert_eq!(untested.la_status, LaBranchStatus::Untested);
        assert!(!untested.fired);

        // At threshold: Passed, not fired.
        let mut at_thresh = base_kd01(22, 220, clean_ttpt());
        at_thresh.query_log.la_thresholds = Some(LaThresholds {
            min_counties: 12,
            min_valid_pairs: 120,
        });
        let passed = evaluate_kd01(&at_thresh, true).expect("at threshold");
        assert_eq!(passed.la_status, LaBranchStatus::Passed);
        assert!(!passed.fired);

        // One below threshold on W. LA counties (TX passes): fires East TX branch, drops W. LA.
        let mut below = at_thresh;
        below.query_log.w_la_counties = 11;
        let fired = evaluate_kd01(&below, true).expect("below threshold");
        assert_eq!(fired.la_status, LaBranchStatus::Failed);
        assert!(fired.fired);
        assert!(fired.fallback.east_tx_only);
        assert!(!fired.fallback.pooled_gulf_south);
        assert_eq!(fired.fallback.active_fia_states, vec!["TX"]);
        assert!(
            !fired
                .fallback
                .provenance_sources
                .contains(&"usfs.fia.la".to_owned())
        );
        assert!(
            fired
                .fallback
                .provenance_sources
                .contains(&"usfs.fia.tx".to_owned())
        );
    }

    #[test]
    fn kd01_pending_268_counts_neither() {
        let issues = vec![
            obs_issue("2025-b5", 51, 100, false),
            TtptIssue {
                issue_id: "2025-b6".to_owned(),
                status: TtptIssueStatus::Pending268,
            },
        ];
        let res = evaluate_kd01(&base_kd01(25, 250, issues), true).expect("pending");
        assert!(!res.ttpt_suspended);
        assert!(!res.ttpt_two_consecutive_over_half);
        assert!(!res.ttpt_failed);
        assert!(!res.fired);
    }

    #[test]
    fn kd01_counts_provisional_logged() {
        let log = base_log(24, 310);
        let bytes = log.to_p8().expect("encode provisional log");
        let round = OpenData1QueryLog::from_p8(&bytes).expect("decode provisional log");
        assert_eq!(round, log);
        assert!(round.provisional);
        assert_eq!(round.sqlite3_version, "3.46.1");

        // Non-provisional or missing sqlite3_version refuses REF_218.
        let mut non_prov = log.clone();
        non_prov.provisional = false;
        assert_eq!(non_prov.validate().unwrap_err().code(), REF_218);

        let mut no_ver = log;
        no_ver.sqlite3_version.clear();
        assert_eq!(no_ver.validate().unwrap_err().code(), REF_218);
    }

    #[test]
    fn kd01_release_sequence_evaluates_each_release() {
        let seq = vec![
            base_kd01(25, 250, vec![obs_issue("2025-b4", 51, 100, false)]),
            base_kd01(
                25,
                250,
                vec![
                    obs_issue("2025-b4", 51, 100, false),
                    obs_issue("2025-b5", 49, 100, false),
                ],
            ),
            base_kd01(
                25,
                250,
                vec![
                    obs_issue("2025-b4", 51, 100, false),
                    obs_issue("2025-b5", 51, 100, false),
                    obs_issue("2025-b6", 51, 100, false),
                ],
            ),
        ];
        let evals = evaluate_kd01_on_releases(&seq, true).expect("sequence");
        assert_eq!(evals.len(), 3);
        assert!(!evals[0].fired);
        assert!(!evals[1].fired);
        assert!(evals[2].fired);
    }

    fn kd02_states(specs: &[(&str, CivilDate)]) -> Vec<StatePublicationStatus> {
        specs
            .iter()
            .map(|(st, dt)| StatePublicationStatus {
                state: (*st).to_owned(),
                last_required_publication: *dt,
            })
            .collect()
    }

    #[test]
    fn kd02_three_states_over_24() {
        let assess = d(2026, 4, 15);
        // 3 states at exactly 24 months: not fired.
        let eq24 = evaluate_kd02(
            &Kd02Input {
                milestone: Milestone::M2,
                assessment_date: assess,
                states: kd02_states(&[
                    ("TX", d(2024, 4, 15)),
                    ("LA", d(2024, 4, 15)),
                    ("AL", d(2024, 4, 15)),
                    ("MS", d(2025, 10, 15)),
                ]),
                official_halt: OfficialHaltClaim::default(),
                last_pinned_vintage: "fiadb-2024-q2".to_owned(),
            },
            true,
        )
        .expect("eq24");
        assert!(!eq24.predicate_fired);
        assert!(!eq24.operational_fired);

        // 2 states at 25 months: not fired.
        let two25 = evaluate_kd02(
            &Kd02Input {
                milestone: Milestone::M2,
                assessment_date: assess,
                states: kd02_states(&[
                    ("TX", d(2024, 3, 15)),
                    ("LA", d(2024, 3, 15)),
                    ("AL", d(2024, 4, 15)),
                ]),
                official_halt: OfficialHaltClaim::default(),
                last_pinned_vintage: "fiadb-2024-q2".to_owned(),
            },
            true,
        )
        .expect("two25");
        assert_eq!(two25.stale_states.len(), 2);
        assert!(!two25.predicate_fired);

        // 3 states at 25 months: fired.
        let three25 = evaluate_kd02(
            &Kd02Input {
                milestone: Milestone::M2,
                assessment_date: assess,
                states: kd02_states(&[
                    ("TX", d(2024, 3, 15)),
                    ("LA", d(2024, 3, 15)),
                    ("AL", d(2024, 3, 15)),
                ]),
                official_halt: OfficialHaltClaim::default(),
                last_pinned_vintage: "fiadb-2024-q2".to_owned(),
            },
            true,
        )
        .expect("three25");
        assert_eq!(three25.stale_states, vec!["AL", "LA", "TX"]);
        assert!(three25.predicate_fired);
        assert!(three25.operational_armed);
        assert!(three25.operational_fired);
    }

    #[test]
    fn kd02_operational_off_before_m2() {
        for ms in [Milestone::M0, Milestone::M1] {
            let res = evaluate_kd02(
                &Kd02Input {
                    milestone: ms,
                    assessment_date: d(2026, 4, 15),
                    states: kd02_states(&[
                        ("TX", d(2024, 3, 15)),
                        ("LA", d(2024, 3, 15)),
                        ("MS", d(2024, 3, 15)),
                    ]),
                    official_halt: OfficialHaltClaim::default(),
                    last_pinned_vintage: "fiadb-2024-q1".to_owned(),
                },
                true,
            )
            .expect("eval");
            assert!(res.predicate_fired);
            assert!(!res.operational_armed);
            assert!(!res.operational_fired);
        }
    }

    #[test]
    fn kd02_caps_claims() {
        let res = evaluate_kd02(
            &Kd02Input {
                milestone: Milestone::M2,
                assessment_date: d(2026, 5, 1),
                states: kd02_states(&[
                    ("TX", d(2024, 3, 1)),
                    ("LA", d(2024, 3, 1)),
                    ("GA", d(2024, 3, 1)),
                ]),
                official_halt: OfficialHaltClaim::default(),
                last_pinned_vintage: "fiadb-2024-q1".to_owned(),
            },
            true,
        )
        .expect("eval");
        assert_eq!(
            res.fallback.frozen_vintage.as_deref(),
            Some("fiadb-2024-q1")
        );
        assert_eq!(res.fallback.resolution_mode, ResolutionMode::AvailabilityTimeOnly);
        assert_eq!(
            res.fallback.post_freeze_claim_class,
            EvidenceClass::ModelledUncalibrated
        );
        assert_eq!(
            res.fallback
                .classify_claim(true, EvidenceClass::ModelledCalibrated),
            EvidenceClass::ModelledUncalibrated
        );
        assert_eq!(
            res.fallback
                .classify_claim(false, EvidenceClass::ModelledCalibrated),
            EvidenceClass::ModelledCalibrated
        );
    }

    #[test]
    fn kd02_calendar_months_strict() {
        assert_eq!(calendar_month_age(d(2024, 3, 15), d(2026, 3, 15)), 24);
        assert_eq!(calendar_month_age(d(2024, 3, 15), d(2026, 4, 15)), 25);

        let r24 = evaluate_kd02(
            &Kd02Input {
                milestone: Milestone::M2,
                assessment_date: d(2026, 3, 15),
                states: kd02_states(&[
                    ("OR", d(2024, 3, 15)),
                    ("WA", d(2024, 3, 15)),
                    ("TX", d(2024, 3, 15)),
                ]),
                official_halt: OfficialHaltClaim::default(),
                last_pinned_vintage: "fiadb-2024".to_owned(),
            },
            true,
        )
        .expect("24");
        assert!(!r24.predicate_fired);

        let r25 = evaluate_kd02(
            &Kd02Input {
                milestone: Milestone::M2,
                assessment_date: d(2026, 4, 15),
                states: kd02_states(&[
                    ("OR", d(2024, 3, 15)),
                    ("WA", d(2024, 3, 15)),
                    ("TX", d(2024, 3, 15)),
                ]),
                official_halt: OfficialHaltClaim::default(),
                last_pinned_vintage: "fiadb-2024".to_owned(),
            },
            true,
        )
        .expect("25");
        assert!(r25.predicate_fired);
    }

    #[test]
    fn kd02_day_of_month_ignored() {
        // B3D-WP-03-79 exact examples.
        assert_eq!(calendar_month_age(d(2024, 1, 31), d(2026, 1, 30)), 24);
        assert_eq!(calendar_month_age(d(2024, 1, 31), d(2026, 2, 1)), 25);

        let jan30 = evaluate_kd02(
            &Kd02Input {
                milestone: Milestone::M2,
                assessment_date: d(2026, 1, 30),
                states: kd02_states(&[
                    ("TX", d(2024, 1, 31)),
                    ("LA", d(2024, 1, 31)),
                    ("AL", d(2024, 1, 31)),
                ]),
                official_halt: OfficialHaltClaim::default(),
                last_pinned_vintage: "fiadb-2024-01".to_owned(),
            },
            true,
        )
        .expect("jan30");
        assert!(!jan30.predicate_fired);

        let feb01 = evaluate_kd02(
            &Kd02Input {
                milestone: Milestone::M2,
                assessment_date: d(2026, 2, 1),
                states: kd02_states(&[
                    ("TX", d(2024, 1, 31)),
                    ("LA", d(2024, 1, 31)),
                    ("AL", d(2024, 1, 31)),
                ]),
                official_halt: OfficialHaltClaim::default(),
                last_pinned_vintage: "fiadb-2024-01".to_owned(),
            },
            true,
        )
        .expect("feb01");
        assert!(feb01.predicate_fired);
    }

    #[test]
    fn kd02_halt_needs_notice_snapshot() {
        let fresh_states = kd02_states(&[("TX", d(2026, 1, 1)), ("LA", d(2026, 1, 1))]);

        // Flagged halt with NO snapshot: does NOT fire.
        let bare = evaluate_kd02(
            &Kd02Input {
                milestone: Milestone::M2,
                assessment_date: d(2026, 3, 15),
                states: fresh_states.clone(),
                official_halt: OfficialHaltClaim {
                    flagged: true,
                    notice_snapshot: None,
                },
                last_pinned_vintage: "fiadb-2026-01".to_owned(),
            },
            true,
        )
        .expect("bare halt");
        assert!(!bare.halt_substantiated);
        assert!(!bare.predicate_fired);

        // Flagged halt WITH mirrored FMT-SNAP-1 notice snapshot: fires.
        let snap = sample_snapshot("usfs.fia", "2026-halt-notice", b"USFS FIADB halted");
        let substantiated = evaluate_kd02(
            &Kd02Input {
                milestone: Milestone::M2,
                assessment_date: d(2026, 3, 15),
                states: fresh_states,
                official_halt: OfficialHaltClaim {
                    flagged: true,
                    notice_snapshot: Some(snap),
                },
                last_pinned_vintage: "fiadb-2026-01".to_owned(),
            },
            true,
        )
        .expect("substantiated halt");
        assert!(substantiated.halt_substantiated);
        assert!(substantiated.predicate_fired);
        assert!(substantiated.operational_fired);
    }

    #[test]
    fn kd01_kd02_outcome_blocked_by_data() {
        let kd01 = evaluate_kd01(&base_kd01(19, 199, clean_ttpt()), true).expect("kd01");
        assert_eq!(kd01.outcome, Some(EvidenceOutcome::BlockedByData));
        let a1 = kd01.assessment.expect("kd01 assessment");
        assert!(a1.synthetic);
        assert_eq!(a1.assessment.kill.as_str(), KILL_DATA_01_ID);
        assert_eq!(a1.assessment.outcome, EvidenceOutcome::BlockedByData);
        assert_eq!(
            a1.assessment_digest,
            Digest32::derive(KILL_ASSESSMENT_DOMAIN, &a1.assessment_p8)
        );
        assert_eq!(a1.assessment.digest().expect("digest"), a1.assessment_digest);
        assert_eq!(
            a1.assessment.support,
            Digest32::derive(SUPPORT_DOMAIN, &a1.support_p8)
        );

        let kd02 = evaluate_kd02(
            &Kd02Input {
                milestone: Milestone::M2,
                assessment_date: d(2026, 4, 15),
                states: kd02_states(&[
                    ("TX", d(2024, 3, 15)),
                    ("LA", d(2024, 3, 15)),
                    ("MS", d(2024, 3, 15)),
                ]),
                official_halt: OfficialHaltClaim::default(),
                last_pinned_vintage: "fiadb-2024-03".to_owned(),
            },
            true,
        )
        .expect("kd02");
        assert_eq!(kd02.outcome, Some(EvidenceOutcome::BlockedByData));
        let a2 = kd02.assessment.expect("kd02 assessment");
        assert!(a2.synthetic);
        assert_eq!(a2.assessment.kill.as_str(), KILL_DATA_02_ID);
        assert_eq!(a2.assessment.outcome, EvidenceOutcome::BlockedByData);
        assert_eq!(
            a2.assessment_digest,
            Digest32::derive(KILL_ASSESSMENT_DOMAIN, &a2.assessment_p8)
        );
        assert_eq!(a2.assessment.digest().expect("digest"), a2.assessment_digest);
    }

    fn splitmix64(state: &mut u64) -> u64 {
        *state = state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = *state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    #[test]
    fn prop_kd01_predicate_monotone() {
        let mut rng = 0x5eed_0001_u64;
        for _ in 0..512 {
            let c = splitmix64(&mut rng) % 40;
            let p = splitmix64(&mut rng) % 400;
            let den1 = (splitmix64(&mut rng) % 40) + 1;
            let den2 = (splitmix64(&mut rng) % 40) + 1;
            let r1 = splitmix64(&mut rng) % (den1 + 1);
            let r2 = splitmix64(&mut rng) % (den2 + 1);

            let base = evaluate_kd01(
                &base_kd01(
                    c,
                    p,
                    vec![
                        obs_issue("i1", r1, den1, false),
                        obs_issue("i2", r2, den2, false),
                    ],
                ),
                true,
            )
            .expect("base");

            if base.fired {
                // Lowering C or P, or raising either Redacted numerator, must keep fired == true.
                let c_lo = c.saturating_sub(splitmix64(&mut rng) % 10);
                let p_lo = p.saturating_sub(splitmix64(&mut rng) % 50);
                let r1_hi = (r1 + (splitmix64(&mut rng) % 10)).min(den1);
                let r2_hi = (r2 + (splitmix64(&mut rng) % 10)).min(den2);
                let worse = evaluate_kd01(
                    &base_kd01(
                        c_lo,
                        p_lo,
                        vec![
                            obs_issue("i1", r1_hi, den1, false),
                            obs_issue("i2", r2_hi, den2, false),
                        ],
                    ),
                    true,
                )
                .expect("worse");
                assert!(
                    worse.fired,
                    "monotonicity violated: ({c},{p},{r1}/{den1},{r2}/{den2}) fired but ({c_lo},{p_lo},{r1_hi}/{den1},{r2_hi}/{den2}) did not"
                );
            }
        }
    }
}
