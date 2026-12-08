//! §33.10 M2 `KILL-DATA-03` structured transitive revocation drill (`BD-118`,
//! `B3D-WP-03-57 (7)`, `B3D-WP-03-78`).
//!
//! Runs strictly on a digest-identical replica (`drill/kd03-m2/<replica_digest>/`) of the M2
//! source and served-export graph, leaving live `mirror/tombstones.ndjson`, `exchange/`, and
//! served copies untouched. Reuses `BD-112`'s exact reverse closure, `FMT-DATATOMB-1` journal,
//! `WithdrawCommand::Source` (`data exchange withdraw --source <id> --cause <cause> --evidence <file>`),
//! `FFOREST-REF-275` enforcement, restricted-receipt retention check, `BD-095` residual scan, and
//! `ConfirmedHarmful` `KillAssessment` builder — zero re-implementation of the closure walk.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use fforest_core::canonical::{self, Canonical, Value, obj};
use fforest_core::cas;
use fforest_core::data_contract::{TombstoneCause, TombstoneLine, TombstoneTarget};
use fforest_core::evidence_outcome::EvidenceOutcome;
use fforest_core::ids::{Digest32, Sha256};
use fforest_core::refusal::{REF_218, REF_275, REF_553, Refusal};
use fforest_core::sha256::sha256;
use fforest_core::time::ForestTime;

use crate::confidentiality::{Dictionary, scan};

use super::{
    EXCHANGE_DIR, EntryKey, KillAssessmentArtifact, LocalExchangeDriver, PromotedArtifact,
    RecordingWithdrawDriver, RevocationTrigger, TOMBSTONES_REL, WithdrawCommand,
    WithdrawDriver, build_kd03_assessment, check_input_closure_not_revoked,
    compute_reverse_closure_with_seeds, evaluate_guard_with, read_evidence_sha256, ref_at,
    verify_tombstone_journal,
};

/// M2 `KILL-DATA-03` planted drill scenario (`BD-118` §3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum M2DrillCase {
    Linkage,
    Terms,
}

impl M2DrillCase {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Linkage => "linkage",
            Self::Terms => "terms",
        }
    }

    pub const fn cause(self) -> TombstoneCause {
        match self {
            Self::Linkage => TombstoneCause::ProtectedLinkage,
            Self::Terms => TombstoneCause::ExcludedTerms,
        }
    }
}

/// Recursive deterministic tree digest + sorted `(relpath, sha256)` inventory for comparing a
/// live graph root against its replica (`B3D-WP-03-57 (7)`).
pub fn collect_tree_digests(root: &Path) -> Result<Vec<(String, Sha256)>, Refusal> {
    let mut out = Vec::new();
    if !root.exists() {
        return Ok(out);
    }
    collect_tree_digests_inner(root, root, &mut out)?;
    out.sort_by(|a, b| a.0.as_bytes().cmp(b.0.as_bytes()));
    Ok(out)
}

fn collect_tree_digests_inner(
    base: &Path,
    dir: &Path,
    out: &mut Vec<(String, Sha256)>,
) -> Result<(), Refusal> {
    let entries = fs::read_dir(dir).map_err(|_| ref_at(REF_553, "ingest.revoke.m2.read_dir"))?;
    let mut paths: Vec<PathBuf> = Vec::new();
    for entry in entries {
        let e = entry.map_err(|_| ref_at(REF_553, "ingest.revoke.m2.dir_entry"))?;
        paths.push(e.path());
    }
    paths.sort();
    for p in paths {
        if p.is_dir() {
            collect_tree_digests_inner(base, &p, out)?;
        } else if p.is_file() {
            let rel = p
                .strip_prefix(base)
                .map_err(|_| ref_at(REF_218, "ingest.revoke.m2.strip_prefix"))?
                .to_string_lossy()
                .replace('\\', "/");
            let bytes = fs::read(&p).map_err(|_| ref_at(REF_553, "ingest.revoke.m2.read_file"))?;
            out.push((rel, sha256(&bytes)));
        }
    }
    Ok(())
}

/// Deterministic `FMT-CAS-1`-style SHA-256 over a sorted `(relpath, sha256)` tree inventory.
pub fn tree_inventory_digest(items: &[(String, Sha256)]) -> Digest32 {
    let arr = Value::Array(
        items
            .iter()
            .map(|(p, h)| Value::Array(vec![Value::str(p), h.to_value()]))
            .collect(),
    );
    let bytes = canonical::encode(&arr).expect("valid tree inventory P-8");
    Digest32::derive("FMT-DATATOMB-1/tree", &bytes)
}

/// Copy `live_root` to `replica_root` recursively and assert byte-for-byte digest identity.
pub fn replicate_graph_verified(
    live_root: &Path,
    replica_root: &Path,
) -> Result<(Vec<(String, Sha256)>, Digest32), Refusal> {
    if replica_root.exists() {
        return Err(ref_at(REF_218, "ingest.revoke.m2.replica_already_exists"));
    }
    copy_dir_recursive(live_root, replica_root)?;
    let live_inv = collect_tree_digests(live_root)?;
    let rep_inv = collect_tree_digests(replica_root)?;
    if live_inv != rep_inv {
        return Err(ref_at(REF_218, "ingest.revoke.m2.replica_digest_mismatch"));
    }
    let dig = tree_inventory_digest(&rep_inv);
    Ok((rep_inv, dig))
}

fn copy_dir_recursive(src: &Path, dst: &Path) -> Result<(), Refusal> {
    fs::create_dir_all(dst).map_err(|_| ref_at(REF_553, "ingest.revoke.m2.copy_mkdir"))?;
    let entries = fs::read_dir(src).map_err(|_| ref_at(REF_553, "ingest.revoke.m2.copy_readdir"))?;
    for entry in entries {
        let e = entry.map_err(|_| ref_at(REF_553, "ingest.revoke.m2.copy_entry"))?;
        let p = e.path();
        let target = dst.join(e.file_name());
        if p.is_dir() {
            copy_dir_recursive(&p, &target)?;
        } else if p.is_file() {
            let bytes = fs::read(&p).map_err(|_| ref_at(REF_553, "ingest.revoke.m2.copy_read"))?;
            fs::write(&target, bytes).map_err(|_| ref_at(REF_553, "ingest.revoke.m2.copy_write"))?;
        }
    }
    Ok(())
}

/// Rebuilt replacement artifact produced from eligible (non-revoked) inputs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RebuiltArtifact {
    pub original: EntryKey,
    pub rebuilt_digest: Option<Digest32>,
    pub eligible_sources: BTreeSet<String>,
    pub reason: Option<String>,
}

/// Deterministic public-lane rebuild specification for one closure member.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RebuildSpec {
    pub eligible_sources: BTreeSet<String>,
    pub clean_payload: Option<Vec<u8>>,
    pub unrebuildable_reason: Option<String>,
}

/// Structured input to [`run_m2_revocation_drill`].
pub struct M2DrillRequest<'a> {
    pub case: M2DrillCase,
    pub live_root: &'a Path,
    pub replica_root: &'a Path,
    pub source_id: String,
    pub seed_digests: Vec<Digest32>,
    pub evidence_path: PathBuf,
    pub artifacts: &'a [PromotedArtifact],
    pub restricted_receipt_relpaths: Vec<String>,
    pub rebuild_specs: &'a BTreeMap<EntryKey, RebuildSpec>,
    pub public_cache_texts: &'a [String],
    pub dictionary: &'a Dictionary,
    pub actual_euid: Option<u32>,
    pub mirror_uid: u32,
    pub now: ForestTime,
}

/// Structured M2 `KILL-DATA-03` drill report (P-8 serializable).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct M2DrillReport {
    pub case: M2DrillCase,
    pub source_id: String,
    pub cause: TombstoneCause,
    pub evidence_sha256: Sha256,
    pub live_inventory: Vec<(String, Sha256)>,
    pub replica_inventory_before: Vec<(String, Sha256)>,
    pub replica_digest: Digest32,
    pub closure: Vec<EntryKey>,
    pub appended_tombstones: Vec<TombstoneLine>,
    pub all_tombstones: Vec<TombstoneLine>,
    pub withdrawn_paths: Vec<String>,
    pub invoked_argvs: Vec<Vec<String>>,
    pub blocked_source_code: u16,
    pub restricted_receipts_retained: bool,
    pub rebuilt: Vec<RebuiltArtifact>,
    pub public_protected_hits: usize,
    pub assessment: KillAssessmentArtifact,
}

impl M2DrillReport {
    /// Canonical P-8 JSON bytes for `docs/delivery/kills/KILL-DATA-03/drill-<digest>.json`.
    pub fn to_p8(&self) -> Vec<u8> {
        let inv_val = |items: &[(String, Sha256)]| {
            Value::Array(
                items
                    .iter()
                    .map(|(p, h)| Value::Array(vec![Value::str(p), h.to_value()]))
                    .collect(),
            )
        };
        let closure_val = Value::Array(
            self.closure
                .iter()
                .map(|(f, d)| obj([("digest", d.to_value()), ("format_id", f.to_value())]))
                .collect(),
        );
        let rebuilt_val = Value::Array(
            self.rebuilt
                .iter()
                .map(|r| {
                    obj([
                        (
                            "eligible_sources",
                            r.eligible_sources
                                .iter()
                                .cloned()
                                .collect::<Vec<_>>()
                                .to_value(),
                        ),
                        ("original_digest", r.original.1.to_value()),
                        ("original_format_id", r.original.0.to_value()),
                        ("reason", r.reason.to_value()),
                        ("rebuilt_digest", r.rebuilt_digest.to_value()),
                    ])
                })
                .collect(),
        );
        let v = obj([
            ("assessment_digest", self.assessment.assessment_digest.to_value()),
            ("blocked_source_code", u64::from(self.blocked_source_code).to_value()),
            ("case", Value::str(self.case.as_str())),
            ("cause", self.cause.to_value()),
            ("closure", closure_val),
            ("drill", Value::Bool(true)),
            ("evidence_sha256", self.evidence_sha256.to_value()),
            ("live_inventory", inv_val(&self.live_inventory)),
            ("outcome", Value::str("ConfirmedHarmful")),
            ("public_protected_hits", (self.public_protected_hits as u64).to_value()),
            ("rebuilt", rebuilt_val),
            ("replica_digest", self.replica_digest.to_value()),
            ("replica_inventory_before", inv_val(&self.replica_inventory_before)),
            (
                "restricted_receipts_retained",
                self.restricted_receipts_retained.to_value(),
            ),
            ("source_id", self.source_id.to_value()),
            ("withdrawn_paths", self.withdrawn_paths.to_value()),
        ]);
        canonical::encode(&v).expect("valid M2DrillReport P-8")
    }
}

/// Deterministic `FMT-CAS-1` root of raw payload bytes (no writes required).
pub fn cas_root_of(payload: &[u8]) -> Result<Digest32, Refusal> {
    let mut b = cas::Builder::new();
    for chunk in payload.chunks(cas::CHUNK_SIZE) {
        b.push_leaf(chunk)
            .map_err(|_| ref_at(REF_218, "ingest.revoke.m2.cas_write"))?;
    }
    let plan = b
        .finish()
        .map_err(|_| ref_at(REF_218, "ingest.revoke.m2.cas_finish"))?;
    Ok(plan.object.root)
}

/// Run the 10-step `BD-118` M2 `KILL-DATA-03` revocation drill on an already-created replica,
/// first asserting the replica's sorted node-digest list equals `live_root`'s (`B3D-WP-03-57 (7)`).
pub fn run_m2_revocation_drill(req: &M2DrillRequest<'_>) -> Result<M2DrillReport, Refusal> {
    // Guard: replica must NEVER point to live_root.
    if req.live_root == req.replica_root {
        return Err(ref_at(REF_218, "ingest.revoke.m2.replica_equals_live"));
    }

    // Step 0: compare sorted file-digest inventory of live graph vs replica before planting/acting.
    let live_inv = collect_tree_digests(req.live_root)?;
    let rep_inv = collect_tree_digests(req.replica_root)?;
    if live_inv != rep_inv {
        return Err(ref_at(REF_218, "ingest.revoke.m2.replica_digest_mismatch"));
    }
    let replica_digest = tree_inventory_digest(&rep_inv);

    // Step 1–5: compute closure and execute BD-117's source-form withdraw via BD-112 driver
    // (enforces mirror effective UID -> 330 pre-I/O, leaving replica unchanged on failure).
    let cmd = WithdrawCommand::Source {
        source_id: req.source_id.clone(),
        seed_digests: req.seed_digests.clone(),
        cause: req.case.cause(),
        evidence_path: req.evidence_path.clone(),
    };
    let expected_evidence_sha = read_evidence_sha256(&req.evidence_path)?;
    let expected_closure =
        compute_reverse_closure_with_seeds(&req.source_id, &req.seed_digests, req.artifacts);

    let mut drv = RecordingWithdrawDriver::new(LocalExchangeDriver);
    let withdraw = drv.execute(
        req.replica_root,
        &cmd,
        req.artifacts,
        req.actual_euid,
        req.mirror_uid,
        req.now,
    )?;
    if withdraw.evidence_sha256 != expected_evidence_sha || withdraw.closure != expected_closure {
        return Err(ref_at(REF_218, "ingest.revoke.m2.withdraw_invariant"));
    }

    // Verify FMT-DATATOMB-1 journal prev chain.
    let journal_bytes = fs::read(req.replica_root.join(TOMBSTONES_REL))
        .map_err(|_| ref_at(REF_218, "ingest.revoke.m2.missing_journal"))?;
    let all_tombstones = verify_tombstone_journal(&journal_bytes)?;

    // Step 2 check: reading the revoked source refuses 275 (exit 7, retryable=false).
    let blocked_refusal = check_input_closure_not_revoked(
        req.replica_root,
        &[req.source_id.as_str()],
        &req.seed_digests,
    )
    .err()
    .ok_or_else(|| ref_at(REF_218, "ingest.revoke.m2.source_not_blocked"))?;
    if blocked_refusal.code() != REF_275
        || blocked_refusal.exit().0 != 7
        || blocked_refusal.retryable()
    {
        return Err(ref_at(REF_218, "ingest.revoke.m2.wrong_block_refusal"));
    }

    // Step 6: restricted receipts retained under custody/ / mirror/receipts/ (absent from exchange/).
    let mut restricted_ok = true;
    for rel in &req.restricted_receipt_relpaths {
        if !req.replica_root.join(rel).is_file() {
            restricted_ok = false;
        }
        let in_exchange = req.replica_root.join(EXCHANGE_DIR).join(rel);
        if in_exchange.exists() {
            restricted_ok = false;
        }
    }

    // Step 7: rebuild eligible closure members without the revoked source.
    let mut rebuilt = Vec::with_capacity(expected_closure.len());
    let mut public_texts_to_scan: Vec<String> = Vec::new();
    for key in &expected_closure {
        if let Some(spec) = req.rebuild_specs.get(key) {
            if spec.eligible_sources.contains(&req.source_id) {
                return Err(ref_at(REF_218, "ingest.revoke.m2.rebuild_contains_revoked"));
            }
            if let Some(payload) = &spec.clean_payload {
                let new_dig = cas_root_of(payload)?;
                if new_dig == key.1 {
                    return Err(ref_at(REF_218, "ingest.revoke.m2.rebuild_digest_unchanged"));
                }
                if let Ok(text) = std::str::from_utf8(payload) {
                    public_texts_to_scan.push(text.to_owned());
                }
                rebuilt.push(RebuiltArtifact {
                    original: key.clone(),
                    rebuilt_digest: Some(new_dig),
                    eligible_sources: spec.eligible_sources.clone(),
                    reason: None,
                });
            } else {
                rebuilt.push(RebuiltArtifact {
                    original: key.clone(),
                    rebuilt_digest: None,
                    eligible_sources: spec.eligible_sources.clone(),
                    reason: spec.unrebuildable_reason.clone(),
                });
            }
        } else {
            rebuilt.push(RebuiltArtifact {
                original: key.clone(),
                rebuilt_digest: None,
                eligible_sources: BTreeSet::new(),
                reason: Some("no_eligible_replacement".to_owned()),
            });
        }
    }

    // Step 8: scan public outputs, caches, and refusal metadata via BD-095 (INV-DATA-2).
    for c in req.public_cache_texts {
        public_texts_to_scan.push(c.clone());
    }
    public_texts_to_scan.push(blocked_refusal.what().to_owned());
    public_texts_to_scan.push(blocked_refusal.where_().as_str().to_owned());
    public_texts_to_scan.push(blocked_refusal.fix_hint().to_owned());
    let scan_res = scan(
        (0u64..).zip(public_texts_to_scan.iter().map(String::as_str)),
        req.dictionary,
    );
    let public_protected_hits =
        usize::try_from(scan_res.total_hits().saturating_add(scan_res.uncertain_hits))
            .unwrap_or(usize::MAX);

    // Step 10: drill-marked KillAssessment (ConfirmedHarmful, synthetic=true).
    let assessment = build_kd03_assessment(
        req.case.cause(),
        &TombstoneTarget::Source(req.source_id.clone()),
        &expected_closure,
        expected_evidence_sha,
        true,
    )?;
    if assessment.assessment.outcome != EvidenceOutcome::ConfirmedHarmful {
        return Err(ref_at(REF_218, "ingest.revoke.m2.wrong_outcome"));
    }

    let mut withdrawn_paths = withdraw.moved;
    withdrawn_paths.sort();

    Ok(M2DrillReport {
        case: req.case,
        source_id: req.source_id.clone(),
        cause: req.case.cause(),
        evidence_sha256: expected_evidence_sha,
        live_inventory: live_inv,
        replica_inventory_before: rep_inv,
        replica_digest,
        closure: expected_closure,
        appended_tombstones: withdraw.appended,
        all_tombstones,
        withdrawn_paths,
        invoked_argvs: drv.argvs(),
        blocked_source_code: blocked_refusal.code().0,
        restricted_receipts_retained: restricted_ok,
        rebuilt,
        public_protected_hits,
        assessment,
    })
}

/// Inputs to [`matches_continuous_guard_terms`].
pub struct GuardCompareRequest<'a> {
    pub guard_replica_root: &'a Path,
    pub source_id: &'a str,
    pub seed_digests: &'a [Digest32],
    pub terms_record_path: &'a Path,
    pub artifacts: &'a [PromotedArtifact],
    pub mirror_uid: u32,
    pub now: ForestTime,
}

/// Compare an `ExcludedTerms` drill result against `BD-112`'s continuous guard run on a fresh
/// replica (`B3D-WP-03-57`).
pub fn matches_continuous_guard_terms(
    drill: &M2DrillReport,
    req: &GuardCompareRequest<'_>,
) -> Result<bool, Refusal> {
    let mut drv = LocalExchangeDriver;
    let trigger = RevocationTrigger::ExcludedTerms {
        source_id: req.source_id.to_owned(),
        seed_digests: req.seed_digests.to_vec(),
        terms_record_path: req.terms_record_path.to_path_buf(),
    };
    let g_rep = evaluate_guard_with(
        &mut drv,
        req.guard_replica_root,
        &trigger,
        req.artifacts,
        Some(req.mirror_uid),
        req.mirror_uid,
        req.now,
        true,
    )?;
    let Some(gw) = g_rep.withdraw else {
        return Ok(false);
    };
    let Some(ga) = g_rep.assessment else {
        return Ok(false);
    };
    let mut g_moved = gw.moved;
    g_moved.sort();
    Ok(gw.closure == drill.closure
        && gw.appended == drill.appended_tombstones
        && g_moved == drill.withdrawn_paths
        && ga.assessment_digest == drill.assessment.assessment_digest)
}

#[cfg(test)]
pub(crate) mod test_impl {
    use std::sync::atomic::{AtomicU64, Ordering};

    use fforest_core::refusal::REF_330;
    use fforest_core::time::CivilDate;

    use crate::confidentiality::{DictClass, parse_dictionary};

    use super::super::{WITHDRAWN_DIR, open_promoted_checked};
    use super::*;

    static TMP_SEQ: AtomicU64 = AtomicU64::new(0);
    const MIRROR_UID: u32 = 9001;
    const AGENT_UID: u32 = 1000;

    fn fresh_dir(tag: &str) -> PathBuf {
        let n = TMP_SEQ.fetch_add(1, Ordering::Relaxed);
        let d = std::env::temp_dir().join(format!("fforest-kd03-m2-{tag}-{}-{n}", std::process::id()));
        fs::create_dir_all(&d).unwrap();
        d
    }

    fn fixed_time(sec: u64) -> ForestTime {
        ForestTime::from_civil(CivilDate::new(2027, 6, 1).unwrap(), sec * 1_000_000).unwrap()
    }

    fn dict() -> Dictionary {
        let toml = r#"
[[entry]]
text = "ACME_MILL_SECRET"
class = "entity"
"#;
        let _ = DictClass::Entity;
        parse_dictionary("m2_test.toml", toml.as_bytes()).unwrap()
    }

    struct M2Fixture {
        base: PathBuf,
        live_root: PathBuf,
        replica_root: PathBuf,
        terms_path: PathBuf,
        linkage_path: PathBuf,
        seed_digest: Digest32,
        artifacts: Vec<PromotedArtifact>,
        unrelated_key: EntryKey,
        corpus_key: EntryKey,
        landbase_key: EntryKey,
        export_key: EntryKey,
        cache_key: EntryKey,
        rebuild_specs: BTreeMap<EntryKey, RebuildSpec>,
        receipt_relpaths: Vec<String>,
    }

    impl Drop for M2Fixture {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.base);
        }
    }

    fn write_promoted_entry(root: &Path, fmt: &str, payload: &[u8]) -> EntryKey {
        let dig = cas_root_of(payload).unwrap();
        let dir = root.join(EXCHANGE_DIR).join(fmt).join(dig.to_string());
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("payload.json"), payload).unwrap();
        fs::write(dir.join("promote_receipt.json"), b"{\"receipt\":\"ok\"}").unwrap();
        (fmt.to_owned(), dig)
    }

    fn setup_m2(tag: &str) -> M2Fixture {
        let base = fresh_dir(tag);
        let live_root = base.join("live");
        fs::create_dir_all(live_root.join("mirror/receipts")).unwrap();
        fs::create_dir_all(live_root.join("custody/tx.ttpt")).unwrap();

        let seed_bytes = b"raw-ttpt-issue-2026q1";
        let seed_digest = cas_root_of(seed_bytes).unwrap();
        let terms_bytes = b"TTPT 2026 terms changed to exclude forecasting";
        let terms_sha = sha256(terms_bytes);

        fs::write(live_root.join("mirror/receipts/tx.ttpt.json"), b"{\"ok\":true}").unwrap();
        fs::write(live_root.join("custody/tx.ttpt/raw.bin"), seed_bytes).unwrap();

        // Plant a pre-existing unrelated tombstone line so we can verify append-only prefix.
        let mut init_drv = LocalExchangeDriver;
        let pre_ev = base.join("pre_ev.md");
        fs::write(&pre_ev, b"prior unrelated notice").unwrap();
        let prior_art = write_promoted_entry(&live_root, "FMT-SNAP-1", b"{\"old\":\"snap\"}");
        let _ = init_drv
            .execute(
                &live_root,
                &WithdrawCommand::Entry {
                    format_id: prior_art.0,
                    digest: prior_art.1,
                    cause: TombstoneCause::ExcludedTerms,
                    evidence_path: pre_ev,
                },
                &[],
                Some(MIRROR_UID),
                MIRROR_UID,
                fixed_time(10),
            )
            .unwrap();

        // Depth-3 M2 graph: source(tx.ttpt) -> corpus -> landbase -> served export -> served cache.
        let corpus_key = write_promoted_entry(&live_root, "FMT-CORPUS-1", b"{\"corpus\":\"m2\"}");
        let landbase_key = write_promoted_entry(&live_root, "FMT-LB-1", b"{\"lb\":\"m2\"}");
        let export_key = write_promoted_entry(&live_root, "FMT-MILLU-1", b"{\"export\":\"m2\"}");
        let cache_key = write_promoted_entry(&live_root, "FMT-SNAP-1", b"{\"cache\":\"m2\"}");
        let unrelated_key =
            write_promoted_entry(&live_root, "FMT-CORPUS-1", b"{\"corpus\":\"unrelated\"}");

        let artifacts = vec![
            PromotedArtifact {
                format_id: corpus_key.0.clone(),
                digest: corpus_key.1,
                cas_inputs: vec![seed_digest],
                licence_sources: BTreeSet::from(["tx.ttpt".to_owned(), "usfs.fiadb".to_owned()]),
            },
            PromotedArtifact {
                format_id: landbase_key.0.clone(),
                digest: landbase_key.1,
                cas_inputs: vec![corpus_key.1],
                licence_sources: BTreeSet::from(["usfs.fiadb".to_owned()]),
            },
            PromotedArtifact {
                format_id: export_key.0.clone(),
                digest: export_key.1,
                cas_inputs: vec![landbase_key.1],
                licence_sources: BTreeSet::new(),
            },
            PromotedArtifact {
                format_id: cache_key.0.clone(),
                digest: cache_key.1,
                cas_inputs: vec![export_key.1],
                licence_sources: BTreeSet::new(),
            },
            PromotedArtifact {
                format_id: unrelated_key.0.clone(),
                digest: unrelated_key.1,
                cas_inputs: vec![Digest32([0x99; 32])],
                licence_sources: BTreeSet::from(["bls.wpu0811".to_owned()]),
            },
        ];

        // Synthetic terms record at canonical docs/delivery/data/terms/<source>/<sha>.md inside base.
        let terms_dir = base.join("docs/delivery/data/terms/tx.ttpt");
        fs::create_dir_all(&terms_dir).unwrap();
        let terms_path = terms_dir.join(format!("{terms_sha}.md"));
        fs::write(&terms_path, b"Synthetic M2 drill excluded-terms decision (drill=true).\n")
            .unwrap();
        let linkage_path = base.join("linkage_evidence.md");
        fs::write(&linkage_path, b"Synthetic M2 drill 252-class linkage evidence.\n").unwrap();

        let replica_root = base.join("drill/kd03-m2/replica");
        replicate_graph_verified(&live_root, &replica_root).unwrap();

        let mut rebuild_specs = BTreeMap::new();
        for (k, clean) in [
            (&corpus_key, Some(b"{\"corpus\":\"m2-rebuilt-clean\"}".to_vec())),
            (&landbase_key, Some(b"{\"lb\":\"m2-rebuilt-clean\"}".to_vec())),
            (&export_key, Some(b"{\"export\":\"m2-rebuilt-clean\"}".to_vec())),
            (&cache_key, None),
        ] {
            rebuild_specs.insert(
                k.clone(),
                RebuildSpec {
                    eligible_sources: BTreeSet::from(["usfs.fiadb".to_owned()]),
                    clean_payload: clean,
                    unrebuildable_reason: Some("dependent_source_removed".into()),
                },
            );
        }

        M2Fixture {
            base,
            live_root,
            replica_root,
            terms_path,
            linkage_path,
            seed_digest,
            artifacts,
            unrelated_key,
            corpus_key,
            landbase_key,
            export_key,
            cache_key,
            rebuild_specs,
            receipt_relpaths: vec![
                "mirror/receipts/tx.ttpt.json".into(),
                "custody/tx.ttpt/raw.bin".into(),
            ],
        }
    }

    fn run_case(fx: &M2Fixture, case: M2DrillCase, euid: Option<u32>) -> Result<M2DrillReport, Refusal> {
        let d = dict();
        let caches = vec!["public clean cache entry".to_owned()];
        let ev = match case {
            M2DrillCase::Terms => fx.terms_path.clone(),
            M2DrillCase::Linkage => fx.linkage_path.clone(),
        };
        run_m2_revocation_drill(&M2DrillRequest {
            case,
            live_root: &fx.live_root,
            replica_root: &fx.replica_root,
            source_id: "tx.ttpt".into(),
            seed_digests: vec![fx.seed_digest],
            evidence_path: ev,
            artifacts: &fx.artifacts,
            restricted_receipt_relpaths: fx.receipt_relpaths.clone(),
            rebuild_specs: &fx.rebuild_specs,
            public_cache_texts: &caches,
            dictionary: &d,
            actual_euid: euid,
            mirror_uid: MIRROR_UID,
            now: fixed_time(500),
        })
    }

    pub(crate) fn m2_closure_depth3() {
        let fx = setup_m2("depth3");
        let rep = run_case(&fx, M2DrillCase::Terms, Some(MIRROR_UID)).unwrap();
        let mut expected = vec![
            fx.corpus_key.clone(),
            fx.landbase_key.clone(),
            fx.export_key.clone(),
            fx.cache_key.clone(),
        ];
        expected.sort();
        assert_eq!(rep.closure, expected);
    }

    pub(crate) fn m2_unrelated_untouched() {
        let fx = setup_m2("unrelated");
        let rep = run_case(&fx, M2DrillCase::Linkage, Some(MIRROR_UID)).unwrap();
        assert!(!rep.closure.contains(&fx.unrelated_key));
        let opened = open_promoted_checked(
            &fx.replica_root,
            &fx.unrelated_key.0,
            fx.unrelated_key.1,
            "payload.json",
            &["bls.wpu0811"],
            &[],
        )
        .expect("unrelated entry remains readable");
        assert_eq!(opened, b"{\"corpus\":\"unrelated\"}");
    }

    pub(crate) fn m2_tombstones_append_only() {
        let fx = setup_m2("append-only");
        let prefix = fs::read(fx.replica_root.join(TOMBSTONES_REL)).unwrap();
        let rep = run_case(&fx, M2DrillCase::Terms, Some(MIRROR_UID)).unwrap();
        let after = fs::read(fx.replica_root.join(TOMBSTONES_REL)).unwrap();
        assert!(after.starts_with(&prefix));
        // 1 Source line + 4 closure Entry lines = 5 appended lines.
        assert_eq!(rep.appended_tombstones.len(), 5);
        assert_eq!(rep.all_tombstones.len(), 6);
    }

    pub(crate) fn m2_withdrawn_not_readable() {
        let fx = setup_m2("withdrawn-unreadable");
        let rep = run_case(&fx, M2DrillCase::Terms, Some(MIRROR_UID)).unwrap();
        for (fmt, dig) in &rep.closure {
            let err = open_promoted_checked(
                &fx.replica_root,
                fmt,
                *dig,
                "payload.json",
                &[],
                &[],
            )
            .unwrap_err();
            assert_eq!(err.code(), REF_275);
        }
    }

    pub(crate) fn m2_receipts_retained_restricted() {
        let fx = setup_m2("receipts");
        let rep = run_case(&fx, M2DrillCase::Terms, Some(MIRROR_UID)).unwrap();
        assert!(rep.restricted_receipts_retained);
        assert!(fx.replica_root.join("mirror/receipts/tx.ttpt.json").is_file());
        assert!(fx.replica_root.join("custody/tx.ttpt/raw.bin").is_file());
    }

    pub(crate) fn m2_rebuild_without_source() {
        let fx = setup_m2("rebuild");
        let rep = run_case(&fx, M2DrillCase::Terms, Some(MIRROR_UID)).unwrap();
        let rebuilt_some: Vec<_> = rep.rebuilt.iter().filter(|r| r.rebuilt_digest.is_some()).collect();
        assert_eq!(rebuilt_some.len(), 3);
        for r in rebuilt_some {
            assert_ne!(r.rebuilt_digest.unwrap(), r.original.1);
            assert!(!r.eligible_sources.contains("tx.ttpt"));
        }
    }

    pub(crate) fn m2_matches_continuous_guard() {
        let fx = setup_m2("match-guard");
        let guard_rep = fx.base.join("drill/kd03-m2/guard-replica");
        replicate_graph_verified(&fx.live_root, &guard_rep).unwrap();
        let rep = run_case(&fx, M2DrillCase::Terms, Some(MIRROR_UID)).unwrap();
        let matched = matches_continuous_guard_terms(
            &rep,
            &GuardCompareRequest {
                guard_replica_root: &guard_rep,
                source_id: "tx.ttpt",
                seed_digests: &[fx.seed_digest],
                terms_record_path: &fx.terms_path,
                artifacts: &fx.artifacts,
                mirror_uid: MIRROR_UID,
                now: fixed_time(500),
            },
        )
        .unwrap();
        assert!(matched);
    }

    pub(crate) fn m2_zero_public_protected() {
        let fx = setup_m2("zero-protected");
        let rep = run_case(&fx, M2DrillCase::Linkage, Some(MIRROR_UID)).unwrap();
        assert_eq!(rep.public_protected_hits, 0);
        assert!(!rep.to_p8().is_empty());
    }

    pub(crate) fn m2_replica_digest_identical() {
        let fx = setup_m2("replica-id");
        // Tamper one file inside replica before drill starts -> must stop before planting.
        fs::write(fx.replica_root.join("mirror/receipts/tx.ttpt.json"), b"{\"tampered\":true}")
            .unwrap();
        let err = run_case(&fx, M2DrillCase::Terms, Some(MIRROR_UID)).unwrap_err();
        assert_eq!(err.code(), REF_218);
    }

    pub(crate) fn m2_live_untouched() {
        let fx = setup_m2("live-untouched");
        let before = collect_tree_digests(&fx.live_root).unwrap();
        let _ = run_case(&fx, M2DrillCase::Terms, Some(MIRROR_UID)).unwrap();
        let after = collect_tree_digests(&fx.live_root).unwrap();
        assert_eq!(before, after);
    }

    pub(crate) fn m2_blocked_read_275() {
        let fx = setup_m2("blocked-275");
        let rep = run_case(&fx, M2DrillCase::Terms, Some(MIRROR_UID)).unwrap();
        assert_eq!(rep.blocked_source_code, 275);
        let err = check_input_closure_not_revoked(
            &fx.replica_root,
            &["tx.ttpt"],
            &[fx.seed_digest],
        )
        .unwrap_err();
        assert_eq!(err.code(), REF_275);
        assert_eq!(err.exit().0, 7);
        assert!(!err.retryable());
    }

    pub(crate) fn m2_tombstones_datatomb() {
        for (case, expected_cause) in [
            (M2DrillCase::Linkage, TombstoneCause::ProtectedLinkage),
            (M2DrillCase::Terms, TombstoneCause::ExcludedTerms),
        ] {
            let fx = setup_m2(case.as_str());
            let rep = run_case(&fx, case, Some(MIRROR_UID)).unwrap();
            let raw = fs::read(fx.replica_root.join(TOMBSTONES_REL)).unwrap();
            let lines = verify_tombstone_journal(&raw).unwrap();
            for (i, line) in lines.iter().enumerate() {
                assert_eq!(line.seq, (i + 1) as u64);
            }
            for line in &rep.appended_tombstones {
                assert_eq!(line.cause, expected_cause);
            }
        }
    }

    pub(crate) fn m2_withdraw_source_form() {
        let fx = setup_m2("source-form");
        let live_journal_before = fs::read(fx.live_root.join(TOMBSTONES_REL)).unwrap();
        let rep = run_case(&fx, M2DrillCase::Terms, Some(MIRROR_UID)).unwrap();
        let ev_sha = read_evidence_sha256(&fx.terms_path).unwrap();
        assert_eq!(
            rep.appended_tombstones[0].target,
            TombstoneTarget::Source("tx.ttpt".into())
        );
        let entry_targets: Vec<EntryKey> = rep.appended_tombstones[1..]
            .iter()
            .map(|l| match &l.target {
                TombstoneTarget::Entry { format_id, digest } => (format_id.clone(), *digest),
                other => panic!("expected Entry line, got {other:?}"),
            })
            .collect();
        assert_eq!(entry_targets, rep.closure);
        assert!(entry_targets.windows(2).all(|w| w[0] < w[1]));
        for l in &rep.appended_tombstones {
            assert_eq!(l.evidence_sha256, ev_sha);
        }
        assert!(rep.invoked_argvs[0].iter().any(|a| a == "--source"));
        assert_eq!(fs::read(fx.live_root.join(TOMBSTONES_REL)).unwrap(), live_journal_before);
    }

    pub(crate) fn m2_withdraw_via_exchange_verb() {
        let fx = setup_m2("verb-role");
        let rep_before = collect_tree_digests(&fx.replica_root).unwrap();
        let denied = run_case(&fx, M2DrillCase::Terms, Some(AGENT_UID)).unwrap_err();
        assert_eq!(denied.code(), REF_330);
        assert_eq!(collect_tree_digests(&fx.replica_root).unwrap(), rep_before);

        let ok = run_case(&fx, M2DrillCase::Terms, Some(MIRROR_UID)).unwrap();
        assert_eq!(ok.withdrawn_paths.len(), 4);
        for (fmt, dig) in &ok.closure {
            let wdir = fx.replica_root.join(WITHDRAWN_DIR).join(fmt).join(dig.to_string());
            assert!(wdir.join("promote_receipt.json").is_file());
        }
    }

    pub(crate) fn m2_terms_evidence_sha() {
        let fx = setup_m2("terms-sha");
        let rep = run_case(&fx, M2DrillCase::Terms, Some(MIRROR_UID)).unwrap();
        let file_sha = sha256(&fs::read(&fx.terms_path).unwrap());
        assert_eq!(rep.evidence_sha256, file_sha);
    }

    pub(crate) fn m2_outcome_confirmed_harmful() {
        let fx = setup_m2("outcome");
        let rep = run_case(&fx, M2DrillCase::Terms, Some(MIRROR_UID)).unwrap();
        assert_eq!(rep.assessment.assessment.outcome, EvidenceOutcome::ConfirmedHarmful);
        assert!(rep.assessment.synthetic);
    }

    pub(crate) fn prop_m2_idempotence() {
        let fx = setup_m2("prop-idem");
        let first = run_case(&fx, M2DrillCase::Terms, Some(MIRROR_UID)).unwrap();
        let j1 = fs::read(fx.replica_root.join(TOMBSTONES_REL)).unwrap();
        // Direct second withdraw on same replica adds zero tombstones and moves zero files.
        let mut drv = LocalExchangeDriver;
        let second = drv
            .execute(
                &fx.replica_root,
                &WithdrawCommand::Source {
                    source_id: "tx.ttpt".into(),
                    seed_digests: vec![fx.seed_digest],
                    cause: TombstoneCause::ExcludedTerms,
                    evidence_path: fx.terms_path.clone(),
                },
                &fx.artifacts,
                Some(MIRROR_UID),
                MIRROR_UID,
                fixed_time(600),
            )
            .unwrap();
        assert!(second.appended.is_empty());
        assert!(second.moved.is_empty());
        assert_eq!(fs::read(fx.replica_root.join(TOMBSTONES_REL)).unwrap(), j1);
        assert_eq!(second.closure, first.closure);
    }

    pub(crate) fn prop_m2_closure_exactness() {
        let fx = setup_m2("prop-closure");
        let base_c =
            compute_reverse_closure_with_seeds("tx.ttpt", &[fx.seed_digest], &fx.artifacts);
        let extra = PromotedArtifact {
            format_id: "FMT-SNAP-1".into(),
            digest: Digest32([0x5a; 32]),
            cas_inputs: vec![fx.cache_key.1],
            licence_sources: BTreeSet::new(),
        };
        let mut arts = fx.artifacts.clone();
        arts.push(extra.clone());
        let enlarged = compute_reverse_closure_with_seeds("tx.ttpt", &[fx.seed_digest], &arts);
        assert_eq!(enlarged.len(), base_c.len() + 1);
        assert!(enlarged.contains(&extra.key()));
    }

    pub(crate) fn prop_m2_rebuild_determinism() {
        let fx1 = setup_m2("prop-det-1");
        let fx2 = setup_m2("prop-det-2");
        let r1 = run_case(&fx1, M2DrillCase::Terms, Some(MIRROR_UID)).unwrap();
        let r2 = run_case(&fx2, M2DrillCase::Terms, Some(MIRROR_UID)).unwrap();
        assert_eq!(r1.rebuilt, r2.rebuilt);
        assert_eq!(r1.to_p8(), r2.to_p8());
    }
}
