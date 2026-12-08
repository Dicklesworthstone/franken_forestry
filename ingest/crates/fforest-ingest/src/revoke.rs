//! Continuous `KILL-DATA-03` revocation guard, reverse dependency closure, `FMT-DATATOMB-1`
//! append-only journal, served export withdrawal, and post-revocation rebuild scanning
//! (`BD-112`, §33.10, B3D-WP-03-34, -48, -57, -65, -74, -78, INV-DATA-2, INV-DATA-9).
//!
//! Confinement invariants:
//! - Never uses `unsafe` (enforced by crate root `#![forbid(unsafe_code)]`).
//! - Never spawns `std::process::Command` (`check-caps` 516 confines subprocesses to
//!   `mirror`, `quarantine`, and `compile`). CLI execution of `fforest data exchange withdraw`
//!   is modelled via [`WithdrawCommand::argv`] and the injectable [`WithdrawDriver`] trait.
//! - Never reads `SystemTime::now()` or `Instant::now()` directly (`check-caps` 516); callers
//!   pass an explicit [`ForestTime`] (or obtain one from [`crate::clock::host_now`]).
//! - Enforces the `fforest-mirror` effective-UID check (`FFOREST-REF-330`) before any journal
//!   or filesystem mutation (zero env/flag overrides).
//! - Protected dictionary tokens and raw text snippets never appear in any refusal, scan
//!   report, or journal entry (`INV-DATA-2`).

pub mod m2_drill;
pub use m2_drill::{
    GuardCompareRequest, M2DrillCase, M2DrillReport, M2DrillRequest, RebuildSpec, RebuiltArtifact,
    cas_root_of, collect_tree_digests, matches_continuous_guard_terms, replicate_graph_verified,
    run_m2_revocation_drill, tree_inventory_digest,
};

use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};

use fforest_core::canonical::{self, Canonical, Value, obj};
use fforest_core::cas;
use fforest_core::data_contract::{
    TombstoneCause, TombstoneLine, TombstoneTarget, format_utc_second, verify_tombstone_journal,
};
use fforest_core::evidence_outcome::{
    EvidenceOutcome, KILL_ASSESSMENT_DOMAIN, KillAssessment, SUPPORT_DOMAIN,
};
use fforest_core::ids::{Digest32, KillId, Sha256};
use fforest_core::refusal::{
    REF_218, REF_265, REF_266, REF_267, REF_275, REF_553, Refusal, RefusalCode,
};
use fforest_core::sha256::sha256;
use fforest_core::time::ForestTime;

use crate::confidentiality::{Dictionary, JoinSpec, ScanResult, check_join, scan};
use crate::mirror::mirror_role_check_uids;

/// Relative path of the append-only `FMT-DATATOMB-1` journal under the data root.
pub const TOMBSTONES_REL: &str = "mirror/tombstones.ndjson";
/// Relative directory holding promoted entries readable by the main workspace.
pub const EXCHANGE_DIR: &str = "exchange";
/// Relative directory holding withdrawn entries (with their promotion receipts intact).
pub const WITHDRAWN_DIR: &str = "withdrawn";
/// Registered kill identifier for continuous revocation (§33.10, §37).
pub const KILL_DATA_03_ID: &str = "KILL-DATA-03";
/// Canonical repository path prefix for owner/counsel excluded-terms records (B3D-WP-03-57 (5)).
pub const TERMS_RECORD_PREFIX: &str = "docs/delivery/data/terms";

/// Canonical `(format_id, digest)` sort key matching `B3D-WP-03-78`.
pub type EntryKey = (String, Digest32);

fn ref_at(code: RefusalCode, locator: &str) -> Refusal {
    Refusal::at(code, locator).expect("owned refusal code with valid locator")
}

/// Construct `FFOREST-REF-275` (`SourceRevoked`, exit 7, `retryable=false`, `retry_after_s=None`,
/// `fix_cmd=None`, hint `"rebuild from eligible inputs without the revoked source"`).
pub fn ref275_source_revoked(locator: &str) -> Refusal {
    ref_at(REF_275, locator)
}

fn validate_path_token(raw: &str, locator: &str) -> Result<(), Refusal> {
    if raw.is_empty()
        || raw == "."
        || raw == ".."
        || raw.contains('/')
        || raw.contains('\\')
        || raw.contains('\0')
    {
        return Err(ref_at(REF_218, locator));
    }
    Ok(())
}

/// Exact or dot-namespaced source-id match, matching `crates/fforest-cli/src/data/exchange.rs`.
pub fn source_id_matches(candidate: &str, revoked_source: &str) -> bool {
    candidate == revoked_source
        || (candidate.starts_with(revoked_source)
            && candidate[revoked_source.len()..].starts_with('.'))
}

/// Lineage metadata of one promoted artifact inspected when building the `KILL-DATA-03`
/// reverse dependency closure (`CAS lineage ∪ LicenceSet.sources`, B3D-WP-03-57 (2)).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PromotedArtifact {
    pub format_id: String,
    pub digest: Digest32,
    /// Direct CAS input roots (raw mirror blob roots, snapshot ids, or upstream artifact roots).
    pub cas_inputs: Vec<Digest32>,
    /// Source identifiers present in `LicenceSet.sources`.
    pub licence_sources: BTreeSet<String>,
}

impl PromotedArtifact {
    pub fn key(&self) -> EntryKey {
        (self.format_id.clone(), self.digest)
    }
}

/// Compute the transitive reverse dependency closure of `source_id` (plus optional raw
/// `seed_digests` belonging to `source_id`) over `artifacts` as the exact fixed-point union
/// of CAS lineage (`cas_inputs`) and `LicenceSet.sources` (B3D-WP-03-57 (2)).
///
/// Returned keys are sorted and deduplicated in `(format_id, digest)` order (B3D-WP-03-78).
pub fn compute_reverse_closure_with_seeds(
    source_id: &str,
    seed_digests: &[Digest32],
    artifacts: &[PromotedArtifact],
) -> Vec<EntryKey> {
    let mut affected: BTreeSet<EntryKey> = BTreeSet::new();
    let mut revoked_digests: BTreeSet<Digest32> = seed_digests.iter().copied().collect();

    loop {
        let before = affected.len();
        for art in artifacts {
            let key = art.key();
            if affected.contains(&key) {
                continue;
            }
            let hits_source = art
                .licence_sources
                .iter()
                .any(|s| source_id_matches(s, source_id));
            let hits_cas = art.cas_inputs.iter().any(|d| revoked_digests.contains(d));
            if hits_source || hits_cas {
                affected.insert(key);
                revoked_digests.insert(art.digest);
            }
        }
        if affected.len() == before {
            break;
        }
    }

    affected.into_iter().collect()
}

/// Shorthand for [`compute_reverse_closure_with_seeds`] with no separate raw seed digests.
pub fn compute_reverse_closure(source_id: &str, artifacts: &[PromotedArtifact]) -> Vec<EntryKey> {
    compute_reverse_closure_with_seeds(source_id, &[], artifacts)
}

/// Validate that `path` points to an existing regular file (not a symlink or directory),
/// read its raw bytes, and return its SHA-256 digest (`REF_267` if absent, `REF_218` if
/// non-regular or empty).
pub fn read_evidence_sha256(path: &Path) -> Result<Sha256, Refusal> {
    let meta = fs::symlink_metadata(path).map_err(|e| {
        if e.kind() == std::io::ErrorKind::NotFound {
            ref_at(REF_267, "ingest.revoke.evidence.missing")
        } else {
            ref_at(REF_218, "ingest.revoke.evidence.meta")
        }
    })?;
    if !meta.file_type().is_file() {
        return Err(ref_at(REF_218, "ingest.revoke.evidence.non_regular"));
    }
    let bytes = fs::read(path).map_err(|_| ref_at(REF_553, "ingest.revoke.evidence.read"))?;
    if bytes.is_empty() {
        return Err(ref_at(REF_218, "ingest.revoke.evidence.empty"));
    }
    Ok(sha256(&bytes))
}

/// Return true iff `rel_path` matches `docs/delivery/data/terms/<source_key>/<64-hex>.md`
/// (B3D-WP-03-57 (5)).
pub fn is_canonical_terms_record_path(rel_path: &Path) -> bool {
    let parts: Vec<&str> = rel_path
        .iter()
        .filter_map(|c| c.to_str())
        .collect();
    if parts.len() < 6 {
        return false;
    }
    let tail = &parts[parts.len() - 6..];
    if tail[0] != "docs" || tail[1] != "delivery" || tail[2] != "data" || tail[3] != "terms" {
        return false;
    }
    let source_key = tail[4];
    if source_key.is_empty() || source_key == "." || source_key == ".." {
        return false;
    }
    let Some(stem) = tail[5].strip_suffix(".md") else {
        return false;
    };
    Sha256::from_hex_full(stem).is_ok()
}

/// Decoded and chain-verified `FMT-DATATOMB-1` journal (`mirror/tombstones.ndjson`).
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct TombstoneJournal {
    lines: Vec<TombstoneLine>,
    last_raw: Option<Vec<u8>>,
    sources: BTreeSet<String>,
    entries: BTreeSet<EntryKey>,
    digests: BTreeSet<Digest32>,
}

impl TombstoneJournal {
    /// Load and verify `mirror/tombstones.ndjson` under `root`. Missing file yields an empty journal.
    pub fn load(root: &Path) -> Result<Self, Refusal> {
        Self::load_path(&root.join(TOMBSTONES_REL))
    }

    /// Load and verify a `FMT-DATATOMB-1` journal at an explicit path.
    pub fn load_path(path: &Path) -> Result<Self, Refusal> {
        let meta = match fs::symlink_metadata(path) {
            Ok(m) => m,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Self::default()),
            Err(_) => return Err(ref_at(REF_218, "ingest.revoke.tombstones.meta")),
        };
        if !meta.file_type().is_file() {
            return Err(ref_at(REF_218, "ingest.revoke.tombstones.non_regular"));
        }
        let raw = fs::read(path).map_err(|_| ref_at(REF_553, "ingest.revoke.tombstones.read"))?;
        Self::from_bytes(&raw)
    }

    /// Verify raw `FMT-DATATOMB-1` NDJSON bytes via S0 [`verify_tombstone_journal`].
    pub fn from_bytes(raw: &[u8]) -> Result<Self, Refusal> {
        let lines = verify_tombstone_journal(raw)?;
        let last_raw = raw
            .strip_suffix(b"\n")
            .unwrap_or(raw)
            .split(|&b| b == b'\n')
            .rfind(|l| !l.is_empty())
            .map(<[u8]>::to_vec);
        let mut sources = BTreeSet::new();
        let mut entries = BTreeSet::new();
        let mut digests = BTreeSet::new();
        for line in &lines {
            match &line.target {
                TombstoneTarget::Source(s) => {
                    sources.insert(s.clone());
                }
                TombstoneTarget::Entry { format_id, digest } => {
                    entries.insert((format_id.clone(), *digest));
                    digests.insert(*digest);
                }
            }
        }
        Ok(Self {
            lines,
            last_raw,
            sources,
            entries,
            digests,
        })
    }

    pub fn lines(&self) -> &[TombstoneLine] {
        &self.lines
    }

    pub fn contains_exact(
        &self,
        target: &TombstoneTarget,
        cause: TombstoneCause,
        evidence_sha256: Sha256,
    ) -> bool {
        self.lines.iter().any(|line| {
            &line.target == target && line.cause == cause && line.evidence_sha256 == evidence_sha256
        })
    }

    pub fn is_source_revoked(&self, source_id: &str) -> bool {
        self.sources
            .iter()
            .any(|revoked| source_id_matches(source_id, revoked))
    }

    pub fn is_entry_revoked(&self, format_id: &str, digest: Digest32) -> bool {
        self.entries.contains(&(format_id.to_owned(), digest)) || self.digests.contains(&digest)
    }

    pub fn is_digest_revoked(&self, digest: Digest32) -> bool {
        self.digests.contains(&digest)
    }

    fn next_seq_and_prev(&self) -> (u64, Option<Digest32>) {
        match (self.lines.last(), &self.last_raw) {
            (Some(prev_line), Some(raw)) => (
                prev_line.seq.saturating_add(1),
                Some(TombstoneLine::chain_digest(raw)),
            ),
            _ => (1, None),
        }
    }

    /// Append one canonical `FMT-DATATOMB-1` line to `mirror/tombstones.ndjson` if the exact
    /// `(target, cause, evidence_sha256)` tuple is not already present (idempotent on retries).
    ///
    /// Checks `actual_euid == Some(mirror_uid)` **before** any filesystem I/O (`FFOREST-REF-330`).
    #[allow(clippy::too_many_arguments)]
    pub fn append_idempotent(
        &mut self,
        root: &Path,
        target: TombstoneTarget,
        cause: TombstoneCause,
        evidence_sha256: Sha256,
        actual_euid: Option<u32>,
        mirror_uid: u32,
        now: ForestTime,
    ) -> Result<Option<TombstoneLine>, Refusal> {
        mirror_role_check_uids(actual_euid, mirror_uid)?;
        if self.contains_exact(&target, cause, evidence_sha256) {
            return Ok(None);
        }
        let (seq, prev) = self.next_seq_and_prev();
        let line = TombstoneLine {
            seq,
            prev,
            target: target.clone(),
            cause,
            evidence_sha256,
            at: format_utc_second(now),
        };
        let raw = line.to_p8()?;
        let journal_path = root.join(TOMBSTONES_REL);
        if let Some(parent) = journal_path.parent() {
            fs::create_dir_all(parent)
                .map_err(|_| ref_at(REF_553, "ingest.revoke.tombstones.mkdir"))?;
        }
        let mut f = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&journal_path)
            .map_err(|_| ref_at(REF_553, "ingest.revoke.tombstones.open"))?;
        f.write_all(&raw)
            .and_then(|()| f.write_all(b"\n"))
            .and_then(|()| f.sync_all())
            .map_err(|_| ref_at(REF_553, "ingest.revoke.tombstones.write"))?;

        match &target {
            TombstoneTarget::Source(s) => {
                self.sources.insert(s.clone());
            }
            TombstoneTarget::Entry { format_id, digest } => {
                self.entries.insert((format_id.clone(), *digest));
                self.digests.insert(*digest);
            }
        }
        self.last_raw = Some(raw);
        self.lines.push(line.clone());
        Ok(Some(line))
    }
}

/// Both canonical forms of BD-117's `fforest data exchange withdraw` verb (B3D-WP-03-78).
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum WithdrawCommand {
    /// `fforest data exchange withdraw --source <id> --cause <cause> --evidence <file>`
    Source {
        source_id: String,
        seed_digests: Vec<Digest32>,
        cause: TombstoneCause,
        evidence_path: PathBuf,
    },
    /// `fforest data exchange withdraw <format-id> <digest> --cause <cause> --evidence <file>`
    Entry {
        format_id: String,
        digest: Digest32,
        cause: TombstoneCause,
        evidence_path: PathBuf,
    },
}

impl WithdrawCommand {
    /// Exact CLI argv tail passed to `fforest` (B3D-WP-03-78).
    pub fn argv(&self) -> Vec<String> {
        match self {
            Self::Source {
                source_id,
                cause,
                evidence_path,
                ..
            } => vec![
                "data".to_owned(),
                "exchange".to_owned(),
                "withdraw".to_owned(),
                "--source".to_owned(),
                source_id.clone(),
                "--cause".to_owned(),
                cause.as_str().to_owned(),
                "--evidence".to_owned(),
                evidence_path.to_string_lossy().into_owned(),
            ],
            Self::Entry {
                format_id,
                digest,
                cause,
                evidence_path,
            } => vec![
                "data".to_owned(),
                "exchange".to_owned(),
                "withdraw".to_owned(),
                format_id.clone(),
                digest.to_string(),
                "--cause".to_owned(),
                cause.as_str().to_owned(),
                "--evidence".to_owned(),
                evidence_path.to_string_lossy().into_owned(),
            ],
        }
    }
}

/// Result returned by a [`WithdrawDriver`] execution.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WithdrawOutcome {
    /// Newly appended `FMT-DATATOMB-1` lines (empty on an idempotent replay).
    pub appended: Vec<TombstoneLine>,
    /// Computed reverse-closure `(format_id, digest)` members in sorted order.
    pub closure: Vec<EntryKey>,
    /// Relative destination paths moved from `exchange/` to `withdrawn/` during this call.
    pub moved: Vec<String>,
    /// SHA-256 of the evidence file recorded in `evidence_sha256`.
    pub evidence_sha256: Sha256,
}

/// Injectable execution boundary for BD-117's `fforest data exchange withdraw`.
///
/// Keeps `fforest-ingest::revoke` free of `std::process::Command` (`check-caps` 516) while
/// allowing tests and callers to inspect invoked verbs or bridge to the real CLI binary.
pub trait WithdrawDriver {
    fn execute(
        &mut self,
        root: &Path,
        cmd: &WithdrawCommand,
        artifacts: &[PromotedArtifact],
        actual_euid: Option<u32>,
        mirror_uid: u32,
        now: ForestTime,
    ) -> Result<WithdrawOutcome, Refusal>;
}

fn move_entry_to_withdrawn_if_served(
    root: &Path,
    format_id: &str,
    digest: Digest32,
    require_present: bool,
) -> Result<Option<String>, Refusal> {
    validate_path_token(format_id, "ingest.revoke.withdraw.format_id")?;
    let hex = digest.to_string();
    let src = root.join(EXCHANGE_DIR).join(format_id).join(&hex);
    let dst_parent = root.join(WITHDRAWN_DIR).join(format_id);
    let dst = dst_parent.join(&hex);

    if src.is_dir() {
        fs::create_dir_all(&dst_parent)
            .map_err(|_| ref_at(REF_553, "ingest.revoke.withdraw.mkdir"))?;
        if dst.exists() {
            return Err(ref_at(REF_218, "ingest.revoke.withdraw.dest_exists"));
        }
        fs::rename(&src, &dst).map_err(|_| ref_at(REF_553, "ingest.revoke.withdraw.rename"))?;
        return Ok(Some(format!("{WITHDRAWN_DIR}/{format_id}/{hex}")));
    }
    if dst.is_dir() {
        // Already withdrawn on an earlier invocation (idempotent replay).
        return Ok(None);
    }
    if require_present {
        return Err(ref_at(REF_267, "ingest.revoke.withdraw.missing_entry"));
    }
    Ok(None)
}

/// In-process mirror-role implementation matching `crates/fforest-cli/src/data/exchange.rs`
/// `FMT-DATATOMB-1` encoding and directory layout byte-for-byte, with idempotent repeat handling.
#[derive(Clone, Copy, Debug, Default)]
pub struct LocalExchangeDriver;

impl WithdrawDriver for LocalExchangeDriver {
    fn execute(
        &mut self,
        root: &Path,
        cmd: &WithdrawCommand,
        artifacts: &[PromotedArtifact],
        actual_euid: Option<u32>,
        mirror_uid: u32,
        now: ForestTime,
    ) -> Result<WithdrawOutcome, Refusal> {
        // Pre-I/O kernel effective-UID enforcement (B3D-WP-03-48, INV-DATA-9).
        mirror_role_check_uids(actual_euid, mirror_uid)?;

        match cmd {
            WithdrawCommand::Source {
                source_id,
                seed_digests,
                cause,
                evidence_path,
            } => {
                if source_id.trim().is_empty() {
                    return Err(ref_at(REF_218, "ingest.revoke.withdraw.empty_source"));
                }
                let evidence_sha = read_evidence_sha256(evidence_path)?;
                let mut journal = TombstoneJournal::load(root)?;
                let closure =
                    compute_reverse_closure_with_seeds(source_id, seed_digests, artifacts);

                let mut appended = Vec::new();
                let mut moved = Vec::new();

                if let Some(src_line) = journal.append_idempotent(
                    root,
                    TombstoneTarget::Source(source_id.clone()),
                    *cause,
                    evidence_sha,
                    actual_euid,
                    mirror_uid,
                    now,
                )? {
                    appended.push(src_line);
                }

                for (fmt_id, dig) in &closure {
                    if let Some(entry_line) = journal.append_idempotent(
                        root,
                        TombstoneTarget::Entry {
                            format_id: fmt_id.clone(),
                            digest: *dig,
                        },
                        *cause,
                        evidence_sha,
                        actual_euid,
                        mirror_uid,
                        now,
                    )? {
                        appended.push(entry_line);
                    }
                    if let Some(dst) =
                        move_entry_to_withdrawn_if_served(root, fmt_id, *dig, false)?
                    {
                        moved.push(dst);
                    }
                }

                Ok(WithdrawOutcome {
                    appended,
                    closure,
                    moved,
                    evidence_sha256: evidence_sha,
                })
            }
            WithdrawCommand::Entry {
                format_id,
                digest,
                cause,
                evidence_path,
            } => {
                validate_path_token(format_id, "ingest.revoke.withdraw.format_id")?;
                let evidence_sha = read_evidence_sha256(evidence_path)?;
                let hex = digest.to_string();
                let served = root.join(EXCHANGE_DIR).join(format_id).join(&hex).is_dir();
                let already_withdrawn =
                    root.join(WITHDRAWN_DIR).join(format_id).join(&hex).is_dir();
                let mut journal = TombstoneJournal::load(root)?;
                let target = TombstoneTarget::Entry {
                    format_id: format_id.clone(),
                    digest: *digest,
                };
                if !served && !(already_withdrawn && journal.contains_exact(&target, *cause, evidence_sha)) {
                    return Err(ref_at(REF_267, "ingest.revoke.withdraw.missing_entry"));
                }

                let mut appended = Vec::new();
                if let Some(entry_line) = journal.append_idempotent(
                    root,
                    target,
                    *cause,
                    evidence_sha,
                    actual_euid,
                    mirror_uid,
                    now,
                )? {
                    appended.push(entry_line);
                }
                let mut moved = Vec::new();
                if let Some(dst) =
                    move_entry_to_withdrawn_if_served(root, format_id, *digest, true)?
                {
                    moved.push(dst);
                }
                Ok(WithdrawOutcome {
                    appended,
                    closure: vec![(format_id.clone(), *digest)],
                    moved,
                    evidence_sha256: evidence_sha,
                })
            }
        }
    }
}

/// Wrapper [`WithdrawDriver`] recording every issued [`WithdrawCommand`] and exact CLI argv.
#[derive(Clone, Debug)]
pub struct RecordingWithdrawDriver<D> {
    inner: D,
    pub calls: Vec<WithdrawCommand>,
}

impl<D> RecordingWithdrawDriver<D> {
    pub fn new(inner: D) -> Self {
        Self {
            inner,
            calls: Vec::new(),
        }
    }

    pub fn argvs(&self) -> Vec<Vec<String>> {
        self.calls.iter().map(WithdrawCommand::argv).collect()
    }
}

impl<D: WithdrawDriver> WithdrawDriver for RecordingWithdrawDriver<D> {
    fn execute(
        &mut self,
        root: &Path,
        cmd: &WithdrawCommand,
        artifacts: &[PromotedArtifact],
        actual_euid: Option<u32>,
        mirror_uid: u32,
        now: ForestTime,
    ) -> Result<WithdrawOutcome, Refusal> {
        self.calls.push(cmd.clone());
        self.inner
            .execute(root, cmd, artifacts, actual_euid, mirror_uid, now)
    }
}

/// Candidate input evaluated by the continuous `KILL-DATA-03` guard.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RevocationTrigger {
    /// Owner or counsel excluded-terms decision at
    /// `docs/delivery/data/terms/<source key>/<terms_sha256>.md` (B3D-WP-03-57 (5)).
    ExcludedTerms {
        source_id: String,
        seed_digests: Vec<Digest32>,
        terms_record_path: PathBuf,
    },
    /// Upstream terms hash changed without an owner/counsel exclusion record.
    /// Stays on the `Pending/268` path and MUST NOT fire `KILL-DATA-03` (B3D-WP-03-34).
    TermsChangedWithoutRecord {
        source_id: String,
        observed_terms_sha256: Sha256,
    },
    /// Evidence of a protected linkage (252-class join or 265/266 residual hit) on one entry
    /// (B3D-WP-03-78 entry form — no `Source` tombstone line is appended).
    ProtectedLinkage {
        format_id: String,
        digest: Digest32,
        evidence_path: PathBuf,
    },
}

/// Canonical P-8 `KillAssessment` envelope paired with its `FMT-GATEREC-1/kill-assessment`
/// digest and `FMT-GATEREC-1/support` payload (explicitly tagged `synthetic` for drills).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct KillAssessmentArtifact {
    pub assessment: KillAssessment,
    pub assessment_p8: Vec<u8>,
    pub assessment_digest: Digest32,
    pub support_p8: Vec<u8>,
    pub disposition_p8: Vec<u8>,
    pub synthetic: bool,
}

/// Build the canonical P-8 `KillAssessment` for a fired `KILL-DATA-03` event, recording
/// `EvidenceOutcome::ConfirmedHarmful` (B3D-WP-03-57 (6)).
pub fn build_kd03_assessment(
    cause: TombstoneCause,
    target: &TombstoneTarget,
    closure: &[EntryKey],
    evidence_sha256: Sha256,
    synthetic: bool,
) -> Result<KillAssessmentArtifact, Refusal> {
    let closure_vals: Vec<Value> = closure
        .iter()
        .map(|(fmt, dig)| obj([("digest", dig.to_value()), ("format_id", fmt.to_value())]))
        .collect();
    let support_val = obj([
        ("cause", cause.to_value()),
        ("closure", Value::Array(closure_vals)),
        ("evidence_sha256", evidence_sha256.to_value()),
        ("kill", Value::str(KILL_DATA_03_ID)),
        ("synthetic", Value::Bool(synthetic)),
        ("target", target.to_value()),
    ]);
    let support_p8 =
        canonical::encode(&support_val).map_err(|_| ref_at(REF_218, "ingest.revoke.support_p8"))?;
    let support = Digest32::derive(SUPPORT_DOMAIN, &support_p8);

    let disposition_val = obj([
        (
            "action",
            Value::str("tombstone_withdraw_retain_receipts_rebuild"),
        ),
        ("kill", Value::str(KILL_DATA_03_ID)),
        ("synthetic", Value::Bool(synthetic)),
    ]);
    let disposition_p8 = canonical::encode(&disposition_val)
        .map_err(|_| ref_at(REF_218, "ingest.revoke.disposition_p8"))?;
    let disposition = Digest32::derive(SUPPORT_DOMAIN, &disposition_p8);

    let assessment = KillAssessment {
        kill: KillId::new(KILL_DATA_03_ID).expect("valid KillId"),
        outcome: EvidenceOutcome::ConfirmedHarmful,
        support,
        material_band: None,
        additional_evidence_cost: None,
        research_option_value: None,
        disposition,
        reentry: None,
    };
    let assessment_p8 = canonical::to_bytes(&assessment)
        .map_err(|_| ref_at(REF_218, "ingest.revoke.assessment_p8"))?;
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

/// Outcome of running the continuous `KILL-DATA-03` guard.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum GuardStatus {
    /// Terms drift without an owner/counsel record: stays `Pending/268`, does not fire.
    NotFiredPendingTerms,
    /// `KILL-DATA-03` fired, journal/withdrawals executed, `ConfirmedHarmful` recorded.
    Fired,
}

/// Full structured report produced by [`evaluate_guard_with`].
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GuardReport {
    pub status: GuardStatus,
    pub command: Option<WithdrawCommand>,
    pub withdraw: Option<WithdrawOutcome>,
    pub assessment: Option<KillAssessmentArtifact>,
}

/// Evaluate the continuous `KILL-DATA-03` guard using the supplied [`WithdrawDriver`].
///
/// - [`RevocationTrigger::TermsChangedWithoutRecord`] returns [`GuardStatus::NotFiredPendingTerms`]
///   with zero journal writes and zero withdrawals (`B3D-WP-03-34`, `-57 (5)`).
/// - [`RevocationTrigger::ExcludedTerms`] drives `withdraw --source <id> --cause ExcludedTerms --evidence <file>`.
/// - [`RevocationTrigger::ProtectedLinkage`] drives `withdraw <format-id> <digest> --cause ProtectedLinkage --evidence <file>`.
/// - Never deletes or alters restricted receipts in `mirror/receipts/` or `custody/`.
#[allow(clippy::too_many_arguments)]
pub fn evaluate_guard_with<D: WithdrawDriver>(
    driver: &mut D,
    root: &Path,
    trigger: &RevocationTrigger,
    artifacts: &[PromotedArtifact],
    actual_euid: Option<u32>,
    mirror_uid: u32,
    now: ForestTime,
    synthetic: bool,
) -> Result<GuardReport, Refusal> {
    match trigger {
        RevocationTrigger::TermsChangedWithoutRecord { .. } => Ok(GuardReport {
            status: GuardStatus::NotFiredPendingTerms,
            command: None,
            withdraw: None,
            assessment: None,
        }),
        RevocationTrigger::ExcludedTerms {
            source_id,
            seed_digests,
            terms_record_path,
        } => {
            let cmd = WithdrawCommand::Source {
                source_id: source_id.clone(),
                seed_digests: seed_digests.clone(),
                cause: TombstoneCause::ExcludedTerms,
                evidence_path: terms_record_path.clone(),
            };
            let withdraw =
                driver.execute(root, &cmd, artifacts, actual_euid, mirror_uid, now)?;
            let assessment = build_kd03_assessment(
                TombstoneCause::ExcludedTerms,
                &TombstoneTarget::Source(source_id.clone()),
                &withdraw.closure,
                withdraw.evidence_sha256,
                synthetic,
            )?;
            Ok(GuardReport {
                status: GuardStatus::Fired,
                command: Some(cmd),
                withdraw: Some(withdraw),
                assessment: Some(assessment),
            })
        }
        RevocationTrigger::ProtectedLinkage {
            format_id,
            digest,
            evidence_path,
        } => {
            let cmd = WithdrawCommand::Entry {
                format_id: format_id.clone(),
                digest: *digest,
                cause: TombstoneCause::ProtectedLinkage,
                evidence_path: evidence_path.clone(),
            };
            let withdraw =
                driver.execute(root, &cmd, artifacts, actual_euid, mirror_uid, now)?;
            let assessment = build_kd03_assessment(
                TombstoneCause::ProtectedLinkage,
                &TombstoneTarget::Entry {
                    format_id: format_id.clone(),
                    digest: *digest,
                },
                &withdraw.closure,
                withdraw.evidence_sha256,
                synthetic,
            )?;
            Ok(GuardReport {
                status: GuardStatus::Fired,
                command: Some(cmd),
                withdraw: Some(withdraw),
                assessment: Some(assessment),
            })
        }
    }
}

/// Refuse `FFOREST-REF-275` (`SourceRevoked`, exit 7) if any source id or digest in a read,
/// build, export, or promote input closure is tombstoned in `mirror/tombstones.ndjson`.
pub fn check_input_closure_not_revoked(
    root: &Path,
    sources: &[&str],
    digests: &[Digest32],
) -> Result<(), Refusal> {
    let journal = TombstoneJournal::load(root)?;
    for src in sources {
        if journal.is_source_revoked(src) {
            return Err(ref275_source_revoked("ingest.revoke.closure.source"));
        }
    }
    for dig in digests {
        if journal.is_digest_revoked(*dig) {
            return Err(ref275_source_revoked("ingest.revoke.closure.digest"));
        }
    }
    Ok(())
}

/// Open a promoted entry under `exchange/<format_id>/<digest>/<primary_file>`, refusing
/// `FFOREST-REF-275` (`SourceRevoked`, exit 7) if the entry, any supplied input-closure source,
/// or any supplied input-closure digest is tombstoned or already withdrawn, and verifying its
/// S0 `FMT-CAS-1` root (`REF_218`).
pub fn open_promoted_checked(
    root: &Path,
    format_id: &str,
    digest: Digest32,
    primary_file: &str,
    closure_sources: &[&str],
    closure_digests: &[Digest32],
) -> Result<Vec<u8>, Refusal> {
    validate_path_token(format_id, "ingest.revoke.open.format_id")?;
    validate_path_token(primary_file, "ingest.revoke.open.primary_file")?;

    let journal = TombstoneJournal::load(root)?;
    if journal.is_entry_revoked(format_id, digest) {
        return Err(ref275_source_revoked("ingest.revoke.open.revoked_entry"));
    }
    for src in closure_sources {
        if journal.is_source_revoked(src) {
            return Err(ref275_source_revoked("ingest.revoke.open.revoked_source"));
        }
    }
    for dig in closure_digests {
        if journal.is_digest_revoked(*dig) {
            return Err(ref275_source_revoked("ingest.revoke.open.revoked_dependency"));
        }
    }

    let hex = digest.to_string();
    let withdrawn_dir = root.join(WITHDRAWN_DIR).join(format_id).join(&hex);
    if withdrawn_dir.exists() {
        return Err(ref275_source_revoked("ingest.revoke.open.withdrawn"));
    }

    let file_path = root
        .join(EXCHANGE_DIR)
        .join(format_id)
        .join(&hex)
        .join(primary_file);
    let meta = fs::symlink_metadata(&file_path).map_err(|e| {
        if e.kind() == std::io::ErrorKind::NotFound {
            ref_at(REF_267, "ingest.revoke.open.missing")
        } else {
            ref_at(REF_218, "ingest.revoke.open.meta")
        }
    })?;
    if !meta.file_type().is_file() {
        return Err(ref_at(REF_218, "ingest.revoke.open.non_regular"));
    }
    let bytes = fs::read(&file_path).map_err(|_| ref_at(REF_553, "ingest.revoke.open.read"))?;
    let actual = cas::root(&bytes).map_err(|_| ref_at(REF_218, "ingest.revoke.open.cas"))?;
    if actual != digest {
        return Err(ref_at(REF_218, "ingest.revoke.open.cas_mismatch"));
    }
    Ok(bytes)
}

/// Detect a `252`-class protected linkage join via `BD-095` [`check_join`].
pub fn detect_linkage_join(spec: &JoinSpec) -> Option<Refusal> {
    check_join(spec).err()
}

/// Scan rebuilt artifact records using `BD-095` [`scan`], returning `Ok(result)` iff every
/// hit counter is zero (`INV-DATA-2`). Never echoes matched tokens.
pub fn verify_rebuilt_clean<'a>(
    records: impl IntoIterator<Item = (u64, &'a str)>,
    dict: &Dictionary,
) -> Result<ScanResult, (ScanResult, Refusal)> {
    let result = scan(records, dict);
    if result.parcel_hits > 0 || result.flagged_field_hits > 0 || result.uncertain_hits > 0 {
        return Err((result, ref_at(REF_265, "ingest.revoke.rebuild.parcel_residue")));
    }
    if result.entity_hits > 0 {
        return Err((result, ref_at(REF_266, "ingest.revoke.rebuild.entity_residue")));
    }
    Ok(result)
}

/// Confirm every listed restricted receipt (under `mirror/receipts/` or `custody/`) remains
/// intact on disk and matches its expected SHA-256 digest (`REF_267` if missing, `REF_218` on
/// digest drift or non-regular file).
pub fn verify_restricted_receipts_retained(
    root: &Path,
    expected: &BTreeMap<PathBuf, Sha256>,
) -> Result<(), Refusal> {
    for (rel, want_sha) in expected {
        let full = root.join(rel);
        let got_sha = read_evidence_sha256(&full)?;
        if got_sha != *want_sha {
            return Err(ref_at(REF_218, "ingest.revoke.receipt.tampered"));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::confidentiality::{JoinKeyKind, parse_dictionary};
    use fforest_core::data_contract::FMT_DATATOMB_1_DOMAIN;
    use fforest_core::refusal::REF_330;
    use fforest_core::time::CivilDate;
    use std::sync::atomic::{AtomicU64, Ordering};

    static TEST_SEQ: AtomicU64 = AtomicU64::new(0);
    const MIRROR_UID: u32 = 4201;
    const AGENT_UID: u32 = 1000;

    fn fresh_dir(tag: &str) -> PathBuf {
        let n = TEST_SEQ.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!(
            "fforest_revoke_test_{}_{}_{}",
            std::process::id(),
            tag,
            n
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("create temp test dir");
        dir
    }

    fn fixed_time(y: i32, mo: u8, d: u8, secs: u64) -> ForestTime {
        let date = CivilDate::new(y, mo, d).expect("valid date");
        ForestTime::from_civil(date, secs * 1_000_000).expect("valid time")
    }

    fn write_promoted(root: &Path, fmt: &str, payload: &[u8]) -> Digest32 {
        let dig = cas::root(payload).expect("cas root");
        let dir = root.join(EXCHANGE_DIR).join(fmt).join(dig.to_string());
        fs::create_dir_all(&dir).expect("mkdir exchange entry");
        fs::write(dir.join("payload.json"), payload).expect("write payload");
        fs::write(
            dir.join("receipt.json"),
            format!(r#"{{"digest":"{dig}","format_id":"{fmt}"}}"#),
        )
        .expect("write receipt");
        dig
    }

    fn write_terms_record(root: &Path, source_key: &str, body: &[u8]) -> (PathBuf, Sha256) {
        let terms_sha = sha256(body);
        let rel = PathBuf::from(format!(
            "{TERMS_RECORD_PREFIX}/{source_key}/{terms_sha}.md"
        ));
        let full = root.join(&rel);
        fs::create_dir_all(full.parent().expect("parent")).expect("mkdir terms");
        fs::write(&full, body).expect("write terms record");
        (full, terms_sha)
    }

    struct Kd03Fixture {
        root: PathBuf,
        source_s: String,
        s_raw_digest: Digest32,
        d1: PromotedArtifact,
        d2: PromotedArtifact,
        e: PromotedArtifact,
        u: PromotedArtifact,
        receipts: BTreeMap<PathBuf, Sha256>,
        terms_path: PathBuf,
        terms_sha: Sha256,
    }

    impl Kd03Fixture {
        fn build(tag: &str) -> Self {
            let root = fresh_dir(tag);
            let source_s = "src.protected.s".to_owned();
            let s_raw_bytes = br#"{"source":"src.protected.s","raw":"custody"}"#;
            let s_raw_digest = cas::root(s_raw_bytes).expect("s raw cas");

            // Restricted receipt + terms bytes kept in mirror/receipts/ and custody/.
            let mr_rel = PathBuf::from("mirror/receipts/src.protected.s.json");
            let mr_bytes = br#"{"receipt":"mirror-s","sha256":"kept"}"#;
            fs::create_dir_all(root.join("mirror/receipts")).expect("mkdir receipts");
            fs::write(root.join(&mr_rel), mr_bytes).expect("write mirror receipt");

            let custody_terms_rel = PathBuf::from("custody/src.protected.s/terms.txt");
            let custody_terms_bytes = b"Restricted terms archived in custody.";
            fs::create_dir_all(root.join("custody/src.protected.s")).expect("mkdir custody");
            fs::write(root.join(&custody_terms_rel), custody_terms_bytes).expect("write custody");

            let mut receipts = BTreeMap::new();
            receipts.insert(mr_rel, sha256(mr_bytes));
            receipts.insert(custody_terms_rel, sha256(custody_terms_bytes));

            let (terms_path, terms_sha) = write_terms_record(
                &root,
                "src.protected.s",
                b"# Counsel Excluded-Terms Determination\n\nExcluded use: model training and export.\n",
            );

            // Two direct derivatives D1, D2; one transitive export E; one unrelated artifact U.
            let d1_dig = write_promoted(&root, "FMT-DATASRC-1", br#"{"id":"D1","from":"S"}"#);
            let d2_dig = write_promoted(&root, "FMT-COVMASK-1", br#"{"id":"D2","from":"S"}"#);
            let e_dig = write_promoted(&root, "FMT-CORPUS-1", br#"{"id":"E","from":"D1+D2"}"#);
            let u_dig = write_promoted(&root, "FMT-CORPUS-1", br#"{"id":"U","from":"clean"}"#);

            let d1 = PromotedArtifact {
                format_id: "FMT-DATASRC-1".to_owned(),
                digest: d1_dig,
                cas_inputs: vec![s_raw_digest],
                licence_sources: BTreeSet::from([source_s.clone()]),
            };
            let d2 = PromotedArtifact {
                format_id: "FMT-COVMASK-1".to_owned(),
                digest: d2_dig,
                cas_inputs: vec![s_raw_digest],
                licence_sources: BTreeSet::new(),
            };
            let e = PromotedArtifact {
                format_id: "FMT-CORPUS-1".to_owned(),
                digest: e_dig,
                cas_inputs: vec![d1_dig, d2_dig],
                licence_sources: BTreeSet::from(["src.public.clean".to_owned()]),
            };
            let u = PromotedArtifact {
                format_id: "FMT-CORPUS-1".to_owned(),
                digest: u_dig,
                cas_inputs: vec![],
                licence_sources: BTreeSet::from(["src.public.clean".to_owned()]),
            };

            Self {
                root,
                source_s,
                s_raw_digest,
                d1,
                d2,
                e,
                u,
                receipts,
                terms_path,
                terms_sha,
            }
        }

        fn artifacts(&self) -> Vec<PromotedArtifact> {
            vec![
                self.e.clone(),
                self.u.clone(),
                self.d1.clone(),
                self.d2.clone(),
            ]
        }

        fn excluded_terms_trigger(&self) -> RevocationTrigger {
            RevocationTrigger::ExcludedTerms {
                source_id: self.source_s.clone(),
                seed_digests: vec![self.s_raw_digest],
                terms_record_path: self.terms_path.clone(),
            }
        }
    }

    impl Drop for Kd03Fixture {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.root);
        }
    }

    #[test]
    fn reverse_closure_exact() {
        let fx = Kd03Fixture::build("closure_exact");
        let closure = compute_reverse_closure_with_seeds(
            &fx.source_s,
            &[fx.s_raw_digest],
            &fx.artifacts(),
        );
        let mut expected = vec![fx.d1.key(), fx.d2.key(), fx.e.key()];
        expected.sort();
        assert_eq!(closure, expected);
        assert!(!closure.contains(&fx.u.key()));
    }

    #[test]
    fn tombstone_per_member_append_only() {
        let fx = Kd03Fixture::build("append_only");
        let mut drv = LocalExchangeDriver;
        let t0 = fixed_time(2026, 12, 6, 3600);

        let report = evaluate_guard_with(
            &mut drv,
            &fx.root,
            &fx.excluded_terms_trigger(),
            &fx.artifacts(),
            Some(MIRROR_UID),
            MIRROR_UID,
            t0,
            true,
        )
        .expect("revoke S");
        assert_eq!(report.status, GuardStatus::Fired);

        let raw_before = fs::read(fx.root.join(TOMBSTONES_REL)).expect("read journal");
        let journal = TombstoneJournal::from_bytes(&raw_before).expect("verify journal");
        // 1 Source line for S + 3 Entry lines for D1, D2, E = 4 lines total.
        assert_eq!(journal.lines().len(), 4);
        assert_eq!(
            journal.lines()[0].target,
            TombstoneTarget::Source(fx.source_s.clone())
        );

        // Appending a subsequent revocation keeps the prior bytes as an exact prefix.
        let (other_path, _) = write_terms_record(&fx.root, "src.other", b"Excluded second source.");
        let other_trigger = RevocationTrigger::ExcludedTerms {
            source_id: "src.other".to_owned(),
            seed_digests: vec![],
            terms_record_path: other_path,
        };
        let t1 = fixed_time(2026, 12, 6, 7200);
        evaluate_guard_with(
            &mut drv,
            &fx.root,
            &other_trigger,
            &fx.artifacts(),
            Some(MIRROR_UID),
            MIRROR_UID,
            t1,
            true,
        )
        .expect("revoke second source");

        let raw_after = fs::read(fx.root.join(TOMBSTONES_REL)).expect("read journal after");
        assert!(raw_after.starts_with(&raw_before));
        let journal_after = TombstoneJournal::from_bytes(&raw_after).expect("verify after");
        assert_eq!(journal_after.lines().len(), 5);
        assert_eq!(journal_after.lines()[..4], journal.lines()[..4]);
    }

    #[test]
    fn restricted_receipts_retained() {
        let fx = Kd03Fixture::build("receipts_retained");
        let mut drv = LocalExchangeDriver;
        evaluate_guard_with(
            &mut drv,
            &fx.root,
            &fx.excluded_terms_trigger(),
            &fx.artifacts(),
            Some(MIRROR_UID),
            MIRROR_UID,
            fixed_time(2026, 12, 6, 120),
            true,
        )
        .expect("revoke S");

        verify_restricted_receipts_retained(&fx.root, &fx.receipts)
            .expect("restricted receipts and custody terms must survive revocation");
    }

    #[test]
    fn rebuild_has_no_protected_payload() {
        let dict = parse_dictionary(
            "fixture/dictionary.toml",
            b"[[entry]]\nclass = \"parcel\"\ntext = \"123 Secret Pine Rd\"\n[[entry]]\nclass = \"entity\"\ntext = \"Sabine Private Holdings LLC\"\n",
        )
        .expect("parse dictionary");

        // Planted protected linkage join is caught with REF_252.
        let linkage = JoinSpec {
            left_source_id: "usfs.fia.tx".to_owned(),
            left_fields: vec!["PLT_CN".to_owned()],
            right_source_id: "usgs.naip.pixel".to_owned(),
            right_fields: vec!["pixel_id".to_owned()],
            key_kind: JoinKeyKind::PixelCell,
            internal_only: false,
            restricted_microdata: false,
        };
        let join_ref = detect_linkage_join(&linkage).expect("linkage must refuse 252");
        assert_eq!(join_ref.code().0, 252);

        // Pre-revocation artifact containing protected residue refuses 265 without leaking token.
        let dirty = [(1u64, "stand summary near 123 Secret Pine Rd county 48403")];
        let (dirty_scan, dirty_ref) = verify_rebuilt_clean(dirty, &dict).unwrap_err();
        assert_eq!(dirty_scan.parcel_hits, 1);
        assert_eq!(dirty_ref.code(), REF_265);
        assert!(!format!("{dirty_ref:?}").contains("Secret Pine"));

        // Rebuilt artifact excluding S produces a new CAS digest and 0 hits.
        let old_bytes = br#"{"sources":["src.protected.s","src.public.clean"],"note":"123 Secret Pine Rd"}"#;
        let rebuilt_bytes = br#"{"sources":["src.public.clean"],"note":"county aggregate volume"}"#;
        assert_ne!(
            cas::root(old_bytes).expect("old cas"),
            cas::root(rebuilt_bytes).expect("rebuilt cas")
        );
        let clean = verify_rebuilt_clean([(1u64, "county aggregate volume")], &dict)
            .expect("rebuilt output must be clean");
        assert_eq!(clean.parcel_hits, 0);
        assert_eq!(clean.entity_hits, 0);
        assert_eq!(clean.uncertain_hits, 0);
        assert_eq!(clean.flagged_field_hits, 0);
    }

    #[test]
    fn blocked_source_read_refuses_275() {
        let fx = Kd03Fixture::build("blocked_275");
        let mut drv = LocalExchangeDriver;
        evaluate_guard_with(
            &mut drv,
            &fx.root,
            &fx.excluded_terms_trigger(),
            &fx.artifacts(),
            Some(MIRROR_UID),
            MIRROR_UID,
            fixed_time(2026, 12, 6, 42),
            true,
        )
        .expect("revoke S");

        // Any read/build/export/promote citing S or any closure digest refuses REF_275 (exit 7).
        for err in [
            check_input_closure_not_revoked(&fx.root, &[&fx.source_s], &[]).unwrap_err(),
            check_input_closure_not_revoked(&fx.root, &[], &[fx.d1.digest]).unwrap_err(),
            check_input_closure_not_revoked(&fx.root, &[], &[fx.d2.digest]).unwrap_err(),
            check_input_closure_not_revoked(&fx.root, &[], &[fx.e.digest]).unwrap_err(),
        ] {
            assert_eq!(err.code(), REF_275);
            assert_eq!(err.exit().0, 7);
            assert!(!err.retryable());
            assert_eq!(err.retry_after_s(), None);
            assert!(err.fix_cmd().is_none());
            assert_eq!(
                err.fix_hint(),
                "rebuild from eligible inputs without the revoked source"
            );
        }

        // Unrelated artifact U still reads cleanly.
        let u_bytes = open_promoted_checked(
            &fx.root,
            &fx.u.format_id,
            fx.u.digest,
            "payload.json",
            &["src.public.clean"],
            &[],
        )
        .expect("unrelated U must remain readable");
        assert_eq!(u_bytes, br#"{"id":"U","from":"clean"}"#);
    }

    #[test]
    fn withdrawn_digest_open_275() {
        let fx = Kd03Fixture::build("withdrawn_open_275");
        let mut drv = LocalExchangeDriver;
        evaluate_guard_with(
            &mut drv,
            &fx.root,
            &fx.excluded_terms_trigger(),
            &fx.artifacts(),
            Some(MIRROR_UID),
            MIRROR_UID,
            fixed_time(2026, 12, 6, 99),
            true,
        )
        .expect("revoke S");

        let e_hex = fx.e.digest.to_string();
        assert!(!fx.root.join(EXCHANGE_DIR).join(&fx.e.format_id).join(&e_hex).exists());
        let withdrawn_dir = fx.root.join(WITHDRAWN_DIR).join(&fx.e.format_id).join(&e_hex);
        assert!(withdrawn_dir.join("payload.json").is_file());
        assert!(withdrawn_dir.join("receipt.json").is_file());

        let err = open_promoted_checked(
            &fx.root,
            &fx.e.format_id,
            fx.e.digest,
            "payload.json",
            &[],
            &[],
        )
        .unwrap_err();
        assert_eq!(err.code(), REF_275);
        assert_eq!(err.exit().0, 7);
    }

    #[test]
    fn reverse_closure_union() {
        let seed_cas = cas::root(b"raw-source-blob").expect("cas");
        let lic_only_dig = cas::root(b"licence-only").expect("cas");
        let cas_only_dig = cas::root(b"cas-only").expect("cas");
        let trans_dig = cas::root(b"transitive-from-cas").expect("cas");
        let clean_dig = cas::root(b"clean").expect("cas");

        let arts = vec![
            PromotedArtifact {
                format_id: "FMT-DATASRC-1".to_owned(),
                digest: lic_only_dig,
                cas_inputs: vec![],
                licence_sources: BTreeSet::from(["src.alpha".to_owned()]),
            },
            PromotedArtifact {
                format_id: "FMT-COVMASK-1".to_owned(),
                digest: cas_only_dig,
                cas_inputs: vec![seed_cas],
                licence_sources: BTreeSet::new(),
            },
            PromotedArtifact {
                format_id: "FMT-CORPUS-1".to_owned(),
                digest: trans_dig,
                cas_inputs: vec![cas_only_dig],
                licence_sources: BTreeSet::new(),
            },
            PromotedArtifact {
                format_id: "FMT-CORPUS-1".to_owned(),
                digest: clean_dig,
                cas_inputs: vec![],
                licence_sources: BTreeSet::from(["src.beta".to_owned()]),
            },
        ];

        let closure = compute_reverse_closure_with_seeds("src.alpha", &[seed_cas], &arts);
        assert!(closure.contains(&("FMT-DATASRC-1".to_owned(), lic_only_dig)));
        assert!(closure.contains(&("FMT-COVMASK-1".to_owned(), cas_only_dig)));
        assert!(closure.contains(&("FMT-CORPUS-1".to_owned(), trans_dig)));
        assert!(!closure.contains(&("FMT-CORPUS-1".to_owned(), clean_dig)));
        assert_eq!(closure.len(), 3);
    }

    #[test]
    fn datatomb_line_format() {
        let fx = Kd03Fixture::build("datatomb_fmt");
        let mut drv = LocalExchangeDriver;
        evaluate_guard_with(
            &mut drv,
            &fx.root,
            &fx.excluded_terms_trigger(),
            &fx.artifacts(),
            Some(MIRROR_UID),
            MIRROR_UID,
            fixed_time(2026, 12, 6, 3661),
            true,
        )
        .expect("revoke");

        let raw = fs::read_to_string(fx.root.join(TOMBSTONES_REL)).expect("read ndjson");
        let raw_lines: Vec<&str> = raw.lines().collect();
        assert_eq!(raw_lines.len(), 4);

        let mut prev_bytes: Option<&[u8]> = None;
        for (idx, line_str) in raw_lines.iter().enumerate() {
            let parsed = TombstoneLine::from_p8(line_str.as_bytes()).expect("canonical P-8 line");
            assert_eq!(parsed.seq, (idx as u64) + 1);
            match prev_bytes {
                None => {
                    assert_eq!(parsed.prev, None);
                    assert!(line_str.contains(r#""prev":null"#));
                    assert!(line_str.contains(r#""target":{"Source":"src.protected.s"}"#));
                }
                Some(pb) => {
                    let expected_prev = Digest32::derive(FMT_DATATOMB_1_DOMAIN, pb);
                    assert_eq!(parsed.prev, Some(expected_prev));
                    assert!(line_str.contains(r#""target":{"Entry":{"digest":""#));
                    assert!(line_str.contains(r#""format_id":""#));
                }
            }
            assert_eq!(parsed.cause, TombstoneCause::ExcludedTerms);
            assert!(parsed.at.ends_with('Z'));
            assert_eq!(parsed.at, "2026-12-06T01:01:01Z");
            prev_bytes = Some(line_str.as_bytes());
        }

        // Editing an earlier line breaks the prev chain with REF_218.
        let tampered = raw.replacen("01:01:01Z", "01:01:02Z", 1);
        let err = TombstoneJournal::from_bytes(tampered.as_bytes()).unwrap_err();
        assert_eq!(err.code(), REF_218);
    }

    #[test]
    fn journal_mirror_role_only() {
        let fx = Kd03Fixture::build("role_only");
        let journal_path = fx.root.join(TOMBSTONES_REL);
        assert!(!journal_path.exists());

        let mut drv = LocalExchangeDriver;
        let err = evaluate_guard_with(
            &mut drv,
            &fx.root,
            &fx.excluded_terms_trigger(),
            &fx.artifacts(),
            Some(AGENT_UID),
            MIRROR_UID,
            fixed_time(2026, 12, 6, 10),
            true,
        )
        .unwrap_err();
        assert_eq!(err.code(), REF_330);
        assert!(!journal_path.exists());

        // Seed one valid line as mirror, then confirm non-mirror leaves bytes identical.
        evaluate_guard_with(
            &mut drv,
            &fx.root,
            &fx.excluded_terms_trigger(),
            &fx.artifacts(),
            Some(MIRROR_UID),
            MIRROR_UID,
            fixed_time(2026, 12, 6, 10),
            true,
        )
        .expect("mirror write succeeds");
        let snapshot_before = fs::read(&journal_path).expect("read journal");

        let (other_path, _) = write_terms_record(&fx.root, "src.second", b"Excluded.");
        let err2 = evaluate_guard_with(
            &mut drv,
            &fx.root,
            &RevocationTrigger::ExcludedTerms {
                source_id: "src.second".to_owned(),
                seed_digests: vec![],
                terms_record_path: other_path,
            },
            &fx.artifacts(),
            None,
            MIRROR_UID,
            fixed_time(2026, 12, 6, 20),
            true,
        )
        .unwrap_err();
        assert_eq!(err2.code(), REF_330);
        assert_eq!(fs::read(&journal_path).expect("read after"), snapshot_before);
    }

    #[test]
    fn guard_source_form_excluded_terms() {
        let fx = Kd03Fixture::build("source_form");
        let mut drv = RecordingWithdrawDriver::new(LocalExchangeDriver);
        let report = evaluate_guard_with(
            &mut drv,
            &fx.root,
            &fx.excluded_terms_trigger(),
            &fx.artifacts(),
            Some(MIRROR_UID),
            MIRROR_UID,
            fixed_time(2026, 12, 6, 500),
            true,
        )
        .expect("excluded terms source form");

        assert_eq!(drv.calls.len(), 1);
        let argv = &drv.argvs()[0];
        assert_eq!(
            argv,
            &vec![
                "data".to_owned(),
                "exchange".to_owned(),
                "withdraw".to_owned(),
                "--source".to_owned(),
                fx.source_s.clone(),
                "--cause".to_owned(),
                "ExcludedTerms".to_owned(),
                "--evidence".to_owned(),
                fx.terms_path.to_string_lossy().into_owned(),
            ]
        );

        let appended = &report.withdraw.expect("withdraw outcome").appended;
        assert_eq!(appended.len(), 4);
        assert_eq!(
            appended[0].target,
            TombstoneTarget::Source(fx.source_s.clone())
        );
        let entry_order: Vec<EntryKey> = appended[1..]
            .iter()
            .map(|l| match &l.target {
                TombstoneTarget::Entry { format_id, digest } => (format_id.clone(), *digest),
                TombstoneTarget::Source(_) => panic!("expected Entry line"),
            })
            .collect();
        let mut sorted = entry_order.clone();
        sorted.sort();
        assert_eq!(entry_order, sorted);
    }

    #[test]
    fn protected_linkage_entry_form() {
        let fx = Kd03Fixture::build("entry_form");
        let ev_path = fx.root.join("custody/linkage_evidence.md");
        fs::write(&ev_path, b"Detected PLT_CN to NAIP pixel join in lineage.").expect("write ev");
        let ev_sha = sha256(b"Detected PLT_CN to NAIP pixel join in lineage.");

        let mut drv = RecordingWithdrawDriver::new(LocalExchangeDriver);
        let trigger = RevocationTrigger::ProtectedLinkage {
            format_id: fx.e.format_id.clone(),
            digest: fx.e.digest,
            evidence_path: ev_path.clone(),
        };
        let report = evaluate_guard_with(
            &mut drv,
            &fx.root,
            &trigger,
            &fx.artifacts(),
            Some(MIRROR_UID),
            MIRROR_UID,
            fixed_time(2026, 12, 6, 600),
            true,
        )
        .expect("entry form withdraw");

        assert_eq!(drv.calls.len(), 1);
        assert_eq!(
            drv.argvs()[0],
            vec![
                "data".to_owned(),
                "exchange".to_owned(),
                "withdraw".to_owned(),
                fx.e.format_id.clone(),
                fx.e.digest.to_string(),
                "--cause".to_owned(),
                "ProtectedLinkage".to_owned(),
                "--evidence".to_owned(),
                ev_path.to_string_lossy().into_owned(),
            ]
        );

        let journal = TombstoneJournal::load(&fx.root).expect("load journal");
        assert_eq!(journal.lines().len(), 1);
        let line = &journal.lines()[0];
        assert_eq!(
            line.target,
            TombstoneTarget::Entry {
                format_id: fx.e.format_id.clone(),
                digest: fx.e.digest,
            }
        );
        assert_eq!(line.cause, TombstoneCause::ProtectedLinkage);
        assert_eq!(line.evidence_sha256, ev_sha);
        assert!(
            journal
                .lines()
                .iter()
                .all(|l| !matches!(l.target, TombstoneTarget::Source(_)))
        );
        assert_eq!(
            report.assessment.expect("assessment").assessment.outcome,
            EvidenceOutcome::ConfirmedHarmful
        );
    }

    #[test]
    fn excluded_terms_evidence_sha256() {
        let fx = Kd03Fixture::build("terms_sha");
        assert!(is_canonical_terms_record_path(&fx.terms_path));
        assert!(!is_canonical_terms_record_path(Path::new(
            "docs/delivery/data/terms/src/not-a-sha.md"
        )));

        let mut drv = RecordingWithdrawDriver::new(LocalExchangeDriver);
        // Terms change with NO counsel/owner record must stay Pending/268 and NOT fire.
        let drift_report = evaluate_guard_with(
            &mut drv,
            &fx.root,
            &RevocationTrigger::TermsChangedWithoutRecord {
                source_id: fx.source_s.clone(),
                observed_terms_sha256: fx.terms_sha,
            },
            &fx.artifacts(),
            Some(MIRROR_UID),
            MIRROR_UID,
            fixed_time(2026, 12, 6, 700),
            true,
        )
        .expect("drift stays pending");
        assert_eq!(drift_report.status, GuardStatus::NotFiredPendingTerms);
        assert!(drift_report.assessment.is_none());
        assert!(drv.calls.is_empty());
        assert!(!fx.root.join(TOMBSTONES_REL).exists());

        // Missing terms record file refuses REF_267 and leaves journal untouched.
        let missing_err = evaluate_guard_with(
            &mut drv,
            &fx.root,
            &RevocationTrigger::ExcludedTerms {
                source_id: fx.source_s.clone(),
                seed_digests: vec![],
                terms_record_path: fx.root.join("docs/delivery/data/terms/missing.md"),
            },
            &fx.artifacts(),
            Some(MIRROR_UID),
            MIRROR_UID,
            fixed_time(2026, 12, 6, 701),
            true,
        )
        .unwrap_err();
        assert_eq!(missing_err.code(), REF_267);
        assert!(!fx.root.join(TOMBSTONES_REL).exists());

        // Present counsel/owner record writes its exact SHA-256 into every appended line.
        evaluate_guard_with(
            &mut drv,
            &fx.root,
            &fx.excluded_terms_trigger(),
            &fx.artifacts(),
            Some(MIRROR_UID),
            MIRROR_UID,
            fixed_time(2026, 12, 6, 702),
            true,
        )
        .expect("fire with record");
        let journal = TombstoneJournal::load(&fx.root).expect("load journal");
        assert_eq!(journal.lines().len(), 4);
        for line in journal.lines() {
            assert_eq!(line.evidence_sha256, fx.terms_sha);
        }
    }

    #[test]
    fn kd03_outcome_confirmed_harmful() {
        let fx = Kd03Fixture::build("outcome_harmful");
        let mut drv = LocalExchangeDriver;
        let report = evaluate_guard_with(
            &mut drv,
            &fx.root,
            &fx.excluded_terms_trigger(),
            &fx.artifacts(),
            Some(MIRROR_UID),
            MIRROR_UID,
            fixed_time(2026, 12, 6, 800),
            true,
        )
        .expect("fire");
        let ka_art = report.assessment.expect("KillAssessment");
        assert!(ka_art.synthetic);
        assert_eq!(ka_art.assessment.kill.as_str(), KILL_DATA_03_ID);
        assert_eq!(ka_art.assessment.outcome, EvidenceOutcome::ConfirmedHarmful);
        assert_eq!(
            ka_art.assessment_digest,
            Digest32::derive(KILL_ASSESSMENT_DOMAIN, &ka_art.assessment_p8)
        );
        assert_eq!(
            ka_art.assessment.digest().expect("digest"),
            ka_art.assessment_digest
        );
        assert_eq!(
            ka_art.assessment.support,
            Digest32::derive(SUPPORT_DOMAIN, &ka_art.support_p8)
        );
        let decoded: KillAssessment =
            canonical::from_bytes(&ka_art.assessment_p8).expect("decode P-8");
        assert_eq!(decoded, ka_art.assessment);
    }

    fn splitmix64(state: &mut u64) -> u64 {
        *state = state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = *state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    #[test]
    fn prop_closure_monotonic() {
        let mut rng = 0x5eed_0003_u64;
        let seed_s = cas::root(b"source-s").expect("cas");
        for trial in 0..128u64 {
            let n = (splitmix64(&mut rng) % 10) as usize + 1;
            let mut arts: Vec<PromotedArtifact> = Vec::with_capacity(n + 2);
            for i in 0..n {
                let dig = cas::root(format!("trial-{trial}-node-{i}").as_bytes()).expect("cas");
                let mut cas_inputs = Vec::new();
                if (splitmix64(&mut rng) & 3) == 0 {
                    cas_inputs.push(seed_s);
                }
                for prev in &arts {
                    if (splitmix64(&mut rng) & 3) == 0 {
                        cas_inputs.push(prev.digest);
                    }
                }
                let mut licence_sources = BTreeSet::new();
                if (splitmix64(&mut rng) & 3) == 0 {
                    licence_sources.insert("src.s".to_owned());
                } else {
                    licence_sources.insert("src.other".to_owned());
                }
                arts.push(PromotedArtifact {
                    format_id: "FMT-DATASRC-1".to_owned(),
                    digest: dig,
                    cas_inputs,
                    licence_sources,
                });
            }

            let base = compute_reverse_closure_with_seeds("src.s", &[seed_s], &arts);

            // Adding an unrelated artifact never enlarges the closure.
            let mut with_unrelated = arts.clone();
            let u_dig = cas::root(format!("trial-{trial}-unrelated").as_bytes()).expect("cas");
            with_unrelated.push(PromotedArtifact {
                format_id: "FMT-CORPUS-1".to_owned(),
                digest: u_dig,
                cas_inputs: vec![],
                licence_sources: BTreeSet::from(["src.clean".to_owned()]),
            });
            assert_eq!(
                compute_reverse_closure_with_seeds("src.s", &[seed_s], &with_unrelated),
                base
            );

            // Adding an artifact citing S (via LicenceSet or CAS lineage) always enters closure.
            let mut with_citing = arts;
            let c_dig = cas::root(format!("trial-{trial}-citing").as_bytes()).expect("cas");
            let via_lic = (trial & 1) == 0;
            with_citing.push(PromotedArtifact {
                format_id: "FMT-CORPUS-1".to_owned(),
                digest: c_dig,
                cas_inputs: if via_lic { vec![] } else { vec![seed_s] },
                licence_sources: if via_lic {
                    BTreeSet::from(["src.s".to_owned()])
                } else {
                    BTreeSet::new()
                },
            });
            let after = compute_reverse_closure_with_seeds("src.s", &[seed_s], &with_citing);
            assert!(after.contains(&("FMT-CORPUS-1".to_owned(), c_dig)));
            for k in &base {
                assert!(after.contains(k));
            }
            assert_eq!(after.len(), base.len() + 1);
        }
    }

    #[test]
    fn prop_idempotent_revocation() {
        let fx = Kd03Fixture::build("idempotent");
        let mut drv = LocalExchangeDriver;
        let first = evaluate_guard_with(
            &mut drv,
            &fx.root,
            &fx.excluded_terms_trigger(),
            &fx.artifacts(),
            Some(MIRROR_UID),
            MIRROR_UID,
            fixed_time(2026, 12, 6, 1000),
            true,
        )
        .expect("first revocation");
        let bytes_first = fs::read(fx.root.join(TOMBSTONES_REL)).expect("journal 1");
        let ka_first = first.assessment.expect("ka 1").assessment_digest;

        // Re-running with later timestamps appends zero duplicate lines and keeps digests identical.
        for offset in 1..=5u64 {
            let repeat = evaluate_guard_with(
                &mut drv,
                &fx.root,
                &fx.excluded_terms_trigger(),
                &fx.artifacts(),
                Some(MIRROR_UID),
                MIRROR_UID,
                fixed_time(2026, 12, 6, 1000 + offset * 60),
                true,
            )
            .expect("repeat revocation");
            let w = repeat.withdraw.expect("withdraw");
            assert!(w.appended.is_empty());
            assert!(w.moved.is_empty());
            assert_eq!(fs::read(fx.root.join(TOMBSTONES_REL)).expect("journal n"), bytes_first);
            assert_eq!(repeat.assessment.expect("ka n").assessment_digest, ka_first);
        }
    }

    #[test]
    fn m2_closure_depth3() {
        super::m2_drill::test_impl::m2_closure_depth3();
    }

    #[test]
    fn m2_unrelated_untouched() {
        super::m2_drill::test_impl::m2_unrelated_untouched();
    }

    #[test]
    fn m2_tombstones_append_only() {
        super::m2_drill::test_impl::m2_tombstones_append_only();
    }

    #[test]
    fn m2_withdrawn_not_readable() {
        super::m2_drill::test_impl::m2_withdrawn_not_readable();
    }

    #[test]
    fn m2_receipts_retained_restricted() {
        super::m2_drill::test_impl::m2_receipts_retained_restricted();
    }

    #[test]
    fn m2_rebuild_without_source() {
        super::m2_drill::test_impl::m2_rebuild_without_source();
    }

    #[test]
    fn m2_matches_continuous_guard() {
        super::m2_drill::test_impl::m2_matches_continuous_guard();
    }

    #[test]
    fn m2_zero_public_protected() {
        super::m2_drill::test_impl::m2_zero_public_protected();
    }

    #[test]
    fn m2_replica_digest_identical() {
        super::m2_drill::test_impl::m2_replica_digest_identical();
    }

    #[test]
    fn m2_live_untouched() {
        super::m2_drill::test_impl::m2_live_untouched();
    }

    #[test]
    fn m2_blocked_read_275() {
        super::m2_drill::test_impl::m2_blocked_read_275();
    }

    #[test]
    fn m2_tombstones_datatomb() {
        super::m2_drill::test_impl::m2_tombstones_datatomb();
    }

    #[test]
    fn m2_withdraw_source_form() {
        super::m2_drill::test_impl::m2_withdraw_source_form();
    }

    #[test]
    fn m2_withdraw_via_exchange_verb() {
        super::m2_drill::test_impl::m2_withdraw_via_exchange_verb();
    }

    #[test]
    fn m2_terms_evidence_sha() {
        super::m2_drill::test_impl::m2_terms_evidence_sha();
    }

    #[test]
    fn m2_outcome_confirmed_harmful() {
        super::m2_drill::test_impl::m2_outcome_confirmed_harmful();
    }

    #[test]
    fn prop_m2_idempotence() {
        super::m2_drill::test_impl::prop_m2_idempotence();
    }

    #[test]
    fn prop_m2_closure_exactness() {
        super::m2_drill::test_impl::prop_m2_closure_exactness();
    }

    #[test]
    fn prop_m2_rebuild_determinism() {
        super::m2_drill::test_impl::prop_m2_rebuild_determinism();
    }
}
