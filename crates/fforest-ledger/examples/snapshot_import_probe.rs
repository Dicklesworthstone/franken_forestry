#![forbid(unsafe_code)]
//! BD-880 E2E probe (`e2e/wp08_snapshot_import.sh`): exercises main-side `FMT-SNAP-1`
//! import, witness join, outage recovery, restatement preservation, and refusal checks.

use fforest_core::data_contract::{Cadence, OutcomeVintageRule, ResolverSourceSpec};
use fforest_core::ids::{
    Anchor, CELL_FCST, Digest32, PersonId, Principal, ReleaseId, RoleId, SessionId, SnapshotId,
    SourceId,
};
use fforest_core::refusal::Refusal;
use fforest_core::sha256::sha256;
use fforest_core::snapshot::Snapshot;
use fforest_core::time::{
    CivilDate, ForestTime, TimeBounds, TimeEvidence, TimeSource, VintageRef,
};
use fforest_ledger::cas::CasStore;
use fforest_ledger::forecast_registry::FcstRegistry;
use fforest_ledger::forecast_registry::snapshot_import::{
    LocalGitReceiveSubmitter, StagedSnapshotBundle, WitnessOutage, import_snapshot, snapshot,
    snapshot_index,
};
use fforest_ledger::ledger::store::{StorageModel, StoreOptions};
use fforest_ledger::ledger::{LedgerRecord, RecordKind};
use fforest_ledger::witness::{
    GitReceiveToken, WitnessKeyRow, WitnessKeys, WitnessKind, WitnessReceipt, encode as encode_witness,
    head_manifest, synthetic_keypair,
};
use fforest_verify::forecast::public_real_world;
use std::path::Path;

const EXT4_EVIDENCE: Digest32 = Digest32([0xE4; 32]);
const WITNESS_SEED: [u8; 32] = [0x42; 32];
const COMMIT_HEX: &str = "0c02079000000000000000000000000000000000";

fn ts(y: i32, m: u8, day: u8) -> ForestTime {
    ForestTime::from_civil(CivilDate::new(y, m, day).unwrap(), 0).unwrap()
}

fn bounds(t: ForestTime, source: TimeSource) -> TimeBounds {
    TimeBounds::new(t, t, TimeEvidence { source, receipt: None }).unwrap()
}

fn human_mirror() -> Principal {
    Principal::Human {
        person: PersonId("mirror-ops".into()),
        role: RoleId("fforest-mirror".into()),
    }
}

fn witness_keys() -> WitnessKeys {
    let (pub_key, key_id) = synthetic_keypair(&WITNESS_SEED);
    WitnessKeys::from_rows(vec![WitnessKeyRow {
        remote: "origin".into(),
        ed25519_pub: pub_key,
        key_id,
        added_by: human_mirror(),
    }])
    .unwrap()
}

fn open_reg(dir: &Path) -> FcstRegistry {
    let _ = std::fs::remove_dir_all(dir);
    std::fs::create_dir_all(dir).unwrap();
    let opts = StoreOptions {
        storage_model: StorageModel::RecordedExt4LinuxX86_64 {
            evidence: EXT4_EVIDENCE,
        },
        ..StoreOptions::default()
    };
    let mut reg = FcstRegistry::open(dir, public_real_world(), opts).unwrap();
    reg.set_witness_config("origin", witness_keys());
    reg.set_ledger_clock(bounds(ts(2026, 4, 1), TimeSource::HostClock));
    for (src, stream) in [
        ("tx.tfs.ttpt", "tx.ttpt.pine_saw"),
        ("la.ldaf.qtr", "la.ldaf.pine_saw"),
        ("usfs.fia", "ga.fia.plot_grm"),
    ] {
        reg.register_resolver(ResolverSourceSpec {
            source_key: src.into(),
            stream_id: stream.into(),
            region_domain: "us-south".into(),
            cluster_unit: "release_epoch".into(),
            unit_basis: "USD/green_short_ton".into(),
            outcome_vintage_rule: OutcomeVintageRule::FirstPublicationHashed,
            expected_lag_days: (46, 72),
            cadence: Cadence::Bimonthly,
            prior_rho: None,
        })
        .unwrap();
    }
    reg
}

fn make_bundle(
    source: &str,
    release: &str,
    published: ForestTime,
    mirror: Principal,
    blob: Vec<u8>,
) -> (StagedSnapshotBundle, SnapshotId) {
    let src = SourceId(source.into());
    let snap = Snapshot::new(
        src.clone(),
        VintageRef {
            source: src,
            tag: format!("{release}-v1"),
        },
        ReleaseId(release.into()),
        bounds(published, TimeSource::Publisher),
        sha256(&blob),
        published,
        sha256(b"terms-v1"),
        mirror,
    )
    .unwrap();
    let sid = snap.id();
    let bundle = StagedSnapshotBundle {
        snapshot_bytes: snap.p8_bytes(),
        publisher_blob: blob,
        mirror_receipt: None,
    };
    (bundle, sid)
}

fn submitter(at: ForestTime) -> LocalGitReceiveSubmitter {
    LocalGitReceiveSubmitter {
        seed: WITNESS_SEED,
        commit_id: COMMIT_HEX.into(),
        refname: "refs/heads/witness-fcst".into(),
        received: at,
    }
}

fn exit_refusal(r: Refusal) -> ! {
    eprintln!("{}: {:?}", r.code(), r.where_());
    std::process::exit(i32::from(r.exit().0));
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() != 3 {
        eprintln!("usage: snapshot_import_probe <step> <scratch_dir>");
        std::process::exit(2);
    }
    let step = args[1].as_str();
    let dir = Path::new(&args[2]).join(step);

    match step {
        "import_ttpt" => {
            let mut reg = open_reg(&dir);
            let (b, sid) = make_bundle(
                "tx.tfs.ttpt",
                "2026-01",
                ts(2026, 4, 15),
                human_mirror(),
                b"{\"rows\":[]}".to_vec(),
            );
            let h = reg.expected_head().unwrap();
            let out = import_snapshot(&mut reg, &b, sid, h, &submitter(ts(2026, 4, 16))).unwrap();
            assert!(!out.deduped);
            let view = snapshot(&reg, sid).unwrap().unwrap();
            assert!(view.snapshot.witness().is_some());
            println!("witness={}", view.snapshot.witness().unwrap().0.to_hex());
        }
        "reimport" => {
            let mut reg = open_reg(&dir);
            let (b, sid) = make_bundle(
                "tx.tfs.ttpt",
                "2026-01",
                ts(2026, 4, 15),
                human_mirror(),
                b"{\"rows\":[]}".to_vec(),
            );
            let h0 = reg.expected_head().unwrap();
            import_snapshot(&mut reg, &b, sid, h0, &submitter(ts(2026, 4, 16))).unwrap();
            let h1 = reg.expected_head().unwrap();
            let out2 = import_snapshot(&mut reg, &b, sid, h1, &submitter(ts(2026, 4, 16))).unwrap();
            assert!(out2.deduped);
            assert_eq!(reg.expected_head().unwrap(), h1);
            println!("deduped=true");
        }
        "tamper" => {
            let mut reg = open_reg(&dir);
            let (mut b, sid) = make_bundle(
                "tx.tfs.ttpt",
                "2026-01",
                ts(2026, 4, 15),
                human_mirror(),
                b"{\"rows\":[]}".to_vec(),
            );
            b.publisher_blob[0] ^= 0x01;
            let h = reg.expected_head().unwrap();
            match import_snapshot(&mut reg, &b, sid, h, &WitnessOutage) {
                Ok(_) => std::process::exit(1),
                Err(r) => exit_refusal(r),
            }
        }
        "agent_mirror" => {
            let mut reg = open_reg(&dir);
            let agent = Principal::Agent {
                program: "codex".into(),
                model: "gpt-5".into(),
                version: "1.0.0".into(),
                session: SessionId("sess-bd880".into()),
            };
            let (b, sid) = make_bundle(
                "tx.tfs.ttpt",
                "2026-01",
                ts(2026, 4, 15),
                agent,
                b"{\"rows\":[]}".to_vec(),
            );
            let h = reg.expected_head().unwrap();
            match import_snapshot(&mut reg, &b, sid, h, &WitnessOutage) {
                Ok(_) => std::process::exit(1),
                Err(r) => exit_refusal(r),
            }
        }
        "other_role" => {
            let mut reg = open_reg(&dir);
            let other = Principal::Human {
                person: PersonId("owner-1".into()),
                role: RoleId("owner".into()),
            };
            let (b, sid) = make_bundle(
                "tx.tfs.ttpt",
                "2026-01",
                ts(2026, 4, 15),
                other,
                b"{\"rows\":[]}".to_vec(),
            );
            let h = reg.expected_head().unwrap();
            match import_snapshot(&mut reg, &b, sid, h, &WitnessOutage) {
                Ok(_) => std::process::exit(1),
                Err(r) => exit_refusal(r),
            }
        }
        "unpinned" => {
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).unwrap();
            let opts = StoreOptions {
                storage_model: StorageModel::RecordedExt4LinuxX86_64 {
                    evidence: EXT4_EVIDENCE,
                },
                ..StoreOptions::default()
            };
            // Registry without any pinned resolver row for `tx.tfs.ttpt` refuses 258 (exit 6).
            let mut reg = FcstRegistry::open(&dir, public_real_world(), opts).unwrap();
            let (b, sid) = make_bundle(
                "tx.tfs.ttpt",
                "2026-01",
                ts(2026, 4, 15),
                human_mirror(),
                b"{\"rows\":[]}".to_vec(),
            );
            let h = reg.expected_head().unwrap();
            match import_snapshot(&mut reg, &b, sid, h, &WitnessOutage) {
                Ok(_) => std::process::exit(1),
                Err(r) => exit_refusal(r),
            }
        }
        "unregistered_source" => {
            let mut reg = open_reg(&dir);
            let (b, sid) = make_bundle(
                "unregistered.src",
                "2026-01",
                ts(2026, 4, 15),
                human_mirror(),
                b"{\"rows\":[]}".to_vec(),
            );
            let h = reg.expected_head().unwrap();
            match import_snapshot(&mut reg, &b, sid, h, &WitnessOutage) {
                Ok(_) => std::process::exit(1),
                Err(r) => exit_refusal(r),
            }
        }
        "witness_set_in_staged" => {
            let mut reg = open_reg(&dir);
            let (b, sid) = make_bundle(
                "tx.tfs.ttpt",
                "2026-01",
                ts(2026, 4, 15),
                human_mirror(),
                b"{\"rows\":[]}".to_vec(),
            );
            let with_w = Snapshot::from_p8(&b.snapshot_bytes)
                .unwrap()
                .with_witness(fforest_core::ids::WitnessDigest(Digest32([0x77; 32])));
            let bad_bundle = StagedSnapshotBundle {
                snapshot_bytes: with_w.p8_bytes(),
                publisher_blob: b.publisher_blob,
                mirror_receipt: None,
            };
            let h = reg.expected_head().unwrap();
            match import_snapshot(&mut reg, &bad_bundle, sid, h, &WitnessOutage) {
                Ok(_) => std::process::exit(1),
                Err(r) => exit_refusal(r),
            }
        }
        "outage_then_witness" => {
            let mut reg = open_reg(&dir);
            let (b, sid) = make_bundle(
                "tx.tfs.ttpt",
                "2026-01",
                ts(2026, 4, 15),
                human_mirror(),
                b"{\"rows\":[]}".to_vec(),
            );
            let h0 = reg.expected_head().unwrap();
            import_snapshot(&mut reg, &b, sid, h0, &WitnessOutage).unwrap();
            assert!(snapshot(&reg, sid).unwrap().unwrap().snapshot.witness().is_none());

            // Now append a covering WitnessReceipt.
            let h1 = reg.expected_head().unwrap();
            let anchor = Anchor::new(vec![(CELL_FCST, h1.seq, h1.digest)]).unwrap();
            let manifest = head_manifest(&anchor);
            let tok = GitReceiveToken::sign_with_seed(
                &WITNESS_SEED,
                manifest,
                COMMIT_HEX,
                "refs/heads/witness-fcst",
                ts(2026, 4, 16),
            )
            .unwrap();
            let receipt = WitnessReceipt {
                head: anchor,
                manifest,
                witness: WitnessKind::GitReceive,
                token: tok.encode().unwrap(),
                at: bounds(ts(2026, 4, 16), TimeSource::Witness),
            };
            let mut cas = CasStore::open(reg.base()).unwrap();
            let w_obj = cas.put_bytes(&encode_witness(&receipt).unwrap()).unwrap();
            reg.append_raw_guarded(
                LedgerRecord {
                    cell: CELL_FCST,
                    epoch: 1,
                    seq: h1.seq + 1,
                    prev: h1.digest,
                    body: w_obj.root,
                    cites: vec![],
                    kind: RecordKind::Witness,
                    author: None,
                    recorded: bounds(ts(2026, 4, 16), TimeSource::HostClock),
                },
                h1,
            )
            .unwrap();
            assert!(snapshot(&reg, sid).unwrap().unwrap().snapshot.witness().is_some());
            println!("outage_then_witness=ok");
        }
        "restated_ldaf" => {
            let mut reg = open_reg(&dir);
            let (b1, sid1) = make_bundle(
                "la.ldaf.qtr",
                "2025-Q4",
                ts(2026, 1, 20),
                human_mirror(),
                b"{\"v\":1}".to_vec(),
            );
            let (b2, sid2) = make_bundle(
                "la.ldaf.qtr",
                "2025-Q4",
                ts(2026, 3, 15),
                human_mirror(),
                b"{\"v\":2}".to_vec(),
            );
            let h0 = reg.expected_head().unwrap();
            import_snapshot(&mut reg, &b1, sid1, h0, &WitnessOutage).unwrap();
            let h1 = reg.expected_head().unwrap();
            import_snapshot(&mut reg, &b2, sid2, h1, &WitnessOutage).unwrap();
            let idx = snapshot_index(&reg).unwrap();
            let count = idx.value.len();
            assert_eq!(count, 2);
            assert!(snapshot(&reg, sid1).unwrap().is_some());
            println!("restated_count=2");
        }
        "fia_gate_snapshots" => {
            let mut reg = open_reg(&dir);
            for (tag, day) in [("v0", ts(2023, 5, 19)), ("v1", ts(2023, 11, 3)), ("v2", ts(2025, 2, 12))] {
                let (b, sid) = make_bundle(
                    "usfs.fia",
                    "GA-2023",
                    day,
                    human_mirror(),
                    format!("{{\"v\":\"{tag}\"}}").into_bytes(),
                );
                let h = reg.expected_head().unwrap();
                import_snapshot(&mut reg, &b, sid, h, &WitnessOutage).unwrap();
            }
            let idx = snapshot_index(&reg).unwrap();
            let count = idx.value.len();
            assert_eq!(count, 3);
            println!("fia_snapshots=3");
        }
        other => {
            eprintln!("unknown step: {other}");
            std::process::exit(2);
        }
    }
}
