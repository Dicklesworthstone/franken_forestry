//! G-LEDGER reference, integrity, and stale-basis commit guard (BD-063; §12.5, B3D-WP-02a-05).
//!
//! Resolves `LedgerRecord.cites` strictly at the supplied `Anchor` (never wall-clock "now")
//! without ever decoding record bodies, and never repairs corrupt or missing bytes in place.
//!
//! Deterministic refusal order (recorded in `crates/fforest-ledger/CONTRACT.md`):
//! 1. **Integrity (`FFOREST-REF-218 DigestMismatch`, exit 8)**: record body or cited CAS object
//!    fails its `FMT-CAS-1` hash/framing verification.
//! 2. **References (`FFOREST-REF-217 DanglingReference`, exit 6)**: record body or any entry of
//!    `LedgerRecord.cites` is absent at the supplied `Anchor` (or missing from CAS).
//! 3. **Stale basis (`FFOREST-REF-214 StaleBasis`, exit 6)**: any entry of `LedgerRecord.cites`
//!    has been superseded by a `RecordKind::Supersede` record present at or below the supplied
//!    `Anchor`, populating `Refusal.stale_refs` with the superseded `StaleRef`.

use crate::cas::{CasStore, StoreError as CasError};
use crate::ledger::store::{CellJournal, StoreOptions};
use crate::ledger::{LedgerRecord, RecordKind, record_digest};
use fforest_core::ids::{Anchor, Digest32, TypedId, WorldKind};
use fforest_core::refusal::{Refusal, RefusalCode, RefusalError, StaleRef, row};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::path::Path;

/// Typed G-LEDGER guard refusal carrying registered code, exit, locator, optional `StaleRef`s,
/// and human-readable detail.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GuardError {
    pub code: RefusalCode,
    pub exit: u8,
    pub locator: String,
    pub stale_refs: Vec<StaleRef>,
    pub message: String,
}

impl GuardError {
    pub fn refused(
        code: u16,
        exit: u8,
        locator: impl Into<String>,
        message: impl Into<String>,
    ) -> Self {
        let rc = RefusalCode(code);
        Self {
            code: rc,
            exit: row(rc).map_or(exit, |r| r.exit.0),
            locator: locator.into(),
            stale_refs: Vec::new(),
            message: message.into(),
        }
    }

    pub fn digest_mismatch(message: impl Into<String>) -> Self {
        Self::refused(218, 8, "ledger.integrity", message)
    }

    pub fn dangling(id: Digest32, message: impl Into<String>) -> Self {
        Self::refused(217, 6, format!("ledger.cites.{}", id.to_hex()), message)
    }

    pub fn stale_basis(
        superseded: Digest32,
        superseding: Digest32,
        message: impl Into<String>,
    ) -> Self {
        let rc = RefusalCode(214);
        let id = TypedId::new(format!("rec-{}", superseded.to_hex()))
            .expect("valid hex-based TypedId");
        Self {
            code: rc,
            exit: row(rc).map_or(6, |r| r.exit.0),
            locator: format!("ledger.cites.{}", superseded.to_hex()),
            stale_refs: vec![StaleRef {
                id,
                expected: superseded,
                current: superseding,
            }],
            message: message.into(),
        }
    }

    /// Build the full §11.4 `Refusal` (with `stale_refs` populated for `214 StaleBasis`).
    pub fn as_refusal(&self) -> Result<Refusal, RefusalError> {
        let mut builder = Refusal::builder_at(self.code, &self.locator)?;
        for sr in &self.stale_refs {
            builder = builder.stale(sr.clone())?;
        }
        builder.build()
    }
}

impl fmt::Display for GuardError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.code, self.message)
    }
}

impl std::error::Error for GuardError {}

/// Compute the map `superseded_target_digest -> superseding_record_digest` across all
/// `RecordKind::Supersede` records present in `anchored`.
pub fn superseded_map(anchored: &BTreeMap<Digest32, LedgerRecord>) -> BTreeMap<Digest32, Digest32> {
    let mut out = BTreeMap::new();
    for (&rec_digest, rec) in anchored {
        if rec.kind == RecordKind::Supersede {
            for &target in &rec.cites {
                out.entry(target).or_insert(rec_digest);
            }
        }
    }
    out
}

/// Load the exact map of committed records visible at `anchor` (strictly `<= seq` per anchor row;
/// records committed above `anchor` are NOT included).
pub fn load_anchored_records(
    base: &Path,
    world: &WorldKind,
    anchor: &Anchor,
    options: &StoreOptions,
) -> Result<BTreeMap<Digest32, LedgerRecord>, GuardError> {
    let mut out = BTreeMap::new();
    for &(cell, seq, digest) in anchor.rows() {
        let journal = CellJournal::open(base, cell, world.clone(), options.clone())
            .map_err(map_store_err)?;
        let recs = journal
            .records_through(seq, digest)
            .map_err(map_store_err)?;
        for rec in recs {
            let d = record_digest(&rec).map_err(|e| GuardError::digest_mismatch(e.to_string()))?;
            out.insert(d, rec);
        }
    }
    Ok(out)
}

fn map_store_err(err: crate::ledger::store::StoreError) -> GuardError {
    match err.code().map(|c| c.0) {
        Some(217) => GuardError::refused(217, 6, "ledger.anchor", err.to_string()),
        Some(218) => GuardError::digest_mismatch(err.to_string()),
        Some(code) => GuardError::refused(code, err.exit_code(), "ledger.guard", err.to_string()),
        None => GuardError::digest_mismatch(err.to_string()),
    }
}

fn verify_cas_root(cas: &CasStore, root: Digest32, max_bytes: u64) -> Result<(), GuardError> {
    match cas.verify(root, max_bytes) {
        Ok(_) => Ok(()),
        Err(CasError::Missing(_)) => Err(GuardError::dangling(
            root,
            format!("CAS object {} is absent", root.to_hex()),
        )),
        Err(other) => Err(GuardError::digest_mismatch(format!(
            "CAS object {} failed integrity verification: {other}",
            root.to_hex()
        ))),
    }
}

/// Evaluate G-LEDGER's integrity (`218`), reference (`217`), and stale-basis (`214`) checks for
/// `records` against `anchored` records and `cas`, strictly without decoding any record body and
/// without mutating or repairing any stored file.
pub fn check_commit_at_anchor(
    cas: &CasStore,
    anchored: &BTreeMap<Digest32, LedgerRecord>,
    records: &[LedgerRecord],
    max_cas_payload_len: u64,
) -> Result<(), GuardError> {
    let visible_cas_roots: BTreeSet<Digest32> = anchored
        .values()
        .flat_map(|r| std::iter::once(r.body).chain(r.cites.iter().copied()))
        .collect();
    let superseded = superseded_map(anchored);
    let mut verified_roots = BTreeSet::new();

    // Pass 1: Integrity (`218`) before references (`217`/`214`) where objects exist in CAS, and
    // resolve every record body & `cites` entry strictly at `anchored`.
    for record in records {
        // Record's own body must exist and verify in CAS (never decoded).
        if verified_roots.insert(record.body) {
            verify_cas_root(cas, record.body, max_cas_payload_len)?;
        }

        // First verify integrity of any cited CAS object or cited record's CAS body.
        for &cite in &record.cites {
            if let Some(target_rec) = anchored.get(&cite) {
                if verified_roots.insert(target_rec.body) {
                    verify_cas_root(cas, target_rec.body, max_cas_payload_len)?;
                }
            } else if visible_cas_roots.contains(&cite) {
                if verified_roots.insert(cite) {
                    verify_cas_root(cas, cite, max_cas_payload_len)?;
                }
            } else if cas
                .contains(cite)
                .map_err(|e| GuardError::digest_mismatch(e.to_string()))?
            {
                // If an object is present in CAS outside the anchor, check its integrity first
                // only if corrupt, otherwise it is dangling at this anchor (`217`).
                if cas.verify(cite, max_cas_payload_len).is_err() {
                    verify_cas_root(cas, cite, max_cas_payload_len)?;
                }
                return Err(GuardError::dangling(
                    cite,
                    format!("cited id {} is not visible at the supplied anchor", cite.to_hex()),
                ));
            } else {
                return Err(GuardError::dangling(
                    cite,
                    format!("cited id {} is absent at the supplied anchor", cite.to_hex()),
                ));
            }
        }

        // Pass 2: Stale-basis check (`214 StaleBasis`, exit 6) naming any superseded dependency.
        for &cite in &record.cites {
            if let Some(&superseding) = superseded.get(&cite) {
                return Err(GuardError::stale_basis(
                    cite,
                    superseding,
                    format!(
                        "cited dependency {} was superseded at the anchor by {}",
                        cite.to_hex(),
                        superseding.to_hex()
                    ),
                ));
            }
        }
    }
    Ok(())
}

/// Evaluate G-LEDGER against a ledger directory on disk at `anchor` (works on any filesystem,
/// read-only, never mutates or repairs bytes).
pub fn check_commit_on_disk(
    base: &Path,
    world: &WorldKind,
    anchor: &Anchor,
    records: &[LedgerRecord],
    options: &StoreOptions,
) -> Result<(), GuardError> {
    let cas = CasStore::open(base).map_err(|e| GuardError::digest_mismatch(e.to_string()))?;
    let anchored = load_anchored_records(base, world, anchor, options)?;
    check_commit_at_anchor(&cas, &anchored, records, options.max_cas_payload_len)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ledger::{
        CommittedHead, encode_frame, encode_head, encode_segment_header, record_digest,
    };
    use fforest_core::ids::{
        CELL_EVID, FamilyDigest, HostId, LedgerCell, TruthCommitment, WorldId,
    };
    use fforest_core::registry::{self as toml_reg, Value as TomlValue};
    use fforest_core::sha256::sha256;
    use fforest_core::time::{ForestTime, TimeBounds, TimeEvidence, TimeSource};
    use std::fs;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU64, Ordering};

    static NEXT_DIR: AtomicU64 = AtomicU64::new(0);

    fn scratch_dir(tag: &str) -> PathBuf {
        let parent = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/guard-tests");
        fs::create_dir_all(&parent).unwrap();
        loop {
            let candidate = parent.join(format!(
                "{tag}-{}-{}",
                std::process::id(),
                NEXT_DIR.fetch_add(1, Ordering::Relaxed)
            ));
            match fs::create_dir(&candidate) {
                Ok(()) => return candidate,
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(e) => panic!("mkdir: {e}"),
            }
        }
    }

    fn sim_world() -> WorldKind {
        WorldKind::Sim {
            world: WorldId(Digest32([0x11; 32])),
            truth: TruthCommitment::new(
                FamilyDigest(Digest32([0x22; 32])),
                Digest32([0x33; 32]),
                Vec::new(),
                HostId::new("syn-sealer").unwrap(),
            )
            .unwrap(),
        }
    }

    fn time_bounds() -> TimeBounds {
        TimeBounds::new(
            ForestTime::from_micros(1_780_000_000_000_000),
            ForestTime::from_micros(1_780_000_000_000_000),
            TimeEvidence {
                source: TimeSource::HostClock,
                receipt: None,
            },
        )
        .unwrap()
    }

    struct ScratchCell {
        dir: PathBuf,
        world: WorldKind,
        cell: LedgerCell,
        records: Vec<LedgerRecord>,
    }

    impl ScratchCell {
        fn new(tag: &str) -> Self {
            Self {
                dir: scratch_dir(tag),
                world: sim_world(),
                cell: CELL_EVID,
                records: Vec::new(),
            }
        }

        fn put_cas(&self, payload: &[u8]) -> Digest32 {
            let mut cas = CasStore::open(&self.dir).unwrap();
            cas.put_bytes(payload).unwrap().root
        }

        fn next_record(&self, body: Digest32, cites: Vec<Digest32>, kind: RecordKind) -> LedgerRecord {
            let seq = (self.records.len() as u64) + 1;
            let prev = self
                .records
                .last()
                .map_or(Digest32([0; 32]), |r| record_digest(r).unwrap());
            let mut sorted_cites = cites;
            sorted_cites.sort();
            sorted_cites.dedup();
            LedgerRecord {
                cell: self.cell,
                epoch: 1,
                seq,
                prev,
                body,
                cites: sorted_cites,
                kind,
                author: None,
                recorded: time_bounds(),
            }
        }

        fn commit_checked(&mut self, anchor: &Anchor, rec: LedgerRecord) -> Result<Digest32, GuardError> {
            check_commit_on_disk(
                &self.dir,
                &self.world,
                anchor,
                std::slice::from_ref(&rec),
                &StoreOptions::default(),
            )?;
            let d = record_digest(&rec).unwrap();
            self.records.push(rec);
            self.flush();
            Ok(d)
        }

        fn flush(&self) {
            let cell_dir = self.dir.join("ledger").join(self.cell.get().to_string());
            let seg_dir = cell_dir.join("segments");
            fs::create_dir_all(&seg_dir).unwrap();
            let mut seg = encode_segment_header(&self.world).unwrap();
            let mut prev = Digest32([0; 32]);
            for r in &self.records {
                seg.extend_from_slice(&encode_frame(r).unwrap());
                prev = record_digest(r).unwrap();
            }
            fs::write(seg_dir.join("00000000000000000001.seg"), seg).unwrap();
            let head = CommittedHead::new(self.cell, 1, self.records.len() as u64, prev).unwrap();
            fs::write(cell_dir.join("head"), encode_head(&head)).unwrap();
        }

        fn current_anchor(&self) -> Anchor {
            if let Some(last) = self.records.last() {
                Anchor::new(vec![(self.cell, last.seq, record_digest(last).unwrap())]).unwrap()
            } else {
                Anchor::default()
            }
        }

        fn head_bytes(&self) -> Vec<u8> {
            fs::read(
                self.dir
                    .join("ledger")
                    .join(self.cell.get().to_string())
                    .join("head"),
            )
            .unwrap()
        }
    }

    impl Drop for ScratchCell {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.dir);
        }
    }

    mod guard {
        use super::*;

        #[test]
        fn dangling_reference_217() {
            let mut cell = ScratchCell::new("dangling-217");
            let b1 = cell.put_cas(b"record-1");
            let r1 = cell.next_record(b1, vec![], RecordKind::Resolution);
            cell.commit_checked(&Anchor::default(), r1).unwrap();
            let head_before = cell.head_bytes();
            let anchor = cell.current_anchor();

            let missing = Digest32([0xDE; 32]);
            let b2 = cell.put_cas(b"record-2");
            let r2 = cell.next_record(b2, vec![missing], RecordKind::Resolution);
            let err = cell.commit_checked(&anchor, r2).unwrap_err();
            assert_eq!((err.code.0, err.exit), (217, 6));
            assert!(err.message.contains(&missing.to_hex()));
            assert_eq!(cell.head_bytes(), head_before);
            assert_eq!(err.as_refusal().unwrap().code().0, 217);
        }

        #[test]
        fn every_cite_resolved() {
            let mut cell = ScratchCell::new("every-cite");
            let b1 = cell.put_cas(b"rec-1");
            let d1 = cell
                .commit_checked(&Anchor::default(), cell.next_record(b1, vec![], RecordKind::Resolution))
                .unwrap();
            let b2 = cell.put_cas(b"rec-2");
            let d2 = cell
                .commit_checked(
                    &cell.current_anchor(),
                    cell.next_record(b2, vec![], RecordKind::Resolution),
                )
                .unwrap();
            let anchor = cell.current_anchor();

            // Third cite missing -> refuses 217 naming third.
            let missing_third = Digest32([0xFF; 32]);
            let b3 = cell.put_cas(b"rec-3");
            let r_bad = cell.next_record(b3, vec![d1, d2, missing_third], RecordKind::Resolution);
            let err = cell.commit_checked(&anchor, r_bad).unwrap_err();
            assert_eq!((err.code.0, err.exit), (217, 6));
            assert!(err.message.contains(&missing_third.to_hex()));

            // Commit third, then all three present -> commits!
            let b3_ok = cell.put_cas(b"rec-3-present");
            let d3 = cell
                .commit_checked(&anchor, cell.next_record(b3_ok, vec![], RecordKind::Resolution))
                .unwrap();
            let anchor3 = cell.current_anchor();
            let b4 = cell.put_cas(b"rec-4");
            let r_ok = cell.next_record(b4, vec![d1, d2, d3], RecordKind::Resolution);
            assert!(cell.commit_checked(&anchor3, r_ok).is_ok());
        }

        #[test]
        fn body_never_decoded() {
            let mut cell = ScratchCell::new("opaque-body");
            let b1 = cell.put_cas(b"dep-1");
            let d1 = cell
                .commit_checked(&Anchor::default(), cell.next_record(b1, vec![], RecordKind::Resolution))
                .unwrap();
            let anchor = cell.current_anchor();

            // Opaque non-UTF-8, non-JSON, arbitrary binary garbage under Custom(999).
            let opaque_garbage = [0xFF, 0x00, 0xFE, 0xED, 0x01, 0x02, 0x80, 0x7F];
            let b_opaque = cell.put_cas(&opaque_garbage);
            let r_custom = cell.next_record(b_opaque, vec![d1], RecordKind::Custom(999));
            assert!(cell.commit_checked(&anchor, r_custom).is_ok());
        }

        #[test]
        fn cited_after_anchor_is_dangling_217() {
            let mut cell = ScratchCell::new("after-anchor-217");
            let b1 = cell.put_cas(b"r1");
            let _d1 = cell
                .commit_checked(&Anchor::default(), cell.next_record(b1, vec![], RecordKind::Resolution))
                .unwrap();
            let old_anchor = cell.current_anchor();

            // Commit r2 AFTER old_anchor.
            let b2 = cell.put_cas(b"r2");
            let d2 = cell
                .commit_checked(&old_anchor, cell.next_record(b2, vec![], RecordKind::Resolution))
                .unwrap();

            // Citing d2 at old_anchor MUST refuse 217 (resolution is at anchor, not "now").
            let b3 = cell.put_cas(b"r3");
            let r3 = cell.next_record(b3, vec![d2], RecordKind::Resolution);
            let err = cell.commit_checked(&old_anchor, r3).unwrap_err();
            assert_eq!((err.code.0, err.exit), (217, 6));
            assert!(err.message.contains(&d2.to_hex()));
        }

        #[test]
        fn digest_mismatch_218() {
            let mut cell = ScratchCell::new("digest-218");
            let b1 = cell.put_cas(b"authentic-body");
            let d1 = cell
                .commit_checked(&Anchor::default(), cell.next_record(b1, vec![], RecordKind::Resolution))
                .unwrap();
            let anchor = cell.current_anchor();
            let head_before = cell.head_bytes();

            // Flip one byte in b1's stored CAS object on disk.
            let cas = CasStore::open(&cell.dir).unwrap();
            let obj_path = cas.object_path(b1);
            let mut raw = fs::read(&obj_path).unwrap();
            let last = raw.len() - 1;
            raw[last] ^= 0xFF;
            fs::write(&obj_path, &raw).unwrap();

            let b2 = cell.put_cas(b"citing-body");
            let r2 = cell.next_record(b2, vec![d1], RecordKind::Resolution);
            let err = cell.commit_checked(&anchor, r2).unwrap_err();
            assert_eq!((err.code.0, err.exit), (218, 8));
            assert_eq!(cell.head_bytes(), head_before);
        }

        #[test]
        fn stale_basis_214_names_dep() {
            let mut cell = ScratchCell::new("stale-214");
            let b1 = cell.put_cas(b"original-claim");
            let d1 = cell
                .commit_checked(&Anchor::default(), cell.next_record(b1, vec![], RecordKind::Resolution))
                .unwrap();
            let a1 = cell.current_anchor();

            // Supersede d1.
            let b_sup = cell.put_cas(b"replacement-claim");
            let d_sup = cell
                .commit_checked(&a1, cell.next_record(b_sup, vec![d1], RecordKind::Supersede))
                .unwrap();
            let a2 = cell.current_anchor();
            let head_before = cell.head_bytes();

            // Committing a record citing d1 at a2 refuses 214 (exit 6) with stale_refs naming d1.
            let b_use = cell.put_cas(b"derived-from-stale");
            let r_use = cell.next_record(b_use, vec![d1], RecordKind::Resolution);
            let err = cell.commit_checked(&a2, r_use).unwrap_err();
            assert_eq!((err.code.0, err.exit), (214, 6));
            assert!(err.message.contains(&d1.to_hex()));
            assert_eq!(err.stale_refs.len(), 1);
            assert_eq!(err.stale_refs[0].expected, d1);
            assert_eq!(err.stale_refs[0].current, d_sup);
            let refusal = err.as_refusal().unwrap();
            assert_eq!(refusal.code().0, 214);
            assert_eq!(refusal.stale_refs().len(), 1);
            assert_eq!(refusal.stale_refs()[0].expected, d1);
            assert_eq!(cell.head_bytes(), head_before);
        }

        #[test]
        fn superseded_after_anchor_not_stale() {
            let mut cell = ScratchCell::new("superseded-after-anchor");
            let b1 = cell.put_cas(b"original");
            let d1 = cell
                .commit_checked(&Anchor::default(), cell.next_record(b1, vec![], RecordKind::Resolution))
                .unwrap();
            let a1 = cell.current_anchor();

            // Supersede d1 AFTER a1.
            let b_sup = cell.put_cas(b"replacement");
            let _d_sup = cell
                .commit_checked(&a1, cell.next_record(b_sup, vec![d1], RecordKind::Supersede))
                .unwrap();

            // Checking a cite to d1 AT a1 (before the supersession) does NOT fire 214!
            let b_use = cell.put_cas(b"as-of-a1");
            let r_use = cell.next_record(b_use, vec![d1], RecordKind::Resolution);
            assert!(
                check_commit_on_disk(&cell.dir, &cell.world, &a1, &[r_use], &StoreOptions::default())
                    .is_ok()
            );
        }

        #[test]
        fn no_repair_in_place() {
            let mut cell = ScratchCell::new("no-repair");
            let b1 = cell.put_cas(b"immutable");
            let d1 = cell
                .commit_checked(&Anchor::default(), cell.next_record(b1, vec![], RecordKind::Resolution))
                .unwrap();
            let anchor = cell.current_anchor();

            let cas = CasStore::open(&cell.dir).unwrap();
            let obj_path = cas.object_path(b1);
            let mut tampered = fs::read(&obj_path).unwrap();
            let last = tampered.len() - 1;
            tampered[last] ^= 0x55;
            fs::write(&obj_path, &tampered).unwrap();
            let tampered_sha = sha256(&tampered);
            let head_sha = sha256(&cell.head_bytes());

            // 218 refusal leaves tampered CAS bytes and head byte-identical.
            let b2 = cell.put_cas(b"c2");
            let r_218 = cell.next_record(b2, vec![d1], RecordKind::Resolution);
            assert_eq!(cell.commit_checked(&anchor, r_218).unwrap_err().code.0, 218);
            assert_eq!(sha256(&fs::read(&obj_path).unwrap()), tampered_sha);
            assert_eq!(sha256(&cell.head_bytes()), head_sha);

            // 217 refusal leaves stored bytes byte-identical.
            let r_217 = cell.next_record(b2, vec![Digest32([0x99; 32])], RecordKind::Resolution);
            assert_eq!(cell.commit_checked(&anchor, r_217).unwrap_err().code.0, 217);
            assert_eq!(sha256(&fs::read(&obj_path).unwrap()), tampered_sha);
            assert_eq!(sha256(&cell.head_bytes()), head_sha);
        }
    }

    mod registry {
        use super::*;

        fn read_refusal_exits() -> BTreeMap<u16, (String, u8)> {
            let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../registries/refusals.toml");
            let bytes = fs::read(&path).expect("read registries/refusals.toml");
            let doc = toml_reg::parse("registries/refusals.toml", &bytes)
                .expect("parse registries/refusals.toml");
            let mut out = BTreeMap::new();
            if let Some(TomlValue::Array(rows)) = doc.root.get("refusal") {
                for item in rows {
                    if let TomlValue::Table(tbl) = item {
                        let code = match tbl.get("code") {
                            Some(TomlValue::Int(n)) => *n as u16,
                            Some(TomlValue::Str(s)) => s
                                .strip_prefix("FFOREST-REF-")
                                .unwrap_or(s)
                                .parse::<u16>()
                                .unwrap(),
                            _ => continue,
                        };
                        let name = match tbl.get("name") {
                            Some(TomlValue::Str(s)) => s.clone(),
                            _ => String::new(),
                        };
                        let exit = match tbl.get("exit") {
                            Some(TomlValue::Int(n)) => *n as u8,
                            _ => 0,
                        };
                        out.insert(code, (name, exit));
                    }
                }
            }
            out
        }

        #[test]
        fn codes_214_217_218_present() {
            let rows = read_refusal_exits();
            assert_eq!(rows.get(&214).map(|(_, e)| *e), Some(6), "214 StaleBasis exit 6");
            assert_eq!(rows.get(&217).map(|(_, e)| *e), Some(6), "217 DanglingReference exit 6");
            assert_eq!(rows.get(&218).map(|(_, e)| *e), Some(8), "218 DigestMismatch exit 8");
        }

        #[test]
        fn code_247_present() {
            let rows = read_refusal_exits();
            let (name, exit) = rows.get(&247).expect("247 HumanActUnverified row present");
            assert!(name.contains("HumanActUnverified"), "unexpected 247 name: {name}");
            assert_eq!(*exit, 7, "247 HumanActUnverified exit 7");
        }
    }
}
