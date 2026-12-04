#![forbid(unsafe_code)]
//! BD-652 clean-host restoration drill probe (`FMT-RECOVERY-1`, GATE-LEDGER-01 recovery leg).
//!
//! Executes the full synthetic multi-cell backup, clean-host offline restore, missing-CAS 241
//! drill, authority reconciliation, signed gap-free `RecoveryReceipt` reopening (BD-062 takeover),
//! pinned pre-N−1 v1 archive read, signed tombstone application, BD-067 `243` erased-payload
//! replay, and RPO/RTO measurement, printing canonical JSON lines for `e2e/recovery.sh` and BD-078.

use fforest_core::canonical::{self, Canonical, Value};
use fforest_core::ids::{
    Anchor, AnchorPoint, AnchorRef, BaselineId, CELL_CLAIM, CELL_EVID, CertRef, Digest32,
    KernelRef, OccurrenceId, PersonId, Principal, RoleId, Sha256, TenantId, WorldKind,
};
use fforest_core::refusal::RefusalCode;
use fforest_core::time::{ForestTime, TimeBounds, TimeEvidence, TimeSource};
use fforest_ledger::cas::CasStore;
use fforest_ledger::ledger::store::{CellJournal, StorageModel, StoreOptions};
use fforest_ledger::ledger::{LedgerRecord, RecordKind};
use fforest_ledger::recovery::{
    AlphaAdmission, ArchiveRecord, AuthorityJournal, FixtureCipherKey, LeaseEntry,
    OccurrenceEntry, OccurrenceState, PinnedV1ArchiveReader, ReservationEntry, RestoreSession,
    SigningEpochEntry, SyntheticKeypair, TombstoneEntry, TombstoneJournal, create_backup,
    delete_cas_object_from_backup, read_live_archive,
};
use fforest_ledger::replay::{
    DeterminismClass, KernelCatalog, MemorySealedStatus, ReplayEnv, ReplaySpec, RetentionRecord,
    default_m0_kernel_registry, execute_and_certify, parse_unavailable_locator, replay_with_env,
    semantics_digest,
};
use fforest_ledger::witness::{
    GitReceiveToken, WitnessKeyRow, WitnessKeys, WitnessKind, WitnessReceipt, head_manifest,
    synthetic_keypair as witness_synthetic_keypair,
};
use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

const REMOTE: &str = "git.recovery-drill.example";
const WITNESS_SEED: [u8; 32] = [0x42; 32];
const RECOVERY_SEED: [u8; 32] = [0x61; 32];
const AUTHORITY_SEED: [u8; 32] = [0x62; 32];
const TOMBSTONE_SEED: [u8; 32] = [0x63; 32];
const CIPHER_KEY: [u8; 32] = [0x64; 32];
const CIPHER_NONCE: [u8; 24] = [0x65; 24];
const COMMIT_ID: &str = "0123456789abcdef0123456789abcdef01234567";

fn run_drill() -> Value {
    let base = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/recovery-probe")
        .join(format!("run-{}", std::process::id()));
    let _ = fs::remove_dir_all(&base);
    let src = base.join("source");
    let host_missing = base.join("host-missing");
    let host_clean = base.join("host-clean");
    fs::create_dir_all(&src).unwrap();
    fs::create_dir_all(&host_missing).unwrap();
    fs::create_dir_all(&host_clean).unwrap();

    let world = WorldKind::Shadow {
        tenant: TenantId::new("syn-bd652-drill").unwrap(),
    };
    let opts = StoreOptions {
        storage_model: StorageModel::RecordedExt4LinuxX86_64 {
            evidence: Digest32([0x5E; 32]),
        },
        ..StoreOptions::default()
    };
    let cut = ForestTime::from_micros(1_780_000_000_000_000);
    let post_cut = ForestTime::from_micros(cut.as_micros() + 10_000_000);

    let mut cas = CasStore::open(&src).unwrap();
    let erasable_root = cas.put_bytes(b"bd652-drill-erasable-v1").unwrap().root;
    let retained_root = cas.put_bytes(b"bd652-drill-retained-v1").unwrap().root;
    let claim_meta_root = cas.put_bytes(b"bd652-drill-claim-meta-v1").unwrap().root;

    let mut j1 = CellJournal::open(&src, CELL_EVID, world.clone(), opts.clone()).unwrap();
    let g1 = j1.genesis().unwrap();
    let h1 = j1
        .append(
            g1.expected(),
            &Anchor::default(),
            &[LedgerRecord {
                cell: CELL_EVID,
                epoch: g1.epoch(),
                seq: 1,
                prev: g1.digest(),
                kind: RecordKind::SnapshotImport,
                body: retained_root,
                cites: vec![],
                author: Some(Principal::Baseline {
                    id: BaselineId::new("bd652-drill").unwrap(),
                }),
                recorded: TimeBounds::new(
                    cut,
                    cut,
                    TimeEvidence {
                        source: TimeSource::HostClock,
                        receipt: None,
                    },
                )
                .unwrap(),
            }],
            |_| Ok(()),
        )
        .unwrap();

    let mut j2 = CellJournal::open(&src, CELL_CLAIM, world.clone(), opts.clone()).unwrap();
    let g2 = j2.genesis().unwrap();
    let h2 = j2
        .append(
            g2.expected(),
            &Anchor::default(),
            &[LedgerRecord {
                cell: CELL_CLAIM,
                epoch: g2.epoch(),
                seq: 1,
                prev: g2.digest(),
                kind: RecordKind::SnapshotImport,
                body: claim_meta_root,
                cites: vec![],
                author: Some(Principal::Baseline {
                    id: BaselineId::new("bd652-drill").unwrap(),
                }),
                recorded: TimeBounds::new(
                    cut,
                    cut,
                    TimeEvidence {
                        source: TimeSource::HostClock,
                        receipt: None,
                    },
                )
                .unwrap(),
            }],
            |_| Ok(()),
        )
        .unwrap();
    drop(j1);
    drop(j2);

    let anchor = Anchor::new(vec![
        (CELL_EVID, h1.head.seq(), h1.head.digest()),
        (CELL_CLAIM, h2.head.seq(), h2.head.digest()),
    ])
    .unwrap();

    let spec = ReplaySpec {
        format_version: 1,
        seed_root: Digest32::derive("BD-652/drill-seed", b"v1"),
        replicates: vec![0, 1],
        now: cut,
        budget_stand_years: 100,
        budget_solver_iters: 100,
        toolchain: "nightly-2026-08-31".to_owned(),
        target_triple: "x86_64-unknown-linux-gnu".to_owned(),
        executable_sha256: Sha256([0xAA; 32]),
        anchor: AnchorRef::new(AnchorPoint::new(cut, anchor.clone(), None)),
    };
    let reg = default_m0_kernel_registry();
    let catalog = KernelCatalog::m0_default();
    let (cert_root, cert, _, _) = execute_and_certify(
        &mut cas,
        &spec,
        &[erasable_root],
        semantics_digest(COMMIT_ID, "ieee754-det-v1").unwrap(),
        DeterminismClass::BitwisePortable,
        &[KernelRef::new("toy-bitwise-kernel").unwrap()],
        &reg,
        &catalog,
        1,
    )
    .unwrap();

    let (wpk, wkid) = witness_synthetic_keypair(&WITNESS_SEED);
    let witness_keys = WitnessKeys::from_rows(vec![WitnessKeyRow {
        remote: REMOTE.to_owned(),
        ed25519_pub: wpk,
        key_id: wkid,
        added_by: Principal::Human {
            person: PersonId::new("owner-01").unwrap(),
            role: RoleId::new("owner").unwrap(),
        },
    }])
    .unwrap();
    let w_manifest = head_manifest(&anchor);
    let w_tok = GitReceiveToken::sign_with_seed(
        &WITNESS_SEED,
        w_manifest,
        COMMIT_ID,
        "refs/heads/witness-drill",
        cut,
    )
    .unwrap();
    let w_receipt = WitnessReceipt {
        head: anchor.clone(),
        manifest: w_manifest,
        witness: WitnessKind::GitReceive,
        token: w_tok.encode().unwrap(),
        at: TimeBounds::new(
            cut,
            cut,
            TimeEvidence {
                source: TimeSource::Witness,
                receipt: None,
            },
        )
        .unwrap(),
    };

    let recovery_key = SyntheticKeypair::from_seed(RECOVERY_SEED);
    let authority_key = SyntheticKeypair::from_seed(AUTHORITY_SEED);
    let tombstone_key = SyntheticKeypair::from_seed(TOMBSTONE_SEED);
    let cipher_key = FixtureCipherKey(CIPHER_KEY);

    let occ_applied = OccurrenceId(Digest32([0xA1; 32]));
    let occ_unknown = OccurrenceId(Digest32([0xA2; 32]));
    let revoked_key = Sha256([0xC1; 32]);
    let backup_auth = AuthorityJournal {
        cut,
        occurrences: vec![OccurrenceEntry {
            id: occ_applied,
            state: OccurrenceState::Pending,
            at: cut,
        }],
        leases: vec![LeaseEntry {
            id: Digest32([0xB1; 32]),
            holder: "old".to_owned(),
            expires_at: ForestTime::from_micros(cut.as_micros() + 1_000),
        }],
        signing_epochs: vec![SigningEpochEntry {
            epoch: 1,
            key_id: revoked_key,
            revoked: false,
        }],
        alpha_admissions: vec![AlphaAdmission {
            id: Digest32([0xE1; 32]),
            campaign: Digest32([0xF1; 32]),
            alpha_millionths: 10_000,
        }],
        reservations: vec![ReservationEntry {
            id: Digest32([0xD1; 32]),
            scope: Digest32([0xD2; 32]),
            amount_units: 500,
            active: true,
        }],
    };
    let newer_auth = AuthorityJournal {
        cut: post_cut,
        occurrences: vec![
            OccurrenceEntry {
                id: occ_applied,
                state: OccurrenceState::Applied,
                at: post_cut,
            },
            OccurrenceEntry {
                id: occ_unknown,
                state: OccurrenceState::Unknown,
                at: post_cut,
            },
        ],
        leases: vec![],
        signing_epochs: vec![SigningEpochEntry {
            epoch: 1,
            key_id: revoked_key,
            revoked: true,
        }],
        alpha_admissions: vec![
            AlphaAdmission {
                id: Digest32([0xE1; 32]),
                campaign: Digest32([0xF1; 32]),
                alpha_millionths: 10_000,
            },
            AlphaAdmission {
                id: Digest32([0xE2; 32]),
                campaign: Digest32([0xF1; 32]),
                alpha_millionths: 25_000,
            },
        ],
        reservations: vec![],
    }
    .sign(&authority_key)
    .unwrap();

    let mut ret_entries = BTreeMap::new();
    ret_entries.insert(
        erasable_root,
        RetentionRecord {
            edition: "v1-archive".to_owned(),
            rule: "gdpr-30d".to_owned(),
            class: "erasable".to_owned(),
            expiry: Some(post_cut),
            key_epoch: "epoch-1".to_owned(),
            erased: None,
        },
    );

    let backup = create_backup(
        &src,
        world,
        Digest32([0x77; 32]),
        anchor,
        cut,
        vec![
            retained_root,
            erasable_root,
            cert_root,
            cert.inputs()[0],
            cert.output(),
            cert.trace(),
        ],
        vec![w_receipt.encode().unwrap()],
        REMOTE,
        backup_auth,
        ret_entries,
        &recovery_key,
        &cipher_key,
        CIPHER_NONCE,
        0,
    )
    .unwrap();

    // Missing CAS -> 241/6
    let mut damaged = backup.clone();
    delete_cas_object_from_backup(&mut damaged, &cipher_key, erasable_root).unwrap();
    let err_241 = RestoreSession::restore_offline(
        &host_missing,
        &damaged,
        &recovery_key.public_key,
        &cipher_key,
        &witness_keys,
        &newer_auth,
        &authority_key.public_key,
    )
    .err()
    .unwrap();
    assert_eq!(err_241.code(), RefusalCode(241));

    // Clean restore + reconcile + receipt + reopen
    let mut session = RestoreSession::restore_offline(
        &host_clean,
        &backup,
        &recovery_key.public_key,
        &cipher_key,
        &witness_keys,
        &newer_auth,
        &authority_key.public_key,
    )
    .unwrap();
    assert!(!session.authority.can_dispatch(&occ_applied));
    assert!(!session.authority.can_dispatch(&occ_unknown));
    assert_eq!(session.authority.spent_alpha_millionths(), 35_000);
    assert!(session.authority.verify_signing_epoch(1, &revoked_key).is_err());

    let receipt = session
        .issue_receipt(post_cut, vec![], None, &recovery_key)
        .unwrap();
    let receipt_digest = receipt.verify(&recovery_key.public_key).unwrap();
    let metrics = session
        .reopen_writes(&receipt, &recovery_key.public_key, &[CELL_EVID, CELL_CLAIM], &opts)
        .unwrap();

    // Pre-N-1 v1 reader check
    let v1_bytes = ArchiveRecord {
        version: 1,
        label: "v1".to_owned(),
        payload: b"historic-v1".to_vec(),
    }
    .encode();
    assert_eq!(read_live_archive(&v1_bytes).unwrap_err().code(), RefusalCode(243));
    assert_eq!(PinnedV1ArchiveReader.read_v1(&v1_bytes).unwrap().payload, b"historic-v1");

    // Signed tombstone before reads -> BD-067 replay returns 243/3
    let disp = Digest32([0x9E; 32]);
    let tombstones = TombstoneJournal {
        entries: vec![TombstoneEntry {
            digest: erasable_root,
            disposition: disp,
            erased_at: post_cut,
            reason: "erasure".to_owned(),
        }],
    }
    .sign(&tombstone_key)
    .unwrap();
    session
        .apply_tombstones_and_open_reads(&tombstones, &tombstone_key.public_key)
        .unwrap();
    let restored_cas = CasStore::open(&host_clean).unwrap();
    let env = ReplayEnv::new(&restored_cas, &reg, &catalog);
    let err_243 = replay_with_env(
        &env,
        CertRef(cert_root),
        None,
        &session.retention,
        &session.retention,
        &MemorySealedStatus::new(),
    )
    .unwrap_err();
    assert_eq!(err_243.code(), RefusalCode(243));
    assert_eq!(parse_unavailable_locator(&err_243), Some((erasable_root.to_hex(), disp)));

    let result = Value::object([
        ("bead", Value::str("BD-652")),
        ("manifest_digest", session.manifest_digest.to_value()),
        ("metrics", metrics.to_value()),
        ("missing_cas_code", Value::Int(i128::from(err_241.code().0))),
        ("receipt_digest", receipt_digest.to_value()),
        ("replay_erased_code", Value::Int(i128::from(err_243.code().0))),
        ("spent_alpha_millionths", Value::Int(35_000)),
        ("verified_witness_count", Value::Int(1)),
    ]);
    let _ = fs::remove_dir_all(&base);
    result
}

fn main() {
    let val = run_drill();
    println!(
        "{}",
        String::from_utf8(canonical::encode(&val).unwrap()).unwrap()
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drill_probe_completes_all_legs() {
        let val = run_drill();
        assert_eq!(val.get("bead").and_then(Value::as_str), Some("BD-652"));
        assert_eq!(val.get("missing_cas_code").and_then(Value::as_int), Some(241));
        assert_eq!(val.get("replay_erased_code").and_then(Value::as_int), Some(243));
    }
}
