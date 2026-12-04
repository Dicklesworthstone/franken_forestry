use super::*;
use crate::cas::CasStore;
use crate::ledger::store::{CellJournal, StorageModel, StoreOptions};
use crate::ledger::{LedgerRecord, RecordKind};
use crate::replay::{
    Certificate, DeterminismClass, KernelCatalog, MemorySealedStatus, ReplayEnv, ReplaySpec,
    default_m0_kernel_registry, execute_and_certify, parse_unavailable_locator, replay_with_env,
    semantics_digest,
};
use crate::witness::{
    GitReceiveToken, WitnessKeyRow, WitnessKeys, WitnessKind, WitnessReceipt, head_manifest,
    synthetic_keypair as witness_synthetic_keypair,
};
use fforest_core::ids::{
    AnchorPoint, AnchorRef, BaselineId, CELL_CLAIM, CELL_EVID, CertRef, KernelRef, PersonId,
    Principal, RoleId, TenantId,
};
use fforest_core::time::{TimeBounds, TimeEvidence, TimeSource};
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_DIR: AtomicU64 = AtomicU64::new(0);

const WITNESS_REMOTE: &str = "git.recovery-witness.example";
const WITNESS_SEED: [u8; 32] = [0x42; 32];
const RECOVERY_SEED: [u8; 32] = [0x61; 32];
const AUTHORITY_SEED: [u8; 32] = [0x62; 32];
const TOMBSTONE_SEED: [u8; 32] = [0x63; 32];
const CIPHER_KEY: [u8; 32] = [0x64; 32];
const CIPHER_NONCE: [u8; 24] = [0x65; 24];
const COMMIT_ID: &str = "0123456789abcdef0123456789abcdef01234567";

fn scratch_dir(tag: &str) -> PathBuf {
    // Under target/ so Linux ext4 x86_64 workers satisfy StorageModel::RecordedExt4LinuxX86_64.
    let parent = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/recovery-tests");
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

fn shadow_world() -> WorldKind {
    WorldKind::Shadow {
        tenant: TenantId::new("syn-bd652").unwrap(),
    }
}

fn test_store_options() -> StoreOptions {
    StoreOptions {
        storage_model: StorageModel::RecordedExt4LinuxX86_64 {
            evidence: Digest32([0x5E; 32]),
        },
        ..StoreOptions::default()
    }
}

fn off_host_witness_keys() -> WitnessKeys {
    let (pk, kid) = witness_synthetic_keypair(&WITNESS_SEED);
    WitnessKeys::from_rows(vec![WitnessKeyRow {
        remote: WITNESS_REMOTE.to_owned(),
        ed25519_pub: pk,
        key_id: kid,
        added_by: Principal::Human {
            person: PersonId::new("owner-01").unwrap(),
            role: RoleId::new("owner").unwrap(),
        },
    }])
    .unwrap()
}

struct DrillFixture {
    source_dir: PathBuf,
    backup: BackupPackage,
    newer_authority: SignedAuthorityJournal,
    signed_tombstones: SignedTombstoneJournal,
    recovery_key: SyntheticKeypair,
    authority_key: SyntheticKeypair,
    tombstone_key: SyntheticKeypair,
    cipher_key: FixtureCipherKey,
    witness_keys: WitnessKeys,
    cert_root: Digest32,
    erasable_input_root: Digest32,
    tombstone_disposition: Digest32,
    occ_applied: OccurrenceId,
    occ_unknown: OccurrenceId,
    expired_lease: Digest32,
    live_lease: Digest32,
    revoked_epoch_key: Sha256,
    reservation_id: Digest32,
}

fn build_drill_fixture(tag: &str) -> DrillFixture {
    let source_dir = scratch_dir(&format!("src-{tag}"));
    let world = shadow_world();
    let opts = test_store_options();
    let cut = ForestTime::from_micros(1_780_000_000_000_000);

    // 1. Multi-cell source ledger (CELL_EVID + CELL_CLAIM) + CAS objects + BD-067 replayable cert.
    let mut cas = CasStore::open(&source_dir).unwrap();
    let erasable_input_root = cas
        .put_bytes(b"bd652-erasable-training-payload-v1")
        .unwrap()
        .root;
    let extra_blob = cas.put_bytes(b"bd652-retained-evidence-v1").unwrap().root;
    let claim_meta_blob = cas.put_bytes(b"bd652-retained-claim-meta-v1").unwrap().root;

    let mut evid_j = CellJournal::open(&source_dir, CELL_EVID, world.clone(), opts.clone()).unwrap();
    let g1 = evid_j.genesis().unwrap();
    let r1 = LedgerRecord {
        cell: CELL_EVID,
        epoch: g1.epoch(),
        seq: 1,
        prev: g1.digest(),
        kind: RecordKind::SnapshotImport,
        body: extra_blob,
        cites: vec![],
        author: Some(Principal::Baseline {
            id: BaselineId::new("bd652-evid").unwrap(),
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
    };
    let h1 = evid_j
        .append(g1.expected(), &Anchor::default(), &[r1], |_| Ok(()))
        .unwrap();

    let mut claim_j =
        CellJournal::open(&source_dir, CELL_CLAIM, world.clone(), opts.clone()).unwrap();
    let g2 = claim_j.genesis().unwrap();
    let r2 = LedgerRecord {
        cell: CELL_CLAIM,
        epoch: g2.epoch(),
        seq: 1,
        prev: g2.digest(),
        kind: RecordKind::SnapshotImport,
        body: claim_meta_blob,
        cites: vec![],
        author: Some(Principal::Baseline {
            id: BaselineId::new("bd652-claim").unwrap(),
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
    };
    let h2 = claim_j
        .append(g2.expected(), &Anchor::default(), &[r2], |_| Ok(()))
        .unwrap();
    drop(evid_j);
    drop(claim_j);

    let anchor = Anchor::new(vec![
        (CELL_EVID, h1.head.seq(), h1.head.digest()),
        (CELL_CLAIM, h2.head.seq(), h2.head.digest()),
    ])
    .unwrap();

    // Build a real BD-067 replayable toy certificate referencing `erasable_input_root`.
    let spec = ReplaySpec {
        format_version: 1,
        seed_root: Digest32::derive("BD-652/replay-seed", b"drill-v1"),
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
        &[erasable_input_root],
        semantics_digest(COMMIT_ID, "ieee754-det-v1").unwrap(),
        DeterminismClass::BitwisePortable,
        &[KernelRef::new("toy-bitwise-kernel").unwrap()],
        &reg,
        &catalog,
        1,
    )
    .unwrap();

    // 2. Signed FMT-WITNESS-1 GitReceive witness receipt over the multi-cell anchor.
    let w_manifest = head_manifest(&anchor);
    let w_tok = GitReceiveToken::sign_with_seed(
        &WITNESS_SEED,
        w_manifest,
        COMMIT_ID,
        "refs/heads/witness-recovery",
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
    let w_bytes = w_receipt.encode().unwrap();

    // 3. Synthetic authority snapshots: backup cut vs newer off-primary journal.
    let occ_applied = OccurrenceId(Digest32([0xA1; 32]));
    let occ_unknown = OccurrenceId(Digest32([0xA2; 32]));
    let expired_lease = Digest32([0xB1; 32]);
    let live_lease = Digest32([0xB2; 32]);
    let revoked_epoch_key = Sha256([0xC1; 32]);
    let reservation_id = Digest32([0xD1; 32]);

    let backup_authority = AuthorityJournal {
        cut,
        occurrences: vec![OccurrenceEntry {
            id: occ_applied,
            state: OccurrenceState::Pending,
            at: cut,
        }],
        leases: vec![LeaseEntry {
            id: expired_lease,
            holder: "worker-old".to_owned(),
            expires_at: ForestTime::from_micros(cut.as_micros() + 1_000),
        }],
        signing_epochs: vec![SigningEpochEntry {
            epoch: 1,
            key_id: revoked_epoch_key,
            revoked: false,
        }],
        alpha_admissions: vec![AlphaAdmission {
            id: Digest32([0xE1; 32]),
            campaign: Digest32([0xF1; 32]),
            alpha_millionths: 10_000,
        }],
        reservations: vec![ReservationEntry {
            id: reservation_id,
            scope: Digest32([0xD2; 32]),
            amount_units: 500,
            active: true,
        }],
    };

    // Newer off-primary journal extends past backup cut:
    // - occ_applied advances Pending -> Applied
    // - occ_unknown recorded as Unknown
    // - epoch 1 revoked!
    // - duplicate alpha admission E1 + new alpha admission E2 (total spent = 10_000 + 25_000 = 35_000)
    // - live lease added
    let post_cut = ForestTime::from_micros(cut.as_micros() + 10_000_000);
    let newer_journal = AuthorityJournal {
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
        leases: vec![LeaseEntry {
            id: live_lease,
            holder: "worker-new".to_owned(),
            expires_at: ForestTime::from_micros(post_cut.as_micros() + 60_000_000),
        }],
        signing_epochs: vec![SigningEpochEntry {
            epoch: 1,
            key_id: revoked_epoch_key,
            revoked: true,
        }],
        alpha_admissions: vec![
            // Duplicate of E1 — must count ONCE!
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
    };

    let recovery_key = SyntheticKeypair::from_seed(RECOVERY_SEED);
    let authority_key = SyntheticKeypair::from_seed(AUTHORITY_SEED);
    let tombstone_key = SyntheticKeypair::from_seed(TOMBSTONE_SEED);
    let cipher_key = FixtureCipherKey(CIPHER_KEY);
    let witness_keys = off_host_witness_keys();

    let mut retention_entries = BTreeMap::new();
    retention_entries.insert(
        erasable_input_root,
        RetentionRecord {
            edition: "v1-archive".to_owned(),
            rule: "gdpr-30d".to_owned(),
            class: "erasable".to_owned(),
            expiry: Some(post_cut),
            key_epoch: "epoch-1".to_owned(),
            erased: None,
        },
    );
    retention_entries.insert(
        extra_blob,
        RetentionRecord {
            edition: "v1-archive".to_owned(),
            rule: "permanent-audit".to_owned(),
            class: "retained".to_owned(),
            expiry: None,
            key_epoch: "epoch-1".to_owned(),
            erased: None,
        },
    );

    let cas_roots = vec![
        extra_blob,
        erasable_input_root,
        cert_root,
        cert.inputs()[0],
        cert.output(),
        cert.trace(),
    ];
    let backup = create_backup(
        &source_dir,
        world,
        Digest32([0x77; 32]),
        anchor,
        cut,
        cas_roots,
        vec![w_bytes],
        WITNESS_REMOTE,
        backup_authority,
        retention_entries,
        &recovery_key,
        &cipher_key,
        CIPHER_NONCE,
        0,
    )
    .unwrap();

    let newer_authority = newer_journal.sign(&authority_key).unwrap();
    let tombstone_disposition = Digest32([0x9E; 32]);
    let signed_tombstones = TombstoneJournal {
        entries: vec![TombstoneEntry {
            digest: erasable_input_root,
            disposition: tombstone_disposition,
            erased_at: post_cut,
            reason: "authorized-erasure-v1".to_owned(),
        }],
    }
    .sign(&tombstone_key)
    .unwrap();

    DrillFixture {
        source_dir,
        backup,
        newer_authority,
        signed_tombstones,
        recovery_key,
        authority_key,
        tombstone_key,
        cipher_key,
        witness_keys,
        cert_root,
        erasable_input_root,
        tombstone_disposition,
        occ_applied,
        occ_unknown,
        expired_lease,
        live_lease,
        revoked_epoch_key,
        reservation_id,
    }
}

mod recovery {
    use super::*;

    #[test]
    fn manifest_golden_roundtrip() {
        let anchor = Anchor::new(vec![(CELL_EVID, 2, Digest32([0x22; 32]))]).unwrap();
        let m = RecoveryManifest {
            world: shadow_world(),
            scope: Digest32([0x01; 32]),
            anchor,
            cut: ForestTime::from_micros(1_780_000_000_000_000),
            frames: Digest32([0x02; 32]),
            cas_roots: Digest32([0x03; 32]),
            exports: Digest32([0x04; 32]),
            readers: Digest32([0x05; 32]),
            key_epochs: Digest32([0x06; 32]),
            revocations: Digest32([0x07; 32]),
            reservations: Digest32([0x08; 32]),
            outbox: Digest32([0x09; 32]),
            spending: Digest32([0x0A; 32]),
            witnesses: Digest32([0x0B; 32]),
        };
        let bytes = m.encode_p8().unwrap();
        let decoded = RecoveryManifest::decode_p8(&bytes).unwrap();
        assert_eq!(decoded, m);
        assert_eq!(decoded.encode_p8().unwrap(), bytes);
        assert_eq!(
            m.scoped_digest().unwrap(),
            Digest32::derive(MANIFEST_CONTEXT, &bytes)
        );
    }

    #[test]
    fn receipt_golden_roundtrip() {
        let anchor = Anchor::new(vec![(CELL_EVID, 2, Digest32([0x22; 32]))]).unwrap();
        let r = RecoveryReceipt {
            manifest: Digest32([0x11; 32]),
            reconciled_anchor: anchor,
            checked_at: ForestTime::from_micros(1_780_000_010_000_000),
            authority_history: Digest32([0x22; 32]),
            gaps: vec![],
            approval: Some(HumanActId(Digest32([0x33; 32]))),
        };
        let bytes = r.encode_p8().unwrap();
        let decoded = RecoveryReceipt::decode_p8(&bytes).unwrap();
        assert_eq!(decoded, r);
        assert_eq!(decoded.encode_p8().unwrap(), bytes);
        assert_eq!(
            r.scoped_digest().unwrap(),
            Digest32::derive(RECEIPT_CONTEXT, &bytes)
        );
    }

    #[test]
    fn two_distinct_scoped_digests() {
        let payload = b"{\"same\":\"canonical-field-bytes\"}";
        let d_manifest = Digest32::derive(MANIFEST_CONTEXT, payload);
        let d_receipt = Digest32::derive(RECEIPT_CONTEXT, payload);
        assert_ne!(d_manifest, d_receipt);
        // Deterministic stability check against repeated derivation.
        assert_eq!(d_manifest, Digest32::derive("FMT-RECOVERY-1/manifest", payload));
        assert_eq!(d_receipt, Digest32::derive("FMT-RECOVERY-1/receipt", payload));
    }

    #[test]
    fn object_index_sorted_unique() {
        let a = Digest32([0x01; 32]);
        let b = Digest32([0x02; 32]);
        assert!(scoped_object_index_digest("FMT-RECOVERY-1/cas_roots", &[a, b]).is_ok());
        // Unsorted refused with 218.
        let err_unsorted =
            scoped_object_index_digest("FMT-RECOVERY-1/cas_roots", &[b, a]).unwrap_err();
        assert_eq!(err_unsorted.code(), RefusalCode(218));
        // Duplicate refused with 218.
        let err_dup =
            scoped_object_index_digest("FMT-RECOVERY-1/cas_roots", &[a, a]).unwrap_err();
        assert_eq!(err_dup.code(), RefusalCode(218));
    }

    #[test]
    fn missing_cas_241() {
        let mut fx = build_drill_fixture("missing_cas_241");
        delete_cas_object_from_backup(&mut fx.backup, &fx.cipher_key, fx.erasable_input_root)
            .unwrap();
        let host = scratch_dir("host-missing-cas");
        let err = RestoreSession::restore_offline(
            &host,
            &fx.backup,
            &fx.recovery_key.public_key,
            &fx.cipher_key,
            &fx.witness_keys,
            &fx.newer_authority,
            &fx.authority_key.public_key,
        )
        .err()
        .expect("missing CAS object must refuse 241");
        assert_eq!(err.code(), RefusalCode(241));
        assert_eq!(err.exit().0, 6);
        let w = err.where_().as_str();
        assert!(w.contains("world=shadow-syn-bd652"), "{w}");
        assert!(w.contains("cut="), "{w}");
        assert!(w.contains(&fx.erasable_input_root.to_hex()), "{w}");
        // Host remained clean/read-only without opening writes.
        assert!(!host.join("ledger").exists());
        let _ = fs::remove_dir_all(&fx.source_dir);
        let _ = fs::remove_dir_all(&host);
    }

    #[test]
    fn absent_ledger_no_init() {
        let mut fx = build_drill_fixture("absent_no_init");
        // Empty host with a failing restore (wrong cipher key) must NEVER run genesis.
        let host = scratch_dir("host-absent-no-init");
        let wrong_key = FixtureCipherKey([0xFF; 32]);
        let err = RestoreSession::restore_offline(
            &host,
            &fx.backup,
            &fx.recovery_key.public_key,
            &wrong_key,
            &fx.witness_keys,
            &fx.newer_authority,
            &fx.authority_key.public_key,
        )
        .err()
        .unwrap();
        assert_eq!(err.code(), RefusalCode(241));
        assert!(!host.join("ledger").exists());

        // Even on missing CAS object, never initializes genesis.
        delete_cas_object_from_backup(&mut fx.backup, &fx.cipher_key, fx.cert_root).unwrap();
        let err2 = RestoreSession::restore_offline(
            &host,
            &fx.backup,
            &fx.recovery_key.public_key,
            &fx.cipher_key,
            &fx.witness_keys,
            &fx.newer_authority,
            &fx.authority_key.public_key,
        )
        .err()
        .unwrap();
        assert_eq!(err2.code(), RefusalCode(241));
        assert!(!host.join("ledger").exists());
        let _ = fs::remove_dir_all(&fx.source_dir);
        let _ = fs::remove_dir_all(&host);
    }

    #[test]
    fn applied_occurrence_no_resend() {
        let fx = build_drill_fixture("applied_no_resend");
        let host = scratch_dir("host-applied");
        let session = RestoreSession::restore_offline(
            &host,
            &fx.backup,
            &fx.recovery_key.public_key,
            &fx.cipher_key,
            &fx.witness_keys,
            &fx.newer_authority,
            &fx.authority_key.public_key,
        )
        .unwrap();
        assert_eq!(
            session.authority.occurrence_state(&fx.occ_applied),
            Some(OccurrenceState::Applied)
        );
        assert!(!session.authority.can_dispatch(&fx.occ_applied));
        let _ = fs::remove_dir_all(&fx.source_dir);
        let _ = fs::remove_dir_all(&host);
    }

    #[test]
    fn unknown_survives_no_resend() {
        let fx = build_drill_fixture("unknown_survives");
        let host = scratch_dir("host-unknown");
        let session = RestoreSession::restore_offline(
            &host,
            &fx.backup,
            &fx.recovery_key.public_key,
            &fx.cipher_key,
            &fx.witness_keys,
            &fx.newer_authority,
            &fx.authority_key.public_key,
        )
        .unwrap();
        assert_eq!(
            session.authority.occurrence_state(&fx.occ_unknown),
            Some(OccurrenceState::Unknown)
        );
        assert!(!session.authority.can_dispatch(&fx.occ_unknown));
        let _ = fs::remove_dir_all(&fx.source_dir);
        let _ = fs::remove_dir_all(&host);
    }

    #[test]
    fn expired_lease_cannot_authorize() {
        let fx = build_drill_fixture("expired_lease");
        let host = scratch_dir("host-expired-lease");
        let session = RestoreSession::restore_offline(
            &host,
            &fx.backup,
            &fx.recovery_key.public_key,
            &fx.cipher_key,
            &fx.witness_keys,
            &fx.newer_authority,
            &fx.authority_key.public_key,
        )
        .unwrap();
        let now = ForestTime::from_micros(fx.backup.signed_manifest.manifest.cut.as_micros() + 20_000_000);
        assert!(!session.authority.can_authorize_lease(&fx.expired_lease, now));
        assert!(session.authority.can_authorize_lease(&fx.live_lease, now));
        let _ = fs::remove_dir_all(&fx.source_dir);
        let _ = fs::remove_dir_all(&host);
    }

    #[test]
    fn revoked_epoch_stays_revoked() {
        let fx = build_drill_fixture("revoked_epoch");
        let host = scratch_dir("host-revoked-epoch");
        let mut session = RestoreSession::restore_offline(
            &host,
            &fx.backup,
            &fx.recovery_key.public_key,
            &fx.cipher_key,
            &fx.witness_keys,
            &fx.newer_authority,
            &fx.authority_key.public_key,
        )
        .unwrap();
        let err = session
            .authority
            .verify_signing_epoch(1, &fx.revoked_epoch_key)
            .unwrap_err();
        assert_eq!(err.code(), RefusalCode(247));

        // Reissuing fresh epoch 2 under fresh synthetic key succeeds while epoch 1 stays revoked.
        let fresh = SyntheticKeypair::generate().unwrap();
        session.authority.reissue_epoch(2, fresh.key_id).unwrap();
        assert!(session.authority.verify_signing_epoch(2, &fresh.key_id).is_ok());
        assert!(session
            .authority
            .verify_signing_epoch(1, &fx.revoked_epoch_key)
            .is_err());
        let _ = fs::remove_dir_all(&fx.source_dir);
        let _ = fs::remove_dir_all(&host);
    }

    #[test]
    fn spent_alpha_stays_spent() {
        let fx = build_drill_fixture("spent_alpha");
        let host = scratch_dir("host-spent-alpha");
        let session = RestoreSession::restore_offline(
            &host,
            &fx.backup,
            &fx.recovery_key.public_key,
            &fx.cipher_key,
            &fx.witness_keys,
            &fx.newer_authority,
            &fx.authority_key.public_key,
        )
        .unwrap();
        // Backup had E1=10_000; newer journal duplicated E1=10_000 + added E2=25_000.
        // Deduplication by identity gives exact 35_000 (not 45_000 and not rolled back to 10_000).
        assert_eq!(session.authority.spent_alpha_millionths(), 35_000);
        let _ = fs::remove_dir_all(&fx.source_dir);
        let _ = fs::remove_dir_all(&host);
    }

    #[test]
    fn reservations_survive() {
        let fx = build_drill_fixture("reservations");
        let host = scratch_dir("host-reservations");
        let session = RestoreSession::restore_offline(
            &host,
            &fx.backup,
            &fx.recovery_key.public_key,
            &fx.cipher_key,
            &fx.witness_keys,
            &fx.newer_authority,
            &fx.authority_key.public_key,
        )
        .unwrap();
        let active = session.authority.active_reservations();
        assert_eq!(active.len(), 1);
        assert_eq!(active[0].id, fx.reservation_id);
        assert_eq!(active[0].amount_units, 500);
        let _ = fs::remove_dir_all(&fx.source_dir);
        let _ = fs::remove_dir_all(&host);
    }

    #[test]
    fn reopen_requires_gap_free_receipt() {
        let fx = build_drill_fixture("reopen_gap_free");
        let host = scratch_dir("host-reopen");
        let mut session = RestoreSession::restore_offline(
            &host,
            &fx.backup,
            &fx.recovery_key.public_key,
            &fx.cipher_key,
            &fx.witness_keys,
            &fx.newer_authority,
            &fx.authority_key.public_key,
        )
        .unwrap();
        assert!(!session.writes_open);

        // Receipt with non-empty gaps refuses 241 and keeps writes closed.
        let with_gaps = session
            .issue_receipt(
                ForestTime::from_micros(1_780_000_020_000_000),
                vec![Digest32([0x99; 32])],
                None,
                &fx.recovery_key,
            )
            .unwrap();
        let err_gap = session
            .reopen_writes(
                &with_gaps,
                &fx.recovery_key.public_key,
                &[CELL_EVID, CELL_CLAIM],
                &test_store_options(),
            )
            .unwrap_err();
        assert_eq!(err_gap.code(), RefusalCode(241));
        assert!(!session.writes_open);

        // Unsigned / forged receipt refuses 241 and keeps writes closed.
        let mut bad_sig = session
            .issue_receipt(
                ForestTime::from_micros(1_780_000_020_000_000),
                vec![],
                None,
                &fx.recovery_key,
            )
            .unwrap();
        bad_sig.signature[0] ^= 0xFF;
        let err_sig = session
            .reopen_writes(
                &bad_sig,
                &fx.recovery_key.public_key,
                &[CELL_EVID, CELL_CLAIM],
                &test_store_options(),
            )
            .unwrap_err();
        assert_eq!(err_sig.code(), RefusalCode(241));
        assert!(!session.writes_open);

        // Signed, gap-free receipt reopens writes via BD-062 exclusive takeover and records RPO/RTO.
        let good = session
            .issue_receipt(
                ForestTime::from_micros(1_780_000_020_000_000),
                vec![],
                None,
                &fx.recovery_key,
            )
            .unwrap();
        let metrics = session
            .reopen_writes(
                &good,
                &fx.recovery_key.public_key,
                &[CELL_EVID, CELL_CLAIM],
                &test_store_options(),
            )
            .unwrap();
        assert!(session.writes_open);
        assert_eq!(metrics.authority_loss_count, 0);
        assert!(metrics.meets_open_ledger_2_defaults);
        let _ = fs::remove_dir_all(&fx.source_dir);
        let _ = fs::remove_dir_all(&host);
    }

    #[test]
    fn pre_n_minus_1_reader() {
        let v3 = ArchiveRecord {
            version: 3,
            label: "current-v3".to_owned(),
            payload: b"v3-payload".to_vec(),
        };
        let v2 = ArchiveRecord {
            version: 2,
            label: "prev-v2".to_owned(),
            payload: b"v2-payload".to_vec(),
        };
        let v1 = ArchiveRecord {
            version: 1,
            label: "historic-v1".to_owned(),
            payload: b"v1-historic-canonical-bytes".to_vec(),
        };
        // Live N/N-1 readers accept v3 and v2, and reject v1 with 243.
        assert_eq!(read_live_archive(&v3.encode()).unwrap(), v3);
        assert_eq!(read_live_archive(&v2.encode()).unwrap(), v2);
        let err = read_live_archive(&v1.encode()).unwrap_err();
        assert_eq!(err.code(), RefusalCode(243));
        assert_eq!(err.exit().0, 3);

        // Pinned v1 reader decodes v1 bytes cleanly without effect transport.
        let pinned = PinnedV1ArchiveReader;
        assert_eq!(pinned.read_v1(&v1.encode()).unwrap(), v1);
        assert!(pinned.read_v1(&v3.encode()).is_err());
    }

    #[test]
    fn ed25519_confined_to_recovery_module() {
        // Verify every crate::ed25519 reference in crates/fforest-ledger/src/ lives strictly in
        // FF-ED25519-00's confined modules (witness, humanact, recovery) plus the internal module.
        let src_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let allowed = [
            "ed25519.rs",
            "lib.rs",
            "witness.rs",
            "witness/tests.rs",
            "humanact.rs",
            "humanact/tests.rs",
            "recovery.rs",
            "recovery/tests.rs",
        ];
        fn walk(root: &Path, cur: &Path, allowed: &[&str], violations: &mut Vec<String>) {
            for entry in fs::read_dir(cur).unwrap() {
                let p = entry.unwrap().path();
                if p.is_dir() {
                    walk(root, &p, allowed, violations);
                } else if p.extension().and_then(|s| s.to_str()) == Some("rs") {
                    let rel = p
                        .strip_prefix(root)
                        .unwrap()
                        .to_string_lossy()
                        .replace('\\', "/");
                    let txt = fs::read_to_string(&p).unwrap();
                    if txt.contains("crate::ed25519") && !allowed.contains(&rel.as_str()) {
                        violations.push(rel);
                    }
                }
            }
        }
        let mut violations = Vec::new();
        walk(&src_dir, &src_dir, &allowed, &mut violations);
        assert!(
            violations.is_empty(),
            "ed25519 call outside FF-ED25519-00 confined modules: {violations:?}"
        );
        // Confirm recovery.rs uses crate::ed25519 directly.
        let rec_src = fs::read_to_string(src_dir.join("recovery.rs")).unwrap();
        assert!(rec_src.contains("use crate::ed25519;"));
    }

    #[test]
    fn ed25519_manifest_receipt_signatures() {
        let kp = SyntheticKeypair::generate().unwrap();
        let anchor = Anchor::new(vec![(CELL_EVID, 1, Digest32([0x11; 32]))]).unwrap();
        let m = RecoveryManifest {
            world: shadow_world(),
            scope: Digest32([0x01; 32]),
            anchor: anchor.clone(),
            cut: ForestTime::from_micros(1_780_000_000_000_000),
            frames: Digest32([0x02; 32]),
            cas_roots: Digest32([0x03; 32]),
            exports: Digest32([0x04; 32]),
            readers: Digest32([0x05; 32]),
            key_epochs: Digest32([0x06; 32]),
            revocations: Digest32([0x07; 32]),
            reservations: Digest32([0x08; 32]),
            outbox: Digest32([0x09; 32]),
            spending: Digest32([0x0A; 32]),
            witnesses: Digest32([0x0B; 32]),
        };
        let sm = m.sign(&kp).unwrap();
        let md = sm.verify(&kp.public_key).unwrap();

        let r = RecoveryReceipt {
            manifest: md,
            reconciled_anchor: anchor,
            checked_at: ForestTime::from_micros(1_780_000_010_000_000),
            authority_history: Digest32([0x0C; 32]),
            gaps: vec![],
            approval: None,
        };
        let sr = r.sign(&kp).unwrap();
        assert!(sr.verify(&kp.public_key).is_ok());

        // Swapping /manifest and /receipt contexts breaks verification.
        let m_p8 = m.encode_p8().unwrap();
        assert!(verify_prefixed(&kp.public_key, RECEIPT_SIGN_PREFIX, &m_p8, &sm.signature).is_err());
        let r_p8 = r.encode_p8().unwrap();
        assert!(verify_prefixed(&kp.public_key, MANIFEST_SIGN_PREFIX, &r_p8, &sr.signature).is_err());

        // Flipping one signature byte breaks verification.
        let mut flipped = sm.clone();
        flipped.signature[0] ^= 0x01;
        assert!(flipped.verify(&kp.public_key).is_err());
    }

    #[test]
    fn fixture_cipher_roundtrip() {
        let key = FixtureCipherKey::generate().unwrap();
        let pt = b"synthetic-backup-plaintext-payload";
        let ct = fixture_encrypt(&shadow_world(), &key, CIPHER_NONCE, pt).unwrap();
        assert_eq!(ct.cipher_name, FIXTURE_CIPHER_NAME);
        let cut = ForestTime::from_micros(1_780_000_000_000_000);
        assert_eq!(
            fixture_decrypt(&shadow_world(), cut, &key, &ct).unwrap(),
            pt
        );

        // Real world is forbidden from using the synthetic fixture cipher.
        let real_world = WorldKind::Real {
            tenant: TenantId::new("real-owner").unwrap(),
        };
        assert_eq!(
            fixture_encrypt(&real_world, &key, CIPHER_NONCE, pt)
                .unwrap_err()
                .code(),
            RefusalCode(325)
        );

        // Wrong fixture key refuses 241 (exit 6).
        let mut wrong = key.clone();
        wrong.0[0] ^= 0x01;
        let err = fixture_decrypt(&shadow_world(), cut, &wrong, &ct).unwrap_err();
        assert_eq!(err.code(), RefusalCode(241));
        assert_eq!(err.exit().0, 6);
    }

    #[test]
    fn retention_index_filled() {
        let fx = build_drill_fixture("retention_filled");
        let host = scratch_dir("host-retention");
        let mut session = RestoreSession::restore_offline(
            &host,
            &fx.backup,
            &fx.recovery_key.public_key,
            &fx.cipher_key,
            &fx.witness_keys,
            &fx.newer_authority,
            &fx.authority_key.public_key,
        )
        .unwrap();
        session
            .apply_tombstones_and_open_reads(&fx.signed_tombstones, &fx.tombstone_key.public_key)
            .unwrap();

        let meta = session
            .retention
            .metadata(&fx.erasable_input_root)
            .expect("archived digest metadata populated");
        assert_eq!(meta.edition, "v1-archive");
        assert_eq!(meta.rule, "gdpr-30d");
        assert_eq!(meta.class, "erasable");
        assert!(meta.expiry.is_some());
        assert_eq!(meta.key_epoch, "epoch-1");
        assert_eq!(meta.erased, Some(fx.tombstone_disposition));
        assert_eq!(
            session.retention.payload(&fx.erasable_input_root),
            Availability::Unavailable {
                disposition: fx.tombstone_disposition
            }
        );
        let _ = fs::remove_dir_all(&fx.source_dir);
        let _ = fs::remove_dir_all(&host);
    }

    #[test]
    fn trust_root_recovery() {
        let fx = build_drill_fixture("trust_root");
        let host = scratch_dir("host-trust-root");
        // Wrong off-host witness keys refuse restore.
        let bad_keys = WitnessKeys::default();
        let err = RestoreSession::restore_offline(
            &host,
            &fx.backup,
            &fx.recovery_key.public_key,
            &fx.cipher_key,
            &bad_keys,
            &fx.newer_authority,
            &fx.authority_key.public_key,
        )
        .err()
        .unwrap();
        assert_eq!(err.code(), RefusalCode(218));

        // Recovered off-host witness keys verify the witness history cleanly.
        let session = RestoreSession::restore_offline(
            &host,
            &fx.backup,
            &fx.recovery_key.public_key,
            &fx.cipher_key,
            &fx.witness_keys,
            &fx.newer_authority,
            &fx.authority_key.public_key,
        )
        .unwrap();
        assert_eq!(session.verified_witness_count, 1);
        let _ = fs::remove_dir_all(&fx.source_dir);
        let _ = fs::remove_dir_all(&host);
    }

    #[test]
    fn tombstone_before_reads() {
        let fx = build_drill_fixture("tombstone_before_reads");
        let host = scratch_dir("host-tombstone-order");
        let mut session = RestoreSession::restore_offline(
            &host,
            &fx.backup,
            &fx.recovery_key.public_key,
            &fx.cipher_key,
            &fx.witness_keys,
            &fx.newer_authority,
            &fx.authority_key.public_key,
        )
        .unwrap();
        // Serving a read BEFORE applying tombstones is refused (241).
        let err_early = session
            .read_payload(fx.erasable_input_root, 1024 * 1024)
            .unwrap_err();
        assert_eq!(err_early.code(), RefusalCode(241));

        // After applying tombstones, erased payload returns 243 while non-erased cert reads cleanly.
        session
            .apply_tombstones_and_open_reads(&fx.signed_tombstones, &fx.tombstone_key.public_key)
            .unwrap();
        let err_erased = session
            .read_payload(fx.erasable_input_root, 1024 * 1024)
            .unwrap_err();
        assert_eq!(err_erased.code(), RefusalCode(243));
        assert!(session.read_payload(fx.cert_root, 1024 * 1024).is_ok());
        let _ = fs::remove_dir_all(&fx.source_dir);
        let _ = fs::remove_dir_all(&host);
    }

    #[test]
    fn backup_cannot_resurrect() {
        let fx = build_drill_fixture("backup_no_resurrect");
        let host = scratch_dir("host-backup-resurrect");
        let mut session = RestoreSession::restore_offline(
            &host,
            &fx.backup,
            &fx.recovery_key.public_key,
            &fx.cipher_key,
            &fx.witness_keys,
            &fx.newer_authority,
            &fx.authority_key.public_key,
        )
        .unwrap();
        session
            .apply_tombstones_and_open_reads(&fx.signed_tombstones, &fx.tombstone_key.public_key)
            .unwrap();
        // Even with the old backup bytes in hand, resurrection is refused (243) and reads still refuse 243.
        let err = session
            .attempt_resurrect(fx.erasable_input_root, b"bd652-erasable-training-payload-v1")
            .unwrap_err();
        assert_eq!(err.code(), RefusalCode(243));
        assert_eq!(
            session
                .read_payload(fx.erasable_input_root, 1024 * 1024)
                .unwrap_err()
                .code(),
            RefusalCode(243)
        );
        let _ = fs::remove_dir_all(&fx.source_dir);
        let _ = fs::remove_dir_all(&host);
    }

    #[test]
    fn cache_cannot_resurrect() {
        let fx = build_drill_fixture("cache_no_resurrect");
        let host = scratch_dir("host-cache-resurrect");
        let mut session = RestoreSession::restore_offline(
            &host,
            &fx.backup,
            &fx.recovery_key.public_key,
            &fx.cipher_key,
            &fx.witness_keys,
            &fx.newer_authority,
            &fx.authority_key.public_key,
        )
        .unwrap();
        // Pre-populate a warm cache with the erasable payload before tombstones apply.
        session.cache.insert(
            fx.erasable_input_root,
            b"bd652-erasable-training-payload-v1".to_vec(),
        );
        session
            .apply_tombstones_and_open_reads(&fx.signed_tombstones, &fx.tombstone_key.public_key)
            .unwrap();
        // Tombstone purged the cache AND blocks re-insertion/reads with 243.
        assert!(!session.cache.contains_key(&fx.erasable_input_root));
        assert_eq!(
            session
                .read_payload(fx.erasable_input_root, 1024 * 1024)
                .unwrap_err()
                .code(),
            RefusalCode(243)
        );
        let _ = fs::remove_dir_all(&fx.source_dir);
        let _ = fs::remove_dir_all(&host);
    }

    #[test]
    fn erased_payload_replay_243() {
        // Full integration with BD-067's replay engine (NO duplicate 243 check!):
        // pass RestoredRetentionIndex directly into BD-067's replay_with_env!
        let fx = build_drill_fixture("erased_replay_243");
        let host = scratch_dir("host-replay-243");
        let mut session = RestoreSession::restore_offline(
            &host,
            &fx.backup,
            &fx.recovery_key.public_key,
            &fx.cipher_key,
            &fx.witness_keys,
            &fx.newer_authority,
            &fx.authority_key.public_key,
        )
        .unwrap();
        session
            .apply_tombstones_and_open_reads(&fx.signed_tombstones, &fx.tombstone_key.public_key)
            .unwrap();

        let cas = CasStore::open(&host).unwrap();
        let reg = default_m0_kernel_registry();
        let catalog = KernelCatalog::m0_default();
        let env = ReplayEnv::new(&cas, &reg, &catalog);
        let sealed = MemorySealedStatus::new();

        let err = replay_with_env(
            &env,
            CertRef(fx.cert_root),
            None,
            &session.retention,
            &session.retention,
            &sealed,
        )
        .unwrap_err();
        assert_eq!(err.code(), RefusalCode(243));
        assert_eq!(err.exit().0, 3);
        assert_eq!(
            parse_unavailable_locator(&err),
            Some((fx.erasable_input_root.to_hex(), fx.tombstone_disposition))
        );

        // Original certificate commitment remains intact on the restored host.
        let cert_bytes = cas.get(fx.cert_root, 1024 * 1024).unwrap();
        let cert = Certificate::decode(&cert_bytes).unwrap();
        assert!(cert.inputs().contains(&fx.erasable_input_root));
        let _ = fs::remove_dir_all(&fx.source_dir);
        let _ = fs::remove_dir_all(&host);
    }
}
