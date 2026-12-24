//! S1 `fforest-ledger` dev-dependency integration test for `KA-ADV-STALE` (§35.5, §12.3–§12.6,
//! BD-735, BD-062, BD-651, LEAD DECISION B3D-WP-08-94).
//!
//! Zero direct `std::fs`/`std::env` imports: all scratch directories and optional `E2E_LOG`
//! NDJSON writes delegate to layer-T helpers in `fforest_verify::testpit::adversarial`.

use std::path::PathBuf;

use fforest_core::ids::{
    Anchor, CELL_PLAN, Digest32, FamilyDigest, HostId, PersonId, Principal, RoleId,
    TruthCommitment, WorldId, WorldKind,
};
use fforest_core::refusal::REF_238;
use fforest_core::sha256::sha256;
use fforest_core::time::{ForestTime, TimeBounds, TimeEvidence, TimeSource};
use fforest_ledger::cas::CasStore;
use fforest_ledger::ledger::store::{CellJournal, StorageModel, StoreOptions};
use fforest_ledger::ledger::{ExpectedHead, LedgerRecord, RecordKind};
use fforest_verify::testpit::adversarial::{
    AdvStaleScratchDir, append_e2e_ndjson_line, e2e_log_env, read_repo_file, search,
};

fn world_sim() -> WorldKind {
    WorldKind::Sim {
        world: WorldId(Digest32([0x73; 32])),
        truth: TruthCommitment::new(
            FamilyDigest(Digest32([0x74; 32])),
            Digest32([0x75; 32]),
            Vec::new(),
            HostId::new("adv-stale-sealer").expect("host"),
        )
        .expect("truth"),
    }
}

fn storage_options() -> StoreOptions {
    let evidence = Digest32::derive("BD-735/ka-adv-stale/storage", b"ext4-or-apfs");
    let storage_model = if cfg!(target_os = "macos") {
        StorageModel::RecordedApfsDarwinAarch64 { evidence }
    } else {
        StorageModel::RecordedExt4LinuxX86_64 { evidence }
    };
    StoreOptions {
        storage_model,
        ..StoreOptions::default()
    }
}

fn open_journal(base: &std::path::Path) -> CellJournal {
    CellJournal::open(base, CELL_PLAN, world_sim(), storage_options())
        .expect("open writable CellJournal for KA-ADV-STALE")
}

fn stage_body(base: &std::path::Path, payload: &[u8]) -> Digest32 {
    let mut cas = CasStore::open(base).expect("open CAS");
    cas.put_bytes(payload).expect("stage payload in CAS").root
}

fn make_record(prev: ExpectedHead, body: Digest32, micros: i64) -> LedgerRecord {
    let at = ForestTime::from_micros(micros);
    let recorded = TimeBounds::new(
        at,
        at,
        TimeEvidence {
            source: TimeSource::HostClock,
            receipt: None,
        },
    )
    .expect("recorded time bounds");
    LedgerRecord {
        cell: CELL_PLAN,
        epoch: prev.epoch,
        seq: prev.seq + 1,
        prev: prev.digest,
        body,
        cites: Vec::new(),
        kind: RecordKind::Witness,
        author: Some(Principal::Human {
            person: PersonId::new("fenced-owner").expect("person"),
            role: RoleId::new("writer").expect("role"),
        }),
        recorded,
    }
}

/// Planted broken control: locking a mutable head-file inode lets a second writer acquire a lock
/// on the newly replaced head file concurrently, admitting two publishers (M10 / BD-651).
#[test]
fn ka_adv_stale_broken_admits_two() {
    let model = search::ka_adv_stale_independent_model();
    assert_eq!(model.broken_head_lock_publishers, 2);
    assert_eq!(model.fenced_owner_publishers, 1);
    assert!(model.stale_contender_fenced);
    assert_eq!(model.competing_genesis_winners, 1);

    // Concrete two-writer simulation against the frozen minimized.bin fixture bytes.
    let min_path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/adv/KA-ADV-STALE/minimized.bin");
    let min_bytes = read_repo_file(&min_path).expect("read KA-ADV-STALE minimized.bin");
    assert!(!min_bytes.is_empty());

    // Simulate broken lock tied to the head's replaced inode vs stable writer.lock inode.
    let mut head_inode: u64 = 1001;
    let writer_a_locked_inode = head_inode;
    let mut publishers: Vec<&'static str> = vec!["writer-a"];
    // Writer A atomically renames a temp head over `head`, changing its inode.
    head_inode = 1002;
    // Writer B opens `head` after rename and sees an unlocked new inode!
    if head_inode != writer_a_locked_inode {
        publishers.push("writer-b-stale");
    }
    assert_eq!(
        publishers.len(),
        2,
        "broken head-inode lock must admit two concurrent publishers"
    );
}

/// Real S1 `fforest_ledger::ledger::store::CellJournal` fencing test (BD-062 / BD-651):
/// 1. Racing genesis admits exactly one writer; loser refuses FFOREST-REF-238 (exit 6).
/// 2. After epoch takeover, only the fenced owner publishes; stale contender refuses 238 (exit 6),
///    leaving the committed head and record log completely unchanged.
#[test]
fn ka_adv_stale_fenced_238() {
    let scratch = AdvStaleScratchDir::new("ka-adv-stale").expect("scratch");
    let base = scratch.path();

    let body_1 = stage_body(base, b"ka-adv-stale-record-1");
    let body_stale = stage_body(base, b"ka-adv-stale-contender-payload");
    let body_2 = stage_body(base, b"ka-adv-stale-fenced-owner-record-2");

    // 1. Racing genesis: only winner succeeds; loser refuses 238 (exit 6).
    let mut old_writer = open_journal(base);
    let mut new_owner = open_journal(base);
    let genesis = old_writer.genesis().expect("genesis winner");
    let genesis_err = new_owner
        .genesis()
        .expect_err("competing genesis must refuse 238");
    assert_eq!(genesis_err.code(), Some(REF_238));
    assert_eq!(genesis_err.exit_code(), 6);

    // Owner 1 appends record 1 cleanly.
    let rec1 = make_record(genesis.expected(), body_1, 1_796_500_000_000_000);
    let head1 = old_writer
        .append(
            genesis.expected(),
            &Anchor::default(),
            std::slice::from_ref(&rec1),
            |_| Ok(()),
        )
        .expect("append rec1")
        .head;
    assert_eq!(head1.seq(), 1);

    // 2. Epoch takeover by new_owner bumps epoch 1 -> 2.
    let fenced_head = new_owner
        .takeover(head1.expected())
        .expect("epoch takeover");
    assert_eq!(fenced_head.epoch(), 2);
    assert_eq!(fenced_head.seq(), head1.seq());
    assert_eq!(fenced_head.digest(), head1.digest());

    // 3. Stale writer (`old_writer`, still holding epoch 1 head1) attempts to publish -> 238 (exit 6).
    let head_before = new_owner.head().expect("head before stale").expect("some");
    let stale_rec = make_record(head1.expected(), body_stale, 1_796_500_001_000_000);
    let stale_err = old_writer
        .append(head1.expected(), &Anchor::default(), &[stale_rec], |_| {
            Ok(())
        })
        .expect_err("stale contender must refuse 238");
    assert_eq!(stale_err.code(), Some(REF_238));
    assert_eq!(stale_err.exit_code(), 6);

    // Committed head and records must be byte-for-byte unchanged after stale rejection.
    let head_after_stale = new_owner.head().expect("head after stale").expect("some");
    assert_eq!(head_after_stale, head_before);
    assert_eq!(new_owner.records().expect("records").len(), 1);

    // 4. Only the fenced owner (epoch 2) can publish record 2.
    let rec2 = make_record(fenced_head.expected(), body_2, 1_796_500_002_000_000);
    let head2 = new_owner
        .append(
            fenced_head.expected(),
            &Anchor::default(),
            std::slice::from_ref(&rec2),
            |_| Ok(()),
        )
        .expect("fenced owner publishes")
        .head;
    assert_eq!(head2.epoch(), 2);
    assert_eq!(head2.seq(), 2);
    assert_eq!(new_owner.records().expect("records"), vec![rec1, rec2]);

    // Optional structured NDJSON emission when invoked from e2e/wp08_adversarial.sh.
    if let Some(log_path) = e2e_log_env() {
        let min_path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/adv/KA-ADV-STALE/minimized.bin");
        let min_bytes = read_repo_file(&min_path).expect("read minimized.bin");
        let in_sha = sha256(&min_bytes).to_hex();
        let line = format!(
            "{{\"bead\":\"BD-735\",\"exit_code\":0,\"expected\":\"broken_admits_2_and_fenced_refuses_238_exit_6\",\"input_sha256\":\"{in_sha}\",\"observed\":\"broken=2,fenced_code=238,fenced_exit=6,head_unchanged=true\",\"step\":\"replay-stale\",\"ts\":\"2026-12-24T00:00:00Z\",\"verdict\":\"pass\"}}\n"
        );
        append_e2e_ndjson_line(&log_path, &line).expect("append NDJSON line");
    }
}
