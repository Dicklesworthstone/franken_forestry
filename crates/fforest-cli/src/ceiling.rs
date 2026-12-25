#![forbid(unsafe_code)]
//! §40.1 / §40.7 `registries/claim_ceiling.toml` loader and render-time `G-CEIL-1` guard
//! (`BD-315`, Layer U; `B3D-WP-09-71`, `B3D-WP-09-72`, `B3D-WP-09-79`, `B3D-WP-08-11`,
//! `B3D-WP-01b-12`).
//!
//! Pure Layer-U guard (`fforest-cli` NEVER depends on `fforest-verify` / Layer T):
//! - Decodes `registries/claim_ceiling.toml` via the §30.6 closed TOML subset (`527` outside
//!   subset, `218` exit `8` on malformed rows, duplicate `(claim, milestone, scope)`, milestone
//!   outside `M0..=M4`, or invalid `requires` vs `decision` invariants).
//! - Lists all `Requires` rows naming a given `GateId` for `BD-270` closure projection
//!   (`B3D-WP-08-11`).
//! - Reads imported `CELL-EVID` `GateMeasurementRecord`s at or below the report anchor's
//!   `CELL-EVID` head strictly via `fforest-ledger`'s public read API (S1) + S0 `assurance` types.
//! - Refuses `FFOREST-REF-492` (`ClaimAboveCeiling`, exit `3`, `fix_cmd = fforest robot-docs ceiling`,
//!   `docs = robot-docs#FFOREST-REF-492`) on missing row, `Denied`, missing applicable `Pass`,
//!   wrong scope (exact match only, zero prefix/wildcard), or `fs1-value-nipf` presented as
//!   `robust-class-headroom` (even after a `GATE-VALUE-01` Pass!).
//! - Feeds `ceiling_allows: Some(true)` / `Some(false)` into `BD-052`'s `EpistemicFold`.

use crate::envelope::{CeilingGuard, CeilingId, CeilingKey};
use fforest_claim::envelope_summary::{CalCertScope, FoldInputs, SealerState};
use fforest_core::assurance::{GateMeasurementRecord, Verdict};
use fforest_core::canonical;
use fforest_core::ids::{
    Anchor, CELL_EVID, Milestone, RegistryRef, Sha256, WorldKind,
};
use fforest_core::refusal::{
    Locator, Milestone as RefusalMilestone, REF_218, REF_492, REF_527, Refusal, RefusalCode,
    VerbTable,
};
use fforest_core::registry::{self, Value as TomlValue};
use fforest_ledger::cas::CasStore;
use fforest_ledger::ledger::store::{CellJournal, StoreOptions};
use std::collections::BTreeSet;
use std::path::Path;
use std::sync::LazyLock;

/// Canonical slug for the §40.7 robust-class headroom claim (`fs1-value-nipf` guard).
pub const ROBUST_HEADROOM_SLUG: &str = "robust-class-headroom";
/// Receipt task name forbidden from ever claiming [`ROBUST_HEADROOM_SLUG`].
pub const NIPF_RECEIPT_TASK: &str = "fs1-value-nipf";

/// Max bytes decoded per `CELL-EVID` `GateMeasurementRecord` CAS blob.
const MAX_GATEREC_BYTES: u64 = 4 * 1024 * 1024;

/// §40.1 decision kind.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub enum CeilingDecision {
    Denied,
    Allowed,
    Requires,
}

impl CeilingDecision {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Denied => "Denied",
            Self::Allowed => "Allowed",
            Self::Requires => "Requires",
        }
    }

    fn parse(s: &str) -> Option<Self> {
        match s {
            "Denied" => Some(Self::Denied),
            "Allowed" => Some(Self::Allowed),
            "Requires" => Some(Self::Requires),
            _ => None,
        }
    }
}

/// One validated `[[ceiling]]` row loaded from `registries/claim_ceiling.toml` (§40.1).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CeilingRow {
    pub claim: String,
    pub milestone: CeilingId,
    pub scope: String,
    pub decision: CeilingDecision,
    pub requires: Vec<String>,
    pub derived_from: Sha256,
}

fn ref218(loc: &str) -> Refusal {
    Refusal::at(REF_218, loc).expect("owned refusal 218")
}

fn ref527(loc: &str) -> Refusal {
    Refusal::at(REF_527, loc).expect("owned refusal 527")
}

static M1_VERBS: LazyLock<VerbTable> = LazyLock::new(|| {
    VerbTable::from_toml(
        include_str!("../../../registries/verbs.toml"),
        RefusalMilestone::M1,
    )
    .expect("checked M1 verb registry")
});

fn ref492(where_: &str) -> Refusal {
    Refusal::builder_with(
        REF_492,
        Locator::new(where_).expect("valid dotted locator"),
        RegistryRef("registries/refusals.toml#FFOREST-REF-492".to_owned()),
        &M1_VERBS,
    )
    .expect("owned refusal 492")
    .build()
    .expect("build refusal 492")
}

/// Parse a `CeilingId` (`"M0"`..`"M4"`) into S0 [`Milestone`].
#[must_use]
pub fn parse_milestone_str(s: &str) -> Option<Milestone> {
    match s {
        "M0" => Some(Milestone::M0),
        "M1" => Some(Milestone::M1),
        "M2" => Some(Milestone::M2),
        "M3" => Some(Milestone::M3),
        "M4" => Some(Milestone::M4),
        _ => None,
    }
}

/// Format an S0 [`Milestone`] as a [`CeilingId`] (`"M0"`..`"M4"`).
#[must_use]
pub fn ceiling_id_for(m: Milestone) -> CeilingId {
    CeilingId(
        match m {
            Milestone::M0 => "M0",
            Milestone::M1 => "M1",
            Milestone::M2 => "M2",
            Milestone::M3 => "M3",
            Milestone::M4 => "M4",
        }
        .to_owned(),
    )
}

fn parse_sha256_hex(hex: &str) -> Option<Sha256> {
    if hex.len() != 64 || !hex.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')) {
        return None;
    }
    let mut out = [0u8; 32];
    for (i, dst) in out.iter_mut().enumerate() {
        *dst = u8::from_str_radix(&hex[2 * i..2 * i + 2], 16).ok()?;
    }
    Some(Sha256(out))
}

fn hex_sha256(s: &Sha256) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(64);
    for &b in &s.0 {
        out.push(HEX[usize::from(b >> 4)] as char);
        out.push(HEX[usize::from(b & 15)] as char);
    }
    out
}

/// Validated claim-ceiling table loaded from `registries/claim_ceiling.toml`.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ClaimCeilingRegistry {
    pub rows: Vec<CeilingRow>,
}

impl ClaimCeilingRegistry {
    /// Decode and validate `registries/claim_ceiling.toml` bytes via §30.6 TOML subset.
    ///
    /// Rejects TOML outside the §30.6 subset (`527`) and any duplicate `(claim, milestone, scope)`,
    /// milestone outside `M0..=M4`, or invalid `requires` vs `decision` (`218`, exit `8`).
    pub fn from_toml_bytes(bytes: &[u8]) -> Result<Self, Refusal> {
        let doc = registry::parse("registries/claim_ceiling.toml", bytes)
            .map_err(|_| ref527("claim_ceiling.toml.subset"))?;
        for (k, _) in &doc.root.entries {
            if k != "ceiling" {
                return Err(ref218("claim_ceiling.unknown_top_key"));
            }
        }
        let Some(TomlValue::Array(items)) = doc.root.get("ceiling") else {
            return Err(ref218("claim_ceiling.missing_ceiling_array"));
        };
        let mut rows = Vec::with_capacity(items.len());
        let mut seen = BTreeSet::new();
        for item in items {
            let TomlValue::Table(t) = item else {
                return Err(ref218("claim_ceiling.row_not_table"));
            };
            for (k, _) in &t.entries {
                if !matches!(
                    k.as_str(),
                    "claim" | "milestone" | "scope" | "decision" | "requires" | "derived_from"
                ) {
                    return Err(ref218("claim_ceiling.unknown_row_key"));
                }
            }
            let claim = match t.get("claim") {
                Some(TomlValue::Str(s)) if !s.is_empty() => s.clone(),
                _ => return Err(ref218("claim_ceiling.claim")),
            };
            let milestone_str = match t.get("milestone") {
                Some(TomlValue::Str(s)) if parse_milestone_str(s).is_some() => s.clone(),
                _ => return Err(ref218("claim_ceiling.milestone")),
            };
            let scope = match t.get("scope") {
                Some(TomlValue::Str(s)) if !s.is_empty() => s.clone(),
                _ => return Err(ref218("claim_ceiling.scope")),
            };
            let decision = match t.get("decision") {
                Some(TomlValue::Str(s)) => {
                    CeilingDecision::parse(s).ok_or_else(|| ref218("claim_ceiling.decision"))?
                }
                _ => return Err(ref218("claim_ceiling.decision")),
            };
            let requires = match t.get("requires") {
                Some(TomlValue::Array(arr)) => {
                    let mut reqs = Vec::with_capacity(arr.len());
                    for v in arr {
                        match v {
                            TomlValue::Str(s) if s.contains(':') && !s.starts_with(':') && !s.ends_with(':') => {
                                reqs.push(s.clone())
                            }
                            _ => return Err(ref218("claim_ceiling.requires_entry")),
                        }
                    }
                    reqs
                }
                _ => return Err(ref218("claim_ceiling.requires")),
            };
            let derived_from = match t.get("derived_from") {
                Some(TomlValue::Str(s)) => {
                    parse_sha256_hex(s).ok_or_else(|| ref218("claim_ceiling.derived_from"))?
                }
                _ => return Err(ref218("claim_ceiling.derived_from")),
            };

            if decision == CeilingDecision::Requires && requires.is_empty() {
                return Err(ref218("claim_ceiling.requires_empty_on_requires"));
            }
            if decision != CeilingDecision::Requires && !requires.is_empty() {
                return Err(ref218("claim_ceiling.requires_nonempty_on_non_requires"));
            }
            if !seen.insert((claim.clone(), milestone_str.clone(), scope.clone())) {
                return Err(ref218("claim_ceiling.duplicate_key"));
            }
            rows.push(CeilingRow {
                claim,
                milestone: CeilingId(milestone_str),
                scope,
                decision,
                requires,
                derived_from,
            });
        }
        Ok(Self { rows })
    }

    /// Re-emit canonical sorted §30.6 TOML bytes (used to prove regeneration idempotence).
    #[must_use]
    pub fn to_toml_bytes(&self) -> Vec<u8> {
        let mut sorted = self.rows.clone();
        sorted.sort_by(|a, b| {
            a.claim
                .cmp(&b.claim)
                .then_with(|| a.milestone.0.cmp(&b.milestone.0))
                .then_with(|| a.scope.cmp(&b.scope))
        });
        let mut out = String::from(
            "# @generated by xtask gen claim-ceiling from planning/plan_parts/P7_lead.md §40.7 (BD-315).\n\
             # Do not hand-edit; `xtask check-generated` refuses drift with FFOREST-REF-528 (exit 8).\n",
        );
        for r in &sorted {
            let reqs: Vec<String> = r.requires.iter().map(|s| format!("{s:?}")).collect();
            out.push_str("\n[[ceiling]]\n");
            out.push_str(&format!("claim = {:?}\n", r.claim));
            out.push_str(&format!("milestone = {:?}\n", r.milestone.0));
            out.push_str(&format!("scope = {:?}\n", r.scope));
            out.push_str(&format!("decision = {:?}\n", r.decision.as_str()));
            out.push_str(&format!("requires = [{}]\n", reqs.join(", ")));
            out.push_str(&format!("derived_from = {:?}\n", hex_sha256(&r.derived_from)));
        }
        out.into_bytes()
    }

    /// List every `Requires` row that names `gate_id` (`B3D-WP-08-11` dependent claims for `BD-270`).
    #[must_use]
    pub fn requires_rows_for_gate(&self, gate_id: &str) -> Vec<&CeilingRow> {
        let prefix = format!("{gate_id}:");
        self.rows
            .iter()
            .filter(|r| {
                r.decision == CeilingDecision::Requires
                    && r.requires.iter().any(|req| req.starts_with(&prefix))
            })
            .collect()
    }
}

/// Read imported `CELL-EVID` `GateMeasurementRecord`s strictly at or below `anchor`'s
/// `CELL-EVID` committed sequence via `fforest-ledger`'s public S1 read API (`B3D-WP-09-79`).
///
/// Records committed above `anchor`'s `CELL-EVID` head (or unimported exports) are never returned.
pub fn load_anchored_gate_records(
    ledger_base: &Path,
    world: WorldKind,
    anchor: &Anchor,
) -> Result<Vec<GateMeasurementRecord>, String> {
    let Some((evid_seq, evid_digest)) = anchor.seq_of(CELL_EVID) else {
        return Ok(Vec::new());
    };
    if !ledger_base.is_dir() {
        return Ok(Vec::new());
    }
    let journal = CellJournal::open(ledger_base, CELL_EVID, world, StoreOptions::default())
        .map_err(|e| format!("open CELL-EVID read-only: {e}"))?;
    let records = journal
        .records_through(evid_seq, evid_digest)
        .map_err(|e| format!("read CELL-EVID through seq {evid_seq}: {e}"))?;
    if records.is_empty() {
        return Ok(Vec::new());
    }
    let cas = CasStore::open(ledger_base).map_err(|e| format!("open CAS read-only: {e}"))?;
    let mut out = Vec::new();
    for rec in records {
        if let Ok(bytes) = cas.get(rec.body, MAX_GATEREC_BYTES)
            && let Ok(gmr) = canonical::from_bytes::<GateMeasurementRecord>(&bytes)
        {
            out.push(gmr);
        }
    }
    Ok(out)
}

/// Active milestone fixed at build time from `registries/allowlist.toml` `active` (`B3D-WP-09-72 (2)`).
#[must_use]
pub fn build_active_milestone() -> Milestone {
    const ALLOWLIST_RAW: &str = include_str!("../../../registries/allowlist.toml");
    for line in ALLOWLIST_RAW.lines() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix("active")
            && let Some(val) = rest.trim_start().strip_prefix('=')
        {
            let m = val.trim().trim_matches('"');
            if let Some(ms) = parse_milestone_str(m) {
                return ms;
            }
        }
    }
    Milestone::M0
}

/// Render-time `G-CEIL-1` guard (`BD-315`, `B3D-WP-09-72`, `B3D-WP-09-79`).
#[derive(Clone, Debug)]
pub struct GCeil1 {
    pub active_milestone: Milestone,
    pub rows: Vec<CeilingRow>,
    /// Imported `CELL-EVID` records already bounded to `<= anchor.CELL-EVID.seq`.
    pub records: Vec<GateMeasurementRecord>,
}

impl GCeil1 {
    #[must_use]
    pub fn new(
        active_milestone: Milestone,
        registry: &ClaimCeilingRegistry,
        records: Vec<GateMeasurementRecord>,
    ) -> Self {
        Self {
            active_milestone,
            rows: registry.rows.clone(),
            records,
        }
    }

    /// Construct using the build's `FMT-ALLOW-1` `active` milestone (`B3D-WP-09-72 (2)`).
    #[must_use]
    pub fn for_build(
        registry: &ClaimCeilingRegistry,
        records: Vec<GateMeasurementRecord>,
    ) -> Self {
        Self::new(build_active_milestone(), registry, records)
    }

    #[must_use]
    pub fn active_ceiling_id(&self) -> CeilingId {
        ceiling_id_for(self.active_milestone)
    }

    fn has_applicable_pass(&self, gate_id: &str, required_scope: &str) -> bool {
        self.records.iter().any(|rec| {
            rec.verdict == Verdict::Pass
                && rec.gate.0 == gate_id
                && rec.scope == required_scope
                && rec.milestone <= self.active_milestone
        })
    }

    /// Evaluate `G-CEIL-1` steps 1–7 for one ceiling-keyed item (claim or wording).
    ///
    /// Returns `Err(Refusal)` with `FFOREST-REF-492`, exit `3`, `fix_cmd = robot-docs ceiling`,
    /// `docs = robot-docs#FFOREST-REF-492`, `where_ = dotted_where`.
    pub fn check_item(&self, key: &CeilingKey, dotted_where: &str) -> Result<(), Refusal> {
        // Step 6: `fs1-value-nipf` may NEVER be presented as robust headroom, even after GATE-VALUE-01 Pass!
        if key.slug == ROBUST_HEADROOM_SLUG
            && key.receipt_task.as_deref() == Some(NIPF_RECEIPT_TASK)
        {
            return Err(ref492(dotted_where));
        }

        // Steps 1 & 2: exact (claim, active_milestone, scope) lookup; missing row Denies.
        let active_id = self.active_ceiling_id();
        let Some(row) = self
            .rows
            .iter()
            .find(|r| r.claim == key.slug && r.milestone == active_id && r.scope == key.scope)
        else {
            return Err(ref492(dotted_where));
        };

        // Steps 3, 4, 5:
        match row.decision {
            CeilingDecision::Denied => Err(ref492(dotted_where)),
            CeilingDecision::Allowed => Ok(()),
            CeilingDecision::Requires => {
                for req in &row.requires {
                    let Some((gate_id, scope)) = req.split_once(':') else {
                        return Err(ref492(dotted_where));
                    };
                    if !self.has_applicable_pass(gate_id, scope) {
                        return Err(ref492(dotted_where));
                    }
                }
                Ok(())
            }
        }
    }

    /// Evaluate an entire list of optional ceiling keys (unkeyed items pass unchecked) and produce
    /// the [`FoldInputs`] feeding `BD-052`'s `EpistemicFold` (`B3D-WP-01b-12`).
    pub fn evaluate_for_fold(
        &self,
        keys: &[Option<CeilingKey>],
        within_tolerance: Option<CalCertScope>,
        sealer: Option<SealerState>,
    ) -> (Result<(), Refusal>, FoldInputs) {
        let mut first_err: Option<Refusal> = None;
        for (idx, maybe_key) in keys.iter().enumerate() {
            if let Some(key) = maybe_key {
                let loc = format!("envelope.data.item_{idx}");
                if let Err(r) = self.check_item(key, &loc) {
                    first_err = Some(r);
                    break;
                }
            }
        }
        let allows = first_err.is_none();
        let fold_inputs = FoldInputs {
            active_ceiling: self.active_ceiling_id(),
            ceiling_allows: Some(allows),
            within_tolerance,
            sealer,
        };
        let res = match first_err {
            None => Ok(()),
            Some(r) => Err(r),
        };
        (res, fold_inputs)
    }
}

impl CeilingGuard for GCeil1 {
    fn check(&self, key: &CeilingKey) -> Result<(), RefusalCode> {
        self.check_item(key, "envelope.data.ceiling")
            .map_err(|r| r.code())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use fforest_claim::envelope_summary::{
        NoClaimAllowlist, NonDecisionReason, SystemText, TextSegment, lint_text, summarize,
    };
    use fforest_core::assurance::GitObjectId;
    use fforest_core::ids::{
        BeadId, Digest32, FamilyDigest, GateId, HostId, TruthCommitment, WorldId,
    };
    use fforest_core::refusal::{ExitCode, REF_491};
    use fforest_core::time::{ForestTime, TimeBounds, TimeEvidence, TimeSource};
    use fforest_ledger::cas::CasStore;
    use fforest_ledger::ledger::store::{CellJournal, StorageModel, StoreOptions};
    use fforest_ledger::ledger::{LedgerRecord, RecordKind};
    use std::fs;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU64, Ordering};

    static TMP_SEQ: AtomicU64 = AtomicU64::new(1);

    fn temp_dir(tag: &str) -> PathBuf {
        let n = TMP_SEQ.fetch_add(1, Ordering::Relaxed);
        let dir = PathBuf::from("target/ceiling_test_work").join(format!(
            "fforest_ceiling_{}_{}_{}",
            tag,
            std::process::id(),
            n
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("mkdir");
        dir
    }

    fn writable_options() -> StoreOptions {
        #[cfg(target_os = "macos")]
        let storage_model = StorageModel::RecordedApfsDarwinAarch64 {
            evidence: Digest32([0xA5; 32]),
        };
        #[cfg(not(target_os = "macos"))]
        let storage_model = StorageModel::RecordedExt4LinuxX86_64 {
            evidence: Digest32([0xE4; 32]),
        };
        StoreOptions {
            storage_model,
            ..StoreOptions::default()
        }
    }

    fn sample_toml() -> &'static [u8] {
        br#"
[[ceiling]]
claim = "policy-beats-slate"
milestone = "M1"
scope = "wedge"
decision = "Allowed"
requires = []
derived_from = "58bf5b555de52f7a5f21b9b3590a7b73f2d30403591914989d63acb18056a434"

[[ceiling]]
claim = "policy-beats-slate"
milestone = "M2"
scope = "fs1-analog"
decision = "Requires"
requires = ["GATE-GYM-FAM-01:FS-1"]
derived_from = "58bf5b555de52f7a5f21b9b3590a7b73f2d30403591914989d63acb18056a434"

[[ceiling]]
claim = "robust-class-headroom"
milestone = "M2"
scope = "FS-1"
decision = "Requires"
requires = ["GATE-VALUE-01:FS-1"]
derived_from = "44d7571475cce7c5bc5e9cf00501523d2af78e5d67a69444cd8d579d1911e3b0"

[[ceiling]]
claim = "authority-mandate-in-real"
milestone = "M1"
scope = "all"
decision = "Denied"
requires = []
derived_from = "7ec9aaf4958dec0ba2066fd155bd0f9736a38dcf2ad6cdc0f90c083365df7455"
"#
    }

    fn gmr(gate: &str, scope: &str, milestone: Milestone, verdict: Verdict) -> GateMeasurementRecord {
        GateMeasurementRecord {
            gate: GateId(gate.to_owned()),
            definition: Digest32([0x01; 32]),
            scope: scope.to_owned(),
            milestone,
            run: 1,
            alpha_run: None,
            command: vec!["xtask".to_owned(), "gate".to_owned()],
            exit_code: 0,
            inputs: vec![],
            outputs: Digest32([0x02; 32]),
            commit: GitObjectId::Sha1([0xaa; 20]),
            tree: GitObjectId::Sha1([0xbb; 20]),
            xtask_sha256: Sha256([0x03; 32]),
            cargo_lock_sha256: Sha256([0x04; 32]),
            host: HostId("hz2".to_owned()),
            measurements: Digest32([0x05; 32]),
            n: 20,
            n_eff: None,
            synthetic: true,
            verdict,
            applicability_evidence: None,
            dispositions: vec![],
            bead: BeadId("BD-315".to_owned()),
        }
    }

    #[test]
    fn loader_rejects_duplicate_key() {
        let dup = br#"
[[ceiling]]
claim = "a"
milestone = "M1"
scope = "all"
decision = "Allowed"
requires = []
derived_from = "58bf5b555de52f7a5f21b9b3590a7b73f2d30403591914989d63acb18056a434"

[[ceiling]]
claim = "a"
milestone = "M1"
scope = "all"
decision = "Denied"
requires = []
derived_from = "58bf5b555de52f7a5f21b9b3590a7b73f2d30403591914989d63acb18056a434"
"#;
        let err = ClaimCeilingRegistry::from_toml_bytes(dup).unwrap_err();
        assert_eq!(err.code(), REF_218);
        assert_eq!(err.exit(), ExitCode(8));
    }

    #[test]
    fn requires_without_gates_rejected() {
        let bad = br#"
[[ceiling]]
claim = "a"
milestone = "M2"
scope = "FS-1"
decision = "Requires"
requires = []
derived_from = "58bf5b555de52f7a5f21b9b3590a7b73f2d30403591914989d63acb18056a434"
"#;
        let err = ClaimCeilingRegistry::from_toml_bytes(bad).unwrap_err();
        assert_eq!(err.code(), REF_218);
        assert_eq!(err.exit(), ExitCode(8));
    }

    #[test]
    fn gates_without_requires_rejected() {
        let bad = br#"
[[ceiling]]
claim = "a"
milestone = "M2"
scope = "FS-1"
decision = "Allowed"
requires = ["GATE-VALUE-01:FS-1"]
derived_from = "58bf5b555de52f7a5f21b9b3590a7b73f2d30403591914989d63acb18056a434"
"#;
        let err = ClaimCeilingRegistry::from_toml_bytes(bad).unwrap_err();
        assert_eq!(err.code(), REF_218);
        assert_eq!(err.exit(), ExitCode(8));
    }

    #[test]
    fn malformed_registry_refuses_218() {
        let bad = br#"
[[ceiling]]
claim = "a"
milestone = "M5"
scope = "all"
decision = "Allowed"
requires = []
derived_from = "58bf5b555de52f7a5f21b9b3590a7b73f2d30403591914989d63acb18056a434"
"#;
        let err = ClaimCeilingRegistry::from_toml_bytes(bad).unwrap_err();
        assert_eq!(err.code(), REF_218);
        assert_eq!(err.exit(), ExitCode(8));
    }

    #[test]
    fn requires_rows_by_gate() {
        let reg = ClaimCeilingRegistry::from_toml_bytes(sample_toml()).expect("parse");
        let deps = reg.requires_rows_for_gate("GATE-GYM-FAM-01");
        assert_eq!(deps.len(), 1);
        assert_eq!(deps[0].claim, "policy-beats-slate");
        assert_eq!(deps[0].scope, "fs1-analog");
    }

    // --- guard tests ---

    #[test]
    fn allowed_passes() {
        let reg = ClaimCeilingRegistry::from_toml_bytes(sample_toml()).expect("parse");
        let guard = GCeil1::new(Milestone::M1, &reg, vec![]);
        let key = CeilingKey {
            slug: "policy-beats-slate".to_owned(),
            scope: "wedge".to_owned(),
            receipt_task: None,
        };
        let (res, fold) = guard.evaluate_for_fold(&[Some(key)], None, None);
        assert!(res.is_ok());
        assert_eq!(fold.ceiling_allows, Some(true));
    }

    #[test]
    fn missing_row_denies() {
        let reg = ClaimCeilingRegistry::from_toml_bytes(sample_toml()).expect("parse");
        let guard = GCeil1::new(Milestone::M0, &reg, vec![]);
        let key = CeilingKey {
            slug: "policy-beats-slate".to_owned(),
            scope: "wedge".to_owned(),
            receipt_task: None,
        };
        let err = guard.check_item(&key, "envelope.data.card_0").unwrap_err();
        assert_eq!(err.code(), REF_492);
        assert_eq!(err.exit(), ExitCode(3));
        assert_eq!(err.docs().as_str(), "robot-docs#FFOREST-REF-492");
        let fix = err.fix_cmd().expect("492 fix_cmd");
        assert_eq!(fix.verb.0, "robot-docs ceiling");
    }

    #[test]
    fn missing_gate_denies() {
        let reg = ClaimCeilingRegistry::from_toml_bytes(sample_toml()).expect("parse");
        let key = CeilingKey {
            slug: "policy-beats-slate".to_owned(),
            scope: "fs1-analog".to_owned(),
            receipt_task: None,
        };
        let guard_empty = GCeil1::new(Milestone::M2, &reg, vec![]);
        assert_eq!(
            guard_empty.check_item(&key, "envelope.data.0").unwrap_err().code(),
            REF_492
        );
        let guard_pass = GCeil1::new(
            Milestone::M2,
            &reg,
            vec![gmr("GATE-GYM-FAM-01", "FS-1", Milestone::M2, Verdict::Pass)],
        );
        assert!(guard_pass.check_item(&key, "envelope.data.0").is_ok());
    }

    #[test]
    fn wrong_scope_denies() {
        let reg = ClaimCeilingRegistry::from_toml_bytes(sample_toml()).expect("parse");
        let guard = GCeil1::new(
            Milestone::M2,
            &reg,
            vec![gmr("GATE-GYM-FAM-01", "FS-1", Milestone::M2, Verdict::Pass)],
        );
        for bad_scope in ["fs1", "fs1-analog-x"] {
            let key = CeilingKey {
                slug: "policy-beats-slate".to_owned(),
                scope: bad_scope.to_owned(),
                receipt_task: None,
            };
            assert_eq!(
                guard.check_item(&key, "envelope.data.0").unwrap_err().code(),
                REF_492
            );
        }
    }

    #[test]
    fn pass_after_anchor_ignored() {
        let dir = temp_dir("pass_after_anchor");
        let world = WorldKind::Sim {
            world: WorldId(Digest32([0x51; 32])),
            truth: TruthCommitment::new(
                FamilyDigest(Digest32([0x10; 32])),
                Digest32([0x20; 32]),
                Vec::new(),
                HostId("sealer-test".to_owned()),
            )
            .expect("truth"),
        };
        let mut cas = CasStore::open(&dir).expect("cas");
        let mut journal =
            CellJournal::open(&dir, CELL_EVID, world.clone(), writable_options()).expect("j");
        let genesis = journal.genesis().expect("genesis");
        let empty_anchor = Anchor::new(Vec::new()).expect("empty anchor");

        // Record 1: Pending at seq 1 (captured by anchor).
        let r1 = canonical::to_bytes(&gmr("GATE-GYM-FAM-01", "FS-1", Milestone::M2, Verdict::Pending))
            .expect("p8");
        let b1 = cas.put(&r1[..]).expect("put 1").root;
        let rec1 = LedgerRecord {
            cell: CELL_EVID,
            epoch: 1,
            seq: 1,
            prev: genesis.digest(),
            body: b1,
            cites: Vec::new(),
            kind: RecordKind::Custom(1),
            author: None,
            recorded: TimeBounds::new(
                ForestTime::from_micros(1_767_220_000_000_000),
                ForestTime::from_micros(1_767_220_000_000_000),
                TimeEvidence {
                    source: TimeSource::Mirror,
                    receipt: None,
                },
            )
            .expect("tb1"),
        };
        let h1 = journal
            .append(genesis.expected(), &empty_anchor, &[rec1], |_| Ok(()))
            .expect("append 1")
            .head;
        let anchor_at_1 = journal.anchor().expect("anchor 1");

        // Record 2: Pass committed AFTER anchor_at_1.
        let r2 = canonical::to_bytes(&gmr("GATE-GYM-FAM-01", "FS-1", Milestone::M2, Verdict::Pass))
            .expect("p8");
        let b2 = cas.put(&r2[..]).expect("put 2").root;
        let rec2 = LedgerRecord {
            cell: CELL_EVID,
            epoch: 1,
            seq: 2,
            prev: h1.digest(),
            body: b2,
            cites: Vec::new(),
            kind: RecordKind::Custom(1),
            author: None,
            recorded: TimeBounds::new(
                ForestTime::from_micros(1_767_221_000_000_000),
                ForestTime::from_micros(1_767_221_000_000_000),
                TimeEvidence {
                    source: TimeSource::Mirror,
                    receipt: None,
                },
            )
            .expect("tb2"),
        };
        journal
            .append(h1.expected(), &empty_anchor, &[rec2], |_| Ok(()))
            .expect("append 2");
        let anchor_at_2 = journal.anchor().expect("anchor 2");

        let reg = ClaimCeilingRegistry::from_toml_bytes(sample_toml()).expect("parse");
        let key = CeilingKey {
            slug: "policy-beats-slate".to_owned(),
            scope: "fs1-analog".to_owned(),
            receipt_task: None,
        };

        let recs1 = load_anchored_gate_records(&dir, world.clone(), &anchor_at_1).expect("load 1");
        let g1 = GCeil1::new(Milestone::M2, &reg, recs1);
        assert_eq!(g1.check_item(&key, "envelope.data.0").unwrap_err().code(), REF_492);

        let recs2 = load_anchored_gate_records(&dir, world, &anchor_at_2).expect("load 2");
        let g2 = GCeil1::new(Milestone::M2, &reg, recs2);
        assert!(g2.check_item(&key, "envelope.data.0").is_ok());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn unimported_pass_ignored() {
        let dir = temp_dir("unimported_pass");
        let world = WorldKind::Sim {
            world: WorldId(Digest32([0x52; 32])),
            truth: TruthCommitment::new(
                FamilyDigest(Digest32([0x10; 32])),
                Digest32([0x20; 32]),
                Vec::new(),
                HostId("sealer-test".to_owned()),
            )
            .expect("truth"),
        };
        // Write a Pass record to a plain file on disk, NOT imported into CELL-EVID!
        let r = canonical::to_bytes(&gmr("GATE-GYM-FAM-01", "FS-1", Milestone::M2, Verdict::Pass))
            .expect("p8");
        fs::write(dir.join("unimported_pass.json"), &r).expect("write");

        let empty_anchor = Anchor::new(Vec::new()).expect("empty anchor");
        let recs = load_anchored_gate_records(&dir, world, &empty_anchor).expect("load");
        assert!(recs.is_empty());
        let reg = ClaimCeilingRegistry::from_toml_bytes(sample_toml()).expect("parse");
        let g = GCeil1::new(Milestone::M2, &reg, recs);
        let key = CeilingKey {
            slug: "policy-beats-slate".to_owned(),
            scope: "fs1-analog".to_owned(),
            receipt_task: None,
        };
        assert_eq!(g.check_item(&key, "envelope.data.0").unwrap_err().code(), REF_492);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn earlier_milestone_pass_counts() {
        let reg = ClaimCeilingRegistry::from_toml_bytes(sample_toml()).expect("parse");
        let key = CeilingKey {
            slug: "policy-beats-slate".to_owned(),
            scope: "fs1-analog".to_owned(),
            receipt_task: None,
        };
        // M1 Pass counts at M2
        let g_m1 = GCeil1::new(
            Milestone::M2,
            &reg,
            vec![gmr("GATE-GYM-FAM-01", "FS-1", Milestone::M1, Verdict::Pass)],
        );
        assert!(g_m1.check_item(&key, "envelope.data.0").is_ok());
        // M3 Pass does NOT count at M2
        let g_m3 = GCeil1::new(
            Milestone::M2,
            &reg,
            vec![gmr("GATE-GYM-FAM-01", "FS-1", Milestone::M3, Verdict::Pass)],
        );
        assert_eq!(g_m3.check_item(&key, "envelope.data.0").unwrap_err().code(), REF_492);
    }

    #[test]
    fn active_is_allowlist_active() {
        let reg = ClaimCeilingRegistry::from_toml_bytes(sample_toml()).expect("parse");
        let g = GCeil1::for_build(&reg, vec![]);
        assert_eq!(g.active_milestone, build_active_milestone());
        let (_, fold) = g.evaluate_for_fold(&[], None, None);
        assert_eq!(fold.active_ceiling, g.active_ceiling_id());
    }

    #[test]
    fn unkeyed_item_not_checked() {
        let reg = ClaimCeilingRegistry::from_toml_bytes(sample_toml()).expect("parse");
        let g = GCeil1::new(Milestone::M0, &reg, vec![]);
        let (res, fold) = g.evaluate_for_fold(&[None, None], None, None);
        assert!(res.is_ok());
        assert_eq!(fold.ceiling_allows, Some(true));
    }

    #[test]
    fn wording_ceiling_same_key() {
        let reg = ClaimCeilingRegistry::from_toml_bytes(sample_toml()).expect("parse");
        let g = GCeil1::new(Milestone::M1, &reg, vec![]);
        let wording_key = CeilingKey {
            slug: "authority-mandate-in-real".to_owned(),
            scope: "all".to_owned(),
            receipt_task: None,
        };
        assert_eq!(
            g.check_item(&wording_key, "envelope.wording.0").unwrap_err().code(),
            REF_492
        );
    }

    #[test]
    fn no_t_layer_dependency() {
        let cargo_toml = include_str!("../Cargo.toml");
        assert!(!cargo_toml.contains("fforest-verify"));
    }

    #[test]
    fn non_pass_verdicts_ignored() {
        let reg = ClaimCeilingRegistry::from_toml_bytes(sample_toml()).expect("parse");
        let key = CeilingKey {
            slug: "policy-beats-slate".to_owned(),
            scope: "fs1-analog".to_owned(),
            receipt_task: None,
        };
        for v in [
            Verdict::Fail,
            Verdict::Indeterminate,
            Verdict::Pending,
            Verdict::NotApplicable,
        ] {
            let g = GCeil1::new(
                Milestone::M2,
                &reg,
                vec![gmr("GATE-GYM-FAM-01", "FS-1", Milestone::M2, v)],
            );
            assert_eq!(g.check_item(&key, "envelope.data.0").unwrap_err().code(), REF_492);
        }
    }

    #[test]
    fn nipf_as_robust_headroom_refuses_even_after_value_pass() {
        let reg = ClaimCeilingRegistry::from_toml_bytes(sample_toml()).expect("parse");
        let g = GCeil1::new(
            Milestone::M2,
            &reg,
            vec![gmr("GATE-VALUE-01", "FS-1", Milestone::M2, Verdict::Pass)],
        );
        // Normal receipt task passes:
        let ok_key = CeilingKey {
            slug: ROBUST_HEADROOM_SLUG.to_owned(),
            scope: "FS-1".to_owned(),
            receipt_task: Some("fs1-value-robust".to_owned()),
        };
        assert!(g.check_item(&ok_key, "envelope.data.0").is_ok());

        // fs1-value-nipf ALWAYS refuses 492 even with GATE-VALUE-01 Pass!
        let nipf_key = CeilingKey {
            slug: ROBUST_HEADROOM_SLUG.to_owned(),
            scope: "FS-1".to_owned(),
            receipt_task: Some(NIPF_RECEIPT_TASK.to_owned()),
        };
        let err = g.check_item(&nipf_key, "envelope.data.0").unwrap_err();
        assert_eq!(err.code(), REF_492);
        assert_eq!(err.exit(), ExitCode(3));
    }

    #[test]
    fn separate_from_noclaim() {
        let reg = ClaimCeilingRegistry::from_toml_bytes(sample_toml()).expect("parse");
        let g = GCeil1::new(Milestone::M1, &reg, vec![]);
        let allowlist = NoClaimAllowlist {
            phrases: vec![],
            templates: vec![],
        };

        // Within ceiling + "certified" -> 491, NOT 492.
        let within_key = CeilingKey {
            slug: "policy-beats-slate".to_owned(),
            scope: "wedge".to_owned(),
            receipt_task: None,
        };
        assert!(g.check_item(&within_key, "envelope.data.0").is_ok());
        let bad_wording = SystemText {
            segments: vec![TextSegment::SystemText("This stand is certified.")],
        };
        assert_eq!(lint_text(&bad_wording, &allowlist).unwrap_err().code(), REF_491);

        // Above ceiling + clean wording -> 492, NOT 491.
        let above_key = CeilingKey {
            slug: "authority-mandate-in-real".to_owned(),
            scope: "all".to_owned(),
            receipt_task: None,
        };
        assert_eq!(g.check_item(&above_key, "envelope.data.0").unwrap_err().code(), REF_492);
        let clean_wording = SystemText {
            segments: vec![TextSegment::SystemText("Clean neutral summary.")],
        };
        assert!(lint_text(&clean_wording, &allowlist).is_ok());
    }

    #[test]
    fn feeds_ceiling_allows() {
        let reg = ClaimCeilingRegistry::from_toml_bytes(sample_toml()).expect("parse");
        let g = GCeil1::new(Milestone::M1, &reg, vec![]);
        let world = WorldKind::Sim {
            world: WorldId(Digest32([0x53; 32])),
            truth: TruthCommitment::new(
                FamilyDigest(Digest32([0x10; 32])),
                Digest32([0x20; 32]),
                Vec::new(),
                HostId("sealer-test".to_owned()),
            )
            .expect("truth"),
        };

        let ok_key = CeilingKey {
            slug: "policy-beats-slate".to_owned(),
            scope: "wedge".to_owned(),
            receipt_task: None,
        };
        let (res_ok, fi_ok) = g.evaluate_for_fold(&[Some(ok_key)], None, Some(SealerState::Separated));
        assert!(res_ok.is_ok());
        assert_eq!(fi_ok.ceiling_allows, Some(true));
        let ef_ok = summarize(&[], &world, &fi_ok);
        assert!(!ef_ok.non_decision_reasons.contains(&NonDecisionReason::AboveCeiling));

        let bad_key = CeilingKey {
            slug: "authority-mandate-in-real".to_owned(),
            scope: "all".to_owned(),
            receipt_task: None,
        };
        let (res_bad, fi_bad) = g.evaluate_for_fold(&[Some(bad_key)], None, Some(SealerState::Separated));
        assert_eq!(res_bad.unwrap_err().code(), REF_492);
        assert_eq!(fi_bad.ceiling_allows, Some(false));
        let ef_bad = summarize(&[], &world, &fi_bad);
        assert!(ef_bad.non_decision_reasons.contains(&NonDecisionReason::AboveCeiling));
    }

    // --- Property and metamorphic tests ---

    #[test]
    fn prop_missing_row_always_denies_492() {
        let reg = ClaimCeilingRegistry::from_toml_bytes(sample_toml()).expect("parse");
        let g = GCeil1::new(Milestone::M2, &reg, vec![]);
        for i in 0..50 {
            let key = CeilingKey {
                slug: format!("nonexistent-claim-{i}"),
                scope: format!("scope-{i}"),
                receipt_task: None,
            };
            assert_eq!(g.check_item(&key, "envelope.data.0").unwrap_err().code(), REF_492);
        }
    }

    #[test]
    fn prop_exact_match_mutation_always_492() {
        let reg = ClaimCeilingRegistry::from_toml_bytes(sample_toml()).expect("parse");
        let g = GCeil1::new(Milestone::M1, &reg, vec![]);
        let base_slug = "policy-beats-slate";
        let base_scope = "wedge";
        assert!(
            g.check_item(
                &CeilingKey {
                    slug: base_slug.to_owned(),
                    scope: base_scope.to_owned(),
                    receipt_task: None,
                },
                "envelope.data.0"
            )
            .is_ok()
        );
        for i in 0..base_scope.len() {
            let mut mutated = base_scope.as_bytes().to_vec();
            mutated[i] = if mutated[i] == b'x' { b'y' } else { b'x' };
            let key = CeilingKey {
                slug: base_slug.to_owned(),
                scope: String::from_utf8(mutated).expect("utf8"),
                receipt_task: None,
            };
            assert_eq!(g.check_item(&key, "envelope.data.0").unwrap_err().code(), REF_492);
        }
        for i in 0..base_slug.len() {
            let mut mutated = base_slug.as_bytes().to_vec();
            mutated[i] = if mutated[i] == b'z' { b'q' } else { b'z' };
            let key = CeilingKey {
                slug: String::from_utf8(mutated).expect("utf8"),
                scope: base_scope.to_owned(),
                receipt_task: None,
            };
            assert_eq!(g.check_item(&key, "envelope.data.0").unwrap_err().code(), REF_492);
        }
    }

    #[test]
    fn prop_pass_monotonicity() {
        let reg = ClaimCeilingRegistry::from_toml_bytes(sample_toml()).expect("parse");
        let key = CeilingKey {
            slug: "policy-beats-slate".to_owned(),
            scope: "fs1-analog".to_owned(),
            receipt_task: None,
        };
        let req_pass = gmr("GATE-GYM-FAM-01", "FS-1", Milestone::M2, Verdict::Pass);
        let extra_pass = gmr("GATE-VALUE-01", "FS-1", Milestone::M2, Verdict::Pass);

        let g_with_req = GCeil1::new(Milestone::M2, &reg, vec![req_pass.clone()]);
        assert!(g_with_req.check_item(&key, "envelope.data.0").is_ok());

        // Adding another Pass never turns passing into 492.
        let g_with_both = GCeil1::new(Milestone::M2, &reg, vec![req_pass, extra_pass.clone()]);
        assert!(g_with_both.check_item(&key, "envelope.data.0").is_ok());

        // Removing the required Pass turns passing into 492.
        let g_without_req = GCeil1::new(Milestone::M2, &reg, vec![extra_pass]);
        assert_eq!(g_without_req.check_item(&key, "envelope.data.0").unwrap_err().code(), REF_492);
    }

    #[test]
    fn prop_regeneration_idempotence() {
        let reg1 = ClaimCeilingRegistry::from_toml_bytes(sample_toml()).expect("parse 1");
        let bytes1 = reg1.to_toml_bytes();
        let reg2 = ClaimCeilingRegistry::from_toml_bytes(&bytes1).expect("parse 2");
        let bytes2 = reg2.to_toml_bytes();
        assert_eq!(bytes1, bytes2);
    }
}
