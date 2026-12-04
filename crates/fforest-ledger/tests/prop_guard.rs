//! Property & metamorphic tests for BD-063 G-LEDGER guard.

use fforest_core::ids::{
    Anchor, CELL_EVID, Digest32, FamilyDigest, HostId, TruthCommitment, WorldId, WorldKind,
};
use fforest_core::lift::philox::philox4x32_10;
use fforest_core::sha256::sha256;
use fforest_core::time::{ForestTime, TimeBounds, TimeEvidence, TimeSource};
use fforest_ledger::cas::CasStore;
use fforest_ledger::ledger::guard::check_commit_on_disk;
use fforest_ledger::ledger::store::StoreOptions;
use fforest_ledger::ledger::{
    CommittedHead, LedgerRecord, RecordKind, encode_frame, encode_head, encode_segment_header,
    record_digest,
};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_DIR: AtomicU64 = AtomicU64::new(0);

fn scratch_dir(tag: &str) -> PathBuf {
    let parent = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/prop-guard");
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

fn flush_cell(dir: &Path, world: &WorldKind, records: &[LedgerRecord]) -> (PathBuf, PathBuf) {
    let cell_dir = dir.join("ledger").join(CELL_EVID.get().to_string());
    let seg_dir = cell_dir.join("segments");
    fs::create_dir_all(&seg_dir).unwrap();
    let mut seg = encode_segment_header(world).unwrap();
    let mut prev = Digest32([0; 32]);
    for r in records {
        seg.extend_from_slice(&encode_frame(r).unwrap());
        prev = record_digest(r).unwrap();
    }
    let seg_path = seg_dir.join("00000000000000000001.seg");
    fs::write(&seg_path, seg).unwrap();
    let head = CommittedHead::new(CELL_EVID, 1, records.len() as u64, prev).unwrap();
    let head_path = cell_dir.join("head");
    fs::write(&head_path, encode_head(&head)).unwrap();
    (head_path, seg_path)
}

fn make_rec(seq: u64, prev: Digest32, body: Digest32, cites: Vec<Digest32>, kind: RecordKind) -> LedgerRecord {
    LedgerRecord {
        cell: CELL_EVID,
        epoch: 1,
        seq,
        prev,
        body,
        cites,
        kind,
        author: None,
        recorded: TimeBounds::new(
            ForestTime::from_micros(1_780_000_000_000_000 + seq as i64),
            ForestTime::from_micros(1_780_000_000_000_000 + seq as i64),
            TimeEvidence {
                source: TimeSource::HostClock,
                receipt: None,
            },
        )
        .unwrap(),
    }
}

mod prop {
    use super::*;

    #[test]
    fn guard_refusals_leave_state_unchanged() {
        let world = sim_world();
        for trial in 0u32..16 {
            let dir = scratch_dir(&format!("unchanged-{trial}"));
            let mut cas = CasStore::open(&dir).unwrap();
            let mut records = Vec::new();
            let mut digests = Vec::new();

            // Seed 3 valid records, with record 0 superseded by record 2.
            let b0 = cas.put_bytes(format!("t{trial}-r0").as_bytes()).unwrap().root;
            let r0 = make_rec(1, Digest32([0; 32]), b0, vec![], RecordKind::Resolution);
            let d0 = record_digest(&r0).unwrap();
            records.push(r0);
            digests.push(d0);

            let b1 = cas.put_bytes(format!("t{trial}-r1").as_bytes()).unwrap().root;
            let r1 = make_rec(2, d0, b1, vec![d0], RecordKind::Resolution);
            let d1 = record_digest(&r1).unwrap();
            records.push(r1);
            digests.push(d1);

            let b2 = cas.put_bytes(format!("t{trial}-r2").as_bytes()).unwrap().root;
            let r2 = make_rec(3, d1, b2, vec![d0], RecordKind::Supersede);
            let d2 = record_digest(&r2).unwrap();
            records.push(r2);
            digests.push(d2);

            let (head_path, seg_path) = flush_cell(&dir, &world, &records);
            let anchor = Anchor::new(vec![(CELL_EVID, 3, d2)]).unwrap();
            let head_sha = sha256(&fs::read(&head_path).unwrap());
            let seg_sha = sha256(&fs::read(&seg_path).unwrap());

            let rnd = philox4x32_10([trial, 1, 0, 0], [0x63, 0x01]);
            let b_new = cas.put_bytes(format!("t{trial}-new").as_bytes()).unwrap().root;
            let case = rnd[0] % 3;
            let expected_code = match case {
                0 => {
                    // Planted dangling reference -> 217
                    let ghost = Digest32([(rnd[1] as u8).wrapping_add(1); 32]);
                    let bad = make_rec(4, d2, b_new, vec![ghost], RecordKind::Resolution);
                    let err = check_commit_on_disk(&dir, &world, &anchor, &[bad], &StoreOptions::default())
                        .unwrap_err();
                    assert_eq!(err.code.0, 217);
                    217
                }
                1 => {
                    // Planted stale reference -> 214
                    let bad = make_rec(4, d2, b_new, vec![d0], RecordKind::Resolution);
                    let err = check_commit_on_disk(&dir, &world, &anchor, &[bad], &StoreOptions::default())
                        .unwrap_err();
                    assert_eq!(err.code.0, 214);
                    214
                }
                _ => {
                    // Planted tampered CAS object -> 218
                    let p = cas.object_path(b1);
                    let mut raw = fs::read(&p).unwrap();
                    let last = raw.len() - 1;
                    raw[last] ^= 0xFF;
                    fs::write(&p, raw).unwrap();
                    let bad = make_rec(4, d2, b_new, vec![d1], RecordKind::Resolution);
                    let err = check_commit_on_disk(&dir, &world, &anchor, &[bad], &StoreOptions::default())
                        .unwrap_err();
                    assert_eq!(err.code.0, 218);
                    218
                }
            };
            assert!(expected_code > 0);
            assert_eq!(sha256(&fs::read(&head_path).unwrap()), head_sha);
            assert_eq!(sha256(&fs::read(&seg_path).unwrap()), seg_sha);
            let _ = fs::remove_dir_all(&dir);
        }
    }

    #[test]
    fn resolution_monotone_in_anchor() {
        let world = sim_world();
        let dir = scratch_dir("monotone");
        let mut cas = CasStore::open(&dir).unwrap();
        let mut records = Vec::new();
        let mut anchors = Vec::new();
        let mut digests = Vec::new();
        let mut prev = Digest32([0; 32]);

        for seq in 1u64..=8 {
            let b = cas.put_bytes(format!("mono-{seq}").as_bytes()).unwrap().root;
            let rec = make_rec(seq, prev, b, vec![], RecordKind::Resolution);
            let d = record_digest(&rec).unwrap();
            prev = d;
            records.push(rec);
            digests.push(d);
            anchors.push(Anchor::new(vec![(CELL_EVID, seq, d)]).unwrap());
        }
        flush_cell(&dir, &world, &records);

        let b_probe = cas.put_bytes(b"probe-body").unwrap().root;
        for (i, &target_d) in digests.iter().enumerate() {
            for (j, anc_j) in anchors.iter().enumerate() {
                let probe = make_rec(9, prev, b_probe, vec![target_d], RecordKind::Resolution);
                let res = check_commit_on_disk(&dir, &world, anc_j, &[probe], &StoreOptions::default());
                if j >= i {
                    assert!(res.is_ok(), "id at seq {} must resolve at later anchor seq {}", i + 1, j + 1);
                } else {
                    assert_eq!(
                        res.unwrap_err().code.0,
                        217,
                        "id at seq {} must refuse 217 at earlier anchor seq {}",
                        i + 1,
                        j + 1
                    );
                }
            }
        }
        let _ = fs::remove_dir_all(&dir);
    }
}
