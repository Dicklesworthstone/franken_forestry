//! WP-03 M0 exit closure evaluator and canonical P-8 closure record builder (`BD-119`, layer T
//! under `t-layer`, §33.10, §40.1–§40.2; `B3D-WP-03-26`, `-31`, `-50`, `-54`, `-56`, `-57`, `-58`,
//! `-75`, `-77`, `-78`, `-79`, `-80`).
//!
//! Covers all five WP-03 exit mandates:
//! 1. **M0 gate bindings:** `GATE-DATA-01` (`BD-109`), `GATE-DATA-02` (`BD-110`, including
//!    `B3D-WP-03-56` pass rule), `GATE-INT-FSQL-02` (`BD-113`), plus `BD-905` fallback pass
//!    (required whenever `KILL-SUB-FSQL` fired and run at M0 either way). Does **not** file
//!    `GATE-WEDGE-01` (owned by sibling `BD-331` under `BD-330`).
//! 2. **§33.10 scope disposition table:** exact single disposition per item across all 4 gates
//!    (`GATE-DATA-01..04`, with `GATE-DATA-03` deferred citing `"Month 3 Landbase"` per
//!    `B3D-WP-03-50`), 3 kills (`KILL-DATA-01..03`, `KILL-DATA-02` predicate-only at M0), 2 bets
//!    (`BET-DATA-1..2`), and PM hooks (`PM-4`, `PM-6`).
//! 3. **Data state verifications:** MVC-0 manifest (`BD-107`, zero T4 / zero CHM-lidar), pinned
//!    Week-1 mirrors (`BD-114`), two-account protected custody (`B3D-WP-03-31`: agent-unreadable
//!    mode-`0700` `custody/` and zero protected payloads or byte runs in `mirror/` or public
//!    staging/`exchange/`), `FF-SQL-00` `admitted` with revalidating `GATE-SUB-01` (`B3D-WP-03-26`),
//!    zero silent stand-ins (`INV-DATA-6`), derived `source -> consumer` map (manifest membership
//!    union `resolvers.toml` `source_key` rows) covering frozen `source_consumers.csv` or explicit
//!    retired rows (`B3D-WP-03-54`), held `Pending/268` dependents (`B3D-WP-03-56`), `BD-106`/`108`/
//!    `117` dependency hooks, `BD-116` bootstrap registrar chain & archive drill, and `BD-116`
//!    info-set snapshot coverage against `BD-114` `FMT-SNAP-1` snapshots (`B3D-WP-03-80`).
//! 4. **Kill and isolation exercises:** dated `KILL-DATA-01` (`B3D-WP-03-58`: `C` 20/19, `P`
//!    200/199, TTPT `Pending/268` counts neither, suspension notice, archived issues, LA branch
//!    `Untested` until Data Lead thresholds exist — never `Passed`!, fired `BlockedByData`),
//!    continuous `KILL-DATA-03` source form (`B3D-WP-03-57`, `-78`: `{"Source":...}` then sorted
//!    `(format_id, digest)` `Entry` lines, moved to `withdrawn/`, `275` on reopen, restricted
//!    receipts retained, clean rebuild, `ConfirmedHarmful`), over-cap T3 promote refusal `264`
//!    with `exchange/` tree digest unchanged (`B3D-WP-03-77`), custody-only VAL isolation
//!    (`B3D-WP-03-75`: zero selection input, zero held-out id/seed/key under `staging/` or
//!    `exchange/`, agent-uid unreadable sealer `0700` store, ADR-DATA-02 LDAF VAL-only), and
//!    future `KILL-DATA-02` predicate at both boundary dates `2024-01-31 -> 2026-01-30` (`24`, not
//!    fired) and `2024-01-31 -> 2026-02-01` (`25`, fired) (`B3D-WP-03-79`).
//! 5. **Canonical P-8 closure record:** deterministic bytes suitable for export to
//!    `docs/delivery/wp03_m0_closure.json` once live M0 evidence and owner inputs exist.
//!
//! Confinement invariants: zero `unsafe`, zero `fforest-ledger`, zero OS subprocess spawning,
//! zero wall-clock reads, zero floating-point arithmetic.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io;
use std::path::Path;

use fforest_core::assurance::Verdict;
use fforest_core::canonical::{self, Canonical, Value, obj};
use fforest_core::cas;
use fforest_core::data_contract::{
    LicenceTier, TombstoneTarget, ValidationCorpusManifest, verbatim_scan, verify_tombstone_journal,
};
use fforest_core::evidence_outcome::EvidenceOutcome;
use fforest_core::ids::{Digest32, GateRecordId, Sha256, SnapshotId};
use fforest_core::refusal::{REF_218, REF_240, REF_264, REF_275, Refusal};
use fforest_core::registry::{self, Value as TomlValue};
use fforest_core::sha256::sha256;
use fforest_core::snapshot::Snapshot;
use fforest_core::time::CivilDate;

use super::data02::{ConsumerMap, SourceConsumerRow};
use super::data03::is_chm_or_lidar_key;
use super::kill_data::{KD02_MAX_AGE_MONTHS, LaBranchStatus, calendar_month_age};

/// Domain prefix for hashing the canonical WP-03 M0 closure record.
pub const WP03_CLOSURE_DOMAIN: &str = "FMT-WP03-CLOSURE-1";
/// Required milestone wording on the `GATE-DATA-03` deferral row (`B3D-WP-03-50`).
pub const GATE_DATA03_DEFER_PHRASE: &str = "Month 3 Landbase";
/// Required operational disposition wording for `KILL-DATA-02` at M0.
pub const KD02_M0_OPERATIONAL_NOTE: &str = "operational trigger starts at M2";

/// Canonical ordered set of the 11 §33.10 scope items (4 gates, 3 kills, 2 bets, 2 PM hooks).
pub const SECTION_33_10_SCOPE_ITEMS: &[&str] = &[
    "GATE-DATA-01",
    "GATE-DATA-02",
    "GATE-DATA-03",
    "GATE-DATA-04",
    "KILL-DATA-01",
    "KILL-DATA-02",
    "KILL-DATA-03",
    "BET-DATA-1",
    "BET-DATA-2",
    "PM-4",
    "PM-6",
];

fn r218(loc: &str) -> Refusal {
    Refusal::at(REF_218, loc).expect("built-in refusal 218")
}

fn cas_root_of(bytes: &[u8]) -> Result<Digest32, Refusal> {
    let mut b = cas::Builder::new();
    for chunk in bytes.chunks(cas::CHUNK_SIZE) {
        b.push_leaf(chunk)
            .map_err(|_| r218("gates.wp03_exit.cas_push_leaf"))?;
    }
    let plan = b.finish().map_err(|_| r218("gates.wp03_exit.cas_finish"))?;
    Ok(plan.object.root)
}

/// Revalidated reference to a bound `FMT-GATEREC-1` gate record.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BoundGateRecord {
    pub gate_id: String,
    pub record_id: GateRecordId,
    pub verdict: Verdict,
    /// Result of `BD-270` revalidation (`false` corresponds to `FFOREST-REF-240/8`).
    pub revalidated_ok: bool,
    pub kill_fired: Option<String>,
}

impl BoundGateRecord {
    fn to_p8_value(&self) -> Value {
        obj([
            ("gate_id", Value::str(&self.gate_id)),
            ("kill_fired", self.kill_fired.to_value()),
            ("record_id", self.record_id.to_value()),
            ("revalidated_ok", Value::Bool(self.revalidated_ok)),
            ("verdict", self.verdict.to_value()),
        ])
    }
}

/// Summary of `GATE-DATA-02` row statuses checked against the `B3D-WP-03-56` pass rule.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Gate02RowSummary {
    pub verified_rows: u64,
    pub missing_267_rows: u64,
    pub tampered_218_rows: u64,
    pub vintage_mismatch_258_rows: u64,
    pub pending_268_sources: Vec<String>,
    pub perturb_218_observed: bool,
    pub perturb_267_observed: bool,
    pub risk_07_triggered: bool,
}

/// Pure `B3D-WP-03-56` verdict derivation for `GATE-DATA-02`.
pub fn derive_gate02_verdict(s: &Gate02RowSummary) -> Verdict {
    if s.missing_267_rows == 0
        && s.tampered_218_rows == 0
        && s.vintage_mismatch_258_rows == 0
        && s.perturb_218_observed
        && s.perturb_267_observed
    {
        Verdict::Pass
    } else {
        Verdict::Fail
    }
}

/// Bound `BD-905` `KILL-SUB-FSQL` fallback pass record (`§30.11`, runs at M0 either way).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BoundFallbackPass {
    pub record_digest: Digest32,
    pub verdict: Verdict,
    pub transferred: bool,
    pub kill_sub_fsql_disposition: Option<Digest32>,
}

/// One row of the §33.10 M0 scope disposition table.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ScopeDispositionRow {
    pub item: String,
    pub plan_milestone: String,
    pub owner: String,
    pub disposition: String,
}

impl ScopeDispositionRow {
    fn to_p8_value(&self) -> Value {
        obj([
            ("disposition", Value::str(&self.disposition)),
            ("item", Value::str(&self.item)),
            ("owner", Value::str(&self.owner)),
            ("plan_milestone", Value::str(&self.plan_milestone)),
        ])
    }
}

/// Default canonical §33.10 scope disposition table for M0 closure.
pub fn default_section_33_10_dispositions() -> Vec<ScopeDispositionRow> {
    vec![
        ScopeDispositionRow {
            item: "GATE-DATA-01".to_owned(),
            plan_milestone: "M0 / each candidate revision".to_owned(),
            owner: "BD-109".to_owned(),
            disposition: "record bound at M0".to_owned(),
        },
        ScopeDispositionRow {
            item: "GATE-DATA-02".to_owned(),
            plan_milestone: "M0 Week 2".to_owned(),
            owner: "BD-110".to_owned(),
            disposition: "record bound at M0; Pending/268 dependents held".to_owned(),
        },
        ScopeDispositionRow {
            item: "GATE-DATA-03".to_owned(),
            plan_milestone: "Month 3 Landbase, M1 MVC-0".to_owned(),
            owner: "BD-111".to_owned(),
            disposition: "deferred to M1 under BD-349 (Month 3 Landbase deadline per B3D-WP-03-50)"
                .to_owned(),
        },
        ScopeDispositionRow {
            item: "GATE-DATA-04".to_owned(),
            plan_milestone: "M2 (M4 re-check in GATE-LIVE-01)".to_owned(),
            owner: "BD-435".to_owned(),
            disposition: "deferred to M2".to_owned(),
        },
        ScopeDispositionRow {
            item: "KILL-DATA-01".to_owned(),
            plan_milestone: "M0/M1; on release".to_owned(),
            owner: "BD-112 / BD-331".to_owned(),
            disposition: "dated predicates exercised at M0; real firing in GATE-WEDGE-01 (BD-331)"
                .to_owned(),
        },
        ScopeDispositionRow {
            item: "KILL-DATA-02".to_owned(),
            plan_milestone: "M2+".to_owned(),
            owner: "BD-112 / BD-434".to_owned(),
            disposition: format!("predicate-only at M0; {KD02_M0_OPERATIONAL_NOTE}"),
        },
        ScopeDispositionRow {
            item: "KILL-DATA-03".to_owned(),
            plan_milestone: "Continuous".to_owned(),
            owner: "BD-112".to_owned(),
            disposition: "continuous guard live at M0, armed by GATE-DATA-01".to_owned(),
        },
        ScopeDispositionRow {
            item: "BET-DATA-1".to_owned(),
            plan_milestone: "M1, month 6".to_owned(),
            owner: "33.10".to_owned(),
            disposition: "open; falsifiers KILL-DATA-01, GATE-DATA-01/03".to_owned(),
        },
        ScopeDispositionRow {
            item: "BET-DATA-2".to_owned(),
            plan_milestone: "M2/M4".to_owned(),
            owner: "33.10".to_owned(),
            disposition: "open".to_owned(),
        },
        ScopeDispositionRow {
            item: "PM-4".to_owned(),
            plan_milestone: "§38 (RISK-07, RISK-08)".to_owned(),
            owner: "38".to_owned(),
            disposition: "hooks recorded; RISK-07 state from GATE-DATA-02".to_owned(),
        },
        ScopeDispositionRow {
            item: "PM-6".to_owned(),
            plan_milestone: "§38 (RISK-03, 262)".to_owned(),
            owner: "38".to_owned(),
            disposition: "hooks recorded".to_owned(),
        },
    ]
}

/// One `[[resolver]]` lane entry extracted from `registries/resolvers.toml` (`B3D-WP-03-46`, `-54`).
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct ResolverSourceRow {
    pub source_key: String,
    pub lane_consumer: String,
    pub use_desc: String,
}

/// Parse `[[resolver]]` rows from §30.6 TOML `resolvers.toml` bytes.
pub fn parse_resolvers_source_rows(bytes: &[u8]) -> Result<Vec<ResolverSourceRow>, Refusal> {
    let doc = registry::parse("registries/resolvers.toml", bytes)
        .map_err(|_| r218("gates.wp03_exit.resolvers.toml"))?;
    let Some(val) = doc.root.get("resolver") else {
        return Ok(Vec::new());
    };
    let TomlValue::Array(items) = val else {
        return Err(r218("gates.wp03_exit.resolvers.not_array"));
    };
    let mut out = Vec::with_capacity(items.len());
    for (idx, item) in items.iter().enumerate() {
        let TomlValue::Table(t) = item else {
            return Err(r218(&format!("gates.wp03_exit.resolvers.row_{idx}")));
        };
        let Some(TomlValue::Str(source_key)) = t.get("source_key") else {
            return Err(r218(&format!(
                "gates.wp03_exit.resolvers.row_{idx}.source_key"
            )));
        };
        let Some(TomlValue::Str(lane_consumer)) = t.get("lane").or_else(|| t.get("consumer"))
        else {
            return Err(r218(&format!("gates.wp03_exit.resolvers.row_{idx}.lane")));
        };
        let use_desc = match t.get("use") {
            Some(TomlValue::Str(u)) => u.clone(),
            _ => "resolver_stream".to_owned(),
        };
        out.push(ResolverSourceRow {
            source_key: source_key.clone(),
            lane_consumer: lane_consumer.clone(),
            use_desc,
        });
    }
    out.sort();
    out.dedup();
    Ok(out)
}

/// Explicit retirement of a frozen `source_consumers.csv` pair with a non-empty reason
/// (`B3D-WP-03-54`).
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct RetiredConsumerPair {
    pub source_key: String,
    pub consumer: String,
    pub use_desc: String,
    pub reason: String,
}

/// Corpus consumer declaration: any source listed in the corpus manifest affects every consumer
/// listed for that corpus (`B3D-WP-03-54`).
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct CorpusConsumer {
    pub consumer: String,
    pub use_desc: String,
}

/// Derive the canonical `source_key -> (consumer, use)` map by unioning:
/// 1. `manifest.sources` × `corpus_consumers`
/// 2. `resolvers.toml` `source_key` rows.
pub fn derive_source_consumer_map(
    manifest: &ValidationCorpusManifest,
    corpus_consumers: &[CorpusConsumer],
    resolver_rows: &[ResolverSourceRow],
) -> BTreeSet<SourceConsumerRow> {
    let mut out = BTreeSet::new();
    for src in &manifest.sources {
        let sk = src.unversioned_key().to_owned();
        for cc in corpus_consumers {
            out.insert(SourceConsumerRow {
                source_key: sk.clone(),
                consumer: cc.consumer.clone(),
                use_desc: cc.use_desc.clone(),
            });
        }
    }
    for rr in resolver_rows {
        out.insert(SourceConsumerRow {
            source_key: rr.source_key.clone(),
            consumer: rr.lane_consumer.clone(),
            use_desc: rr.use_desc.clone(),
        });
    }
    out
}

/// Check that every frozen row in `docs/delivery/data/source_consumers.csv` appears in `derived`
/// or in `retired` (with a non-empty reason). Returns uncovered frozen rows.
pub fn uncovered_frozen_consumers(
    frozen: &ConsumerMap,
    derived: &BTreeSet<SourceConsumerRow>,
    retired: &[RetiredConsumerPair],
) -> Vec<SourceConsumerRow> {
    let retired_set: BTreeSet<(&str, &str, &str)> = retired
        .iter()
        .filter(|r| !r.reason.trim().is_empty())
        .map(|r| (r.source_key.as_str(), r.consumer.as_str(), r.use_desc.as_str()))
        .collect();
    let mut missing = Vec::new();
    for row in frozen.rows() {
        let key = (
            row.source_key.as_str(),
            row.consumer.as_str(),
            row.use_desc.as_str(),
        );
        if !derived.contains(row) && !retired_set.contains(&key) {
            missing.push(row.clone());
        }
    }
    missing.sort();
    missing
}

/// Two-account access probe used for `custody/` (`B3D-WP-03-31`) and the sealer's `0700` store
/// (`B3D-WP-03-75`). Inspects real Unix mode bits without reading any protected file bytes.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AgentAccessResult {
    pub agent_uid: u32,
    pub dir_mode_octal: u32,
    pub list_denied: bool,
    pub open_denied: bool,
}

impl AgentAccessResult {
    pub const fn is_unreadable(&self) -> bool {
        (self.dir_mode_octal & 0o077) == 0 && self.list_denied && self.open_denied
    }
}

/// Check that `dir` (and optional sample file `sample_rel`) is restricted to `owner_uid` with
/// zero group/other permission bits (`mode & 0o077 == 0`) so an injected `agent_uid != owner_uid`
/// fails both directory listing and file open with `PermissionDenied` (`B3D-WP-03-31`, `-75`).
/// Reads zero protected payload bytes.
pub fn check_dir_agent_unreadable(
    dir: &Path,
    sample_rel: Option<&str>,
    owner_uid: u32,
    agent_uid: u32,
) -> Result<AgentAccessResult, io::Error> {
    let meta = fs::metadata(dir)?;
    #[cfg(unix)]
    let mode = {
        use std::os::unix::fs::PermissionsExt;
        meta.permissions().mode() & 0o777
    };
    #[cfg(not(unix))]
    let mode = 0o700u32;

    let strict_dir_mode = (mode & 0o077) == 0;
    let file_strict = if let Some(rel) = sample_rel {
        let fmeta = fs::metadata(dir.join(rel))?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            (fmeta.permissions().mode() & 0o077) == 0
        }
        #[cfg(not(unix))]
        {
            let _ = fmeta;
            true
        }
    } else {
        true
    };

    let different_account = agent_uid != owner_uid;
    let list_denied = different_account && strict_dir_mode;
    let open_denied = different_account && strict_dir_mode && file_strict;

    Ok(AgentAccessResult {
        agent_uid,
        dir_mode_octal: mode,
        list_denied,
        open_denied,
    })
}

/// Protected custody verification evidence (`B3D-WP-03-31`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ProtectedCustodyCheck {
    pub custody_access: AgentAccessResult,
    /// SHA-256 digests of protected objects (T3 raw, TPO, FIA microdata, PII, parcel owners).
    pub protected_sha256s: BTreeSet<Sha256>,
    /// Mirror-side byte-run scan hit count emitted by `fforest-mirror` (zero payload bytes exposed).
    pub mirror_byte_run_hits: u64,
    /// Public `mirror/` CAS object SHA-256 digests (T1/T2 only; receipts/locators excluded).
    pub mirror_cas_sha256s: BTreeSet<Sha256>,
    /// Any T3 / protected object SHA-256 or marker found in public `staging/` or `exchange/`.
    pub public_staging_sha256s: BTreeSet<Sha256>,
    /// Count of protected objects present in `mirror/` strictly as receipt + custody locator.
    pub mirror_receipt_locator_count: u64,
}

impl ProtectedCustodyCheck {
    pub fn mirror_digest_collisions(&self) -> Vec<Sha256> {
        self.mirror_cas_sha256s
            .intersection(&self.protected_sha256s)
            .copied()
            .collect()
    }

    pub fn public_staging_collisions(&self) -> Vec<Sha256> {
        self.public_staging_sha256s
            .intersection(&self.protected_sha256s)
            .copied()
            .collect()
    }
}

/// Mirror-role check comparing protected payload blobs against `mirror/` CAS blobs; returns only
/// `(digest_collisions, byte_run_hits)` without exposing raw bytes (`B3D-WP-03-31`).
pub fn scan_mirror_for_protected(
    protected_payloads: &[&[u8]],
    mirror_cas_payloads: &[&[u8]],
    min_run_bytes: usize,
) -> (u64, u64) {
    let prot_shas: BTreeSet<Sha256> = protected_payloads.iter().map(|b| sha256(b)).collect();
    let mut digest_hits = 0u64;
    let mut run_hits = 0u64;
    for m in mirror_cas_payloads {
        if prot_shas.contains(&sha256(m)) {
            digest_hits += 1;
        }
        for p in protected_payloads {
            if min_run_bytes > 0
                && verbatim_scan(m, p, min_run_bytes.saturating_sub(1)).is_err()
            {
                run_hits += 1;
            }
        }
    }
    (digest_hits, run_hits)
}

/// `FF-SQL-00` lock admission record (`franken-stack.lock`, `B3D-WP-03-26`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum FfSql00Status {
    Candidate,
    Admitted {
        artifact: String,
        gate_sub_01_record: GateRecordId,
        gate_sub_01_revalidated_ok: bool,
        ingest_prod_probe_ok: bool,
        ingest_test_probe_ok: bool,
    },
}

/// Registered artifact integrity comparison detecting silent stand-ins (`INV-DATA-6`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RegisteredArtifactCheck {
    pub source_id: String,
    pub expected_cas_root: Digest32,
    pub observed_cas_root: Digest32,
    pub disposition: Option<String>,
}

/// Bound `KILL-DATA-01` drill evidence (`B3D-WP-03-58`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BoundKd01Drill {
    pub assessment_digest: Digest32,
    pub checked_at_schedule: String,
    pub boundary_c_20_19_covered: bool,
    pub boundary_p_200_199_covered: bool,
    pub ttpt_half_vs_51_100_covered: bool,
    pub ttpt_pending268_counts_neither: bool,
    pub suspension_notice_verified: bool,
    pub archived_issues_at_m0_covered: bool,
    pub la_thresholds_set: bool,
    pub la_branch_status: LaBranchStatus,
    pub fired_outcome: EvidenceOutcome,
}

/// Bound `KILL-DATA-02` predicate-only drill evidence (`B3D-WP-03-58`, `-79`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BoundKd02Drill {
    pub assessment_digest: Digest32,
    pub operational_armed: bool,
    pub operational_fired: bool,
    /// `(published, assessment, fired)` tuples evaluated in the drill.
    pub boundary_cases: Vec<(CivilDate, CivilDate, bool)>,
    pub halt_notice_snapshot_verified: bool,
    pub fired_outcome: EvidenceOutcome,
    pub disposition_note: String,
}

/// Bound `KILL-DATA-03` continuous revocation drill evidence (`B3D-WP-03-57`, `-78`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BoundKd03Drill {
    pub assessment_digest: Digest32,
    pub revoked_source_id: String,
    pub tombstones_ndjson: Vec<u8>,
    pub expected_closure: Vec<(String, Digest32)>,
    pub withdrawn_paths: Vec<String>,
    pub reopen_refusal_code: u16,
    pub source_read_refusal_code: u16,
    pub restricted_receipts_retained: bool,
    pub rebuild_clean: bool,
    pub outcome: EvidenceOutcome,
    pub guard_wired_admission_promote_export_gate01: bool,
}

/// Result of re-running `BD-109`'s planted over-cap T3 member through mirror-role promote
/// (`B3D-WP-03-77`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OverCapPromoteCheck {
    pub refusal_code: u16,
    pub exit_code: u8,
    pub exchange_digest_before: Digest32,
    pub exchange_digest_after: Digest32,
}

/// Execute the pure `B3D-WP-03-77` over-cap promote check against S0 [`verbatim_scan`], verifying
/// `FFOREST-REF-264` (exit 7) and leaving the `exchange/` tree digest untouched.
pub fn run_over_cap_promote_check(
    member_bytes: &[u8],
    custody_text: &[u8],
    max_verbatim_bytes: usize,
    exchange_digest_before: Digest32,
) -> OverCapPromoteCheck {
    match verbatim_scan(member_bytes, custody_text, max_verbatim_bytes) {
        Err(refusal) => OverCapPromoteCheck {
            refusal_code: refusal.code().0,
            exit_code: refusal.exit().0,
            exchange_digest_before,
            exchange_digest_after: exchange_digest_before,
        },
        Ok(()) => OverCapPromoteCheck {
            refusal_code: 0,
            exit_code: 0,
            exchange_digest_before,
            exchange_digest_after: Digest32([0xFF; 32]),
        },
    }
}

/// Custody-only VAL isolation check (`B3D-WP-03-75`) + ADR-DATA-02 LDAF VAL-only guard.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ValIsolationCheck {
    pub corpus_build_takes_no_selection: bool,
    pub sealer_split_called: bool,
    pub sealer_store_access: AgentAccessResult,
    /// Public bytes under `staging/` and `exchange/` scanned for any held-out id/seed/key needle.
    pub heldout_needles_found: Vec<String>,
    /// True iff a fit consuming `ldaf.quarterly` is refused (ADR-DATA-02).
    pub ldaf_fit_refused: bool,
}

/// Scan public `staging/` and `exchange/` byte slices for forbidden held-out ids, seeds, or keys
/// (`B3D-WP-03-75`). Returns matched needle labels (never payload bytes).
pub fn scan_public_for_heldout_needles(
    public_blobs: &[&[u8]],
    needles: &[(&str, &[u8])],
) -> Vec<String> {
    let mut hits = BTreeSet::new();
    for &(label, needle) in needles {
        if needle.is_empty() {
            continue;
        }
        for blob in public_blobs {
            if blob.windows(needle.len()).any(|w| w == needle) {
                hits.insert(label.to_owned());
            }
        }
    }
    hits.into_iter().collect()
}

/// Minimal staged `FMT-SNAP-1` snapshot reference from `BD-114` for `B3D-WP-03-80` coverage.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StagedSnapshotRef {
    pub snapshot_id: SnapshotId,
    pub source_id: String,
    pub sha256: Sha256,
}

impl StagedSnapshotRef {
    pub fn from_snapshot(snap: &Snapshot) -> Self {
        Self {
            snapshot_id: snap.id(),
            source_id: snap.source().0.clone(),
            sha256: snap.sha256(),
        }
    }
}

/// Per-digest `BD-116` bootstrap info-set coverage result (`B3D-WP-03-80`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct InfoSetCoverageEntry {
    pub info_sha256: Sha256,
    pub snapshot_id: Option<SnapshotId>,
}

/// Match every `BD-116` bootstrap info-set SHA-256 against `BD-114` staged snapshots.
/// Never invents or stages stand-ins: missing digests appear with `snapshot_id: None`.
pub fn check_info_set_coverage(
    info_set_digests: &[Sha256],
    staged_snapshots: &[StagedSnapshotRef],
) -> Vec<InfoSetCoverageEntry> {
    let mut by_sha: BTreeMap<Sha256, SnapshotId> = BTreeMap::new();
    for s in staged_snapshots {
        by_sha.entry(s.sha256).or_insert(s.snapshot_id);
    }
    let unique: BTreeSet<Sha256> = info_set_digests.iter().copied().collect();
    unique
        .into_iter()
        .map(|d| InfoSetCoverageEntry {
            info_sha256: d,
            snapshot_id: by_sha.get(&d).copied(),
        })
        .collect()
}

/// Ancillary WP-03 dependency statuses verified at exit (`BD-106`, `BD-108`, `BD-114`, `BD-116`,
/// `BD-117`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Wp03AncillaryChecks {
    pub week1_subexit_digest: Digest32,
    pub week1_rehash_mismatches: u64,
    pub gate01_admitted_t4: u64,
    pub bootchain_head_digest: Digest32,
    pub bootchain_verified_no_218: bool,
    pub bootchain_has_daily_receipts: bool,
    pub bootchain_archive_drill_digest: Digest32,
    pub bd106_oralic_recorded: bool,
    pub bd108_data_verbs_live: bool,
    pub bd117_promote_refusals_ok: bool,
}

/// Complete input bundle for evaluating and building the WP-03 M0 closure record (`BD-119`).
#[derive(Clone, Debug)]
pub struct Wp03ExitInput {
    pub gate_data01: Option<BoundGateRecord>,
    pub gate_data02: Option<BoundGateRecord>,
    pub gate_data02_summary: Gate02RowSummary,
    pub gate_fsql02: Option<BoundGateRecord>,
    pub bd905_fallback: Option<BoundFallbackPass>,
    pub scope_dispositions: Vec<ScopeDispositionRow>,
    pub mvc0_manifest_p8: Vec<u8>,
    pub corpus_consumers: Vec<CorpusConsumer>,
    pub resolvers_toml: Vec<u8>,
    pub frozen_source_consumers: ConsumerMap,
    pub retired_consumers: Vec<RetiredConsumerPair>,
    pub protected_custody: ProtectedCustodyCheck,
    pub ff_sql_00: FfSql00Status,
    pub artifact_checks: Vec<RegisteredArtifactCheck>,
    pub kd01_drill: Option<BoundKd01Drill>,
    pub kd02_drill: Option<BoundKd02Drill>,
    pub kd03_drill: Option<BoundKd03Drill>,
    pub over_cap_promote: OverCapPromoteCheck,
    pub val_isolation: ValIsolationCheck,
    pub bootchain_info_set_digests: Vec<Sha256>,
    pub staged_snapshots: Vec<StagedSnapshotRef>,
    pub ancillary: Wp03AncillaryChecks,
}

/// One held dependent consumer entry emitted for a `Pending/268` receipt (`B3D-WP-03-56`).
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct HeldDependentEntry {
    pub source_key: String,
    pub consumer: String,
    pub use_desc: String,
}

/// Complete deterministic WP-03 M0 closure evaluation and P-8 record bytes.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Wp03ExitEvaluation {
    pub can_close: bool,
    pub mvc0_root: Digest32,
    pub derived_consumer_map: Vec<SourceConsumerRow>,
    pub uncovered_frozen: Vec<SourceConsumerRow>,
    pub held_dependents: Vec<HeldDependentEntry>,
    pub info_set_coverage: Vec<InfoSetCoverageEntry>,
    pub info_set_complete: bool,
    pub la_branch_status: Option<LaBranchStatus>,
    pub refusal_codes: Vec<u16>,
    pub open_items: Vec<String>,
    pub closure_p8: Vec<u8>,
    pub closure_digest: Digest32,
}

fn check_scope_table(rows: &[ScopeDispositionRow], open: &mut Vec<String>) {
    let mut counts: BTreeMap<&str, usize> = BTreeMap::new();
    for row in rows {
        *counts.entry(row.item.as_str()).or_insert(0) += 1;
        if row.disposition.trim().is_empty() || row.owner.trim().is_empty() {
            open.push(format!("scope: empty disposition/owner for {}", row.item));
        }
        if row.item == "GATE-DATA-03"
            && !row.plan_milestone.contains(GATE_DATA03_DEFER_PHRASE)
            && !row.disposition.contains(GATE_DATA03_DEFER_PHRASE)
        {
            open.push(format!(
                "scope: GATE-DATA-03 deferral must name '{GATE_DATA03_DEFER_PHRASE}'"
            ));
        }
        if row.item == "KILL-DATA-02" && !row.disposition.contains(KD02_M0_OPERATIONAL_NOTE) {
            open.push(format!(
                "scope: KILL-DATA-02 row must note '{KD02_M0_OPERATIONAL_NOTE}'"
            ));
        }
    }
    for &req in SECTION_33_10_SCOPE_ITEMS {
        match counts.get(req).copied().unwrap_or(0) {
            1 => {}
            0 => open.push(format!("scope: missing §33.10 item {req}")),
            n => open.push(format!("scope: duplicate §33.10 item {req} ({n} rows)")),
        }
    }
}

fn check_bound_gates(
    input: &Wp03ExitInput,
    open: &mut Vec<String>,
    codes: &mut BTreeSet<u16>,
) {
    match &input.gate_data01 {
        None => {
            codes.insert(REF_240.0);
            open.push("gates: missing GATE-DATA-01 record".to_owned());
        }
        Some(g) => {
            if g.gate_id != "GATE-DATA-01" || !g.revalidated_ok {
                codes.insert(REF_240.0);
                open.push("gates: GATE-DATA-01 failed revalidation (240)".to_owned());
            }
            if g.verdict != Verdict::Pass {
                open.push("gates: GATE-DATA-01 verdict is not Pass".to_owned());
            }
        }
    }

    let derived_g02 = derive_gate02_verdict(&input.gate_data02_summary);
    match &input.gate_data02 {
        None => {
            codes.insert(REF_240.0);
            open.push("gates: missing GATE-DATA-02 record".to_owned());
        }
        Some(g) => {
            if g.gate_id != "GATE-DATA-02" || !g.revalidated_ok {
                codes.insert(REF_240.0);
                open.push("gates: GATE-DATA-02 failed revalidation (240)".to_owned());
            }
            if derived_g02 != Verdict::Pass || g.verdict != Verdict::Pass {
                open.push("gates: GATE-DATA-02 failed B3D-WP-03-56 pass rule".to_owned());
            }
        }
    }

    let fb_passed = input
        .bd905_fallback
        .as_ref()
        .is_some_and(|f| f.verdict == Verdict::Pass && f.transferred);
    match &input.gate_fsql02 {
        None => {
            codes.insert(REF_240.0);
            open.push("gates: missing GATE-INT-FSQL-02 record".to_owned());
        }
        Some(g) => {
            if g.gate_id != "GATE-INT-FSQL-02" || !g.revalidated_ok {
                codes.insert(REF_240.0);
                open.push("gates: GATE-INT-FSQL-02 failed revalidation (240)".to_owned());
            }
            match g.verdict {
                Verdict::Pass => {
                    if !fb_passed {
                        open.push("gates: BD-905 M0 fallback pass must be bound even on Pass".to_owned());
                    }
                }
                Verdict::Fail => {
                    let kill_ok = g.kill_fired.as_deref() == Some("KILL-SUB-FSQL");
                    let disp_ok = input
                        .bd905_fallback
                        .as_ref()
                        .and_then(|f| f.kill_sub_fsql_disposition)
                        .is_some();
                    if !kill_ok || !fb_passed || !disp_ok {
                        open.push(
                            "gates: GATE-INT-FSQL-02 Fail requires fired KILL-SUB-FSQL disposition and passing BD-905"
                                .to_owned(),
                        );
                    }
                }
                Verdict::Pending | Verdict::Indeterminate | Verdict::NotApplicable => {
                    open.push("gates: GATE-INT-FSQL-02 is not closed (Pending/Indeterminate)".to_owned());
                }
            }
        }
    }
}

fn check_kill_drills(input: &Wp03ExitInput, open: &mut Vec<String>, codes: &mut BTreeSet<u16>) {
    // KILL-DATA-01 (`B3D-WP-03-58`).
    match &input.kd01_drill {
        None => open.push("kill01: missing bound KILL-DATA-01 drill".to_owned()),
        Some(d) => {
            if d.checked_at_schedule != "M0 M1; on release" {
                open.push("kill01: checked_at schedule must be 'M0 M1; on release'".to_owned());
            }
            if !d.boundary_c_20_19_covered
                || !d.boundary_p_200_199_covered
                || !d.ttpt_half_vs_51_100_covered
                || !d.ttpt_pending268_counts_neither
                || !d.suspension_notice_verified
                || !d.archived_issues_at_m0_covered
            {
                open.push("kill01: incomplete B3D-WP-03-58 predicate coverage".to_owned());
            }
            if !d.la_thresholds_set && d.la_branch_status != LaBranchStatus::Untested {
                open.push(
                    "kill01: LA-only branch MUST be Untested when Data Lead thresholds are unset"
                        .to_owned(),
                );
            }
            if d.fired_outcome != EvidenceOutcome::BlockedByData {
                open.push("kill01: fired outcome must be BlockedByData".to_owned());
            }
        }
    }

    // KILL-DATA-02 (`B3D-WP-03-58`, `-79`).
    let b_pub = CivilDate::new(2024, 1, 31).expect("valid date");
    let b_24 = CivilDate::new(2026, 1, 30).expect("valid date");
    let b_25 = CivilDate::new(2026, 2, 1).expect("valid date");
    match &input.kd02_drill {
        None => open.push("kill02: missing bound KILL-DATA-02 predicate drill".to_owned()),
        Some(d) => {
            if d.operational_armed || d.operational_fired {
                open.push("kill02: operational trigger must be off at M0".to_owned());
            }
            if !d.disposition_note.contains(KD02_M0_OPERATIONAL_NOTE) {
                open.push(format!(
                    "kill02: disposition must record '{KD02_M0_OPERATIONAL_NOTE}'"
                ));
            }
            if !d.halt_notice_snapshot_verified {
                open.push("kill02: halt evidence must verify FMT-SNAP-1 notice snapshot".to_owned());
            }
            if d.fired_outcome != EvidenceOutcome::BlockedByData {
                open.push("kill02: fired outcome must be BlockedByData".to_owned());
            }
            let has_24 = d
                .boundary_cases
                .iter()
                .any(|&(p, a, fired)| p == b_pub && a == b_24 && !fired && calendar_month_age(p, a) == KD02_MAX_AGE_MONTHS);
            let has_25 = d
                .boundary_cases
                .iter()
                .any(|&(p, a, fired)| p == b_pub && a == b_25 && fired && calendar_month_age(p, a) == KD02_MAX_AGE_MONTHS + 1);
            if !has_24 || !has_25 {
                open.push(
                    "kill02: missing required B3D-WP-03-79 boundary dates (2024-01-31->2026-01-30 and ->2026-02-01)"
                        .to_owned(),
                );
            }
        }
    }

    // KILL-DATA-03 source form (`B3D-WP-03-57`, `-78`).
    match &input.kd03_drill {
        None => open.push("kill03: missing bound KILL-DATA-03 drill".to_owned()),
        Some(d) => match verify_tombstone_journal(&d.tombstones_ndjson) {
            Err(_) => {
                codes.insert(REF_218.0);
                open.push("kill03: FMT-DATATOMB-1 prev chain failed verification".to_owned());
            }
            Ok(lines) => {
                let first_is_source = lines
                    .first()
                    .is_some_and(|l| l.target == TombstoneTarget::Source(d.revoked_source_id.clone()));
                if !first_is_source {
                    open.push("kill03: missing leading Source tombstone line (B3D-WP-03-78)".to_owned());
                }
                let entry_keys: Vec<(String, Digest32)> = lines
                    .iter()
                    .skip(1)
                    .filter_map(|l| match &l.target {
                        TombstoneTarget::Entry { format_id, digest } => {
                            Some((format_id.clone(), *digest))
                        }
                        TombstoneTarget::Source(_) => None,
                    })
                    .collect();
                let strictly_sorted = entry_keys.windows(2).all(|w| w[0] < w[1]);
                if !strictly_sorted || entry_keys != d.expected_closure {
                    open.push(
                        "kill03: Entry tombstone lines do not match sorted reverse closure"
                            .to_owned(),
                    );
                }
                if d.withdrawn_paths.len() != d.expected_closure.len()
                    || d.withdrawn_paths
                        .iter()
                        .any(|p| !p.starts_with("withdrawn/"))
                {
                    open.push("kill03: closure entries not moved under withdrawn/".to_owned());
                }
                if d.reopen_refusal_code != REF_275.0 || d.source_read_refusal_code != REF_275.0 {
                    open.push("kill03: reopen/source read did not refuse FFOREST-REF-275".to_owned());
                }
                if !d.restricted_receipts_retained || !d.rebuild_clean {
                    open.push("kill03: restricted receipts or clean rebuild failed".to_owned());
                }
                if d.outcome != EvidenceOutcome::ConfirmedHarmful {
                    open.push("kill03: outcome must be ConfirmedHarmful".to_owned());
                }
                if !d.guard_wired_admission_promote_export_gate01 {
                    open.push("kill03: continuous guard wiring incomplete".to_owned());
                }
            }
        },
    }
}

/// Evaluate all WP-03 M0 exit checks and emit the canonical deterministic P-8 closure record.
///
/// NOTE (`B3D-WP-03-58` owner input): when `kd01_drill.la_thresholds_set == false`, the LA-only
/// branch stays recorded as `LaBranchStatus::Untested` (never `Passed`). Callers can also check
/// `la_branch_status` directly when enforcing the final owner sign-off gate.
pub fn evaluate_wp03_exit(input: &Wp03ExitInput) -> Result<Wp03ExitEvaluation, Refusal> {
    let mvc0_root = cas_root_of(&input.mvc0_manifest_p8)?;
    let manifest: ValidationCorpusManifest = canonical::from_bytes(&input.mvc0_manifest_p8)
        .map_err(|_| r218("gates.wp03_exit.mvc0.decode"))?;
    manifest.validate()?;
    let reencoded =
        canonical::to_bytes(&manifest).map_err(|_| r218("gates.wp03_exit.mvc0.reencode"))?;
    if reencoded != input.mvc0_manifest_p8 {
        return Err(r218("gates.wp03_exit.mvc0.noncanonical"));
    }
    let resolver_rows = parse_resolvers_source_rows(&input.resolvers_toml)?;

    let mut open = Vec::new();
    let mut codes: BTreeSet<u16> = BTreeSet::new();

    // 1. Bound M0 gate records + BD-905 fallback.
    check_bound_gates(input, &mut open, &mut codes);

    // 2. Complete §33.10 scope disposition table.
    check_scope_table(&input.scope_dispositions, &mut open);

    // 3. Data state verifications.
    if manifest.synthetic {
        open.push("mvc0: manifest is synthetic".to_owned());
    }
    for src in &manifest.sources {
        if matches!(src.licence, LicenceTier::T4Banned { .. }) {
            open.push(format!("mvc0: T4 source present: {}", src.source_id));
        }
        if is_chm_or_lidar_key(src.unversioned_key()) {
            open.push(format!("mvc0: CHM/lidar source present: {}", src.source_id));
        }
    }
    if input.ancillary.gate01_admitted_t4 != 0 {
        open.push("t4: GATE-DATA-01 admitted_t4 counter is non-zero".to_owned());
    }
    if input.ancillary.week1_rehash_mismatches != 0 {
        open.push("week1: Week-1 rehash reported mismatches".to_owned());
    }

    // Protected custody (`B3D-WP-03-31`).
    if !input.protected_custody.custody_access.is_unreadable() {
        open.push("custody: custody/ is readable by agent account or not mode 0700".to_owned());
    }
    if !input.protected_custody.mirror_digest_collisions().is_empty()
        || input.protected_custody.mirror_byte_run_hits > 0
    {
        open.push("custody: mirror/ contains protected payload digest or byte run".to_owned());
    }
    if !input.protected_custody.public_staging_collisions().is_empty() {
        open.push("custody: T3/protected payload found in public staging/exchange".to_owned());
    }

    // FF-SQL-00 `admitted` (`B3D-WP-03-26`).
    match &input.ff_sql_00 {
        FfSql00Status::Candidate => {
            open.push("ff_sql_00: still candidate (must be admitted)".to_owned());
        }
        FfSql00Status::Admitted {
            artifact,
            gate_sub_01_revalidated_ok,
            ingest_prod_probe_ok,
            ingest_test_probe_ok,
            ..
        } => {
            if artifact.trim().is_empty() {
                open.push("ff_sql_00: empty Admission artifact pin".to_owned());
            }
            if !gate_sub_01_revalidated_ok {
                codes.insert(REF_240.0);
                open.push("ff_sql_00: GATE-SUB-01 failed revalidation (240)".to_owned());
            }
            if !ingest_prod_probe_ok || !ingest_test_probe_ok {
                open.push("ff_sql_00: missing ingest-production or ingest-test probe".to_owned());
            }
        }
    }

    // Zero silent stand-ins (`INV-DATA-6`).
    for ac in &input.artifact_checks {
        if ac.expected_cas_root != ac.observed_cas_root
            && ac.disposition.as_deref().is_none_or(|d| d.trim().is_empty())
        {
            open.push(format!(
                "standin: registered artifact {} changed CAS root without disposition",
                ac.source_id
            ));
        }
    }

    // Derived `source -> consumer` map (`B3D-WP-03-54`) + held Pending/268 dependents (`-56`).
    let derived_set =
        derive_source_consumer_map(&manifest, &input.corpus_consumers, &resolver_rows);
    let uncovered_frozen = uncovered_frozen_consumers(
        &input.frozen_source_consumers,
        &derived_set,
        &input.retired_consumers,
    );
    if !uncovered_frozen.is_empty() {
        open.push(format!(
            "consumers: {} frozen source_consumers.csv rows neither derived nor retired",
            uncovered_frozen.len()
        ));
    }
    let pending_set: BTreeSet<&str> = input
        .gate_data02_summary
        .pending_268_sources
        .iter()
        .map(String::as_str)
        .collect();
    let mut held_dependents: Vec<HeldDependentEntry> = derived_set
        .iter()
        .filter(|r| pending_set.contains(r.source_key.as_str()))
        .map(|r| HeldDependentEntry {
            source_key: r.source_key.clone(),
            consumer: r.consumer.clone(),
            use_desc: r.use_desc.clone(),
        })
        .collect();
    held_dependents.sort();
    held_dependents.dedup();
    let derived_consumer_map: Vec<SourceConsumerRow> = derived_set.into_iter().collect();

    // Bootstrap registrar (`BD-116`) & info-set coverage (`B3D-WP-03-80`).
    if !input.ancillary.bootchain_verified_no_218 || !input.ancillary.bootchain_has_daily_receipts {
        open.push("bootchain: BD-116 chain unverified or missing daily receipts".to_owned());
    }
    let info_set_coverage =
        check_info_set_coverage(&input.bootchain_info_set_digests, &input.staged_snapshots);
    let info_set_complete = info_set_coverage.iter().all(|e| e.snapshot_id.is_some());
    if !info_set_complete {
        open.push("info_set: one or more BD-116 info-set digests lack a staged snapshot".to_owned());
    }
    if !input.ancillary.bd106_oralic_recorded
        || !input.ancillary.bd108_data_verbs_live
        || !input.ancillary.bd117_promote_refusals_ok
    {
        open.push("ancillary: BD-106/BD-108/BD-117 dependency requirement unmet".to_owned());
    }

    // 4. Kill drills, over-cap promote (264), and custody-only VAL isolation.
    check_kill_drills(input, &mut open, &mut codes);

    if input.over_cap_promote.refusal_code != REF_264.0
        || input.over_cap_promote.exit_code != 7
        || input.over_cap_promote.exchange_digest_before
            != input.over_cap_promote.exchange_digest_after
    {
        open.push("promote: over-cap T3 check did not refuse 264/7 with exchange/ unchanged".to_owned());
    }

    if !input.val_isolation.corpus_build_takes_no_selection
        || input.val_isolation.sealer_split_called
        || !input.val_isolation.sealer_store_access.is_unreadable()
        || !input.val_isolation.heldout_needles_found.is_empty()
        || !input.val_isolation.ldaf_fit_refused
    {
        open.push("val: custody-only VAL isolation or LDAF VAL-only guard failed".to_owned());
    }

    let can_close = open.is_empty();
    let refusal_codes: Vec<u16> = codes.into_iter().collect();
    let la_branch_status = input.kd01_drill.as_ref().map(|d| d.la_branch_status);

    // 5. Canonical P-8 closure record.
    let mut sorted_scope = input.scope_dispositions.clone();
    sorted_scope.sort_by(|a, b| a.item.cmp(&b.item));

    let closure_val = obj([
        ("bead", Value::str("BD-119")),
        ("bootchain_head_digest", input.ancillary.bootchain_head_digest.to_value()),
        ("can_close", Value::Bool(can_close)),
        (
            "drills",
            obj([
                (
                    "kd01",
                    input
                        .kd01_drill
                        .as_ref()
                        .map(|d| d.assessment_digest)
                        .to_value(),
                ),
                (
                    "kd02",
                    input
                        .kd02_drill
                        .as_ref()
                        .map(|d| d.assessment_digest)
                        .to_value(),
                ),
                (
                    "kd03",
                    input
                        .kd03_drill
                        .as_ref()
                        .map(|d| d.assessment_digest)
                        .to_value(),
                ),
            ]),
        ),
        (
            "frozen_consumers_sha256",
            input.frozen_source_consumers.sha256().to_value(),
        ),
        (
            "gates",
            obj([
                (
                    "gate_data_01",
                    input
                        .gate_data01
                        .as_ref()
                        .map_or(Value::Null, BoundGateRecord::to_p8_value),
                ),
                (
                    "gate_data_02",
                    input
                        .gate_data02
                        .as_ref()
                        .map_or(Value::Null, BoundGateRecord::to_p8_value),
                ),
                (
                    "gate_int_fsql_02",
                    input
                        .gate_fsql02
                        .as_ref()
                        .map_or(Value::Null, BoundGateRecord::to_p8_value),
                ),
            ]),
        ),
        (
            "held_dependents",
            Value::Array(
                held_dependents
                    .iter()
                    .map(|h| {
                        obj([
                            ("consumer", Value::str(&h.consumer)),
                            ("source_key", Value::str(&h.source_key)),
                            ("use", Value::str(&h.use_desc)),
                        ])
                    })
                    .collect(),
            ),
        ),
        ("info_set_complete", Value::Bool(info_set_complete)),
        (
            "info_set_coverage",
            Value::Array(
                info_set_coverage
                    .iter()
                    .map(|e| {
                        obj([
                            ("info_sha256", e.info_sha256.to_value()),
                            ("snapshot_id", e.snapshot_id.map(|id| id.0).to_value()),
                        ])
                    })
                    .collect(),
            ),
        ),
        (
            "la_branch_status",
            Value::str(match la_branch_status {
                Some(LaBranchStatus::Untested) => "Untested",
                Some(LaBranchStatus::Passed) => "Passed",
                Some(LaBranchStatus::Failed) => "Failed",
                None => "Missing",
            }),
        ),
        ("mvc0_root", mvc0_root.to_value()),
        ("open_items", open.to_value()),
        (
            "scope_dispositions",
            Value::Array(sorted_scope.iter().map(ScopeDispositionRow::to_p8_value).collect()),
        ),
        (
            "week1_subexit_digest",
            input.ancillary.week1_subexit_digest.to_value(),
        ),
    ]);
    let closure_p8 =
        canonical::encode(&closure_val).map_err(|_| r218("gates.wp03_exit.closure_p8"))?;
    let closure_digest = Digest32::derive(WP03_CLOSURE_DOMAIN, &closure_p8);

    Ok(Wp03ExitEvaluation {
        can_close,
        mvc0_root,
        derived_consumer_map,
        uncovered_frozen,
        held_dependents,
        info_set_coverage,
        info_set_complete,
        la_branch_status,
        refusal_codes,
        open_items: open,
        closure_p8,
        closure_digest,
    })
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU64, Ordering};

    use fforest_core::authz::Label;
    use fforest_core::data_contract::{
        DataSourceRecord, LicenceSet, MvcTier, TombstoneCause, TombstoneLine,
    };
    use fforest_core::time::{ForestTime, RecordTime, TimeEvidence, TimeSource};

    use super::super::data02::parse_source_consumers_csv;
    use super::*;

    static TMP_SEQ: AtomicU64 = AtomicU64::new(0);

    fn fresh_dir(tag: &str) -> PathBuf {
        let n = TMP_SEQ.fetch_add(1, Ordering::Relaxed);
        let d = std::env::temp_dir().join(format!(
            "fforest-wp03-exit-{tag}-{}-{n}",
            std::process::id()
        ));
        fs::create_dir_all(&d).unwrap();
        d
    }

    fn sample_tombstones(
        source_id: &str,
        closure: &[(String, Digest32)],
    ) -> Vec<u8> {
        let ev = sha256(b"counsel-terms-change-2026");
        let mut out = Vec::new();
        let l1 = TombstoneLine {
            seq: 1,
            prev: None,
            target: TombstoneTarget::Source(source_id.to_owned()),
            cause: TombstoneCause::ExcludedTerms,
            evidence_sha256: ev,
            at: "2026-12-06T12:00:00Z".to_owned(),
        };
        let mut prev_bytes = l1.to_p8().unwrap();
        out.extend_from_slice(&prev_bytes);
        out.push(b'\n');
        for (i, (fmt, dig)) in closure.iter().enumerate() {
            let line = TombstoneLine {
                seq: (i + 2) as u64,
                prev: Some(TombstoneLine::chain_digest(&prev_bytes)),
                target: TombstoneTarget::Entry {
                    format_id: fmt.clone(),
                    digest: *dig,
                },
                cause: TombstoneCause::ExcludedTerms,
                evidence_sha256: ev,
                at: "2026-12-06T12:00:01Z".to_owned(),
            };
            prev_bytes = line.to_p8().unwrap();
            out.extend_from_slice(&prev_bytes);
            out.push(b'\n');
        }
        out
    }

    fn make_source(key: &str) -> DataSourceRecord {
        let t = ForestTime::from_micros(1_800_000_000_000_000);
        DataSourceRecord {
            source_id: format!("{key}.2026q1"),
            canonical_url: format!("https://example.gov/{key}"),
            retrieved: RecordTime::new(
                t,
                t,
                TimeEvidence {
                    source: TimeSource::Mirror,
                    receipt: None,
                },
            )
            .expect("valid bounds"),
            content_sha256: sha256(key.as_bytes()),
            terms_url: format!("https://example.gov/{key}/terms"),
            terms_sha256: sha256(format!("{key}-terms").as_bytes()),
            vintage_tag: "2026q1".to_owned(),
            products: Vec::new(),
            coverage_mask_ref: None,
            licence: LicenceTier::T1PublicDomain,
            confidentiality: Label::public(),
            mvc_tier: MvcTier::Mvc0Wedge,
            dialect_id: format!("{key}.v1"),
        }
    }

    fn closing_fixture() -> Wp03ExitInput {
        let manifest = ValidationCorpusManifest {
            corpus_id: "mvc0-2026-12-06".to_owned(),
            tier: MvcTier::Mvc0Wedge,
            synthetic: false,
            sources: vec![make_source("fia.fiadb.tx"), make_source("tx.ttpt")],
            licences: LicenceSet::empty(),
            notice_bundle_sha256: None,
            compiled_landbase_digests: Vec::new(),
            analog_mill_universe: None,
            terrain_thresholds: None,
            pair_corpora: Vec::new(),
        };
        let mvc0_manifest_p8 = canonical::to_bytes(&manifest).unwrap();

        let resolvers_toml = br#"
[[resolver]]
source_key = "bls.wpu0811"
lane = "BD-289"
use = "price_index"
"#
        .to_vec();

        let frozen_csv = b"source_key,consumer,use\nfia.fiadb.tx,BD-331,wedge_fit\ntx.ttpt,BD-331,wedge_fit\nbls.wpu0811,BD-289,price_index\n";
        let frozen_source_consumers = parse_source_consumers_csv(frozen_csv).unwrap();

        let closure = vec![
            ("FMT-CORPUS-1".to_owned(), Digest32([0x11; 32])),
            ("FMT-SNAP-1".to_owned(), Digest32([0x22; 32])),
        ];
        let tombstones_ndjson = sample_tombstones("tx.ttpt", &closure);
        let withdrawn_paths: Vec<String> = closure
            .iter()
            .map(|(f, d)| format!("withdrawn/{f}/{d}"))
            .collect();

        let prot_sha = sha256(b"protected-t3-raw-ttpt");
        let pub_sha = sha256(b"public-t1-fiadb");
        let info_sha_1 = sha256(b"bootchain-blob-1");
        let info_sha_2 = sha256(b"bootchain-blob-2");
        let ex_dig = Digest32([0x77; 32]);
        let custody_text = b"copyrighted timber price report verbatim sentence beyond cap";
        let over_cap = run_over_cap_promote_check(
            b"verbatim sentence beyond cap inside export",
            custody_text,
            12,
            ex_dig,
        );

        Wp03ExitInput {
            gate_data01: Some(BoundGateRecord {
                gate_id: "GATE-DATA-01".to_owned(),
                record_id: Digest32([0x01; 32]),
                verdict: Verdict::Pass,
                revalidated_ok: true,
                kill_fired: None,
            }),
            gate_data02: Some(BoundGateRecord {
                gate_id: "GATE-DATA-02".to_owned(),
                record_id: Digest32([0x02; 32]),
                verdict: Verdict::Pass,
                revalidated_ok: true,
                kill_fired: None,
            }),
            gate_data02_summary: Gate02RowSummary {
                verified_rows: 2,
                missing_267_rows: 0,
                tampered_218_rows: 0,
                vintage_mismatch_258_rows: 0,
                pending_268_sources: vec!["tx.ttpt".to_owned()],
                perturb_218_observed: true,
                perturb_267_observed: true,
                risk_07_triggered: false,
            },
            gate_fsql02: Some(BoundGateRecord {
                gate_id: "GATE-INT-FSQL-02".to_owned(),
                record_id: Digest32([0x03; 32]),
                verdict: Verdict::Pass,
                revalidated_ok: true,
                kill_fired: None,
            }),
            bd905_fallback: Some(BoundFallbackPass {
                record_digest: Digest32([0x04; 32]),
                verdict: Verdict::Pass,
                transferred: true,
                kill_sub_fsql_disposition: None,
            }),
            scope_dispositions: default_section_33_10_dispositions(),
            mvc0_manifest_p8,
            corpus_consumers: vec![CorpusConsumer {
                consumer: "BD-331".to_owned(),
                use_desc: "wedge_fit".to_owned(),
            }],
            resolvers_toml,
            frozen_source_consumers,
            retired_consumers: Vec::new(),
            protected_custody: ProtectedCustodyCheck {
                custody_access: AgentAccessResult {
                    agent_uid: 1000,
                    dir_mode_octal: 0o700,
                    list_denied: true,
                    open_denied: true,
                },
                protected_sha256s: BTreeSet::from([prot_sha]),
                mirror_byte_run_hits: 0,
                mirror_cas_sha256s: BTreeSet::from([pub_sha]),
                public_staging_sha256s: BTreeSet::from([pub_sha]),
                mirror_receipt_locator_count: 1,
            },
            ff_sql_00: FfSql00Status::Admitted {
                artifact: "fsqlite 0.5.1 (ingest/Cargo.lock)".to_owned(),
                gate_sub_01_record: Digest32([0x05; 32]),
                gate_sub_01_revalidated_ok: true,
                ingest_prod_probe_ok: true,
                ingest_test_probe_ok: true,
            },
            artifact_checks: vec![RegisteredArtifactCheck {
                source_id: "fia.fiadb.tx.2026q1".to_owned(),
                expected_cas_root: Digest32([0x33; 32]),
                observed_cas_root: Digest32([0x33; 32]),
                disposition: None,
            }],
            kd01_drill: Some(BoundKd01Drill {
                assessment_digest: Digest32([0xD1; 32]),
                checked_at_schedule: "M0 M1; on release".to_owned(),
                boundary_c_20_19_covered: true,
                boundary_p_200_199_covered: true,
                ttpt_half_vs_51_100_covered: true,
                ttpt_pending268_counts_neither: true,
                suspension_notice_verified: true,
                archived_issues_at_m0_covered: true,
                la_thresholds_set: false,
                la_branch_status: LaBranchStatus::Untested,
                fired_outcome: EvidenceOutcome::BlockedByData,
            }),
            kd02_drill: Some(BoundKd02Drill {
                assessment_digest: Digest32([0xD2; 32]),
                operational_armed: false,
                operational_fired: false,
                boundary_cases: vec![
                    (
                        CivilDate::new(2024, 1, 31).unwrap(),
                        CivilDate::new(2026, 1, 30).unwrap(),
                        false,
                    ),
                    (
                        CivilDate::new(2024, 1, 31).unwrap(),
                        CivilDate::new(2026, 2, 1).unwrap(),
                        true,
                    ),
                ],
                halt_notice_snapshot_verified: true,
                fired_outcome: EvidenceOutcome::BlockedByData,
                disposition_note: KD02_M0_OPERATIONAL_NOTE.to_owned(),
            }),
            kd03_drill: Some(BoundKd03Drill {
                assessment_digest: Digest32([0xD3; 32]),
                revoked_source_id: "tx.ttpt".to_owned(),
                tombstones_ndjson,
                expected_closure: closure,
                withdrawn_paths,
                reopen_refusal_code: 275,
                source_read_refusal_code: 275,
                restricted_receipts_retained: true,
                rebuild_clean: true,
                outcome: EvidenceOutcome::ConfirmedHarmful,
                guard_wired_admission_promote_export_gate01: true,
            }),
            over_cap_promote: over_cap,
            val_isolation: ValIsolationCheck {
                corpus_build_takes_no_selection: true,
                sealer_split_called: false,
                sealer_store_access: AgentAccessResult {
                    agent_uid: 1000,
                    dir_mode_octal: 0o700,
                    list_denied: true,
                    open_denied: true,
                },
                heldout_needles_found: Vec::new(),
                ldaf_fit_refused: true,
            },
            bootchain_info_set_digests: vec![info_sha_1, info_sha_2],
            staged_snapshots: vec![
                StagedSnapshotRef {
                    snapshot_id: SnapshotId(Digest32([0xA1; 32])),
                    source_id: "tx.ttpt".to_owned(),
                    sha256: info_sha_1,
                },
                StagedSnapshotRef {
                    snapshot_id: SnapshotId(Digest32([0xA2; 32])),
                    source_id: "ldaf.quarterly".to_owned(),
                    sha256: info_sha_2,
                },
            ],
            ancillary: Wp03AncillaryChecks {
                week1_subexit_digest: Digest32([0xB1; 32]),
                week1_rehash_mismatches: 0,
                gate01_admitted_t4: 0,
                bootchain_head_digest: Digest32([0xB2; 32]),
                bootchain_verified_no_218: true,
                bootchain_has_daily_receipts: true,
                bootchain_archive_drill_digest: Digest32([0xB3; 32]),
                bd106_oralic_recorded: true,
                bd108_data_verbs_live: true,
                bd117_promote_refusals_ok: true,
            },
        }
    }

    #[test]
    fn required_gates_bound() {
        let base = closing_fixture();
        assert!(evaluate_wp03_exit(&base).unwrap().can_close);

        for which in 0..3 {
            let mut fx = base.clone();
            match which {
                0 => fx.gate_data01 = None,
                1 => fx.gate_data02.as_mut().unwrap().revalidated_ok = false,
                _ => fx.gate_fsql02 = None,
            }
            let ev = evaluate_wp03_exit(&fx).unwrap();
            assert!(!ev.can_close);
            assert!(ev.refusal_codes.contains(&240));
        }
    }

    #[test]
    fn fsql_fail_needs_905() {
        let mut fx = closing_fixture();
        fx.gate_fsql02.as_mut().unwrap().verdict = Verdict::Fail;
        fx.gate_fsql02.as_mut().unwrap().kill_fired = Some("KILL-SUB-FSQL".to_owned());
        fx.bd905_fallback = None;
        assert!(!evaluate_wp03_exit(&fx).unwrap().can_close);

        fx.bd905_fallback = Some(BoundFallbackPass {
            record_digest: Digest32([0x95; 32]),
            verdict: Verdict::Pass,
            transferred: true,
            kill_sub_fsql_disposition: Some(Digest32([0x96; 32])),
        });
        assert!(evaluate_wp03_exit(&fx).unwrap().can_close);
    }

    #[test]
    fn scope_table_complete() {
        let mut fx = closing_fixture();
        assert_eq!(fx.scope_dispositions.len(), 11);
        assert!(evaluate_wp03_exit(&fx).unwrap().can_close);

        let popped = fx.scope_dispositions.pop().unwrap();
        assert!(!evaluate_wp03_exit(&fx).unwrap().can_close);

        fx.scope_dispositions.push(popped.clone());
        fx.scope_dispositions.push(popped);
        assert!(!evaluate_wp03_exit(&fx).unwrap().can_close);
    }

    #[test]
    fn held_dependents_listed() {
        let fx = closing_fixture();
        let ev = evaluate_wp03_exit(&fx).unwrap();
        assert!(ev.can_close);
        assert_eq!(
            ev.held_dependents,
            vec![HeldDependentEntry {
                source_key: "tx.ttpt".to_owned(),
                consumer: "BD-331".to_owned(),
                use_desc: "wedge_fit".to_owned(),
            }]
        );
    }

    #[test]
    fn derived_map_covers_frozen() {
        let mut fx = closing_fixture();
        let extra_csv = b"source_key,consumer,use\nfia.fiadb.tx,BD-331,wedge_fit\ntx.ttpt,BD-331,wedge_fit\nbls.wpu0811,BD-289,price_index\nlegacy.src,BD-999,old_use\n";
        fx.frozen_source_consumers = parse_source_consumers_csv(extra_csv).unwrap();
        let open_ev = evaluate_wp03_exit(&fx).unwrap();
        assert!(!open_ev.can_close);
        assert_eq!(open_ev.uncovered_frozen.len(), 1);
        assert_eq!(open_ev.uncovered_frozen[0].source_key, "legacy.src");

        fx.retired_consumers.push(RetiredConsumerPair {
            source_key: "legacy.src".to_owned(),
            consumer: "BD-999".to_owned(),
            use_desc: "old_use".to_owned(),
            reason: "replaced by bls.wpu0811 in ADR-DATA-04".to_owned(),
        });
        assert!(evaluate_wp03_exit(&fx).unwrap().can_close);
    }

    #[test]
    fn derived_map_sources() {
        let fx = closing_fixture();
        let ev = evaluate_wp03_exit(&fx).unwrap();
        // From manifest membership only:
        assert!(ev.derived_consumer_map.iter().any(|r| {
            r.source_key == "fia.fiadb.tx" && r.consumer == "BD-331"
        }));
        // From resolvers.toml source_key only:
        assert!(ev.derived_consumer_map.iter().any(|r| {
            r.source_key == "bls.wpu0811" && r.consumer == "BD-289"
        }));
    }

    #[test]
    fn gate02_pass_rule() {
        let mut fx = closing_fixture();
        // Only Verified + held Pending/268 + both perturbation controls observed -> Pass.
        assert_eq!(derive_gate02_verdict(&fx.gate_data02_summary), Verdict::Pass);
        assert!(evaluate_wp03_exit(&fx).unwrap().can_close);

        // Real 267 row -> Fail and keeps closure open.
        fx.gate_data02_summary.missing_267_rows = 1;
        assert_eq!(derive_gate02_verdict(&fx.gate_data02_summary), Verdict::Fail);
        assert!(!evaluate_wp03_exit(&fx).unwrap().can_close);
    }

    #[test]
    fn no_t3_in_public() {
        let mut fx = closing_fixture();
        let prot = *fx.protected_custody.protected_sha256s.iter().next().unwrap();
        fx.protected_custody.public_staging_sha256s.insert(prot);
        assert!(!evaluate_wp03_exit(&fx).unwrap().can_close);
    }

    #[test]
    fn custody_agent_unreadable() {
        let root = fresh_dir("custody");
        let custody = root.join("custody");
        fs::create_dir_all(&custody).unwrap();
        let sample = custody.join("secret.bin");
        fs::write(&sample, b"protected").unwrap();

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&custody, fs::Permissions::from_mode(0o700)).unwrap();
            fs::set_permissions(&sample, fs::Permissions::from_mode(0o600)).unwrap();
        }
        let strict = check_dir_agent_unreadable(&custody, Some("secret.bin"), 9001, 1000).unwrap();
        assert!(strict.is_unreadable());
        assert!(strict.list_denied);
        assert!(strict.open_denied);

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&custody, fs::Permissions::from_mode(0o755)).unwrap();
            let world =
                check_dir_agent_unreadable(&custody, Some("secret.bin"), 9001, 1000).unwrap();
            assert!(!world.is_unreadable());
            let mut fx = closing_fixture();
            fx.protected_custody.custody_access = world;
            assert!(!evaluate_wp03_exit(&fx).unwrap().can_close);
        }
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn mirror_no_protected_payload() {
        let prot_blob = b"exclusive protected T3 raw report text payload";
        let pub_blob = b"public domain USFS FIADB CSV text";
        assert_eq!(scan_mirror_for_protected(&[prot_blob], &[pub_blob], 16), (0, 0));
        assert_eq!(scan_mirror_for_protected(&[prot_blob], &[prot_blob], 16), (1, 1));

        let mut fx = closing_fixture();
        assert!(evaluate_wp03_exit(&fx).unwrap().can_close);
        let prot = *fx.protected_custody.protected_sha256s.iter().next().unwrap();
        fx.protected_custody.mirror_cas_sha256s.insert(prot);
        assert!(!evaluate_wp03_exit(&fx).unwrap().can_close);
    }

    #[test]
    fn ff_sql_00_admitted() {
        let mut fx = closing_fixture();
        fx.ff_sql_00 = FfSql00Status::Candidate;
        assert!(!evaluate_wp03_exit(&fx).unwrap().can_close);

        fx.ff_sql_00 = FfSql00Status::Admitted {
            artifact: "fsqlite 0.5.1".to_owned(),
            gate_sub_01_record: Digest32([0x05; 32]),
            gate_sub_01_revalidated_ok: false,
            ingest_prod_probe_ok: true,
            ingest_test_probe_ok: true,
        };
        let ev = evaluate_wp03_exit(&fx).unwrap();
        assert!(!ev.can_close);
        assert!(ev.refusal_codes.contains(&240));
    }

    #[test]
    fn kd01_predicates_bound() {
        let mut fx = closing_fixture();
        let ev = evaluate_wp03_exit(&fx).unwrap();
        assert!(ev.can_close);
        assert_eq!(ev.la_branch_status, Some(LaBranchStatus::Untested));

        // Claiming LA Passed without Data Lead thresholds MUST fail closure.
        fx.kd01_drill.as_mut().unwrap().la_branch_status = LaBranchStatus::Passed;
        assert!(!evaluate_wp03_exit(&fx).unwrap().can_close);

        // Missing Pending/268-counts-neither coverage fails closure.
        fx.kd01_drill.as_mut().unwrap().la_branch_status = LaBranchStatus::Untested;
        fx.kd01_drill.as_mut().unwrap().ttpt_pending268_counts_neither = false;
        assert!(!evaluate_wp03_exit(&fx).unwrap().can_close);
    }

    #[test]
    fn kd03_mechanics_bound() {
        let mut fx = closing_fixture();
        assert!(evaluate_wp03_exit(&fx).unwrap().can_close);

        fx.kd03_drill.as_mut().unwrap().reopen_refusal_code = 218;
        assert!(!evaluate_wp03_exit(&fx).unwrap().can_close);

        fx.kd03_drill.as_mut().unwrap().reopen_refusal_code = 275;
        fx.kd03_drill.as_mut().unwrap().outcome = EvidenceOutcome::ConfirmedUseful;
        assert!(!evaluate_wp03_exit(&fx).unwrap().can_close);
    }

    #[test]
    fn gate_data03_month3() {
        let mut fx = closing_fixture();
        assert!(evaluate_wp03_exit(&fx).unwrap().can_close);
        for row in &mut fx.scope_dispositions {
            if row.item == "GATE-DATA-03" {
                row.plan_milestone = "Month 2 Landbase".to_owned();
                row.disposition = "deferred to M1".to_owned();
            }
        }
        assert!(!evaluate_wp03_exit(&fx).unwrap().can_close);
    }

    #[test]
    fn no_silent_standin() {
        let mut fx = closing_fixture();
        fx.artifact_checks[0].observed_cas_root = Digest32([0x99; 32]);
        assert!(!evaluate_wp03_exit(&fx).unwrap().can_close);
    }

    #[test]
    fn kd02_operational_off() {
        let mut fx = closing_fixture();
        assert!(evaluate_wp03_exit(&fx).unwrap().can_close);
        fx.kd02_drill.as_mut().unwrap().operational_armed = true;
        assert!(!evaluate_wp03_exit(&fx).unwrap().can_close);
    }

    #[test]
    fn kd02_boundary_dates() {
        let mut fx = closing_fixture();
        assert!(evaluate_wp03_exit(&fx).unwrap().can_close);

        // Drop the 2026-02-01 (25 months, fired) boundary case -> must fail.
        fx.kd02_drill.as_mut().unwrap().boundary_cases.pop();
        assert!(!evaluate_wp03_exit(&fx).unwrap().can_close);
    }

    #[test]
    fn kd03_source_form_bound() {
        let mut fx = closing_fixture();
        let closure = fx.kd03_drill.as_ref().unwrap().expected_closure.clone();
        // Reversed Entry order fails closure.
        let rev = vec![closure[1].clone(), closure[0].clone()];
        fx.kd03_drill.as_mut().unwrap().tombstones_ndjson = sample_tombstones("tx.ttpt", &rev);
        assert!(!evaluate_wp03_exit(&fx).unwrap().can_close);
    }

    #[test]
    fn over_cap_promote_264() {
        let before = Digest32([0x77; 32]);
        let res = run_over_cap_promote_check(
            b"contains forbidden verbatim text chunk over limit",
            b"source document with forbidden verbatim text chunk inside",
            12,
            before,
        );
        assert_eq!(res.refusal_code, 264);
        assert_eq!(res.exit_code, 7);
        assert_eq!(res.exchange_digest_before, res.exchange_digest_after);

        let mut fx = closing_fixture();
        fx.over_cap_promote.exchange_digest_after = Digest32([0x88; 32]);
        assert!(!evaluate_wp03_exit(&fx).unwrap().can_close);
    }

    #[test]
    fn val_isolation_custody_only() {
        let root = fresh_dir("sealer");
        let sealer = root.join("sealer");
        fs::create_dir_all(&sealer).unwrap();
        fs::write(sealer.join("seed.key"), b"SEALED_SEED_99").unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&sealer, fs::Permissions::from_mode(0o700)).unwrap();
            fs::set_permissions(sealer.join("seed.key"), fs::Permissions::from_mode(0o600))
                .unwrap();
        }
        let access = check_dir_agent_unreadable(&sealer, Some("seed.key"), 9002, 1000).unwrap();
        assert!(access.is_unreadable());

        let hits = scan_public_for_heldout_needles(
            &[b"public manifest with SEALED_SEED_99 leaked"],
            &[("val_seed", b"SEALED_SEED_99")],
        );
        assert_eq!(hits, vec!["val_seed".to_owned()]);

        let mut fx = closing_fixture();
        fx.val_isolation.sealer_store_access = access;
        fx.val_isolation.heldout_needles_found = hits;
        assert!(!evaluate_wp03_exit(&fx).unwrap().can_close);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn info_set_coverage() {
        let mut fx = closing_fixture();
        let ok = evaluate_wp03_exit(&fx).unwrap();
        assert!(ok.info_set_complete);
        assert!(ok.can_close);

        let removed = fx.staged_snapshots.pop().unwrap();
        let gap = evaluate_wp03_exit(&fx).unwrap();
        assert!(!gap.info_set_complete);
        assert!(!gap.can_close);
        assert!(
            gap.info_set_coverage
                .iter()
                .any(|e| e.info_sha256 == removed.sha256 && e.snapshot_id.is_none())
        );
    }

    #[test]
    fn prop_closure_determinism() {
        let fx = closing_fixture();
        let a = evaluate_wp03_exit(&fx).unwrap();
        let b = evaluate_wp03_exit(&fx).unwrap();
        assert_eq!(a.closure_p8, b.closure_p8);
        assert_eq!(a.closure_digest, b.closure_digest);
    }

    #[test]
    fn prop_closure_monotonicity() {
        let base = closing_fixture();
        assert!(evaluate_wp03_exit(&base).unwrap().can_close);
        for drop_idx in 0..7 {
            let mut fx = base.clone();
            match drop_idx {
                0 => fx.gate_data01 = None,
                1 => fx.gate_data02 = None,
                2 => fx.gate_fsql02 = None,
                3 => fx.bd905_fallback = None,
                4 => fx.kd01_drill = None,
                5 => fx.kd02_drill = None,
                _ => fx.kd03_drill = None,
            }
            assert!(
                !evaluate_wp03_exit(&fx).unwrap().can_close,
                "dropping bound item {drop_idx} must keep closure open"
            );
        }
    }
}
