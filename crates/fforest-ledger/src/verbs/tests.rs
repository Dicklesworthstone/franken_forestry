mod lib {
    use super::super::*;
    use crate::humanact::{HumanKeyRow, HumanKeys, UnsignedHumanActBody, synthetic_keypair};
    use crate::ledger::store::{CellJournal, StorageModel, StoreOptions};
    use crate::ledger::{LedgerRecord, RecordKind};
    use crate::replay::{
        Certificate, CertificateDraft, DeterminismClass, KernelRegistry, TraceEntry, build_digest,
        encode_trace, seed_plan_id, semantics_digest, trace_root,
    };
    use crate::witness::{WitnessKeyRow, WitnessKeys, synthetic_keypair as witness_keypair};
    use fforest_core::canonical::{self, Value};
    use fforest_core::ids::{
        Anchor, CELL_EVID, CELL_FCST, Digest32, KernelRef, PersonId, Principal, RoleId, Sha256,
        TenantId, WorldKind,
    };
    use fforest_core::time::{ForestTime, TimeBounds, TimeEvidence, TimeSource};
    use std::fs;
    use std::path::{Path, PathBuf};
    use std::sync::atomic::{AtomicU64, Ordering};

    static NONCE: AtomicU64 = AtomicU64::new(0);
    const EVIDENCE: Digest32 = Digest32([0xE7; 32]);
    const HUMAN_SEED: [u8; 32] = [0x55; 32];
    const WITNESS_SEED: [u8; 32] = [0x42; 32];
    const COMMIT_ID: &str = "0c02079000000000000000000000000000000000";

    struct TestDir(PathBuf);
    impl TestDir {
        fn new() -> Self {
            // Use workspace target/ so Linux x86_64 rch workers sit on observed ext4 (not tmpfs).
            let parent =
                Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/ledger-verbs-tests");
            fs::create_dir_all(&parent).unwrap();
            loop {
                let path = parent.join(format!(
                    "p{}-{}",
                    std::process::id(),
                    NONCE.fetch_add(1, Ordering::Relaxed)
                ));
                match fs::create_dir(&path) {
                    Ok(()) => return Self(path),
                    Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                    Err(e) => panic!("create test dir: {e}"),
                }
            }
        }
    }
    impl Drop for TestDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn shadow_world() -> WorldKind {
        WorldKind::Shadow {
            tenant: TenantId::new("syn-bd070").unwrap(),
        }
    }

    fn real_world() -> WorldKind {
        WorldKind::Real {
            tenant: TenantId::new("syn-bd070").unwrap(),
        }
    }

    fn write_opts() -> StoreOptions {
        StoreOptions {
            storage_model: StorageModel::RecordedExt4LinuxX86_64 { evidence: EVIDENCE },
            ..StoreOptions::default()
        }
    }

    fn recorded_at(us: i64) -> TimeBounds {
        let t = ForestTime::from_micros(us);
        TimeBounds::new(
            t,
            t,
            TimeEvidence {
                source: TimeSource::HostClock,
                receipt: None,
            },
        )
        .unwrap()
    }

    fn human_actor() -> Principal {
        Principal::Human {
            person: PersonId::new("owner-01").unwrap(),
            role: RoleId::new("owner").unwrap(),
        }
    }

    fn human_keys() -> HumanKeys {
        let (pk, key_id) = synthetic_keypair(&HUMAN_SEED);
        HumanKeys::from_rows(vec![HumanKeyRow {
            person: PersonId::new("owner-01").unwrap(),
            key_id,
            public_key: pk,
            not_before: ForestTime::from_micros(1_767_225_600_000_000),
            not_after: ForestTime::from_micros(1_798_761_600_000_000),
            worlds: vec!["Sim".to_owned(), "Shadow".to_owned(), "Replay".to_owned()],
        }])
        .unwrap()
    }

    fn witness_keys() -> WitnessKeys {
        let (pk, key_id) = witness_keypair(&WITNESS_SEED);
        WitnessKeys::from_rows(vec![WitnessKeyRow {
            remote: "origin-witness".to_owned(),
            ed25519_pub: pk,
            key_id,
            added_by: human_actor(),
        }])
        .unwrap()
    }

    fn sample_cert(cas: &mut CasStore) -> (Digest32, Certificate) {
        let reg_bytes =
            fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../registries/kernels.toml"))
                .unwrap();
        let reg = KernelRegistry::parse("registries/kernels.toml", &reg_bytes).unwrap();
        let in1 = cas.put_bytes(b"input-one").unwrap().root;
        let out_root = cas.put_bytes(b"output-one").unwrap().root;
        let entries = vec![TraceEntry {
            step: 0,
            kernel: KernelRef::new("toy-bitwise-kernel").unwrap(),
            class: DeterminismClass::BitwisePortable,
            output: out_root,
        }];
        let trace_bytes = encode_trace(&entries).unwrap();
        let trace_cas = cas.put_bytes(&trace_bytes).unwrap().root;
        assert_eq!(trace_cas, trace_root(&entries).unwrap());
        let cert = Certificate::new(
            CertificateDraft {
                inputs: vec![in1],
                semantics: semantics_digest(COMMIT_ID, "ieee754-det-v1").unwrap(),
                build: build_digest(
                    "nightly-2026-08-31",
                    "x86_64-unknown-linux-gnu",
                    Sha256([0xAA; 32]),
                )
                .unwrap(),
                seed_plan: seed_plan_id(Digest32([0xBB; 32]), &[0, 1]),
                class: DeterminismClass::BitwisePortable,
                kernels: vec![KernelRef::new("toy-bitwise-kernel").unwrap()],
                output: out_root,
                trace: trace_cas,
            },
            &[],
            &reg,
        )
        .unwrap();
        let cert_bytes = cert.encode().unwrap();
        let cert_root = cas.put_bytes(&cert_bytes).unwrap().root;
        (cert_root, cert)
    }

    fn init_cell_with_record(
        base: &Path,
        cell: LedgerCell,
        body: Digest32,
        kind: RecordKind,
    ) -> CommittedHead {
        let mut journal = CellJournal::open(base, cell, shadow_world(), write_opts()).unwrap();
        let gen_head = journal.genesis().unwrap();
        let rec = LedgerRecord {
            cell,
            epoch: gen_head.epoch(),
            seq: 1,
            prev: gen_head.digest(),
            body,
            cites: Vec::new(),
            kind,
            author: None,
            recorded: recorded_at(1_772_323_200_000_000),
        };
        journal
            .append(gen_head.expected(), &Anchor::default(), &[rec], |_| Ok(()))
            .unwrap()
            .head
    }

    fn sample_unsigned_act() -> (UnsignedHumanActBody, Vec<u8>, String) {
        let (_pk, key_id) = synthetic_keypair(&HUMAN_SEED);
        let unsigned = UnsignedHumanActBody {
            actor: human_actor(),
            key: key_id,
            scope: Digest32([0xAA; 32]),
            subject: Digest32([0xBB; 32]),
            effective: ForestTime::from_micros(1_772_323_200_000_000),
            act: "approve-fixture-case".to_owned(),
        };
        let bytes = unsigned.encode_p8().unwrap();
        let signed = crate::humanact::HumanActBody::sign_with_seed(
            &HUMAN_SEED,
            unsigned.actor.clone(),
            unsigned.scope,
            unsigned.subject,
            unsigned.effective,
            unsigned.act.clone(),
        )
        .unwrap();
        let sig_hex: String = signed
            .signature
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        (unsigned, bytes, sig_hex)
    }

    #[test]
    fn head_json() {
        let dir = TestDir::new();
        let mut cas = CasStore::open(&dir.0).unwrap();
        let body = cas.put_bytes(b"head-body").unwrap().root;
        let head = init_cell_with_record(&dir.0, CELL_EVID, body, RecordKind::SnapshotImport);

        let val = super::super::head_json(&dir.0, &shadow_world(), &[CELL_EVID]).unwrap();
        let heads = val.get("heads").unwrap().as_array().unwrap();
        assert_eq!(heads.len(), 1);
        let row_head = heads[0].get("head").unwrap();
        assert_eq!(row_head.get("seq").unwrap().as_int(), Some(1));
        assert_eq!(
            row_head.get("digest").unwrap().as_str(),
            Some(head.digest().to_hex().as_str())
        );
        let expected_anchor = Anchor::new(vec![(CELL_EVID, head.seq(), head.digest())]).unwrap();
        assert_eq!(
            val.get("anchor_digest").unwrap().as_str(),
            Some(expected_anchor.digest().to_hex().as_str())
        );
    }

    #[test]
    fn verify_json_clean() {
        let dir = TestDir::new();
        let mut cas = CasStore::open(&dir.0).unwrap();
        let body = cas.put_bytes(b"clean-verify-body").unwrap().root;
        init_cell_with_record(&dir.0, CELL_EVID, body, RecordKind::SnapshotImport);

        let val =
            super::super::verify_json(&dir.0, &shadow_world(), &[CELL_EVID], DEFAULT_MAX_BYTES)
                .unwrap();
        assert_eq!(val.get("verdict").and_then(Value::as_str), Some("verified"));
        let cells = val.get("cells").unwrap().as_array().unwrap();
        assert_eq!(cells.len(), 1);
        assert_eq!(
            cells[0].get("record_count").and_then(Value::as_int),
            Some(1)
        );
    }

    #[test]
    fn verify_json_tampered_218() {
        let dir = TestDir::new();
        let mut cas = CasStore::open(&dir.0).unwrap();
        let body = cas.put_bytes(b"tamper-me").unwrap().root;
        init_cell_with_record(&dir.0, CELL_EVID, body, RecordKind::SnapshotImport);

        let hex = body.to_hex();
        let obj_path = dir.0.join("cas").join(&hex[..2]).join(&hex);
        let mut bytes = fs::read(&obj_path).unwrap();
        bytes[0] ^= 0x01;
        fs::write(&obj_path, &bytes).unwrap();

        let err =
            super::super::verify_json(&dir.0, &shadow_world(), &[CELL_EVID], DEFAULT_MAX_BYTES)
                .unwrap_err();
        assert_eq!(err.code, Some(RefusalCode(218)));
        assert_eq!(err.exit, 8);
    }

    #[test]
    fn anchor_role_denied_330() {
        let dir = TestDir::new();
        let mut cas = CasStore::open(&dir.0).unwrap();
        let body = cas.put_bytes(b"anchor-denied").unwrap().root;
        let head = init_cell_with_record(&dir.0, CELL_EVID, body, RecordKind::SnapshotImport);
        let keys = witness_keys();

        let req = AnchorRequest {
            cell: CELL_EVID,
            batch_label: Some("batch-1"),
            remote: "origin-witness",
            commit_id: COMMIT_ID,
            refname: "refs/heads/witness-evid",
            received: ForestTime::from_micros(1_780_000_000_000_000),
            signer_seed: WITNESS_SEED,
            keys: &keys,
            expected_head: None,
            options: write_opts(),
        };
        let err =
            anchor_json(&dir.0, &shadow_world(), &req, &FixedGroupChecker::none()).unwrap_err();
        assert_eq!(err.code, Some(RefusalCode(330)));
        assert_eq!(err.exit, 7);

        let journal =
            CellJournal::open(&dir.0, CELL_EVID, shadow_world(), StoreOptions::default()).unwrap();
        assert_eq!(journal.head().unwrap(), Some(head));
    }

    #[test]
    fn anchor_admin_ok_returns_receipt() {
        let dir = TestDir::new();
        let mut cas = CasStore::open(&dir.0).unwrap();
        let body = cas.put_bytes(b"anchor-ok").unwrap().root;
        init_cell_with_record(&dir.0, CELL_EVID, body, RecordKind::SnapshotImport);
        let keys = witness_keys();

        let req = AnchorRequest {
            cell: CELL_EVID,
            batch_label: Some("batch-1"),
            remote: "origin-witness",
            commit_id: COMMIT_ID,
            refname: "refs/heads/witness-evid",
            received: ForestTime::from_micros(1_780_000_000_000_000),
            signer_seed: WITNESS_SEED,
            keys: &keys,
            expected_head: None,
            options: write_opts(),
        };
        let val = anchor_json(
            &dir.0,
            &shadow_world(),
            &req,
            &FixedGroupChecker::with_operator(),
        )
        .unwrap();
        assert_eq!(
            val.get("witness").and_then(Value::as_str),
            Some("GitReceive")
        );
        assert_eq!(val.get("batch").and_then(Value::as_str), Some("batch-1"));
        assert!(val.get("witness_digest").and_then(Value::as_str).is_some());

        let journal =
            CellJournal::open(&dir.0, CELL_EVID, shadow_world(), StoreOptions::default()).unwrap();
        let recs = journal.records().unwrap();
        assert_eq!(recs.len(), 2);
        assert_eq!(recs[1].kind, RecordKind::Witness);
    }

    #[test]
    fn anchor_readonly_cell_245() {
        let dir = TestDir::new();
        let mut cas = CasStore::open(&dir.0).unwrap();
        let body = cas.put_bytes(b"anchor-ro").unwrap().root;
        let head = init_cell_with_record(&dir.0, CELL_EVID, body, RecordKind::SnapshotImport);
        let keys = witness_keys();

        let req = AnchorRequest {
            cell: CELL_EVID,
            batch_label: None,
            remote: "origin-witness",
            commit_id: COMMIT_ID,
            refname: "refs/heads/witness-evid",
            received: ForestTime::from_micros(1_780_000_000_000_000),
            signer_seed: WITNESS_SEED,
            keys: &keys,
            expected_head: None,
            options: StoreOptions::default(), // ReadOnly!
        };
        let err = anchor_json(
            &dir.0,
            &shadow_world(),
            &req,
            &FixedGroupChecker::with_operator(),
        )
        .unwrap_err();
        assert_eq!(err.code, Some(RefusalCode(245)));
        assert_eq!(err.exit, 5);

        let journal =
            CellJournal::open(&dir.0, CELL_EVID, shadow_world(), StoreOptions::default()).unwrap();
        assert_eq!(journal.head().unwrap(), Some(head));
    }

    #[test]
    fn verify_lists_digests() {
        let dir = TestDir::new();
        let mut cas = CasStore::open(&dir.0).unwrap();
        let (cert_root, _cert) = sample_cert(&mut cas);
        init_cell_with_record(&dir.0, CELL_EVID, cert_root, RecordKind::SnapshotImport);

        let val =
            super::super::verify_json(&dir.0, &shadow_world(), &[CELL_EVID], DEFAULT_MAX_BYTES)
                .unwrap();
        let cell0 = &val.get("cells").unwrap().as_array().unwrap()[0];
        let digests: Vec<&str> = cell0
            .get("digests")
            .unwrap()
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_str().unwrap())
            .collect();
        let cert_digests: Vec<&str> = cell0
            .get("cert_digests")
            .unwrap()
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_str().unwrap())
            .collect();
        let expected_hex = cert_root.to_hex();
        assert!(digests.contains(&expected_hex.as_str()));
        assert!(cert_digests.contains(&expected_hex.as_str()));

        // Both cas_get_json and cert_show_json accept the listed digest.
        let got =
            super::super::cas_get_json(&dir.0, &shadow_world(), cert_root, DEFAULT_MAX_BYTES, None)
                .unwrap();
        assert_eq!(got.get("verdict").and_then(Value::as_str), Some("verified"));
        let shown =
            super::super::cert_show_json(&dir.0, &shadow_world(), cert_root, DEFAULT_MAX_BYTES)
                .unwrap();
        assert_eq!(
            shown.get("class").and_then(Value::as_str),
            Some("BitwisePortable")
        );
    }

    #[test]
    fn cas_get_json() {
        let dir = TestDir::new();
        let mut cas = CasStore::open(&dir.0).unwrap();
        let payload = b"hello-cas-get";
        let root = cas.put_bytes(payload).unwrap().root;

        let val =
            super::super::cas_get_json(&dir.0, &shadow_world(), root, DEFAULT_MAX_BYTES, None)
                .unwrap();
        assert_eq!(val.get("verdict").and_then(Value::as_str), Some("verified"));
        assert_eq!(
            val.get("len").and_then(Value::as_int),
            Some(payload.len() as i128)
        );
        let expected_hex: String = payload.iter().map(|b| format!("{b:02x}")).collect();
        assert_eq!(
            val.get("payload").and_then(Value::as_str),
            Some(expected_hex.as_str())
        );
    }

    #[test]
    fn cas_verify_flipped_218() {
        let dir = TestDir::new();
        let mut cas = CasStore::open(&dir.0).unwrap();
        let root = cas.put_bytes(b"flip-cas-verify").unwrap().root;
        let hex = root.to_hex();
        let obj_path = dir.0.join("cas").join(&hex[..2]).join(&hex);
        let mut raw = fs::read(&obj_path).unwrap();
        raw[0] ^= 0x80;
        fs::write(&obj_path, &raw).unwrap();

        let err = super::super::cas_verify_json(&dir.0, &shadow_world(), root, DEFAULT_MAX_BYTES)
            .unwrap_err();
        assert_eq!(err.code, Some(RefusalCode(218)));
        assert_eq!(err.exit, 8);
    }

    #[test]
    fn cert_show_json() {
        let dir = TestDir::new();
        let mut cas = CasStore::open(&dir.0).unwrap();
        let (cert_root, cert) = sample_cert(&mut cas);

        let val =
            super::super::cert_show_json(&dir.0, &shadow_world(), cert_root, DEFAULT_MAX_BYTES)
                .unwrap();
        assert_eq!(
            val.get("cert_ref").and_then(Value::as_str),
            Some(cert.cert_ref().unwrap().0.to_hex().as_str())
        );
        assert_eq!(
            val.get("output").and_then(Value::as_str),
            Some(cert.output().to_hex().as_str())
        );
        assert_eq!(
            val.get("trace").and_then(Value::as_str),
            Some(cert.trace().to_hex().as_str())
        );
    }

    #[test]
    fn act_digest_golden_bytes() {
        let (_unsigned, body_bytes, _sig) = sample_unsigned_act();
        let val = act_digest_json(&body_bytes).unwrap();
        // Matches BD-063 CONTRACT.md FMT-LEDGER-1/humanact signing-bytes golden byte-for-byte.
        const GOLDEN: &str = "464d542d4c45444745522d312f68756d616e616374007b22616374223a22617070726f76652d666978747572652d63617365222c22656666656374697665223a313737323332333230303030303030302c2273636f7065223a2261616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161222c227375626a656374223a2262626262626262626262626262626262626262626262626262626262626262626262626262626262626262626262626262626262626262626262626262626262227d";
        assert_eq!(
            val.get("signing_bytes").and_then(Value::as_str),
            Some(GOLDEN)
        );

        // Non-canonical JSON (extra whitespace) refuses 110/2.
        let mut non_canon = b" ".to_vec();
        non_canon.extend_from_slice(&body_bytes);
        let err = act_digest_json(&non_canon).unwrap_err();
        assert_eq!(err.code, Some(RefusalCode(110)));
        assert_eq!(err.exit, 2);
    }

    #[test]
    fn act_commit_ok() {
        let dir = TestDir::new();
        let mut journal =
            CellJournal::open(&dir.0, CELL_FCST, shadow_world(), write_opts()).unwrap();
        journal.genesis().unwrap();
        let (unsigned, body_bytes, sig_hex) = sample_unsigned_act();
        let keys = human_keys();

        let req = ActCommitRequest {
            cell: Some("CELL-FCST"),
            body_bytes: &body_bytes,
            sig_hex: &sig_hex,
            keys: &keys,
            expected_head: None,
            options: write_opts(),
            dry_run: false,
        };
        let val = act_commit_json(&dir.0, &shadow_world(), &req).unwrap();
        let act_hex = val.get("act").and_then(Value::as_str).unwrap();
        let head = val.get("head").unwrap();
        assert_eq!(head.get("seq").and_then(Value::as_int), Some(1));
        assert_eq!(head.get("digest").and_then(Value::as_str), Some(act_hex));

        let recs = journal.records().unwrap();
        assert_eq!(recs.len(), 1);
        assert_eq!(recs[0].kind, RecordKind::HumanAct);
        assert_eq!(recs[0].author.as_ref(), Some(&unsigned.actor));
    }

    #[test]
    fn act_commit_bad_sig_247() {
        let dir = TestDir::new();
        let mut journal =
            CellJournal::open(&dir.0, CELL_FCST, shadow_world(), write_opts()).unwrap();
        let genesis_head = journal.genesis().unwrap();
        let (_unsigned, body_bytes, mut sig_hex) = sample_unsigned_act();
        // Flip the first nibble of the signature.
        let flipped = if sig_hex.starts_with('0') { '1' } else { '0' };
        sig_hex.replace_range(0..1, &flipped.to_string());
        let keys = human_keys();

        let req = ActCommitRequest {
            cell: Some("CELL-FCST"),
            body_bytes: &body_bytes,
            sig_hex: &sig_hex,
            keys: &keys,
            expected_head: None,
            options: write_opts(),
            dry_run: false,
        };
        let err = act_commit_json(&dir.0, &shadow_world(), &req).unwrap_err();
        assert_eq!(err.code, Some(RefusalCode(247)));
        assert_eq!(err.exit, 7);
        assert_eq!(journal.head().unwrap(), Some(genesis_head));
    }

    #[test]
    fn act_commit_real_325() {
        let dir = TestDir::new();
        let (_unsigned, body_bytes, sig_hex) = sample_unsigned_act();
        let keys = human_keys();

        let req = ActCommitRequest {
            cell: Some("CELL-FCST"),
            body_bytes: &body_bytes,
            sig_hex: &sig_hex,
            keys: &keys,
            expected_head: None,
            options: write_opts(),
            dry_run: false,
        };
        let err = act_commit_json(&dir.0, &real_world(), &req).unwrap_err();
        assert_eq!(err.code, Some(RefusalCode(325)));
        assert_eq!(err.exit, 7);
        assert!(fs::read_dir(&dir.0).unwrap().next().is_none());
    }

    #[test]
    fn act_commit_fenced_238() {
        let dir = TestDir::new();
        let mut journal =
            CellJournal::open(&dir.0, CELL_FCST, shadow_world(), write_opts()).unwrap();
        let genesis_head = journal.genesis().unwrap();
        let _new_epoch = journal.takeover(genesis_head.expected()).unwrap();
        let (_unsigned, body_bytes, sig_hex) = sample_unsigned_act();
        let keys = human_keys();

        let req = ActCommitRequest {
            cell: Some("CELL-FCST"),
            body_bytes: &body_bytes,
            sig_hex: &sig_hex,
            keys: &keys,
            expected_head: Some(genesis_head.expected()), // stale epoch!
            options: write_opts(),
            dry_run: false,
        };
        let err = act_commit_json(&dir.0, &shadow_world(), &req).unwrap_err();
        assert_eq!(err.code, Some(RefusalCode(238)));
        assert_eq!(err.exit, 6);
    }

    #[test]
    fn act_commit_cell_110() {
        let dir = TestDir::new();
        let (_unsigned, body_bytes, sig_hex) = sample_unsigned_act();
        let keys = human_keys();

        for bad_cell in [
            None,
            Some("CELL-BOGUS"),
            Some("99"),
            Some("CELL-GYM"),
            Some("7"),
        ] {
            let req = ActCommitRequest {
                cell: bad_cell,
                body_bytes: &body_bytes,
                sig_hex: &sig_hex,
                keys: &keys,
                expected_head: None,
                options: write_opts(),
                dry_run: false,
            };
            let err = act_commit_json(&dir.0, &shadow_world(), &req).unwrap_err();
            assert_eq!(err.code, Some(RefusalCode(110)), "cell={bad_cell:?}");
            assert_eq!(err.exit, 2, "cell={bad_cell:?}");
            assert_eq!(err.locator, "arg.--cell", "cell={bad_cell:?}");
            let r = err.as_refusal().unwrap().unwrap();
            assert_eq!(r.where_().as_str(), "arg.--cell");
        }
        assert!(fs::read_dir(&dir.0).unwrap().next().is_none());
    }

    #[test]
    fn act_commit_dry_run() {
        let dir = TestDir::new();
        let mut journal =
            CellJournal::open(&dir.0, CELL_FCST, shadow_world(), write_opts()).unwrap();
        let genesis_head = journal.genesis().unwrap();
        let (_unsigned, body_bytes, sig_hex) = sample_unsigned_act();
        let keys = human_keys();

        let req = ActCommitRequest {
            cell: Some("CELL-FCST"),
            body_bytes: &body_bytes,
            sig_hex: &sig_hex,
            keys: &keys,
            expected_head: None,
            options: StoreOptions::default(), // Even read-only works for dry-run!
            dry_run: true,
        };
        let dry = act_commit_json(&dir.0, &shadow_world(), &req).unwrap();
        assert_eq!(dry.get("dry_run").and_then(Value::as_bool), Some(true));
        let would_be_act = dry.get("act").and_then(Value::as_str).unwrap().to_owned();
        // Nothing appended!
        assert_eq!(journal.head().unwrap(), Some(genesis_head));

        // Real commit produces the exact same HumanActId!
        let real_req = ActCommitRequest {
            options: write_opts(),
            dry_run: false,
            ..req
        };
        let committed = act_commit_json(&dir.0, &shadow_world(), &real_req).unwrap();
        assert_eq!(
            committed.get("act").and_then(Value::as_str),
            Some(would_be_act.as_str())
        );
    }

    #[test]
    fn os_group_parser_handles_etc_group_and_proc_status() {
        let etc_group = "root:x:0:\nfforest-ledger-operator:x:1042:alice,bob\n";
        assert_eq!(
            OsGroupChecker::find_group_gid(etc_group, OPERATOR_GROUP),
            Some(1042)
        );
        assert_eq!(OsGroupChecker::find_group_gid(etc_group, "missing"), None);
        let status = "Name:\tfforest\nGid:\t1000\t1000\t1000\t1000\nGroups:\t27 1000 1042 \n";
        let gids = OsGroupChecker::parse_proc_gids(status);
        assert!(gids.contains(&1042));
        assert!(!gids.contains(&9999));
        let _ = canonical::encode(&Value::Bool(true)).unwrap();
    }
}
