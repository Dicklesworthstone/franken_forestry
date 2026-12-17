//! §33.8 Week-1 mirror sub-exit record builder and offline rehash verifier (`BD-114`,
//! `fforest-ingest::mirror::subexit`; `B3D-WP-03-10`, `-31`, `-48`, `-80`).
//!
//! Binds:
//! 1. `registries/m0_week1_mirror.toml` (`FMT-MIRROR-WEEK1-1`) by SHA-256, checking the exact
//!    nonempty partition `captured + pending == manifest_len` (every row once, no extras).
//! 2. `BD-109`'s `GATE-DATA-01` firewall record by `GateRecordId` (`Verdict::Pass` required).
//! 3. Offline rehash of every captured object (`mirror/` CAS for T1/T2 via `CasStore` + `verify`;
//!    `custody/` for protected/T3 objects strictly under `fforest-mirror` effective UID,
//!    refusing `FFOREST-REF-330` pre-I/O otherwise).
//! 4. Anti-stand-in checks: exact `canonical_url` and `release` match against manifest row,
//!    mirror-role receipt origin, and `synthetic: true` refused with `FFOREST-REF-259` (exit 8).
//! 5. Visible `Pending` rows carrying `FFOREST-REF-268` (exit 5, `retryable=true`) and held
//!    dependents.
//! 6. Staged `FMT-SNAP-1` snapshots (`witness: null`) for every capture of the sources behind
//!    the six M0 streams (`B3D-WP-03-11`, `-80`), with `Snapshot.sha256 == MirrorReceipt.content_sha256`
//!    and `ldaf.quarterly` carrying a non-empty vintage. Does NOT consume `BD-116` info sets
//!    (`info_set_coverage` stays empty here; coverage runs in `BD-119`).
//! 7. Distinct evidence sections: `capture` (steps 1–6), `pinned_queries` (digests only, never
//!    counted toward `captured`), and `gate_data_02` always `"not_run_here"`.
//! 8. Atomic P-8 canonical JSON write only when all checks pass.
//!
//! Confinement invariants: zero network calls, zero OS subprocess spawning, zero clocks,
//! zero protected payload bytes ever written into `mirror/`, snapshots, or the sub-exit record.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use fforest_core::assurance::Verdict;
use fforest_core::canonical::{self, Canonical, Value, obj};
use fforest_core::data_contract::MirrorReceipt;
use fforest_core::ids::{Digest32, GateRecordId, Sha256, SnapshotId};
use fforest_core::refusal::{REF_218, REF_240, REF_259, REF_267, REF_268, Refusal};
use fforest_core::sha256::sha256;
use fforest_core::snapshot::Snapshot;

use super::cas::CasStore;
use super::{ManifestRow, decode_week1_manifest_toml, mirror_role_check_uids};

/// Fixed evidence-separation marker for `gate_data_02` inside the Week-1 sub-exit record.
pub const GATE_DATA_02_NOT_RUN: &str = "not_run_here";

/// Canonical `registries/sources.toml` key for Louisiana LDAF quarterly price reports.
pub const LDAF_SOURCE_KEY: &str = "ldaf.quarterly";

mod roster;
use roster::Evidence;
pub use roster::Week1Roster;

fn ref_at(code: fforest_core::refusal::RefusalCode, loc: &str) -> Refusal {
    Refusal::at(code, loc).expect("owned refusal code with valid locator")
}

fn sanitize_loc(s: &str) -> String {
    let cleaned: String = s
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | '-') {
                c
            } else {
                '_'
            }
        })
        .collect();
    if cleaned.is_empty() {
        "row".to_owned()
    } else {
        cleaned
    }
}

/// Bound `BD-109` `GATE-DATA-01` firewall record reference.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FirewallBinding {
    pub gate_record_id: GateRecordId,
    pub verdict: Verdict,
}

/// Separate pinned-query evidence digest (e.g. `BD-099` `OPEN-DATA-1`/`7` query log).
/// Never re-run here and never counted toward `captured`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PinnedQueryRef {
    pub label: String,
    pub query_log_sha256: Sha256,
    pub manifest_sha256: Sha256,
}

/// One captured admission row offered to [`build_week1_subexit`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CapturedSubexitInput {
    /// Manifest row key this capture claims to satisfy.
    pub manifest_source_id: String,
    /// Manifest row release label this capture claims to satisfy.
    pub manifest_release: String,
    /// Actual recorded source id on the admission output (must equal `manifest_source_id`).
    pub source_id: String,
    /// Actual recorded release label (must equal `manifest_release`; else stand-in failure).
    pub release: String,
    /// Recorded canonical fetch URL (must equal manifest row's `url`).
    pub canonical_url: String,
    pub receipt: MirrorReceipt,
    pub receipt_digest: Digest32,
    /// `Some(root)` for T1/T2 payloads stored in `mirror/` CAS; MUST be `None` for protected rows.
    pub content_cas_root: Option<Digest32>,
    /// Required `mirror/` CAS root for public terms. Absent for protected rows.
    pub terms_cas_root: Option<Digest32>,
    /// Custody locator recorded in `mirror/` for protected rows (`None` for public T1/T2 rows).
    pub custody_locator: Option<String>,
    /// Relative path under `custody_root` to raw payload bytes (protected rows only).
    pub custody_payload_relpath: Option<String>,
    /// Relative path under `custody_root` to terms bytes (required for protected rows).
    pub custody_terms_relpath: Option<String>,
    pub protected: bool,
    pub synthetic: bool,
    pub vintage: String,
    /// True iff receipt traces to a `BD-115` or `BD-098` capture written by `fforest-mirror`.
    pub mirror_written: bool,
    pub max_bytes: u64,
}

/// One unavailable (`Pending` / `FFOREST-REF-268`) manifest row offered to [`build_week1_subexit`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PendingSubexitInput {
    pub source_id: String,
    pub release: String,
    pub refusal: Refusal,
    pub missed_release_event: String,
    pub held: Vec<String>,
}

/// One staged `FMT-SNAP-1` snapshot P-8 payload produced by `fforest data resolver snapshot`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StagedSnapshotInput {
    /// Manifest publisher. The snapshot itself names the reviewed catalog key.
    pub source_id: String,
    pub release: String,
    pub snapshot_p8: Vec<u8>,
}

/// Full input bundle for [`build_week1_subexit`].
#[derive(Clone, Debug)]
pub struct SubexitRequest {
    pub manifest_bytes: Vec<u8>,
    pub firewall: Option<FirewallBinding>,
    pub mirror_store_root: PathBuf,
    pub custody_root: PathBuf,
    pub expected_mirror_uid: u32,
    pub caller_euid: Option<u32>,
    pub roster: Week1Roster,
    pub captured: Vec<CapturedSubexitInput>,
    pub pending: Vec<PendingSubexitInput>,
    pub staged_snapshots: Vec<StagedSnapshotInput>,
    pub pinned_queries: Vec<PinnedQueryRef>,
    pub out_path: Option<PathBuf>,
    /// Only true inside the dedicated scratch fixture harness; live/real runs MUST keep `false`.
    pub allow_synthetic_fixture: bool,
}

/// Rehash mismatch counters required by `BD-114`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RehashCounts {
    pub cas_mismatches: u64,
    pub content_mismatches: u64,
    pub terms_mismatches: u64,
}

impl RehashCounts {
    pub const fn is_clean(self) -> bool {
        self.cas_mismatches == 0 && self.content_mismatches == 0 && self.terms_mismatches == 0
    }
}

/// One captured entry inside [`SubexitRecord`]. Contains digests and locators only — never raw
/// protected payload bytes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SubexitEntry {
    pub source_id: String,
    pub release: String,
    pub receipt_digest: Digest32,
    pub content_sha256: Sha256,
    pub terms_sha256: Sha256,
    /// `None` for protected objects (`B3D-WP-03-31`).
    pub cas_root: Option<Digest32>,
    /// `None` unless protected (`B3D-WP-03-31`).
    pub custody_locator: Option<String>,
    pub snapshot_id: Option<SnapshotId>,
    pub vintage: String,
}

/// One pending row inside [`SubexitRecord`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PendingRowRecord {
    pub source_id: String,
    pub release: String,
    pub code: String,
    pub missed_release_event: String,
    pub held: Vec<String>,
}

/// Info-set coverage slot (`[]` at `BD-114` per `B3D-WP-03-80`; populated in `BD-119`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InfoSetCoverageRow {
    pub sha256: Sha256,
    pub snapshot_id: Option<SnapshotId>,
}

/// Missing staged `FMT-SNAP-1` snapshot for a captured M0 stream source (`B3D-WP-03-80`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MissingStreamSnapshot {
    pub source_id: String,
    pub release: String,
    pub content_sha256: Sha256,
}

/// Canonical Week-1 mirror sub-exit record (`docs/delivery/m0_week1_subexit.json`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SubexitRecord {
    pub manifest_sha256: Sha256,
    pub manifest_len: u64,
    pub captured: u64,
    pub pending: u64,
    pub gate_data_01: GateRecordId,
    pub rehash: RehashCounts,
    pub entries: Vec<SubexitEntry>,
    pub info_set_coverage: Vec<InfoSetCoverageRow>,
    pub pending_rows: Vec<PendingRowRecord>,
    pub pinned_queries: Vec<PinnedQueryRef>,
    pub gate_data_02: String,
}

impl SubexitRecord {
    /// Encode as strict §30.6 P-8 canonical JSON bytes (sorted UTF-8 keys, compact, lowercase hex).
    pub fn to_p8(&self) -> Vec<u8> {
        let entries_val = Value::Array(
            self.entries
                .iter()
                .map(|e| {
                    obj([
                        ("cas_root", e.cas_root.to_value()),
                        ("content_sha256", e.content_sha256.to_value()),
                        ("custody_locator", e.custody_locator.to_value()),
                        ("receipt_digest", e.receipt_digest.to_value()),
                        ("release", e.release.to_value()),
                        ("snapshot_id", e.snapshot_id.to_value()),
                        ("source_id", e.source_id.to_value()),
                        ("terms_sha256", e.terms_sha256.to_value()),
                        ("vintage", e.vintage.to_value()),
                    ])
                })
                .collect(),
        );
        let coverage_val = Value::Array(
            self.info_set_coverage
                .iter()
                .map(|c| {
                    obj([
                        ("sha256", c.sha256.to_value()),
                        ("snapshot_id", c.snapshot_id.to_value()),
                    ])
                })
                .collect(),
        );
        let pending_val = Value::Array(
            self.pending_rows
                .iter()
                .map(|p| {
                    obj([
                        ("code", p.code.to_value()),
                        ("held", p.held.to_value()),
                        ("missed_release_event", p.missed_release_event.to_value()),
                        ("release", p.release.to_value()),
                        ("source_id", p.source_id.to_value()),
                    ])
                })
                .collect(),
        );
        let queries_val = Value::Array(
            self.pinned_queries
                .iter()
                .map(|q| {
                    obj([
                        ("label", q.label.to_value()),
                        ("manifest_sha256", q.manifest_sha256.to_value()),
                        ("query_log_sha256", q.query_log_sha256.to_value()),
                    ])
                })
                .collect(),
        );
        let rehash_val = obj([
            ("cas_mismatches", self.rehash.cas_mismatches.to_value()),
            (
                "content_mismatches",
                self.rehash.content_mismatches.to_value(),
            ),
            ("terms_mismatches", self.rehash.terms_mismatches.to_value()),
        ]);
        let v = obj([
            ("captured", self.captured.to_value()),
            ("entries", entries_val),
            ("gate_data_01", self.gate_data_01.to_value()),
            ("gate_data_02", self.gate_data_02.to_value()),
            ("info_set_coverage", coverage_val),
            ("manifest_len", self.manifest_len.to_value()),
            ("manifest_sha256", self.manifest_sha256.to_value()),
            ("pending", self.pending.to_value()),
            ("pending_rows", pending_val),
            ("pinned_queries", queries_val),
            ("rehash", rehash_val),
        ]);
        canonical::encode(&v).expect("valid SubexitRecord P-8")
    }

    /// SHA-256 of the canonical P-8 bytes (used for the `BD-009` close reason `output=<hex>`).
    pub fn sha256(&self) -> Sha256 {
        sha256(&self.to_p8())
    }
}

/// Full result returned by [`build_week1_subexit`].
#[derive(Clone, Debug)]
pub struct SubexitOutcome {
    /// `Some` strictly when every sub-exit check passed cleanly; `None` otherwise (no closed record).
    pub record: Option<SubexitRecord>,
    pub rehash: RehashCounts,
    pub missing_rows: Vec<(String, String)>,
    pub missing_stream_snapshots: Vec<MissingStreamSnapshot>,
    pub refusals: Vec<Refusal>,
    /// Always `0`: offline rehash never opens a network socket or re-fetches.
    pub network_requests: u64,
    /// Number of files read from `custody/` (always `0` when non-mirror euid triggers `330`).
    pub custody_files_read: u64,
}

impl SubexitOutcome {
    /// Conventional CLI exit code: `0` when a closed record was produced, `8` otherwise
    /// (or `7` if the only refusal is `330` role denial).
    pub fn exit_code(&self) -> u8 {
        if self.record.is_some() {
            0
        } else if !self.refusals.is_empty() && self.refusals.iter().all(|r| r.exit().0 == 7) {
            7
        } else {
            8
        }
    }
}

fn verify_relative_custody_path(root: &Path, rel: &str) -> Option<PathBuf> {
    if rel.is_empty() || rel.starts_with('/') || rel.contains('\\') {
        return None;
    }
    let rel_path = Path::new(rel);
    for comp in rel_path.components() {
        match comp {
            std::path::Component::Normal(_) => {}
            _ => return None,
        }
    }
    Some(root.join(rel_path))
}

struct RehashAccum {
    rehash: RehashCounts,
    refusals: Vec<Refusal>,
}

fn check_public_cas_object(
    store: &CasStore,
    root: Digest32,
    expected_sha: Sha256,
    max_bytes: u64,
    loc_tag: &str,
    is_terms: bool,
    acc: &mut RehashAccum,
) {
    let kind = if is_terms { "terms" } else { "content" };
    let loc = format!("mirror.subexit.{kind}.{loc_tag}");
    if !store.has_object(&root) {
        acc.refusals.push(ref_at(REF_267, &loc));
        return;
    }
    if let Err(r) = store.verify_root(root, max_bytes) {
        if is_terms {
            acc.rehash.terms_mismatches += 1;
        } else {
            acc.rehash.cas_mismatches += 1;
        }
        acc.refusals.push(ref_at(r.code(), &loc));
        return;
    }
    match store.get_bytes(root, max_bytes) {
        Ok(bytes) => {
            if sha256(&bytes) != expected_sha {
                if is_terms {
                    acc.rehash.terms_mismatches += 1;
                } else {
                    acc.rehash.content_mismatches += 1;
                }
                acc.refusals.push(ref_at(REF_218, &loc));
            }
        }
        Err(r) => {
            if is_terms {
                acc.rehash.terms_mismatches += 1;
            } else {
                acc.rehash.cas_mismatches += 1;
            }
            acc.refusals.push(ref_at(r.code(), &loc));
        }
    }
}

/// Build and verify the §33.8 Week-1 mirror sub-exit record offline (`BD-114`).
pub fn build_week1_subexit(req: &SubexitRequest) -> SubexitOutcome {
    let mut refusals = Vec::new();
    let mut rehash = RehashCounts::default();
    let mut missing_rows = Vec::new();
    let mut missing_stream_snapshots = Vec::new();
    let mut custody_files_read = 0u64;

    let manifest_sha256 = sha256(&req.manifest_bytes);
    let manifest_rows = match decode_week1_manifest_toml(&req.manifest_bytes).and_then(|rows| {
        // An inactive registry is valid TOML, but cannot establish a Week-1 capture.
        if rows.is_empty() {
            Err(ref_at(REF_218, "mirror.subexit.empty_manifest"))
        } else {
            Ok(rows)
        }
    }) {
        Ok(rows) => rows,
        Err(r) => {
            refusals.push(r);
            return SubexitOutcome {
                record: None,
                rehash,
                missing_rows,
                missing_stream_snapshots,
                refusals,
                network_requests: 0,
                custody_files_read,
            };
        }
    };

    let mut manifest_map: BTreeMap<(String, String), &ManifestRow> = BTreeMap::new();
    for row in &manifest_rows {
        let key = (row.source_id.clone(), row.release.clone());
        if manifest_map.insert(key.clone(), row).is_some() {
            refusals.push(ref_at(
                REF_218,
                &format!(
                    "mirror.subexit.duplicate_manifest_row.{}.{}",
                    sanitize_loc(&key.0),
                    sanitize_loc(&key.1)
                ),
            ));
        }
    }

    if req.roster.manifest != manifest_sha256 || !manifest_map.keys().eq(req.roster.releases.keys())
    {
        refusals.push(ref_at(REF_218, "mirror.subexit.roster_manifest_mismatch"));
    }

    // Step 2: Firewall binding (GATE-DATA-01 must exist and Pass).
    let gate_data_01 = match &req.firewall {
        Some(fw) if fw.verdict == Verdict::Pass => Some(fw.gate_record_id),
        Some(_) => {
            refusals.push(ref_at(REF_240, "mirror.subexit.gate_data_01_not_pass"));
            None
        }
        None => {
            refusals.push(ref_at(REF_240, "mirror.subexit.gate_data_01_missing"));
            None
        }
    };

    // Index staged FMT-SNAP-1 snapshots strictly validating witness == None.
    let mut snapshots_by_key: BTreeMap<(String, String), Snapshot> = BTreeMap::new();
    for st in &req.staged_snapshots {
        let tag = format!(
            "{}.{}",
            sanitize_loc(&st.source_id),
            sanitize_loc(&st.release)
        );
        match Snapshot::from_p8(&st.snapshot_p8) {
            Ok(snap) => {
                if snap.witness().is_some() {
                    refusals.push(ref_at(
                        REF_218,
                        &format!("mirror.subexit.snapshot_witness_not_null.{tag}"),
                    ));
                    continue;
                }
                let key = (st.source_id.clone(), st.release.clone());
                let binding = req.roster.releases.get(&key);
                if binding.is_none_or(|b| snap.source().as_str() != b.catalog)
                    || snap.release().as_str() != st.release
                {
                    refusals.push(ref_at(
                        REF_218,
                        &format!("mirror.subexit.snapshot_key_mismatch.{tag}"),
                    ));
                    continue;
                }
                if binding.is_none_or(|b| b.stream == "none") {
                    refusals.push(ref_at(
                        REF_218,
                        &format!("mirror.subexit.unexpected_non_stream_snapshot.{tag}"),
                    ));
                    continue;
                }
                if snapshots_by_key.insert(key, snap).is_some() {
                    refusals.push(ref_at(
                        REF_218,
                        &format!("mirror.subexit.duplicate_snapshot.{tag}"),
                    ));
                }
            }
            Err(_) => {
                refusals.push(ref_at(
                    REF_218,
                    &format!("mirror.subexit.snapshot_invalid_p8.{tag}"),
                ));
            }
        }
    }

    let store = CasStore::new(&req.mirror_store_root);
    let mut seen_keys: BTreeSet<(String, String)> = BTreeSet::new();
    let mut entries: Vec<SubexitEntry> = Vec::new();
    let mut pending_rows: Vec<PendingRowRecord> = Vec::new();

    // Sort inputs deterministically before processing.
    let mut cap_sorted: Vec<&CapturedSubexitInput> = req.captured.iter().collect();
    cap_sorted.sort_by(|a, b| {
        (a.manifest_source_id.as_str(), a.manifest_release.as_str())
            .cmp(&(b.manifest_source_id.as_str(), b.manifest_release.as_str()))
    });

    for cap in cap_sorted {
        let key = (cap.manifest_source_id.clone(), cap.manifest_release.clone());
        let loc_tag = format!("{}.{}", sanitize_loc(&key.0), sanitize_loc(&key.1));
        if !seen_keys.insert(key.clone()) {
            refusals.push(ref_at(
                REF_218,
                &format!("mirror.subexit.duplicate_entry.{loc_tag}"),
            ));
            continue;
        }
        let Some(mrow) = manifest_map.get(&key) else {
            refusals.push(ref_at(
                REF_218,
                &format!("mirror.subexit.unlisted_capture.{loc_tag}"),
            ));
            continue;
        };

        // Step 4: No silent stand-ins.
        if cap.synthetic && !req.allow_synthetic_fixture {
            refusals.push(ref_at(
                REF_259,
                &format!("mirror.subexit.synthetic_standin.{loc_tag}"),
            ));
        }
        if !cap.mirror_written {
            refusals.push(ref_at(
                REF_218,
                &format!("mirror.subexit.non_mirror_origin.{loc_tag}"),
            ));
        }
        if cap.source_id != mrow.source_id || cap.release != mrow.release {
            refusals.push(ref_at(
                REF_218,
                &format!("mirror.subexit.edition_standin.{loc_tag}"),
            ));
        }
        if cap.canonical_url != mrow.url {
            refusals.push(ref_at(
                REF_218,
                &format!("mirror.subexit.url_standin.{loc_tag}"),
            ));
        }
        if cap.source_id == LDAF_SOURCE_KEY && cap.vintage.trim().is_empty() {
            refusals.push(ref_at(
                REF_218,
                &format!("mirror.subexit.ldaf_missing_vintage.{loc_tag}"),
            ));
        }

        let Some(binding) = req.roster.releases.get(&key) else {
            refusals.push(ref_at(REF_218, "mirror.subexit.missing_binding"));
            continue;
        };
        if cap.vintage != binding.vintage || cap.protected != binding.protected {
            refusals.push(ref_at(
                REF_218,
                &format!("mirror.subexit.binding_mismatch.{loc_tag}"),
            ));
        }
        let receipt = canonical::encode(&cap.receipt.to_value()).ok();
        if cap.receipt.source_id != mrow.source_id
            || cap.receipt.validate().is_err()
            || !matches!((&binding.evidence, receipt.as_deref()),
                (Evidence::Receipt(expected), Some(bytes))
                    if sha256(bytes) == *expected && CasStore::compute_root(bytes).ok() == Some(cap.receipt_digest))
        {
            refusals.push(ref_at(
                REF_218,
                &format!("mirror.subexit.receipt_mismatch.{loc_tag}"),
            ));
        }
        let is_protected = binding.protected || cap.protected || mrow.protected;
        if is_protected {
            // B3D-WP-03-31: protected payloads NEVER sit in mirror/ CAS.
            if cap.content_cas_root.is_some() || cap.terms_cas_root.is_some() {
                refusals.push(ref_at(
                    REF_218,
                    &format!("mirror.subexit.protected_in_mirror_cas.{loc_tag}"),
                ));
            }
            if cap
                .custody_locator
                .as_deref()
                .is_none_or(|s| s.trim().is_empty())
            {
                refusals.push(ref_at(
                    REF_218,
                    &format!("mirror.subexit.missing_custody_locator.{loc_tag}"),
                ));
            }
            // Check effective UID BEFORE opening any custody/ byte (B3D-WP-03-48).
            if let Err(r330) = mirror_role_check_uids(req.caller_euid, req.expected_mirror_uid) {
                refusals.push(r330);
            } else {
                match cap
                    .custody_payload_relpath
                    .as_deref()
                    .and_then(|rel| verify_relative_custody_path(&req.custody_root, rel))
                {
                    None => refusals.push(ref_at(
                        REF_267,
                        &format!("mirror.subexit.custody_payload_missing.{loc_tag}"),
                    )),
                    Some(path) => match fs::read(&path) {
                        Ok(bytes) => {
                            custody_files_read += 1;
                            if sha256(&bytes) != cap.receipt.content_sha256 {
                                rehash.content_mismatches += 1;
                                refusals.push(ref_at(
                                    REF_218,
                                    &format!("mirror.subexit.custody_content_mismatch.{loc_tag}"),
                                ));
                            }
                            if let Ok(computed_root) = CasStore::compute_root(&bytes)
                                && store.has_object(&computed_root)
                            {
                                refusals.push(ref_at(
                                    REF_218,
                                    &format!("mirror.subexit.protected_leaked_to_mirror.{loc_tag}"),
                                ));
                            }
                        }
                        Err(_) => refusals.push(ref_at(
                            REF_267,
                            &format!("mirror.subexit.custody_payload_unreadable.{loc_tag}"),
                        )),
                    },
                }

                if let Some(trel) = cap.custody_terms_relpath.as_deref() {
                    match verify_relative_custody_path(&req.custody_root, trel) {
                        None => refusals.push(ref_at(
                            REF_267,
                            &format!("mirror.subexit.custody_terms_missing.{loc_tag}"),
                        )),
                        Some(tpath) => match fs::read(&tpath) {
                            Ok(tbytes) => {
                                custody_files_read += 1;
                                if sha256(&tbytes) != cap.receipt.terms_sha256 {
                                    rehash.terms_mismatches += 1;
                                    refusals.push(ref_at(
                                        REF_218,
                                        &format!("mirror.subexit.custody_terms_mismatch.{loc_tag}"),
                                    ));
                                }
                            }
                            Err(_) => refusals.push(ref_at(
                                REF_267,
                                &format!("mirror.subexit.custody_terms_unreadable.{loc_tag}"),
                            )),
                        },
                    }
                } else {
                    refusals.push(ref_at(
                        REF_267,
                        &format!("mirror.subexit.custody_terms_missing.{loc_tag}"),
                    ));
                }
            }
        } else {
            if cap.custody_locator.is_some() {
                refusals.push(ref_at(
                    REF_218,
                    &format!("mirror.subexit.unexpected_custody_locator.{loc_tag}"),
                ));
            }
            let mut acc = RehashAccum {
                rehash,
                refusals: std::mem::take(&mut refusals),
            };
            match cap.content_cas_root {
                Some(root) => check_public_cas_object(
                    &store,
                    root,
                    cap.receipt.content_sha256,
                    cap.max_bytes,
                    &loc_tag,
                    false,
                    &mut acc,
                ),
                None => acc.refusals.push(ref_at(
                    REF_267,
                    &format!("mirror.subexit.missing_cas_root.{loc_tag}"),
                )),
            }
            if let Some(troot) = cap.terms_cas_root {
                check_public_cas_object(
                    &store,
                    troot,
                    cap.receipt.terms_sha256,
                    cap.max_bytes,
                    &loc_tag,
                    true,
                    &mut acc,
                );
            } else {
                acc.refusals.push(ref_at(
                    REF_267,
                    &format!("mirror.subexit.missing_terms_root.{loc_tag}"),
                ));
            }
            rehash = acc.rehash;
            refusals = acc.refusals;
        }

        // Verify receipt terms match manifest row terms.
        if cap.receipt.terms_sha256 != mrow.terms_sha256 {
            rehash.terms_mismatches += 1;
            refusals.push(ref_at(
                REF_218,
                &format!("mirror.subexit.terms_manifest_mismatch.{loc_tag}"),
            ));
        }

        // Step 6: Stream-source FMT-SNAP-1 staging check (B3D-WP-03-10, -80).
        let snapshot_id = if binding.stream != "none" {
            match snapshots_by_key.remove(&key) {
                Some(snap) => {
                    if snap.sha256() != cap.receipt.content_sha256 {
                        refusals.push(ref_at(
                            REF_218,
                            &format!("mirror.subexit.snapshot_sha_mismatch.{loc_tag}"),
                        ));
                        None
                    } else if snap.terms_sha256() != cap.receipt.terms_sha256 {
                        refusals.push(ref_at(
                            REF_218,
                            &format!("mirror.subexit.snapshot_terms_mismatch.{loc_tag}"),
                        ));
                        None
                    } else if cap.source_id == LDAF_SOURCE_KEY
                        && snap.vintage().tag.trim().is_empty()
                    {
                        refusals.push(ref_at(
                            REF_218,
                            &format!("mirror.subexit.ldaf_snapshot_vintage_empty.{loc_tag}"),
                        ));
                        None
                    } else if snap.vintage().tag != cap.vintage {
                        refusals.push(ref_at(
                            REF_218,
                            &format!("mirror.subexit.snapshot_vintage_mismatch.{loc_tag}"),
                        ));
                        None
                    } else {
                        Some(snap.id())
                    }
                }
                None => {
                    missing_stream_snapshots.push(MissingStreamSnapshot {
                        source_id: cap.source_id.clone(),
                        release: cap.release.clone(),
                        content_sha256: cap.receipt.content_sha256,
                    });
                    None
                }
            }
        } else {
            None
        };

        entries.push(SubexitEntry {
            source_id: cap.source_id.clone(),
            release: cap.release.clone(),
            receipt_digest: cap.receipt_digest,
            content_sha256: cap.receipt.content_sha256,
            terms_sha256: cap.receipt.terms_sha256,
            cas_root: if is_protected {
                None
            } else {
                cap.content_cas_root
            },
            custody_locator: if is_protected {
                cap.custody_locator.clone()
            } else {
                None
            },
            snapshot_id,
            vintage: cap.vintage.clone(),
        });
    }

    // A snapshot for a pending or unlisted release must not vanish from the record silently.
    for (source, release) in snapshots_by_key.keys() {
        let tag = format!("{}.{}", sanitize_loc(source), sanitize_loc(release));
        refusals.push(ref_at(
            REF_218,
            &format!("mirror.subexit.unmatched_snapshot.{tag}"),
        ));
    }

    // Step 5: Pending rows (FFOREST-REF-268, exit 5, retryable=true).
    let mut pend_sorted: Vec<&PendingSubexitInput> = req.pending.iter().collect();
    pend_sorted.sort_by(|a, b| {
        (a.source_id.as_str(), a.release.as_str()).cmp(&(b.source_id.as_str(), b.release.as_str()))
    });
    for pend in pend_sorted {
        let key = (pend.source_id.clone(), pend.release.clone());
        let loc_tag = format!("{}.{}", sanitize_loc(&key.0), sanitize_loc(&key.1));
        if !seen_keys.insert(key.clone()) {
            refusals.push(ref_at(
                REF_218,
                &format!("mirror.subexit.duplicate_entry.{loc_tag}"),
            ));
            continue;
        }
        if !manifest_map.contains_key(&key) {
            refusals.push(ref_at(
                REF_218,
                &format!("mirror.subexit.unlisted_pending.{loc_tag}"),
            ));
            continue;
        }
        if pend.refusal.code() != REF_268 || pend.refusal.exit().0 != 5 || !pend.refusal.retryable()
        {
            refusals.push(ref_at(
                REF_218,
                &format!("mirror.subexit.pending_not_268.{loc_tag}"),
            ));
            continue;
        }
        let mut held = pend.held.clone();
        held.sort();
        if req.roster.releases.get(&key).is_none_or(|b| {
            held != b.held
                || !matches!(&b.evidence, Evidence::Pending(reason)
                if !reason.trim().is_empty() && *reason == pend.missed_release_event)
        }) {
            refusals.push(ref_at(
                REF_218,
                &format!("mirror.subexit.pending_mismatch.{loc_tag}"),
            ));
            continue;
        }
        pending_rows.push(PendingRowRecord {
            source_id: pend.source_id.clone(),
            release: pend.release.clone(),
            code: "FFOREST-REF-268".to_owned(),
            missed_release_event: pend.missed_release_event.clone(),
            held,
        });
    }

    // Step 1 identity check: every manifest row must appear in captured or pending.
    for key in manifest_map.keys() {
        if !seen_keys.contains(key) {
            missing_rows.push(key.clone());
            refusals.push(ref_at(
                REF_218,
                &format!(
                    "mirror.subexit.missing_manifest_row.{}.{}",
                    sanitize_loc(&key.0),
                    sanitize_loc(&key.1)
                ),
            ));
        }
    }

    let manifest_len = manifest_rows.len() as u64;
    let captured_count = entries.len() as u64;
    let pending_count = pending_rows.len() as u64;
    if captured_count + pending_count != manifest_len {
        refusals.push(ref_at(REF_218, "mirror.subexit.partition_identity_failed"));
    }

    if !missing_stream_snapshots.is_empty() {
        for ms in &missing_stream_snapshots {
            refusals.push(ref_at(
                REF_267,
                &format!(
                    "mirror.subexit.missing_stream_snapshot.{}.{}",
                    sanitize_loc(&ms.source_id),
                    sanitize_loc(&ms.release)
                ),
            ));
        }
    }

    let Some(gate_id) = gate_data_01 else {
        return SubexitOutcome {
            record: None,
            rehash,
            missing_rows,
            missing_stream_snapshots,
            refusals,
            network_requests: 0,
            custody_files_read,
        };
    };

    if !refusals.is_empty() || !rehash.is_clean() || !missing_rows.is_empty() {
        return SubexitOutcome {
            record: None,
            rehash,
            missing_rows,
            missing_stream_snapshots,
            refusals,
            network_requests: 0,
            custody_files_read,
        };
    }

    let mut pinned_queries = req.pinned_queries.clone();
    pinned_queries.sort_by(|a, b| a.label.as_bytes().cmp(b.label.as_bytes()));

    let record = SubexitRecord {
        manifest_sha256,
        manifest_len,
        captured: captured_count,
        pending: pending_count,
        gate_data_01: gate_id,
        rehash,
        entries,
        info_set_coverage: Vec::new(),
        pending_rows,
        pinned_queries,
        gate_data_02: GATE_DATA_02_NOT_RUN.to_owned(),
    };

    if let Some(out_path) = &req.out_path {
        if let Some(parent) = out_path.parent()
            && fs::create_dir_all(parent).is_err()
        {
            refusals.push(ref_at(REF_218, "mirror.subexit.output_mkdir"));
            return SubexitOutcome {
                record: None,
                rehash,
                missing_rows,
                missing_stream_snapshots,
                refusals,
                network_requests: 0,
                custody_files_read,
            };
        }
        let tmp = out_path.with_extension("json.tmp");
        let p8 = record.to_p8();
        if fs::write(&tmp, &p8).is_err() || fs::rename(&tmp, out_path).is_err() {
            let _ = fs::remove_file(&tmp);
            refusals.push(ref_at(REF_218, "mirror.subexit.output_write"));
            return SubexitOutcome {
                record: None,
                rehash,
                missing_rows,
                missing_stream_snapshots,
                refusals,
                network_requests: 0,
                custody_files_read,
            };
        }
    }

    SubexitOutcome {
        record: Some(record),
        rehash,
        missing_rows,
        missing_stream_snapshots,
        refusals,
        network_requests: 0,
        custody_files_read,
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicU64, Ordering};

    use fforest_core::ids::{PersonId, Principal, ReleaseId, RoleId, SourceId, WitnessDigest};
    use fforest_core::refusal::REF_330;
    use fforest_core::time::{ForestTime, TimeBounds, TimeEvidence, TimeSource, VintageRef};

    use super::*;

    static TMP_SEQ: AtomicU64 = AtomicU64::new(0);
    const MIRROR_UID: u32 = 9001;
    const AGENT_UID: u32 = 1000;
    const PROTECTED_SENTINEL: &[u8] = b"PROTECTED_T3_TTPT_SECRET_PAYLOAD_998877665544";

    struct FixtureEnv {
        root: PathBuf,
        req: SubexitRequest,
        public_payload_root: Digest32,
        public_terms_root: Digest32,
    }

    impl Drop for FixtureEnv {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.root);
        }
    }

    fn fresh_root(tag: &str) -> PathBuf {
        let n = TMP_SEQ.fetch_add(1, Ordering::Relaxed);
        let dir =
            std::env::temp_dir().join(format!("fforest-subexit-{tag}-{}-{n}", std::process::id()));
        fs::create_dir_all(&dir).expect("mkdir temp");
        dir
    }

    fn sample_time() -> TimeBounds {
        TimeBounds {
            lo: ForestTime::from_micros(1_772_323_200_000_000),
            hi: ForestTime::from_micros(1_772_323_205_000_000),
            evidence: TimeEvidence {
                source: TimeSource::HostClock,
                receipt: None,
            },
        }
    }

    fn make_receipt(source_id: &str, payload: &[u8], terms: &[u8]) -> MirrorReceipt {
        MirrorReceipt {
            source_id: source_id.to_owned(),
            tool: "curl".to_owned(),
            argv: vec!["--fail".into(), "--silent".into()],
            http_status: 200,
            headers_sha256: sha256(b"HTTP/2 200\r\n"),
            body_bytes: payload.len() as u64,
            content_sha256: sha256(payload),
            terms_sha256: sha256(terms),
            members: Vec::new(),
            retrieved: sample_time(),
        }
    }

    fn make_snapshot_p8(
        source_id: &str,
        release: &str,
        vintage_tag: &str,
        payload_sha: Sha256,
        terms_sha: Sha256,
    ) -> Vec<u8> {
        let sid = SourceId::new(source_id).expect("valid source id");
        let snap = Snapshot::new(
            sid.clone(),
            VintageRef {
                source: sid,
                tag: vintage_tag.to_owned(),
            },
            ReleaseId::new(release).expect("valid release"),
            sample_time(),
            payload_sha,
            ForestTime::from_micros(1_772_323_210_000_000),
            terms_sha,
            Principal::Human {
                person: PersonId::new("mirror-op").unwrap(),
                role: RoleId::new("fforest-mirror").unwrap(),
            },
        )
        .expect("valid snapshot");
        snap.p8_bytes()
    }

    /// Build a 6-row Week-1 manifest fixture (4 captured: 2 public stream sources incl.
    /// `ldaf.quarterly`, 1 protected T3 stream source `tx.ttpt.quarterly`, 1 public non-stream
    /// source `usfs.lcms`; plus 2 Pending/268 rows).
    fn build_fixture(tag: &str) -> FixtureEnv {
        let root = fresh_root(tag);
        let mirror_root = root.join("mirror");
        let custody_root = root.join("custody");
        fs::create_dir_all(&custody_root).unwrap();
        let store = CasStore::new(&mirror_root);

        let terms_ldaf = b"LDAF public domain terms v1";
        let terms_bls = b"BLS public domain terms v1";
        let terms_ttpt = b"TTPT T3 subscriber terms v1";
        let terms_lcms = b"USFS LCMS CC0 terms v1";
        let terms_p1 = b"GHGRP terms v1";
        let terms_p2 = b"SSURGO terms v1";

        let manifest = format!(
            concat!(
                "[[source]]\nsource_id = \"ldaf.quarterly\"\nurl = \"https://www.ldaf.la.gov/q1-2026.pdf\"\nrelease = \"2026Q1\"\nterms_sha256 = \"{}\"\nprotected = false\n",
                "[[source]]\nsource_id = \"bls.wpu0811\"\nurl = \"https://api.bls.gov/wpu0811-2026-02.json\"\nrelease = \"2026-02\"\nterms_sha256 = \"{}\"\nprotected = false\n",
                "[[source]]\nsource_id = \"tx.ttpt.quarterly\"\nurl = \"https://tfsweb.tamu.edu/ttpt-2026q1.pdf\"\nrelease = \"2026Q1\"\nterms_sha256 = \"{}\"\nprotected = true\n",
                "[[source]]\nsource_id = \"usfs.lcms\"\nurl = \"https://data.fs.usda.gov/lcms-v2025-11.tif\"\nrelease = \"v2025-11\"\nterms_sha256 = \"{}\"\nprotected = false\n",
                "[[source]]\nsource_id = \"epa.ghgrp.aa\"\nurl = \"https://enviro.epa.gov/ghgrp-aa-2025.csv\"\nrelease = \"2025\"\nterms_sha256 = \"{}\"\nprotected = false\n",
                "[[source]]\nsource_id = \"nrcs.ssurgo.tx403\"\nurl = \"https://sdmdataaccess.nrcs.usda.gov/tx403.gpkg\"\nrelease = \"FY2026\"\nterms_sha256 = \"{}\"\nprotected = false\n",
            ),
            sha256(terms_ldaf),
            sha256(terms_bls),
            sha256(terms_ttpt),
            sha256(terms_lcms),
            sha256(terms_p1),
            sha256(terms_p2),
        );

        let ldaf_bytes = b"LDAF quarterly sawtimber report Q1 2026";
        let bls_bytes = b"{\"series\":\"WPU0811\",\"value\":248.3}";
        let lcms_bytes = b"LCMS raster tile bytes v2025-11";

        let ldaf_root = store.put_bytes(ldaf_bytes).unwrap();
        let ldaf_troot = store.put_bytes(terms_ldaf).unwrap();
        let bls_root = store.put_bytes(bls_bytes).unwrap();
        let bls_troot = store.put_bytes(terms_bls).unwrap();
        let lcms_root = store.put_bytes(lcms_bytes).unwrap();
        let lcms_troot = store.put_bytes(terms_lcms).unwrap();

        fs::create_dir_all(custody_root.join("tx.ttpt.quarterly")).unwrap();
        fs::write(
            custody_root.join("tx.ttpt.quarterly/2026Q1.bin"),
            PROTECTED_SENTINEL,
        )
        .unwrap();
        fs::write(
            custody_root.join("tx.ttpt.quarterly/2026Q1.terms"),
            terms_ttpt,
        )
        .unwrap();

        let rec_ldaf = make_receipt("ldaf.quarterly", ldaf_bytes, terms_ldaf);
        let rec_bls = make_receipt("bls.wpu0811", bls_bytes, terms_bls);
        let rec_ttpt = make_receipt("tx.ttpt.quarterly", PROTECTED_SENTINEL, terms_ttpt);
        let rec_lcms = make_receipt("usfs.lcms", lcms_bytes, terms_lcms);

        let receipt_root = |r: &MirrorReceipt| {
            CasStore::compute_root(&canonical::encode(&r.to_value()).unwrap()).unwrap()
        };
        let captured = vec![
            CapturedSubexitInput {
                manifest_source_id: "ldaf.quarterly".into(),
                manifest_release: "2026Q1".into(),
                source_id: "ldaf.quarterly".into(),
                release: "2026Q1".into(),
                canonical_url: "https://www.ldaf.la.gov/q1-2026.pdf".into(),
                receipt: rec_ldaf.clone(),
                receipt_digest: receipt_root(&rec_ldaf),
                content_cas_root: Some(ldaf_root),
                terms_cas_root: Some(ldaf_troot),
                custody_locator: None,
                custody_payload_relpath: None,
                custody_terms_relpath: None,
                protected: false,
                synthetic: false,
                vintage: "2026Q1-first".into(),
                mirror_written: true,
                max_bytes: 1024 * 1024,
            },
            CapturedSubexitInput {
                manifest_source_id: "bls.wpu0811".into(),
                manifest_release: "2026-02".into(),
                source_id: "bls.wpu0811".into(),
                release: "2026-02".into(),
                canonical_url: "https://api.bls.gov/wpu0811-2026-02.json".into(),
                receipt: rec_bls.clone(),
                receipt_digest: receipt_root(&rec_bls),
                content_cas_root: Some(bls_root),
                terms_cas_root: Some(bls_troot),
                custody_locator: None,
                custody_payload_relpath: None,
                custody_terms_relpath: None,
                protected: false,
                synthetic: false,
                vintage: "2026-02-prelim".into(),
                mirror_written: true,
                max_bytes: 1024 * 1024,
            },
            CapturedSubexitInput {
                manifest_source_id: "tx.ttpt.quarterly".into(),
                manifest_release: "2026Q1".into(),
                source_id: "tx.ttpt.quarterly".into(),
                release: "2026Q1".into(),
                canonical_url: "https://tfsweb.tamu.edu/ttpt-2026q1.pdf".into(),
                receipt: rec_ttpt.clone(),
                receipt_digest: receipt_root(&rec_ttpt),
                content_cas_root: None,
                terms_cas_root: None,
                custody_locator: Some("custody://tx.ttpt.quarterly/2026Q1".into()),
                custody_payload_relpath: Some("tx.ttpt.quarterly/2026Q1.bin".into()),
                custody_terms_relpath: Some("tx.ttpt.quarterly/2026Q1.terms".into()),
                protected: true,
                synthetic: false,
                vintage: "2026Q1".into(),
                mirror_written: true,
                max_bytes: 1024 * 1024,
            },
            CapturedSubexitInput {
                manifest_source_id: "usfs.lcms".into(),
                manifest_release: "v2025-11".into(),
                source_id: "usfs.lcms".into(),
                release: "v2025-11".into(),
                canonical_url: "https://data.fs.usda.gov/lcms-v2025-11.tif".into(),
                receipt: rec_lcms,
                receipt_digest: receipt_root(&rec_lcms),
                content_cas_root: Some(lcms_root),
                terms_cas_root: Some(lcms_troot),
                custody_locator: None,
                custody_payload_relpath: None,
                custody_terms_relpath: None,
                protected: false,
                synthetic: false,
                vintage: "v2025-11".into(),
                mirror_written: true,
                max_bytes: 1024 * 1024,
            },
        ];

        let pending = vec![
            PendingSubexitInput {
                source_id: "epa.ghgrp.aa".into(),
                release: "2025".into(),
                refusal: ref_at(REF_268, "mirror.fetch.ghgrp"),
                missed_release_event: "endpoint_503".into(),
                held: vec!["BD-110".into(), "BD-130".into()],
            },
            PendingSubexitInput {
                source_id: "nrcs.ssurgo.tx403".into(),
                release: "FY2026".into(),
                refusal: ref_at(REF_268, "mirror.fetch.ssurgo"),
                missed_release_event: "unverified_url".into(),
                held: vec!["BD-110".into(), "BD-113".into(), "BD-130".into()],
            },
        ];

        let staged_snapshots = vec![
            StagedSnapshotInput {
                source_id: "ldaf.quarterly".into(),
                release: "2026Q1".into(),
                snapshot_p8: make_snapshot_p8(
                    "ldaf.quarterly",
                    "2026Q1",
                    "2026Q1-first",
                    rec_ldaf.content_sha256,
                    rec_ldaf.terms_sha256,
                ),
            },
            StagedSnapshotInput {
                source_id: "bls.wpu0811".into(),
                release: "2026-02".into(),
                snapshot_p8: make_snapshot_p8(
                    "bls.wpu0811",
                    "2026-02",
                    "2026-02-prelim",
                    rec_bls.content_sha256,
                    rec_bls.terms_sha256,
                ),
            },
            StagedSnapshotInput {
                source_id: "tx.ttpt.quarterly".into(),
                release: "2026Q1".into(),
                snapshot_p8: make_snapshot_p8(
                    "tx.ttpt.quarterly",
                    "2026Q1",
                    "2026Q1",
                    rec_ttpt.content_sha256,
                    rec_ttpt.terms_sha256,
                ),
            },
        ];

        // Smaller than the six-stream launch population. Only private unit fixtures can
        // construct this reduced roster. Production uses Week1Roster::from_handoff.
        let mut roster = Week1Roster {
            manifest: sha256(manifest.as_bytes()),
            releases: BTreeMap::new(),
        };
        for (cap, stream) in captured.iter().zip([
            "la.ldaf.pine_saw",
            "bls.ppi.wpu0811",
            "tx.ttpt.pine_saw",
            "none",
        ]) {
            roster.releases.insert(
                (cap.source_id.clone(), cap.release.clone()),
                roster::Binding {
                    catalog: cap.source_id.clone(),
                    terms: cap.receipt.terms_sha256,
                    status_sha256: sha256(b"unit fixture without raw store"),
                    stream: stream.into(),
                    vintage: cap.vintage.clone(),
                    protected: cap.protected,
                    held: vec!["BD-110".into()],
                    evidence: Evidence::Receipt(sha256(
                        &canonical::encode(&cap.receipt.to_value()).unwrap(),
                    )),
                },
            );
        }
        for p in &pending {
            roster.releases.insert(
                (p.source_id.clone(), p.release.clone()),
                roster::Binding {
                    catalog: p.source_id.clone(),
                    terms: sha256(b"unused pending fixture"),
                    status_sha256: sha256(b"unit fixture without raw store"),
                    stream: "none".into(),
                    vintage: p.release.clone(),
                    protected: false,
                    held: p.held.clone(),
                    evidence: Evidence::Pending(p.missed_release_event.clone()),
                },
            );
        }

        let req = SubexitRequest {
            manifest_bytes: manifest.into_bytes(),
            firewall: Some(FirewallBinding {
                gate_record_id: Digest32([0xab; 32]),
                verdict: Verdict::Pass,
            }),
            mirror_store_root: mirror_root,
            custody_root,
            expected_mirror_uid: MIRROR_UID,
            caller_euid: Some(MIRROR_UID),
            roster,
            captured,
            pending,
            staged_snapshots,
            pinned_queries: vec![PinnedQueryRef {
                label: "open-data-1-tx-la".into(),
                query_log_sha256: sha256(b"query-log-json"),
                manifest_sha256: sha256(b"SHA256SUMS"),
            }],
            out_path: Some(root.join("out/m0_week1_subexit.json")),
            allow_synthetic_fixture: false,
        };

        FixtureEnv {
            root,
            req,
            public_payload_root: ldaf_root,
            public_terms_root: ldaf_troot,
        }
    }

    fn dir_contains_subslice(dir: &Path, needle: &[u8]) -> bool {
        let Ok(entries) = fs::read_dir(dir) else {
            return false;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                if dir_contains_subslice(&path, needle) {
                    return true;
                }
            } else if let Ok(bytes) = fs::read(&path)
                && bytes.windows(needle.len()).any(|w| w == needle)
            {
                return true;
            }
        }
        false
    }

    #[test]
    fn identity_holds() {
        let mut env = build_fixture("identity");
        let ok = build_week1_subexit(&env.req);
        let rec = ok.record.as_ref().expect("clean fixture succeeds");
        assert_eq!(rec.manifest_len, 6);
        assert_eq!(rec.captured, 4);
        assert_eq!(rec.pending, 2);
        assert_eq!(rec.captured + rec.pending, rec.manifest_len);
        assert_eq!(ok.exit_code(), 0);

        // Removing one entry fails exit 8 naming the missing row.
        env.req.pending.pop();
        let bad = build_week1_subexit(&env.req);
        assert!(bad.record.is_none());
        assert_eq!(bad.exit_code(), 8);
        assert_eq!(
            bad.missing_rows,
            vec![("nrcs.ssurgo.tx403".to_owned(), "FY2026".to_owned())]
        );
    }

    #[test]
    fn empty_manifest_cannot_complete_the_partition() {
        let mut env = build_fixture("empty-manifest");
        env.req.out_path = None;
        env.req.captured.clear();
        env.req.pending.clear();
        env.req.staged_snapshots.clear();
        for bytes in [b"".as_slice(), b"# No approved sources yet\n"] {
            env.req.manifest_bytes = bytes.to_vec();
            let outcome = build_week1_subexit(&env.req);
            assert!(outcome.record.is_none());
            assert!(outcome.refusals.iter().any(|r| r.code() == REF_218));
            assert_eq!(outcome.exit_code(), 8);
        }
    }

    fn add_unlisted_snapshot(req: &mut SubexitRequest) {
        let mut extra = req.staged_snapshots[0].clone();
        extra.release = "extra-release".into();
        extra.snapshot_p8 = make_snapshot_p8(
            &extra.source_id,
            &extra.release,
            "extra-vintage",
            sha256(b"other issue"),
            sha256(b"other terms"),
        );
        req.staged_snapshots.push(extra);
    }

    #[test]
    fn unlisted_release_cannot_supply_an_extra_snapshot() {
        let mut env = build_fixture("extra-release");
        add_unlisted_snapshot(&mut env.req);
        let outcome = build_week1_subexit(&env.req);
        assert!(outcome.record.is_none());
        assert!(outcome.refusals.iter().any(|r| r.code() == REF_218));
        assert!(!env.req.out_path.as_ref().unwrap().exists());
    }

    #[test]
    fn equal_bytes_do_not_excuse_a_different_vintage() {
        let mut env = build_fixture("other-vintage");
        let path = env.req.out_path.as_ref().unwrap();
        let original = build_week1_subexit(&env.req).record.unwrap().to_p8();
        env.req
            .captured
            .iter_mut()
            .find(|c| c.source_id == LDAF_SOURCE_KEY)
            .unwrap()
            .vintage = "2026Q1-revised".into();
        let bad = build_week1_subexit(&env.req);
        assert!(bad.record.is_none());
        assert!(bad.refusals.iter().any(|r| r.code() == REF_218));
        assert_eq!(fs::read(path).unwrap(), original);
    }

    fn move_bls_to_pending(req: &mut SubexitRequest) {
        let index = req
            .captured
            .iter()
            .position(|c| c.source_id == "bls.wpu0811")
            .unwrap();
        let moved = req.captured.remove(index);
        req.roster
            .releases
            .get_mut(&(moved.source_id.clone(), moved.release.clone()))
            .unwrap()
            .evidence = Evidence::Pending("moved_pending".into());
        req.pending.push(PendingSubexitInput {
            source_id: moved.source_id,
            release: moved.release,
            refusal: ref_at(REF_268, "mirror.fetch.bls"),
            missed_release_event: "moved_pending".into(),
            held: vec!["BD-110".into()],
        });
    }

    #[test]
    fn pending_stream_cannot_retain_a_snapshot() {
        let mut env = build_fixture("pending-stream");
        move_bls_to_pending(&mut env.req);
        let bad = build_week1_subexit(&env.req);
        assert!(bad.record.is_none());
        assert!(bad.refusals.iter().any(|r| r.code() == REF_218));
        env.req
            .staged_snapshots
            .retain(|s| s.source_id != "bls.wpu0811");
        let record = build_week1_subexit(&env.req)
            .record
            .expect("valid pending stream");
        assert_eq!((record.captured, record.pending), (3, 3));
    }

    fn replay_case(name: &str, req: &SubexitRequest, expected: u16) -> String {
        let path = req.out_path.as_ref().unwrap();
        let read = || match fs::read(path) {
            Ok(bytes) => Some(bytes),
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => None,
            Err(err) => panic!("{name}: {err}"),
        };
        let digest = |bytes: &Option<Vec<u8>>| {
            bytes
                .as_ref()
                .map_or_else(|| "absent".to_owned(), |b| sha256(b).to_hex())
        };
        let before = read();
        let outcome = build_week1_subexit(req);
        let after = read();
        let observed = match outcome.refusals.as_slice() {
            [] => 0,
            [r] => r.code().0,
            _ => panic!("{name}: unexpected additional refusals"),
        };
        assert_eq!(observed, expected, "{name}");
        if expected == 0 {
            assert_eq!(outcome.exit_code(), 0);
            assert_eq!(after, Some(outcome.record.unwrap().to_p8()));
        } else {
            assert_eq!(outcome.exit_code(), 8);
            assert!(outcome.record.is_none());
            assert_eq!(before, after, "{name}");
        }
        let (before, after) = (digest(&before), digest(&after));
        println!(
            r#"{{"case":"{name}","expected":{expected},"observed":{observed},"before":"{before}","after":"{after}","verdict":"pass"}}"#
        );
        after
    }

    #[test]
    fn replay_week1_record_on_disk() {
        const RESTART: &str = "FFOREST_TEST_WEEK1_RESTART_SHA256";
        let mut env = build_fixture("replay");
        if let Ok(digest) = std::env::var(RESTART) {
            // Rebuild the inputs from scratch in this process, keeping only the old output.
            let path = PathBuf::from("out/m0_week1_subexit.json");
            assert_eq!(sha256(&fs::read(&path).unwrap()).to_hex(), digest);
            env.req.out_path = Some(path);
            env.req.captured.reverse();
            env.req.pending.reverse();
            env.req.staged_snapshots.reverse();
            assert_eq!(replay_case("restart_reversed", &env.req, 0), digest);
            return;
        }

        let mut extra = env.req.clone();
        add_unlisted_snapshot(&mut extra);
        assert_eq!(replay_case("invalid_first", &extra, 218), "absent");
        let clean = replay_case("clean", &env.req, 0);
        replay_case("unlisted", &extra, 218);
        let mut pending = env.req.clone();
        move_bls_to_pending(&mut pending);
        replay_case("pending_with_snapshot", &pending, 218);
        env.req.staged_snapshots.pop();
        replay_case("missing", &env.req, 267);

        let child = std::process::Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "mirror::subexit::tests::replay_week1_record_on_disk",
                "--nocapture",
            ])
            .current_dir(&env.root)
            .env(RESTART, &clean)
            .output()
            .unwrap();
        assert!(child.status.success(), "restart failed: {:?}", child.status);
        let stdout = String::from_utf8(child.stdout).unwrap();
        let row = stdout
            .lines()
            .find_map(|line| {
                line.find(r#"{"case":"restart_reversed""#)
                    .map(|i| &line[i..])
            })
            .expect("restart must run one case");
        println!("{row}");
        assert_eq!(
            sha256(&fs::read(env.req.out_path.as_ref().unwrap()).unwrap()).to_hex(),
            clean
        );
    }

    #[test]
    fn requires_gate_data_01() {
        let mut env = build_fixture("firewall");
        let out_file = env.req.out_path.clone().unwrap();
        env.req.firewall = None;
        let missing = build_week1_subexit(&env.req);
        assert!(missing.record.is_none());
        assert_eq!(missing.exit_code(), 8);
        assert!(!out_file.exists());

        env.req.firewall = Some(FirewallBinding {
            gate_record_id: Digest32([0xcd; 32]),
            verdict: Verdict::Fail,
        });
        let failing = build_week1_subexit(&env.req);
        assert!(failing.record.is_none());
        assert_eq!(failing.exit_code(), 8);
        assert!(!out_file.exists());
    }

    #[test]
    fn rehash_zero_mismatch() {
        let env = build_fixture("rehash-clean");
        let res = build_week1_subexit(&env.req);
        assert!(res.record.is_some());
        assert_eq!(res.rehash.cas_mismatches, 0);
        assert_eq!(res.rehash.content_mismatches, 0);
        assert_eq!(res.rehash.terms_mismatches, 0);
    }

    #[test]
    fn flipped_byte_218() {
        let env = build_fixture("flip-218");
        let store = CasStore::new(&env.req.mirror_store_root);
        let path = store.object_path(&env.public_payload_root);
        let mut raw = fs::read(&path).unwrap();
        raw[0] ^= 0x01;
        fs::write(&path, raw).unwrap();

        let res = build_week1_subexit(&env.req);
        assert!(res.record.is_none());
        assert_eq!(res.exit_code(), 8);
        assert_eq!(res.rehash.cas_mismatches, 1);
        assert!(res.refusals.iter().any(|r| r.code() == REF_218));
    }

    #[test]
    fn terms_mismatch_218() {
        let env = build_fixture("terms-218");
        let store = CasStore::new(&env.req.mirror_store_root);
        let path = store.object_path(&env.public_terms_root);
        let mut raw = fs::read(&path).unwrap();
        let last = raw.len() - 1;
        raw[last] ^= 0x80;
        fs::write(&path, raw).unwrap();

        let res = build_week1_subexit(&env.req);
        assert!(res.record.is_none());
        assert_eq!(res.exit_code(), 8);
        assert_eq!(res.rehash.terms_mismatches, 1);
        assert!(res.refusals.iter().any(|r| r.code() == REF_218));
    }

    #[test]
    fn missing_object_267() {
        let env = build_fixture("missing-267");
        let store = CasStore::new(&env.req.mirror_store_root);
        let path = store.object_path(&env.public_payload_root);
        fs::remove_file(&path).unwrap();

        let res = build_week1_subexit(&env.req);
        assert!(res.record.is_none());
        assert_eq!(res.exit_code(), 8);
        let r267 = res
            .refusals
            .iter()
            .find(|r| r.code() == REF_267)
            .expect("267 refusal");
        assert!(r267.where_().as_str().contains("ldaf.quarterly"));
    }

    #[test]
    fn edition_standin_fails() {
        let mut env = build_fixture("edition-standin");
        env.req.captured[0].release = "2025Q4".into();
        let res = build_week1_subexit(&env.req);
        assert!(res.record.is_none());
        assert_eq!(res.exit_code(), 8);
        assert!(
            res.refusals
                .iter()
                .any(|r| r.code() == REF_218 && r.where_().as_str().contains("edition_standin"))
        );
    }

    #[test]
    fn synthetic_standin_fails() {
        let mut env = build_fixture("synthetic-259");
        env.req.captured[0].synthetic = true;
        let res = build_week1_subexit(&env.req);
        assert!(res.record.is_none());
        assert_eq!(res.exit_code(), 8);
        assert!(res.refusals.iter().any(|r| r.code() == REF_259));
    }

    #[test]
    fn ldaf_key_and_vintage() {
        let env = build_fixture("ldaf-key");
        let rec = build_week1_subexit(&env.req).record.expect("clean record");
        let ldaf = rec
            .entries
            .iter()
            .find(|e| e.source_id == LDAF_SOURCE_KEY)
            .expect("ldaf.quarterly entry");
        assert!(!ldaf.vintage.is_empty());
        assert_eq!(ldaf.vintage, "2026Q1-first");
    }

    #[test]
    fn sections_separate() {
        let env = build_fixture("sections");
        let rec = build_week1_subexit(&env.req).record.expect("clean record");
        assert_eq!(rec.pinned_queries.len(), 1);
        assert_eq!(rec.captured, 4);
        assert_eq!(rec.gate_data_02, "not_run_here");
        assert!(rec.info_set_coverage.is_empty());
    }

    #[test]
    fn witness_null() {
        let mut env = build_fixture("witness-null");
        for st in &env.req.staged_snapshots {
            let snap = Snapshot::from_p8(&st.snapshot_p8).unwrap();
            assert!(snap.witness().is_none());
        }
        // Planting a non-null witness fails 218.
        let witnessed = Snapshot::from_p8(&env.req.staged_snapshots[0].snapshot_p8)
            .unwrap()
            .with_witness(WitnessDigest(Digest32([0x77; 32])));
        env.req.staged_snapshots[0].snapshot_p8 = witnessed.p8_bytes();
        let res = build_week1_subexit(&env.req);
        assert!(res.record.is_none());
        assert!(res.refusals.iter().any(|r| r.code() == REF_218));
    }

    #[test]
    fn offline() {
        let env = build_fixture("offline");
        let res = build_week1_subexit(&env.req);
        assert!(res.record.is_some());
        assert_eq!(res.network_requests, 0);
    }

    #[test]
    fn snapshots_per_stream_source() {
        let mut env = build_fixture("stream-snaps");
        let ok = build_week1_subexit(&env.req).record.expect("clean record");
        for e in &ok.entries {
            if e.source_id != "usfs.lcms" {
                assert!(
                    e.snapshot_id.is_some(),
                    "{} must have snapshot",
                    e.source_id
                );
            } else {
                assert!(
                    e.snapshot_id.is_none(),
                    "non-stream {} must not be snapshotted",
                    e.source_id
                );
            }
        }
        // Removing one stream capture's snapshot lists it missing and prevents closing.
        env.req
            .staged_snapshots
            .retain(|s| s.source_id != "bls.wpu0811");
        let bad = build_week1_subexit(&env.req);
        assert!(bad.record.is_none());
        assert_eq!(bad.missing_stream_snapshots.len(), 1);
        assert_eq!(bad.missing_stream_snapshots[0].source_id, "bls.wpu0811");
    }

    #[test]
    fn snapshot_sha_is_receipt_content() {
        let mut env = build_fixture("snap-sha");
        for st in &env.req.staged_snapshots {
            let snap = Snapshot::from_p8(&st.snapshot_p8).unwrap();
            let cap = env
                .req
                .captured
                .iter()
                .find(|c| c.source_id == st.source_id && c.release == st.release)
                .unwrap();
            assert_eq!(snap.sha256(), cap.receipt.content_sha256);
        }
        // Mismatched snapshot sha256 refuses 218.
        let bad_p8 = make_snapshot_p8(
            "bls.wpu0811",
            "2026-02",
            "2026-02-prelim",
            sha256(b"different-bytes"),
            env.req.captured[1].receipt.terms_sha256,
        );
        env.req.staged_snapshots[1].snapshot_p8 = bad_p8;
        let res = build_week1_subexit(&env.req);
        assert!(res.record.is_none());
        assert!(res.refusals.iter().any(|r| r.code() == REF_218));
    }

    #[test]
    fn no_protected_payload() {
        let env = build_fixture("no-protected");
        let res = build_week1_subexit(&env.req);
        let rec = res.record.expect("clean record");
        let ttpt = rec
            .entries
            .iter()
            .find(|e| e.source_id == "tx.ttpt.quarterly")
            .expect("protected entry");
        assert!(ttpt.cas_root.is_none());
        assert_eq!(
            ttpt.custody_locator.as_deref(),
            Some("custody://tx.ttpt.quarterly/2026Q1")
        );

        let rec_bytes = rec.to_p8();
        let needle = b"TTPT_SECRET_PAYLOAD";
        assert!(!rec_bytes.windows(needle.len()).any(|w| w == needle));
        for st in &env.req.staged_snapshots {
            assert!(!st.snapshot_p8.windows(needle.len()).any(|w| w == needle));
        }
        assert!(!dir_contains_subslice(&env.req.mirror_store_root, needle));
    }

    #[test]
    fn custody_rehash_mirror_role() {
        let mut env = build_fixture("custody-role");
        env.req.caller_euid = Some(AGENT_UID);
        let denied = build_week1_subexit(&env.req);
        assert!(denied.record.is_none());
        assert_eq!(denied.custody_files_read, 0);
        assert!(denied.refusals.iter().any(|r| r.code() == REF_330));
        assert_eq!(denied.exit_code(), 7);

        env.req.caller_euid = Some(MIRROR_UID);
        let ok = build_week1_subexit(&env.req);
        assert!(ok.record.is_some());
        assert_eq!(ok.custody_files_read, 2);
        assert_eq!(ok.exit_code(), 0);
    }

    #[test]
    fn prop_deterministic_bytes() {
        let env = build_fixture("prop-det");
        let r1 = build_week1_subexit(&env.req).record.unwrap();
        let r2 = build_week1_subexit(&env.req).record.unwrap();
        assert_eq!(r1.to_p8(), r2.to_p8());
        assert_eq!(r1.sha256(), r2.sha256());
    }

    #[test]
    fn prop_single_bit_flip_218() {
        let env = build_fixture("prop-flip");
        let store = CasStore::new(&env.req.mirror_store_root);
        let path = store.object_path(&env.public_payload_root);
        let orig = fs::read(&path).unwrap();
        for pos in [0usize, orig.len() / 2, orig.len() - 1] {
            for bit in 0..8u8 {
                let mut mutated = orig.clone();
                mutated[pos] ^= 1u8 << bit;
                fs::write(&path, &mutated).unwrap();
                let res = build_week1_subexit(&env.req);
                assert!(res.record.is_none());
                assert!(res.refusals.iter().any(|r| r.code() == REF_218));
            }
        }
        fs::write(&path, &orig).unwrap();
        assert!(build_week1_subexit(&env.req).record.is_some());
    }

    #[test]
    fn prop_move_captured_to_pending_preserves_identity() {
        let mut env = build_fixture("prop-move");
        let before = build_week1_subexit(&env.req).record.unwrap();
        let moved = env.req.captured.remove(
            env.req
                .captured
                .iter()
                .position(|c| c.source_id == "usfs.lcms")
                .unwrap(),
        );
        env.req
            .roster
            .releases
            .get_mut(&(moved.source_id.clone(), moved.release.clone()))
            .unwrap()
            .evidence = Evidence::Pending("moved_pending".into());
        env.req.pending.push(PendingSubexitInput {
            source_id: moved.source_id,
            release: moved.release,
            refusal: ref_at(REF_268, "mirror.fetch.lcms"),
            missed_release_event: "moved_pending".into(),
            held: vec!["BD-110".into()],
        });
        let after = build_week1_subexit(&env.req).record.unwrap();
        assert_eq!(before.manifest_sha256, after.manifest_sha256);
        assert_eq!(before.manifest_len, after.manifest_len);
        assert_eq!(before.gate_data_01, after.gate_data_01);
        assert_eq!(before.rehash, after.rehash);
        assert_eq!(before.pinned_queries, after.pinned_queries);
        assert_eq!(before.gate_data_02, after.gate_data_02);
        assert_eq!(before.info_set_coverage, after.info_set_coverage);
        assert_eq!(after.captured, before.captured - 1);
        assert_eq!(after.pending, before.pending + 1);
        assert_eq!(after.captured + after.pending, after.manifest_len);
    }
}
