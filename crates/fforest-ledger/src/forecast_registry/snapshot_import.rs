//! §12.4 / §33.9 main-side `FMT-SNAP-1` snapshot import into `CELL-FCST`, `FMT-WITNESS-1`
//! receipt commit over `manifest = SnapshotId`, read-time witness join, and BD-278's
//! `first_publication(question)` lookup (BD-880, BD-278, BD-281; B3D-WP-08-41/-43/-78).
//!
//! Strict import check order:
//! `218 (digests/canonical/witness-null/blob-sha256)` → `330 (Human role = fforest-mirror)` →
//! `258 (registered resolver row + pinned release + vintage policy)` → `dedupe` → `append` →
//! `witness` (outage keeps import with `witness: None`).

use super::{FcstRegistry, RegistryRecordRef, map_store_err_to_refusal};
use crate::cas::CasStore;
use crate::ledger::store::CellJournal;
use crate::ledger::{ExpectedHead, LedgerRecord, RecordKind, record_digest};
use crate::projection::{Anchored, CellProjection, ProjectionError};
use crate::witness::{
    self, GitReceiveToken, WitnessKind, WitnessReceipt, encode as encode_witness,
    decode as decode_witness, digest as witness_digest,
};
use fforest_core::canonical::{self, Canonical, Value, require_fields};
use fforest_core::data_contract::{
    FiaRotationPin, OutcomeVintageRule, decode_fia_outcomes, decode_fia_roster,
};
use fforest_core::ids::{
    Anchor, CELL_FCST, Digest32, Principal, RoleId, SnapshotId, VerbId, WitnessDigest,
};
use fforest_core::refusal::{REF_218, REF_330, Refusal};
use fforest_core::sha256::sha256;
use fforest_core::snapshot::Snapshot;
use fforest_core::time::{ForestTime, TimeBounds, TimeEvidence, TimeSource, TimeInterval};
use fforest_verify::forecast::{Question, SnapshotView, unpinned_snapshot_refusal};
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

/// Required mirror role name for `Snapshot.mirror` (B3D-WP-08-41).
pub const MIRROR_ROLE: &str = "fforest-mirror";

/// Promoted `FMT-SNAP-1` bundle crossing from `exchange/FMT-SNAP-1/<digest>/` into main.
///
/// Main never trusts an exchange `PromoteReceipt`: it re-decodes `snapshot_bytes` with S0
/// `Snapshot::from_p8`, recomputes `SnapshotId`, and re-hashes `publisher_blob` against
/// `Snapshot.sha256` before inspecting any other field.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StagedSnapshotBundle {
    /// Canonical P-8 `FMT-SNAP-1` bytes with `witness: null`.
    pub snapshot_bytes: Vec<u8>,
    /// Raw publisher payload bytes whose SHA-256 must match `Snapshot.sha256`.
    pub publisher_blob: Vec<u8>,
    /// Optional explicit `(expected_digest, mirror_receipt_bytes)` to recheck if present in bundle.
    pub mirror_receipt: Option<(Digest32, Vec<u8>)>,
}

impl StagedSnapshotBundle {
    /// Load a promoted `FMT-SNAP-1` bundle directory (`exchange/FMT-SNAP-1/<digest>/`)
    /// containing `snapshot.json` and `payload.bin`, refusing symlinks/non-regular entries with `218`.
    pub fn load_promoted_dir(bundle_dir: &Path) -> Result<Self, Refusal> {
        let snap_path = bundle_dir.join("snapshot.json");
        let blob_path = bundle_dir.join("payload.bin");
        for p in [&snap_path, &blob_path] {
            let meta = fs::symlink_metadata(p)
                .map_err(|_| Refusal::at(REF_218, "snapshot.import.missing_file").expect("218"))?;
            if meta.file_type().is_symlink() || !meta.is_file() {
                return Err(Refusal::at(REF_218, "snapshot.import.non_regular").expect("218"));
            }
        }
        let snapshot_bytes = fs::read(&snap_path)
            .map_err(|_| Refusal::at(REF_218, "snapshot.import.read_snapshot").expect("218"))?;
        let publisher_blob = fs::read(&blob_path)
            .map_err(|_| Refusal::at(REF_218, "snapshot.import.read_blob").expect("218"))?;
        Ok(Self {
            snapshot_bytes,
            publisher_blob,
            mirror_receipt: None,
        })
    }
}

/// Result of [`import_snapshot`] (BD-880).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ImportOutcome {
    pub snapshot: SnapshotId,
    pub record: RegistryRecordRef,
    pub deduped: bool,
    pub witness: Option<WitnessDigest>,
}

/// Read-joined snapshot view returned by [`snapshot`] (BD-880).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SnapshotReadView {
    pub id: SnapshotId,
    pub snapshot: Snapshot,
    pub record: RegistryRecordRef,
    pub blob_root: Digest32,
    pub anchor: Anchor,
}

/// Committed `SnapshotImport` entry returned by [`first_publication`] (BD-278 / BD-281).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ImportedSnapshot {
    pub id: SnapshotId,
    pub snapshot: Snapshot,
    pub record: RegistryRecordRef,
    pub blob_root: Digest32,
}

impl ImportedSnapshot {
    /// A verified CAS tree still needs to match the publisher digest in
    /// FMT-SNAP-1. A missing object is not evidence of missing coverage.
    pub(super) fn publisher_bytes(&self, cas: &CasStore, limit: u64) -> Result<Vec<u8>, Refusal> {
        let bytes = cas
            .get(self.blob_root, limit)
            .map_err(|_| Refusal::at(REF_218, "snapshot.read.blob").expect("218"))?;
        if sha256(&bytes) != self.snapshot.sha256() {
            return Err(Refusal::at(REF_218, "snapshot.read.blob_sha_mismatch").expect("218"));
        }
        Ok(bytes)
    }

    /// Project into pure K4 [`SnapshotView`] for `order_release` / `scoring_choice`.
    pub fn to_view(&self) -> SnapshotView {
        SnapshotView {
            id: self.id,
            source: self.snapshot.source().clone(),
            release: self.snapshot.release().clone(),
            sha256: self.snapshot.sha256(),
            published: self.snapshot.published(),
        }
    }
}

/// Pluggable witness-receipt obtainer for `import_snapshot` (zero network in tests;
/// supports local bare-git stand-ins and deterministic outage injection).
pub trait WitnessSubmitter {
    /// Obtain a `FMT-WITNESS-1` receipt for `head` and `manifest`. Returning `None` models
    /// a witness outage: the snapshot import remains committed with `witness: None`.
    fn submit(&self, head: &Anchor, manifest: Digest32) -> Option<WitnessReceipt>;
}

/// Deterministic witness outage submitter (always returns `None`).
pub struct WitnessOutage;

impl WitnessSubmitter for WitnessOutage {
    fn submit(&self, _head: &Anchor, _manifest: Digest32) -> Option<WitnessReceipt> {
        None
    }
}

/// Local Ed25519 `GitReceive` witness submitter for offline stand-in tests and probes.
pub struct LocalGitReceiveSubmitter {
    pub seed: [u8; 32],
    pub commit_id: String,
    pub refname: String,
    pub received: ForestTime,
}

impl WitnessSubmitter for LocalGitReceiveSubmitter {
    fn submit(&self, head: &Anchor, manifest: Digest32) -> Option<WitnessReceipt> {
        let token = GitReceiveToken::sign_with_seed(
            &self.seed,
            manifest,
            self.commit_id.clone(),
            self.refname.clone(),
            self.received,
        )
        .ok()?;
        let token_bytes = token.encode().ok()?;
        let at = TimeBounds::new(
            self.received,
            self.received,
            TimeEvidence {
                source: TimeSource::Witness,
                receipt: None,
            },
        )
        .ok()?;
        Some(WitnessReceipt {
            head: head.clone(),
            manifest,
            witness: WitnessKind::GitReceive,
            token: token_bytes,
            at,
        })
    }
}

/// Parse either the canonical `SnapshotImport` CAS envelope (`{"blob_root", "snapshot"}`) or a
/// bare witness-null `FMT-SNAP-1` `Snapshot` P-8 payload.
fn parse_snapshot_body(raw: &[u8], body_root: Digest32) -> Result<(Snapshot, Digest32), Refusal> {
    let val = canonical::decode(raw)
        .map_err(|_| Refusal::at(REF_218, "snapshot.read.p8").expect("218"))?;
    let (snap, blob_root) = if val.get("snapshot").is_some() && val.get("blob_root").is_some() {
        let snap_val = val.get("snapshot").expect("checked");
        let blob_val = val.get("blob_root").expect("checked");
        let snap = Snapshot::from_value(snap_val)
            .map_err(|_| Refusal::at(REF_218, "snapshot.read.envelope_snapshot").expect("218"))?;
        let blob_root = Digest32::from_value(blob_val)
            .map_err(|_| Refusal::at(REF_218, "snapshot.read.envelope_blob_root").expect("218"))?;
        (snap, blob_root)
    } else {
        let snap = Snapshot::from_p8(raw)?;
        (snap, body_root)
    };
    if snap.witness().is_some() {
        return Err(Refusal::at(REF_218, "snapshot.stored.witness_not_null").expect("218"));
    }
    Ok((snap, blob_root))
}

fn encode_snapshot_envelope(snap: &Snapshot, blob_root: Digest32) -> Result<Vec<u8>, Refusal> {
    canonical::encode(&canonical::obj([
        ("blob_root", blob_root.to_value()),
        ("snapshot", snap.to_value()),
    ]))
    .map_err(|_| Refusal::at(REF_218, "snapshot.import.envelope_encode").expect("218"))
}

/// Canonical wrapper stored in CAS for each `SnapshotImport` record body so main retains
/// the exact witness-null `FMT-SNAP-1` bytes alongside the verified publisher blob CAS root
/// without altering the `FMT-SNAP-1` identity derivation or putting non-record digests in `cites`.
fn decode_snapshot_cas_body(cas: &CasStore, body_root: Digest32) -> Result<(Vec<u8>, Snapshot, Digest32), Refusal> {
    let raw = cas
        .get(body_root, 64 * 1024 * 1024)
        .map_err(|_| Refusal::at(REF_218, "snapshot.read.cas").expect("218"))?;
    let (snap, blob_root) = parse_snapshot_body(&raw, body_root)?;
    Ok((raw, snap, blob_root))
}

/// Validate a staged `FMT-SNAP-1` bundle in strict order:
/// 1. Digests & canonical P-8 (`218`);
/// 2. Mirror principal `Human { role: "fforest-mirror" }` (`330`);
/// 3. Registered resolver row, pinned release, and `FirstPublicationHashed` vintage policy (`258`).
fn validate_staged_snapshot(
    reg: &FcstRegistry,
    bundle: &StagedSnapshotBundle,
    claimed: SnapshotId,
) -> Result<Snapshot, Refusal> {
    // Step 2: Digests and canonical P-8 (218) BEFORE trusting any field.
    let snap = Snapshot::from_p8(&bundle.snapshot_bytes)?;
    if snap.p8_bytes() != bundle.snapshot_bytes {
        return Err(Refusal::at(REF_218, "snapshot.import.noncanonical").expect("218"));
    }
    if snap.witness().is_some() {
        return Err(Refusal::at(REF_218, "snapshot.import.witness_not_null").expect("218"));
    }
    if snap.id() != claimed {
        return Err(Refusal::at(REF_218, "snapshot.import.id_mismatch").expect("218"));
    }
    let blob_sha = sha256(&bundle.publisher_blob);
    if blob_sha != snap.sha256() {
        return Err(Refusal::at(REF_218, "snapshot.import.blob_sha_mismatch").expect("218"));
    }
    if let Some((expected_receipt_digest, ref receipt_bytes)) = bundle.mirror_receipt {
        let actual = Digest32::derive("FMT-SNAP-1/mirror-receipt", receipt_bytes);
        if actual != expected_receipt_digest {
            return Err(Refusal::at(REF_218, "snapshot.import.mirror_receipt").expect("218"));
        }
    }

    // Step 3: Mirror principal MUST be Human { role: RoleId("fforest-mirror") } (330).
    let mirror_ok = matches!(
        snap.mirror(),
        Principal::Human { role, .. } if role.as_str() == MIRROR_ROLE
    );
    if !mirror_ok {
        return Err(
            Refusal::builder_at(REF_330, "snapshot.import.mirror_role")
                .expect("owned refusal 330")
                .role_required(
                    RoleId(MIRROR_ROLE.into()),
                    VerbId("data resolver snapshot".into()),
                )
                .expect("valid role_required")
                .build()
                .expect("valid 330 refusal"),
        );
    }

    // Step 4: Registered resolver row + pinned non-empty release + vintage policy (258).
    let matching_rows: Vec<_> = reg
        .resolvers_for_source(snap.source().as_str())
        .collect();
    if matching_rows.is_empty() {
        return Err(unpinned_snapshot_refusal("snapshot.import.unregistered_source"));
    }
    if snap.release().as_str().trim().is_empty() || snap.vintage().tag.trim().is_empty() {
        return Err(unpinned_snapshot_refusal("snapshot.import.unpinned_release"));
    }
    // Check that at least one registered resolver row for this source has a valid vintage rule.
    let has_admitted_vintage = matching_rows.iter().any(|spec| {
        matches!(
            spec.outcome_vintage_rule,
            OutcomeVintageRule::FirstPublicationHashed
                | OutcomeVintageRule::FinalRevisionAtHorizon { .. }
        )
    });
    if !has_admitted_vintage {
        return Err(unpinned_snapshot_refusal("snapshot.import.unpinned_vintage"));
    }

    Ok(snap)
}

/// Verify a `FMT-WITNESS-1` receipt whose `manifest` is `SnapshotId` (unlike plain head
/// witnesses where `manifest == head_manifest(head)`), checking canonical encoding, head
/// anchor, `GitReceive` Ed25519 signature against `reg.witness_keys`, `at == [received, received]`,
/// and `at.lo <= at.hi` (BD-880 steps 7–8, B3D-WP-02a-13).
pub(crate) fn verify_snapshot_witness(
    receipt: &WitnessReceipt,
    expected_snapshot: SnapshotId,
    min_fcst_seq: u64,
    remote: &str,
    keys: &witness::WitnessKeys,
) -> Result<WitnessDigest, Refusal> {
    let encoded = encode_witness(receipt)
        .map_err(|_| Refusal::at(REF_218, "snapshot.witness.encode").expect("218"))?;
    let decoded = decode_witness(&encoded)
        .map_err(|_| Refusal::at(REF_218, "snapshot.witness.decode").expect("218"))?;
    if decoded != *receipt {
        return Err(Refusal::at(REF_218, "snapshot.witness.noncanonical").expect("218"));
    }
    if receipt.manifest != expected_snapshot.0 {
        return Err(Refusal::at(REF_218, "snapshot.witness.manifest").expect("218"));
    }
    let Some((fcst_seq, _)) = receipt.head.seq_of(CELL_FCST) else {
        return Err(Refusal::at(REF_218, "snapshot.witness.no_fcst_head").expect("218"));
    };
    if fcst_seq < min_fcst_seq {
        return Err(Refusal::at(REF_218, "snapshot.witness.seq_before_import").expect("218"));
    }
    if receipt.at.lo > receipt.at.hi {
        return Err(Refusal::at(REF_218, "snapshot.witness.inverted_bounds").expect("218"));
    }
    match receipt.witness {
        WitnessKind::GitReceive => {
            let token = GitReceiveToken::decode(&receipt.token)
                .map_err(|_| Refusal::at(REF_218, "snapshot.witness.token").expect("218"))?;
            if token.manifest != receipt.manifest {
                return Err(Refusal::at(REF_218, "snapshot.witness.token_manifest").expect("218"));
            }
            let Some(key_row) = keys.lookup(remote, &token.key_id) else {
                return Err(Refusal::at(REF_218, "snapshot.witness.unknown_key").expect("218"));
            };
            token
                .verify_signature(&key_row.ed25519_pub)
                .map_err(|_| Refusal::at(REF_218, "snapshot.witness.bad_sig").expect("218"))?;
            if receipt.at.lo != token.received
                || receipt.at.hi != token.received
                || receipt.at.evidence.source != TimeSource::Witness
            {
                return Err(Refusal::at(REF_218, "snapshot.witness.at_mismatch").expect("218"));
            }
            witness_digest(receipt)
                .map_err(|_| Refusal::at(REF_218, "snapshot.witness.digest").expect("218"))
        }
        WitnessKind::Rfc3161Tsa | WitnessKind::HarnessVirtual => {
            Err(Refusal::at(REF_218, "snapshot.witness.unadmitted_kind").expect("218"))
        }
    }
}

/// Main-side import of a promoted `FMT-SNAP-1` bundle into `CELL-FCST` (BD-880).
///
/// Check order: `218` → `330` → `258` → dedupe → append (`SnapshotImport`) → witness (`Witness`).
/// Witness outage or verification failure keeps the committed import with `witness: None`.
pub fn import_snapshot(
    reg: &mut FcstRegistry,
    bundle: &StagedSnapshotBundle,
    claimed: SnapshotId,
    expected: ExpectedHead,
    submitter: &dyn WitnessSubmitter,
) -> Result<ImportOutcome, Refusal> {
    // Steps 2–4: 218 -> 330 -> 258 before touching CAS or ledger.
    let snap = validate_staged_snapshot(reg, bundle, claimed)?;

    let mut cas = CasStore::open(reg.base())
        .map_err(|_| Refusal::at(REF_218, "snapshot.import.cas_open").expect("218"))?;

    // Step 5: Verify the stored publisher bytes before returning an old
    // receipt or asking a witness to cover a previously unwitnessed import.
    if let Some(existing) = find_imported_snapshot(reg, claimed)? {
        existing.publisher_bytes(&cas, bundle.publisher_blob.len() as u64)?;
        let joined_witness = earliest_snapshot_witness(reg, claimed, existing.record.seq)?;
        let witness = if let Some(w) = joined_witness {
            Some(w)
        } else {
            // Unwitnessed earlier import: attempt witness on current head without re-appending import.
            attempt_append_snapshot_witness(reg, claimed, existing.record.seq, submitter)?
        };
        return Ok(ImportOutcome {
            snapshot: claimed,
            record: existing.record,
            deduped: true,
            witness,
        });
    }

    // Step 6: Store verified publisher blob and canonical SnapshotImport envelope in CAS, then
    // append one `RecordKind::SnapshotImport` record to `CELL-FCST` under `writer.lock`.
    let blob_obj = cas
        .put_bytes(&bundle.publisher_blob)
        .map_err(|_| Refusal::at(REF_218, "snapshot.import.cas_put_blob").expect("218"))?;
    let envelope_bytes = encode_snapshot_envelope(&snap, blob_obj.root)?;
    let snap_obj = cas
        .put_bytes(&envelope_bytes)
        .map_err(|_| Refusal::at(REF_218, "snapshot.import.cas_put_snap").expect("218"))?;

    let mut journal = reg.open_fcst_journal()?;
    let anchor = journal.anchor().map_err(map_store_err_to_refusal)?;
    let recorded = reg.ledger_clock();
    let rec = LedgerRecord {
        cell: CELL_FCST,
        epoch: expected.epoch,
        seq: expected.seq + 1,
        prev: expected.digest,
        body: snap_obj.root,
        cites: Vec::new(),
        kind: RecordKind::SnapshotImport,
        author: None,
        recorded,
    };
    let commit = journal
        .append(expected, &anchor, std::slice::from_ref(&rec), |_| Ok(()))
        .map_err(map_store_err_to_refusal)?;

    let rec_ref = RegistryRecordRef {
        cell: CELL_FCST,
        seq: commit.head.seq(),
        at: recorded,
        digest: record_digest(&rec)
            .map_err(|_| Refusal::at(REF_218, "snapshot.import.rec_digest").expect("218"))?,
    };

    // Steps 7–8: Witness over the new head with manifest = SnapshotId; outage -> witness: None.
    let witness = attempt_append_snapshot_witness(reg, claimed, rec_ref.seq, submitter)?;

    Ok(ImportOutcome {
        snapshot: claimed,
        record: rec_ref,
        deduped: false,
        witness,
    })
}

fn attempt_append_snapshot_witness(
    reg: &mut FcstRegistry,
    claimed: SnapshotId,
    import_seq: u64,
    submitter: &dyn WitnessSubmitter,
) -> Result<Option<WitnessDigest>, Refusal> {
    let mut journal = reg.open_fcst_journal()?;
    let Some(cur_head) = journal.head().map_err(map_store_err_to_refusal)? else {
        return Ok(None);
    };
    let anchor = journal.anchor().map_err(map_store_err_to_refusal)?;
    let Some(receipt) = submitter.submit(&anchor, claimed.0) else {
        return Ok(None);
    };
    let Ok(w_digest) = verify_snapshot_witness(
        &receipt,
        claimed,
        import_seq,
        reg.witness_remote(),
        reg.witness_keys(),
    ) else {
        // Step 8: bad witness verification is treated as an outage; import stays committed with None.
        return Ok(None);
    };
    let receipt_bytes = match encode_witness(&receipt) {
        Ok(b) => b,
        Err(_) => return Ok(None),
    };
    let mut cas = CasStore::open(reg.base())
        .map_err(|_| Refusal::at(REF_218, "snapshot.witness.cas_open").expect("218"))?;
    let receipt_obj = cas
        .put_bytes(&receipt_bytes)
        .map_err(|_| Refusal::at(REF_218, "snapshot.witness.cas_put").expect("218"))?;
    let w_rec = LedgerRecord {
        cell: CELL_FCST,
        epoch: cur_head.epoch(),
        seq: cur_head.seq() + 1,
        prev: cur_head.digest(),
        body: receipt_obj.root,
        cites: Vec::new(),
        kind: RecordKind::Witness,
        author: None,
        recorded: receipt.at,
    };
    journal
        .append(cur_head.expected(), &anchor, &[w_rec], |_| Ok(()))
        .map_err(map_store_err_to_refusal)?;
    Ok(Some(w_digest))
}

/// Read-join a committed snapshot by [`SnapshotId`] (BD-880 §4): returns the stored witness-null
/// `Snapshot` with `Snapshot.witness` set to the earliest verified `RecordKind::Witness` receipt
/// digest whose `manifest == id` and `head` seq >= import seq, without mutating stored bytes.
pub fn snapshot(reg: &FcstRegistry, id: SnapshotId) -> Result<Option<SnapshotReadView>, Refusal> {
    let journal = reg.open_fcst_journal()?;
    let anchor = journal.anchor().map_err(map_store_err_to_refusal)?;
    let Some(imported) = find_imported_snapshot(reg, id)? else {
        return Ok(None);
    };
    let joined = match earliest_snapshot_witness(reg, id, imported.record.seq)? {
        Some(w) => imported.snapshot.with_witness(w),
        None => imported.snapshot,
    };
    Ok(Some(SnapshotReadView {
        id,
        snapshot: joined,
        record: imported.record,
        blob_root: imported.blob_root,
        anchor,
    }))
}

pub(crate) fn earliest_snapshot_witness(
    reg: &FcstRegistry,
    id: SnapshotId,
    import_seq: u64,
) -> Result<Option<WitnessDigest>, Refusal> {
    Ok(snapshot_witness_before(
        reg,
        id,
        import_seq,
        u64::MAX,
        fforest_core::time::ForestTime::MAX,
    )?
    .map(|(digest, _)| digest))
}

pub(super) fn snapshot_witness_before(
    reg: &FcstRegistry,
    id: SnapshotId,
    import_seq: u64,
    before_seq: u64,
    cut: fforest_core::time::ForestTime,
) -> Result<Option<(WitnessDigest, fforest_core::time::ForestTime)>, Refusal> {
    let journal = reg.open_fcst_journal()?;
    let records = journal.records().map_err(map_store_err_to_refusal)?;
    let cas = CasStore::open(reg.base())
        .map_err(|_| Refusal::at(REF_218, "snapshot.read.cas_open").expect("218"))?;
    snapshot_witness_before_in(reg, &records, &cas, id, import_seq, before_seq, cut)
}

pub(super) fn snapshot_witness_before_in(
    reg: &FcstRegistry,
    records: &[LedgerRecord],
    cas: &CasStore,
    id: SnapshotId,
    import_seq: u64,
    before_seq: u64,
    cut: fforest_core::time::ForestTime,
) -> Result<Option<(WitnessDigest, fforest_core::time::ForestTime)>, Refusal> {
    for rec in records {
        if rec.kind != RecordKind::Witness {
            continue;
        }
        let Ok(bytes) = cas.get(rec.body, 16 * 1024 * 1024) else {
            continue;
        };
        let Ok(receipt) = decode_witness(&bytes) else {
            continue;
        };
        if receipt.manifest != id.0
            || rec.seq <= import_seq
            || rec.seq >= before_seq
            || receipt.at.hi > cut
        {
            continue;
        }
        if let Ok(d) = verify_snapshot_witness(
            &receipt,
            id,
            import_seq,
            reg.witness_remote(),
            reg.witness_keys(),
        ) {
            return Ok(Some((d, receipt.at.hi)));
        }
    }
    Ok(None)
}

pub(crate) fn list_imported_snapshots(reg: &FcstRegistry) -> Result<Vec<ImportedSnapshot>, Refusal> {
    let journal = reg.open_fcst_journal()?;
    let records = journal.records().map_err(map_store_err_to_refusal)?;
    let cas = CasStore::open(reg.base())
        .map_err(|_| Refusal::at(REF_218, "snapshot.list.cas_open").expect("218"))?;
    imported_snapshots_in(&records, &cas)
}

/// Read the imports from the same committed journal as the registrations.
pub(super) fn imported_snapshots_in(
    records: &[LedgerRecord],
    cas: &CasStore,
) -> Result<Vec<ImportedSnapshot>, Refusal> {
    let mut out = Vec::new();
    for rec in records {
        if rec.kind != RecordKind::SnapshotImport {
            continue;
        }
        let (_, snap, blob_root) = decode_snapshot_cas_body(cas, rec.body)?;
        let dig = record_digest(rec)
            .map_err(|_| Refusal::at(REF_218, "snapshot.list.rec_digest").expect("218"))?;
        out.push(ImportedSnapshot {
            id: snap.id(),
            snapshot: snap,
            record: RegistryRecordRef {
                cell: CELL_FCST,
                seq: rec.seq,
                at: rec.recorded,
                digest: dig,
            },
            blob_root,
        });
    }
    Ok(out)
}

fn find_imported_snapshot(
    reg: &FcstRegistry,
    id: SnapshotId,
) -> Result<Option<ImportedSnapshot>, Refusal> {
    Ok(list_imported_snapshots(reg)?
        .into_iter()
        .find(|s| s.id == id))
}

/// Inspect a verified publisher file from the matching source. P-8
/// `covers` and `rows` narrow coverage. Opaque documents keep source scope.
fn snapshot_covers_question(blob: &[u8], question: &Question) -> bool {
    // An institutional forecast about a period is never its outcome.
    if fforest_verify::forecast::decode_v2(blob)
        .is_ok_and(|r| matches!(r.author, Principal::Reference { .. }))
    {
        return false;
    }
    // Protected FIA due-slot rosters and frozen rotation pins are inputs, never outcomes (BD-560).
    if decode_fia_roster(blob).is_ok() || FiaRotationPin::from_p8(blob).is_ok() {
        return false;
    }
    // Protected FIA first-publication slot outcomes cover only their matching `fia.slot.<hex>` question.
    if let Ok(outcomes) = decode_fia_outcomes(blob) {
        return outcomes
            .iter()
            .any(|o| format!("fia.slot.{}", o.slot.to_hex()) == question.series.as_str());
    }
    let Ok(val) = canonical::decode(blob) else {
        // Non-JSON raw publisher artifact: covers by source match.
        return true;
    };
    if val.get("lot_date").is_some() && val.get("question").is_some() && val.get("rows").is_none() {
        return false;
    }
    // Structured publisher payload with explicit `covers` TimeInterval:
    if let Some(covers_val) = val.get("covers")
        && let Ok(interval) = TimeInterval::from_value(covers_val)
    {
        return interval.start() <= question.target.start()
            && question.target.end() <= interval.end();
    }
    // Structured resolver payload with explicit `rows` list keyed by `series` & `valid`:
    if let Some(Value::Array(rows)) = val.get("rows") {
        return rows.iter().any(|row| {
            let series_ok = row
                .get("series")
                .and_then(Value::as_str)
                .is_some_and(|s| s == question.series.as_str());
            let valid_ok = row
                .get("valid")
                .and_then(|v| TimeInterval::from_value(v).ok())
                .is_some_and(|iv| iv == question.target);
            series_ok && valid_ok
        });
    }
    true
}

/// BD-278 / B3D-WP-08-43: return the earliest `SnapshotImport` in `CELL-FCST` of
/// `question.source` whose release covers `question.target`, ordered by `(published.lo, id)`.
///
/// Reused by BD-281 (`resolve`) and BD-278's registration-time `222` guard.
pub fn first_publication(
    reg: &FcstRegistry,
    question: &Question,
) -> Result<Option<ImportedSnapshot>, Refusal> {
    let imports = list_imported_snapshots(reg)?;
    Ok(first_publication_in(reg, question, &imports)?.cloned())
}

/// The same coverage and integrity rules apply to a historical journal prefix.
pub(super) fn first_publication_in<'a>(
    reg: &FcstRegistry,
    question: &Question,
    imports: &'a [ImportedSnapshot],
) -> Result<Option<&'a ImportedSnapshot>, Refusal> {
    let cas = CasStore::open(reg.base())
        .map_err(|_| Refusal::at(REF_218, "snapshot.first_pub.cas_open").expect("218"))?;
    let mut candidates: Vec<_> = imports
        .iter()
        .filter(|imp| imp.snapshot.source() == &question.source)
        .collect();
    // Check the earliest possible cutoff first. An unreadable earlier
    // candidate cannot be skipped in favour of a later release.
    candidates.sort_by_key(|imp| (imp.snapshot.published().lo, imp.id));
    for imp in candidates {
        let blob = imp.publisher_bytes(&cas, 64 * 1024 * 1024)?;
        if snapshot_covers_question(&blob, question) {
            return Ok(Some(imp));
        }
    }
    Ok(None)
}

// ------------------------------------------------------------------------------------------------ Rebuildable Projection Index (BD-064)

/// Disposable, anchor-stating `SnapshotId -> seq` projection state over `CELL-FCST` (BD-880).
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct SnapshotIndexState {
    pub last_seq: u64,
    pub by_id: BTreeMap<SnapshotId, u64>,
}

impl Canonical for SnapshotIndexState {
    fn to_value(&self) -> Value {
        Value::object([
            (
                "by_id",
                Value::Array(
                    self.by_id
                        .iter()
                        .map(|(id, seq)| Value::Array(vec![id.to_value(), seq.to_value()]))
                        .collect(),
                ),
            ),
            ("last_seq", self.last_seq.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, canonical::Error> {
        require_fields(value, &["by_id", "last_seq"])?;
        let last_seq = u64::from_value(value.get("last_seq").expect("checked"))?;
        let rows = value
            .get("by_id")
            .and_then(Value::as_array)
            .ok_or_else(|| canonical::Error::new(0, "by_id must be an array"))?;
        let mut by_id = BTreeMap::new();
        for row in rows {
            let pair = row
                .as_array()
                .filter(|p| p.len() == 2)
                .ok_or_else(|| canonical::Error::new(0, "by_id row must be [id, seq]"))?;
            by_id.insert(SnapshotId::from_value(&pair[0])?, u64::from_value(&pair[1])?);
        }
        Ok(Self { last_seq, by_id })
    }
}

/// BD-064 [`CellProjection`] indexing `SnapshotId -> seq` in `CELL-FCST`.
pub struct SnapshotIndexProjection;

impl CellProjection for SnapshotIndexProjection {
    type State = SnapshotIndexState;
    const NAME: &'static str = "snapshot-imports/v1";

    fn initial(_cell: fforest_core::ids::LedgerCell) -> Self::State {
        SnapshotIndexState::default()
    }

    fn apply(
        state: &mut Self::State,
        record: &LedgerRecord,
        body: &[u8],
    ) -> Result<(), ProjectionError> {
        state.last_seq = record.seq;
        if record.cell == CELL_FCST && record.kind == RecordKind::SnapshotImport {
            let (snap, _) = parse_snapshot_body(body, record.body)
                .map_err(|e| ProjectionError::Reducer(format!("invalid snapshot body: {e}")))?;
            state.by_id.entry(snap.id()).or_insert(record.seq);
        }
        Ok(())
    }
}

/// Build an anchored `SnapshotId -> seq` lookup over `CELL-FCST` via BD-064's projection engine.
pub fn snapshot_index(
    reg: &FcstRegistry,
) -> Result<Anchored<BTreeMap<SnapshotId, u64>>, Refusal> {
    let journal: CellJournal = reg.open_fcst_journal()?;
    let anchor = journal.anchor().map_err(map_store_err_to_refusal)?;
    let source = crate::projection::ProjectionSource::open(
        reg.base(),
        reg.world().clone(),
        crate::projection::ProjectionLimits::default(),
    )
    .map_err(|_| Refusal::at(REF_218, "snapshot.index.open").expect("218"))?;
    let proj = crate::projection::Projection::<SnapshotIndexProjection>::build(&source, &anchor)
        .map_err(|_| Refusal::at(REF_218, "snapshot.index.build").expect("218"))?;
    Ok(proj.query(|states| {
        states
            .get(&CELL_FCST)
            .map(|s| s.by_id.clone())
            .unwrap_or_default()
    }))
}
