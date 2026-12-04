use super::*;
use crate::cas::CasStore;
use crate::ledger::{CommittedHead, encode_frame, encode_head, encode_segment_header, record_digest};
use fforest_core::ids::{
    CELL_EVID, FamilyDigest, HostId, TenantId, TruthCommitment, WorldId, WorldKind,
};
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_DIR: AtomicU64 = AtomicU64::new(0);

fn scratch_dir(tag: &str) -> PathBuf {
    let parent = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/witness-tests");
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

fn unhex(s: &str) -> Vec<u8> {
    assert_eq!(s.len() % 2, 0);
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap())
        .collect()
}

const SYNTH_SEED: [u8; 32] = [0x42; 32];
const REMOTE: &str = "witness-origin";
const COMMIT_ID: &str = "0c02079000000000000000000000000000000000";
const REFNAME: &str = "refs/heads/witness-evid";
const RECV_US: i64 = 1_780_000_000_000_000;

const GOLDEN_PUB_HEX: &str = "2152f8d19b791d24453242e15f2eab6cb7cffa7b6a5ed30097960e069881db12";
const GOLDEN_KEY_ID_HEX: &str = "3097e2dee2cb4a34b53840cdb705aed71067c36f68db0e0f559c3f3fa043315f";
const GOLDEN_MANIFEST_HEX: &str =
    "e37158d0618cc6b1b02f344cb1654e0e13228e8d422831aa05832d9467033df0";
const GOLDEN_TOKEN_SIGNED_HEX: &str = "0100e37158d0618cc6b1b02f344cb1654e0e13228e8d422831aa05832d9467033df0280000003063303230373930303030303030303030303030303030303030303030303030303030303030303017000000726566732f68656164732f7769746e6573732d657669640040b38be65206003097e2dee2cb4a34b53840cdb705aed71067c36f68db0e0f559c3f3fa043315f";
const GOLDEN_TOKEN_SIG_HEX: &str = "1696230f41b74a72965fc3d00b08f07349c3398947dc0a0d1c9b3f566724e2e30e0a483e25b3078ba960c057ba698d35f49a3136dd668ae3c32d597088419d0c";
const GOLDEN_TOKEN_GIT_HEX: &str = "0100e37158d0618cc6b1b02f344cb1654e0e13228e8d422831aa05832d9467033df0280000003063303230373930303030303030303030303030303030303030303030303030303030303030303017000000726566732f68656164732f7769746e6573732d657669640040b38be65206003097e2dee2cb4a34b53840cdb705aed71067c36f68db0e0f559c3f3fa043315f1696230f41b74a72965fc3d00b08f07349c3398947dc0a0d1c9b3f566724e2e30e0a483e25b3078ba960c057ba698d35f49a3136dd668ae3c32d597088419d0c";
const GOLDEN_RECEIPT_GIT_HEX: &str = "010001000000010003000000000000003333333333333333333333333333333333333333333333333333333333333333e37158d0618cc6b1b02f344cb1654e0e13228e8d422831aa05832d9467033df000d10000000100e37158d0618cc6b1b02f344cb1654e0e13228e8d422831aa05832d9467033df0280000003063303230373930303030303030303030303030303030303030303030303030303030303030303017000000726566732f68656164732f7769746e6573732d657669640040b38be65206003097e2dee2cb4a34b53840cdb705aed71067c36f68db0e0f559c3f3fa043315f1696230f41b74a72965fc3d00b08f07349c3398947dc0a0d1c9b3f566724e2e30e0a483e25b3078ba960c057ba698d35f49a3136dd668ae3c32d597088419d0c0040b38be65206000040b38be65206000100";
const GOLDEN_DIGEST_GIT_HEX: &str =
    "d4e6f3be25e9e64504c43e3e024e14b496e2ae4c82a638b8cc9b2860c3399be8";
const GOLDEN_RECEIPT_VIRT_HEX: &str = "010001000000010003000000000000003333333333333333333333333333333333333333333333333333333333333333e37158d0618cc6b1b02f344cb1654e0e13228e8d422831aa05832d9467033df002130000006c61622d7669727475616c2d7469636b2d34320040b38be65206004082c28be65206000100";
const GOLDEN_DIGEST_VIRT_HEX: &str =
    "4ab15503f6915a01d636df75492095b054e82f73e0108e856c718e7d36b4220b";

fn fixture_keys() -> WitnessKeys {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/witness_keys.toml");
    let text = fs::read_to_string(path).expect("read fixture witness_keys.toml");
    WitnessKeys::load(&text).expect("parse fixture witness_keys.toml")
}

fn fixture_anchor() -> Anchor {
    Anchor::new(vec![(CELL_EVID, 3, Digest32([0x33; 32]))]).unwrap()
}

fn fixture_git_receipt() -> WitnessReceipt {
    let head = fixture_anchor();
    let manifest = head_manifest(&head);
    let recv = ForestTime::from_micros(RECV_US);
    let token =
        GitReceiveToken::sign_with_seed(&SYNTH_SEED, manifest, COMMIT_ID, REFNAME, recv).unwrap();
    WitnessReceipt {
        head,
        manifest,
        witness: WitnessKind::GitReceive,
        token: token.encode().unwrap(),
        at: TimeBounds::new(
            recv,
            recv,
            TimeEvidence {
                source: TimeSource::Witness,
                receipt: None,
            },
        )
        .unwrap(),
    }
}

fn fixture_virtual_receipt() -> WitnessReceipt {
    let head = fixture_anchor();
    let manifest = head_manifest(&head);
    let recv = ForestTime::from_micros(RECV_US);
    WitnessReceipt {
        head,
        manifest,
        witness: WitnessKind::HarnessVirtual,
        token: b"lab-virtual-tick-42".to_vec(),
        at: TimeBounds::new(
            recv,
            ForestTime::from_micros(RECV_US + 1_000_000),
            TimeEvidence {
                source: TimeSource::Witness,
                receipt: None,
            },
        )
        .unwrap(),
    }
}

fn shadow_world() -> WorldKind {
    WorldKind::Shadow {
        tenant: TenantId::new("syn-shadow").unwrap(),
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

fn write_committed_cell(base: &Path, world: &WorldKind, cell: LedgerCell, count: u64) -> Anchor {
    let mut cas = CasStore::open(base).unwrap();
    let cell_dir = base.join("ledger").join(cell.get().to_string());
    let seg_dir = cell_dir.join("segments");
    fs::create_dir_all(&seg_dir).unwrap();
    let mut seg = encode_segment_header(world).unwrap();
    let mut prev = Digest32([0; 32]);
    let mut last_seq = 0u64;
    for seq in 1..=count {
        let body = cas
            .put_bytes(format!("record-{seq}").as_bytes())
            .unwrap()
            .root;
        let rec = LedgerRecord {
            cell,
            epoch: 1,
            seq,
            prev,
            body,
            cites: Vec::new(),
            kind: RecordKind::Resolution,
            author: None,
            recorded: TimeBounds::new(
                ForestTime::from_micros(RECV_US),
                ForestTime::from_micros(RECV_US),
                TimeEvidence {
                    source: TimeSource::HostClock,
                    receipt: None,
                },
            )
            .unwrap(),
        };
        seg.extend_from_slice(&encode_frame(&rec).unwrap());
        prev = record_digest(&rec).unwrap();
        last_seq = seq;
    }
    fs::write(seg_dir.join("00000000000000000001.seg"), seg).unwrap();
    let head = CommittedHead::new(cell, 1, last_seq, prev).unwrap();
    fs::write(cell_dir.join("head"), encode_head(&head)).unwrap();
    Anchor::new(vec![(cell, last_seq, prev)]).unwrap()
}

mod witness {
    use super::*;

    #[test]
    fn golden_git_receive_roundtrip() {
        let r = fixture_git_receipt();
        let encoded = encode(&r).unwrap();
        assert_eq!(encoded, unhex(GOLDEN_RECEIPT_GIT_HEX));
        assert_eq!(decode(&encoded).unwrap(), r);
        assert_eq!(digest(&r).unwrap().0.to_string(), GOLDEN_DIGEST_GIT_HEX);
    }

    #[test]
    fn golden_harness_virtual_roundtrip() {
        let r = fixture_virtual_receipt();
        let encoded = encode(&r).unwrap();
        assert_eq!(encoded, unhex(GOLDEN_RECEIPT_VIRT_HEX));
        assert_eq!(decode(&encoded).unwrap(), r);
        assert_eq!(digest(&r).unwrap().0.to_string(), GOLDEN_DIGEST_VIRT_HEX);
    }

    #[test]
    fn bad_token_never_anchors() {
        let keys = fixture_keys();
        let head = fixture_anchor();
        let heads = BundledHeads(std::slice::from_ref(&head));
        let mut bad = fixture_git_receipt();
        bad.token[5] ^= 0x01;
        let mut ap = AnchorPoint::new(ForestTime::from_micros(RECV_US), head.clone(), None);
        let err = establish_anchor(ForestTime::from_micros(RECV_US), &bad, REMOTE, &heads, &keys)
            .unwrap_err();
        assert_eq!(err.code.0, 218);
        assert_eq!(err.exit, 8);
        assert_eq!(err.step, "d");
        assert!(ap.witness().is_none());
        // Establishing with good receipt sets witness; failed attempt leaves original unwitnessed.
        let good = establish_anchor(
            ForestTime::from_micros(RECV_US),
            &fixture_git_receipt(),
            REMOTE,
            &heads,
            &keys,
        )
        .unwrap();
        assert_eq!(good.witness(), Some(digest(&fixture_git_receipt()).unwrap().0));
        ap = AnchorPoint::new(ForestTime::from_micros(RECV_US), head, None);
        assert!(ap.witness().is_none());
    }

    #[test]
    fn manifest_mismatch_fails() {
        let keys = fixture_keys();
        let head = fixture_anchor();
        let heads = BundledHeads(std::slice::from_ref(&head));
        let mut r = fixture_git_receipt();
        r.manifest = Digest32([0x99; 32]);
        let err = verify(&r, REMOTE, &heads, &keys).unwrap_err();
        assert_eq!(err.code.0, 218);
        assert_eq!(err.exit, 8);
        assert_eq!(err.step, "c");
    }

    #[test]
    fn manifest_is_anchor_digest() {
        let head = fixture_anchor();
        let expected = Digest32::derive("FMT-ANCHOR-1", &head.encode());
        assert_eq!(head_manifest(&head), expected);
        assert_eq!(expected.to_string(), GOLDEN_MANIFEST_HEX);
    }

    #[test]
    fn git_receive_token_golden() {
        let (pubkey, key_id) = synthetic_keypair(&SYNTH_SEED);
        assert_eq!(pubkey, unhex(GOLDEN_PUB_HEX).as_slice());
        assert_eq!(key_id.to_string(), GOLDEN_KEY_ID_HEX);

        let r = fixture_git_receipt();
        assert_eq!(r.token, unhex(GOLDEN_TOKEN_GIT_HEX));
        let tok = GitReceiveToken::decode(&r.token).unwrap();
        assert_eq!(tok.signing_bytes().unwrap(), unhex(GOLDEN_TOKEN_SIGNED_HEX));
        assert_eq!(tok.signature.as_slice(), unhex(GOLDEN_TOKEN_SIG_HEX).as_slice());
        assert_eq!(tok.key_id, key_id);
        assert_eq!(tok.encode().unwrap(), r.token);

        // Verifies WITH context `FMT-WITNESS-1/git-receive\0`, fails WITHOUT context.
        tok.verify_signature(&pubkey).unwrap();
        assert!(!ed25519::verify(
            &pubkey,
            &tok.signing_bytes().unwrap(),
            &tok.signature
        ));
    }

    #[test]
    fn bad_signature_218() {
        let keys = fixture_keys();
        let head = fixture_anchor();
        let heads = BundledHeads(std::slice::from_ref(&head));
        let mut r = fixture_git_receipt();
        let last = r.token.len() - 1;
        r.token[last] ^= 0x40;
        let err = verify(&r, REMOTE, &heads, &keys).unwrap_err();
        assert_eq!(err.code.0, 218);
        assert_eq!(err.exit, 8);
        assert_eq!(err.step, "d");
    }

    #[test]
    fn unknown_key_id_218() {
        let keys = fixture_keys();
        let head = fixture_anchor();
        let heads = BundledHeads(std::slice::from_ref(&head));
        let other_seed = [0x99u8; 32];
        let tok = GitReceiveToken::sign_with_seed(
            &other_seed,
            head_manifest(&head),
            COMMIT_ID,
            REFNAME,
            ForestTime::from_micros(RECV_US),
        )
        .unwrap();
        let mut r = fixture_git_receipt();
        r.token = tok.encode().unwrap();
        let err = verify(&r, REMOTE, &heads, &keys).unwrap_err();
        assert_eq!(err.code.0, 218);
        assert_eq!(err.exit, 8);
        assert_eq!(err.step, "d");
    }

    #[test]
    fn token_manifest_differs_218() {
        let keys = fixture_keys();
        let head = fixture_anchor();
        let heads = BundledHeads(std::slice::from_ref(&head));
        let tok = GitReceiveToken::sign_with_seed(
            &SYNTH_SEED,
            Digest32([0xAA; 32]),
            COMMIT_ID,
            REFNAME,
            ForestTime::from_micros(RECV_US),
        )
        .unwrap();
        let mut r = fixture_git_receipt();
        r.token = tok.encode().unwrap();
        let err = verify(&r, REMOTE, &heads, &keys).unwrap_err();
        assert_eq!(err.code.0, 218);
        assert_eq!(err.exit, 8);
        assert_eq!(err.step, "d");
    }

    #[test]
    fn unknown_remote_218() {
        let keys = fixture_keys();
        let head = fixture_anchor();
        let heads = BundledHeads(std::slice::from_ref(&head));
        let r = fixture_git_receipt();
        // Key exists under `witness-origin`, NOT under `other-remote`.
        let err = verify(&r, "other-remote", &heads, &keys).unwrap_err();
        assert_eq!(err.code.0, 218);
        assert_eq!(err.exit, 8);
        assert_eq!(err.step, "d");
    }

    #[test]
    fn unknown_key_gate_225() {
        let keys = fixture_keys();
        let head = fixture_anchor();
        let r = fixture_git_receipt();
        let later = ForestTime::from_micros(RECV_US + 1_000_000);
        // Unknown remote in Shadow refuses 225 (exit 3); Sim passes.
        let err = gate_eligible(&r, &head, later, &shadow_world(), "other-remote", &keys)
            .unwrap_err();
        assert_eq!(err.code.0, 225);
        assert_eq!(err.exit, 3);
        assert!(gate_eligible(&r, &head, later, &sim_world(), "other-remote", &keys).is_ok());

        // Unknown key id in Shadow refuses 225 (exit 3); Sim passes.
        let empty = WitnessKeys::default();
        let err2 =
            gate_eligible(&r, &head, later, &shadow_world(), REMOTE, &empty).unwrap_err();
        assert_eq!(err2.code.0, 225);
        assert_eq!(err2.exit, 3);
        assert!(gate_eligible(&r, &head, later, &sim_world(), REMOTE, &empty).is_ok());
    }

    #[test]
    fn git_receive_at_is_point() {
        let keys = fixture_keys();
        let head = fixture_anchor();
        let heads = BundledHeads(std::slice::from_ref(&head));
        let mut r = fixture_git_receipt();
        r.at.hi = ForestTime::from_micros(RECV_US + 1);
        let err = verify(&r, REMOTE, &heads, &keys).unwrap_err();
        assert_eq!(err.code.0, 218);
        assert_eq!(err.exit, 8);
        assert_eq!(err.step, "d");
    }

    #[test]
    fn digest_context_golden() {
        let r = fixture_git_receipt();
        let bytes = encode(&r).unwrap();
        let direct = Digest32::derive("FMT-WITNESS-1", &bytes);
        assert_eq!(digest(&r).unwrap().0, direct);
        assert_eq!(direct.to_string(), GOLDEN_DIGEST_GIT_HEX);
    }

    #[test]
    fn decode_malformed_218() {
        let valid = encode(&fixture_git_receipt()).unwrap();

        // Unknown version 2
        let mut bad_ver = valid.clone();
        bad_ver[0] = 2;
        bad_ver[1] = 0;
        assert_eq!(decode(&bad_ver).unwrap_err().code.0, 218);

        // Short buffer
        assert_eq!(decode(&valid[..valid.len() - 1]).unwrap_err().code.0, 218);
        assert_eq!(decode(&[1]).unwrap_err().code.0, 218);

        // Trailing byte
        let mut trailing = valid.clone();
        trailing.push(0x00);
        assert_eq!(decode(&trailing).unwrap_err().code.0, 218);

        // Bad WitnessKind tag (3)
        // Offset: 2 (ver) + 4 (row count) + 42 (1 row) + 32 (manifest) = 80
        let mut bad_kind = valid.clone();
        bad_kind[80] = 3;
        assert_eq!(decode(&bad_kind).unwrap_err().code.0, 218);
    }

    #[test]
    fn gate_eligible_cases() {
        let keys = fixture_keys();
        let head = fixture_anchor();
        let r = fixture_git_receipt();
        let shadow = shadow_world();
        let sim = sim_world();

        // at.hi < earliest_available_lo -> passes
        assert!(
            gate_eligible(
                &r,
                &head,
                ForestTime::from_micros(RECV_US + 1),
                &shadow,
                REMOTE,
                &keys
            )
            .is_ok()
        );

        // at.hi == lo -> refuses 225 (exit 3)
        let eq_err = gate_eligible(
            &r,
            &head,
            ForestTime::from_micros(RECV_US),
            &shadow,
            REMOTE,
            &keys,
        )
        .unwrap_err();
        assert_eq!((eq_err.code.0, eq_err.exit), (225, 3));

        // at.hi > lo -> refuses 225 (exit 3)
        let gt_err = gate_eligible(
            &r,
            &head,
            ForestTime::from_micros(RECV_US - 1),
            &shadow,
            REMOTE,
            &keys,
        )
        .unwrap_err();
        assert_eq!((gt_err.code.0, gt_err.exit), (225, 3));

        // Different head manifest -> refuses 225 (exit 3)
        let other_head = Anchor::new(vec![(CELL_EVID, 4, Digest32([0x44; 32]))]).unwrap();
        let man_err = gate_eligible(
            &r,
            &other_head,
            ForestTime::from_micros(RECV_US + 100),
            &shadow,
            REMOTE,
            &keys,
        )
        .unwrap_err();
        assert_eq!((man_err.code.0, man_err.exit), (225, 3));

        // Sim passes in EVERY case
        for (h, lo) in [
            (&head, RECV_US + 1),
            (&head, RECV_US),
            (&head, RECV_US - 1),
            (&other_head, RECV_US - 100),
        ] {
            assert!(
                gate_eligible(&r, h, ForestTime::from_micros(lo), &sim, REMOTE, &keys).is_ok()
            );
        }
    }

    #[test]
    fn ed25519_confined() {
        // Verify no external ed25519* crate dependency leaks outside the confined set and our
        // pure-Rust std helper is crate-private (`pub(crate)`) to fforest-ledger.
        let cargo_toml =
            fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml")).unwrap();
        assert!(
            !cargo_toml.contains("ed25519"),
            "fforest-ledger Cargo.toml must not add unpinned ed25519* crate before FF-ED25519-00"
        );
        let lib_rs =
            fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("src/lib.rs")).unwrap();
        assert!(
            !lib_rs.contains("pub mod ed25519"),
            "internal ed25519 helper must not be exported publicly outside fforest-ledger"
        );
    }

    #[test]
    fn head_not_in_ledger_fails() {
        let dir = scratch_dir("head-not-in-ledger");
        let world = shadow_world();
        let committed = write_committed_cell(&dir, &world, CELL_EVID, 2);
        let ledger_heads = LedgerHeadSource::new(&dir, world);
        let keys = fixture_keys();

        // Anchor row above committed head (seq=3 > 2) -> refuses 217 (exit 6).
        let above = Anchor::new(vec![(CELL_EVID, 3, Digest32([0x33; 32]))]).unwrap();
        let above_man = head_manifest(&above);
        let above_tok = GitReceiveToken::sign_with_seed(
            &SYNTH_SEED,
            above_man,
            COMMIT_ID,
            REFNAME,
            ForestTime::from_micros(RECV_US),
        )
        .unwrap();
        let above_r = WitnessReceipt {
            head: above,
            manifest: above_man,
            witness: WitnessKind::GitReceive,
            token: above_tok.encode().unwrap(),
            at: fixture_git_receipt().at,
        };
        let err_above = verify(&above_r, REMOTE, &ledger_heads, &keys).unwrap_err();
        assert_eq!((err_above.code.0, err_above.exit), (217, 6));
        assert_eq!(err_above.step, "b");

        // Same seq=2, wrong digest -> refuses 218 (exit 8).
        let bad_dig = Anchor::new(vec![(CELL_EVID, 2, Digest32([0xEE; 32]))]).unwrap();
        let bad_man = head_manifest(&bad_dig);
        let bad_tok = GitReceiveToken::sign_with_seed(
            &SYNTH_SEED,
            bad_man,
            COMMIT_ID,
            REFNAME,
            ForestTime::from_micros(RECV_US),
        )
        .unwrap();
        let bad_r = WitnessReceipt {
            head: bad_dig,
            manifest: bad_man,
            witness: WitnessKind::GitReceive,
            token: bad_tok.encode().unwrap(),
            at: fixture_git_receipt().at,
        };
        let err_dig = verify(&bad_r, REMOTE, &ledger_heads, &keys).unwrap_err();
        assert_eq!((err_dig.code.0, err_dig.exit), (218, 8));
        assert_eq!(err_dig.step, "b");

        // Committed head verifies cleanly!
        let ok_man = head_manifest(&committed);
        let ok_tok = GitReceiveToken::sign_with_seed(
            &SYNTH_SEED,
            ok_man,
            COMMIT_ID,
            REFNAME,
            ForestTime::from_micros(RECV_US),
        )
        .unwrap();
        let ok_r = WitnessReceipt {
            head: committed,
            manifest: ok_man,
            witness: WitnessKind::GitReceive,
            token: ok_tok.encode().unwrap(),
            at: fixture_git_receipt().at,
        };
        assert!(verify(&ok_r, REMOTE, &ledger_heads, &keys).is_ok());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn client_commit_time_ignored() {
        let keys = fixture_keys();
        let head = fixture_anchor();
        let heads = BundledHeads(std::slice::from_ref(&head));
        let server_recv = ForestTime::from_micros(RECV_US);
        let backdated_client_time = ForestTime::from_micros(RECV_US - 86_400_000_000);
        let tok = GitReceiveToken::sign_with_seed(
            &SYNTH_SEED,
            head_manifest(&head),
            COMMIT_ID,
            REFNAME,
            server_recv,
        )
        .unwrap();
        // Attempting to claim the backdated client time in `receipt.at` refuses 218.
        let forged = WitnessReceipt {
            head: head.clone(),
            manifest: head_manifest(&head),
            witness: WitnessKind::GitReceive,
            token: tok.encode().unwrap(),
            at: TimeBounds::new(
                backdated_client_time,
                backdated_client_time,
                TimeEvidence {
                    source: TimeSource::Witness,
                    receipt: None,
                },
            )
            .unwrap(),
        };
        let err = verify(&forged, REMOTE, &heads, &keys).unwrap_err();
        assert_eq!((err.code.0, err.exit), (218, 8));
        // And under gate_eligible with earliest_available_lo between client time and server time,
        // the backdated receipt refuses 225 (only server receive time counts!).
        let err_gate = gate_eligible(
            &forged,
            &head,
            ForestTime::from_micros(RECV_US - 1_000),
            &shadow_world(),
            REMOTE,
            &keys,
        )
        .unwrap_err();
        assert_eq!((err_gate.code.0, err_gate.exit), (225, 3));
    }

    #[test]
    fn harness_virtual_not_gate_eligible_non_sim() {
        let keys = fixture_keys();
        let head = fixture_anchor();
        let r = fixture_virtual_receipt();
        let later = ForestTime::from_micros(RECV_US + 10_000_000);
        let err = gate_eligible(&r, &head, later, &shadow_world(), REMOTE, &keys).unwrap_err();
        assert_eq!((err.code.0, err.exit), (225, 3));
        assert!(gate_eligible(&r, &head, later, &sim_world(), REMOTE, &keys).is_ok());
    }

    #[test]
    fn rfc3161_not_admitted_m0() {
        let keys = fixture_keys();
        let head = fixture_anchor();
        let heads = BundledHeads(std::slice::from_ref(&head));
        let r = WitnessReceipt {
            head: head.clone(),
            manifest: head_manifest(&head),
            witness: WitnessKind::Rfc3161Tsa,
            token: vec![0x30, 0x03, 0x02, 0x01, 0x00],
            at: fixture_git_receipt().at,
        };
        // Decodes canonically...
        let bytes = encode(&r).unwrap();
        assert_eq!(decode(&bytes).unwrap(), r);
        // ...but verify refuses 225 (not admitted before M2) and gate_eligible refuses 225.
        let err = verify(&r, REMOTE, &heads, &keys).unwrap_err();
        assert_eq!((err.code.0, err.exit), (225, 3));
        let gerr = gate_eligible(
            &r,
            &head,
            ForestTime::from_micros(RECV_US + 10_000),
            &shadow_world(),
            REMOTE,
            &keys,
        )
        .unwrap_err();
        assert_eq!((gerr.code.0, gerr.exit), (225, 3));
    }

    #[test]
    fn inverted_bounds_rejected() {
        let mut r = fixture_git_receipt();
        r.at.lo = ForestTime::from_micros(RECV_US + 10);
        r.at.hi = ForestTime::from_micros(RECV_US);
        // Encode refuses 218.
        assert_eq!(encode(&r).unwrap_err().code.0, 218);

        // Hand-crafted inverted bytes also refuse 218 on decode.
        let mut raw = encode(&fixture_git_receipt()).unwrap();
        // Last 18 bytes of receipt with receipt=None: lo(8) + hi(8) + source(1) + none(1)
        let n = raw.len();
        raw[n - 18..n - 10].copy_from_slice(&(RECV_US + 5).to_le_bytes());
        raw[n - 10..n - 2].copy_from_slice(&RECV_US.to_le_bytes());
        let err = decode(&raw).unwrap_err();
        assert_eq!((err.code.0, err.exit), (218, 8));
        assert_eq!(err.step, "e");
    }

    #[test]
    fn offline_verify_no_ledger_write() {
        let dir = scratch_dir("offline-readonly");
        let world = shadow_world();
        let committed = write_committed_cell(&dir, &world, CELL_EVID, 2);
        let head_path = dir.join("ledger/1/head");
        let before = fs::read(&head_path).unwrap();

        let keys = fixture_keys();
        let man = head_manifest(&committed);
        let tok = GitReceiveToken::sign_with_seed(
            &SYNTH_SEED,
            man,
            COMMIT_ID,
            REFNAME,
            ForestTime::from_micros(RECV_US),
        )
        .unwrap();
        let r = WitnessReceipt {
            head: committed.clone(),
            manifest: man,
            witness: WitnessKind::GitReceive,
            token: tok.encode().unwrap(),
            at: fixture_git_receipt().at,
        };
        let bytes = encode(&r).unwrap();
        let d = verify_offline(&bytes, REMOTE, &[committed], &keys).unwrap();
        assert_eq!(d, digest(&r).unwrap());
        let after = fs::read(&head_path).unwrap();
        assert_eq!(before, after);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn record_kind_witness() {
        let dir = scratch_dir("record-kind-witness");
        let mut cas = CasStore::open(&dir).unwrap();
        let r = fixture_git_receipt();
        let (root, rec) =
            prepare_witness_record(&mut cas, &r, CELL_EVID, 1, 4, Digest32([0x33; 32])).unwrap();
        assert_eq!(rec.kind, RecordKind::Witness);
        assert_eq!(rec.body, root);
        let stored = cas.get(root, 1 << 20).unwrap();
        assert_eq!(stored, encode(&r).unwrap());
        let _ = fs::remove_dir_all(&dir);
    }
}

mod witness_keys {
    use super::*;

    #[test]
    fn load_rows() {
        let keys = fixture_keys();
        assert_eq!(keys.rows().len(), 1);
        let row = &keys.rows()[0];
        assert_eq!(row.remote, REMOTE);
        assert_eq!(sha256(&row.ed25519_pub), row.key_id);
        assert_eq!(keys.lookup(REMOTE, &row.key_id), Some(row));
    }

    #[test]
    fn key_id_mismatch_218() {
        let bad_id = format!(
            "[[key]]\nremote = \"witness-origin\"\ned25519_pub = \"{GOLDEN_PUB_HEX}\"\nkey_id = \"{}\"\n\n[key.added_by]\nkind = \"Human\"\nperson = \"syn-owner\"\nrole = \"owner\"\n",
            "00".repeat(32)
        );
        let err = WitnessKeys::load(&bad_id).unwrap_err();
        assert_eq!((err.code.0, err.exit), (218, 8));

        // Inline table outside §30.6 TOML subset refuses 527.
        let inline = format!(
            "[[key]]\nremote = \"witness-origin\"\ned25519_pub = \"{GOLDEN_PUB_HEX}\"\nkey_id = \"{GOLDEN_KEY_ID_HEX}\"\nadded_by = {{ kind = \"Human\" }}\n"
        );
        let err527 = WitnessKeys::load(&inline).unwrap_err();
        assert_eq!((err527.code.0, err527.exit), (527, 8));
    }

    #[test]
    fn no_tofu() {
        let keys = fixture_keys();
        let before = keys.rows().to_vec();
        let head = fixture_anchor();
        let heads = BundledHeads(std::slice::from_ref(&head));
        let rogue_seed = [0x77u8; 32];
        let tok = GitReceiveToken::sign_with_seed(
            &rogue_seed,
            head_manifest(&head),
            COMMIT_ID,
            REFNAME,
            ForestTime::from_micros(RECV_US),
        )
        .unwrap();
        let mut r = fixture_git_receipt();
        r.token = tok.encode().unwrap();
        assert_eq!(verify(&r, REMOTE, &heads, &keys).unwrap_err().code.0, 218);
        assert_eq!(keys.rows(), before.as_slice());
        assert!(keys.lookup(REMOTE, &tok.key_id).is_none());
    }
}

mod prop {
    use super::*;

    #[test]
    fn any_token_flip_rejected() {
        let keys = fixture_keys();
        let head = fixture_anchor();
        let heads = BundledHeads(std::slice::from_ref(&head));
        let base = fixture_git_receipt();
        assert!(verify(&base, REMOTE, &heads, &keys).is_ok());

        for byte_idx in 0..base.token.len() {
            let mut mutated = base.clone();
            mutated.token[byte_idx] ^= 0x01;
            let err = verify(&mutated, REMOTE, &heads, &keys).unwrap_err();
            assert_eq!(
                err.code.0, 218,
                "flipping token byte {byte_idx} must refuse 218, got {err:?}"
            );
        }
    }

    #[test]
    fn receipt_digest_injective() {
        let mut seen = BTreeSet::new();
        for seq in 1u64..=32 {
            let head = Anchor::new(vec![(CELL_EVID, seq, Digest32([seq as u8; 32]))]).unwrap();
            let man = head_manifest(&head);
            for dt in [0i64, 1, 1000] {
                let t = ForestTime::from_micros(RECV_US + dt);
                let r = WitnessReceipt {
                    head: head.clone(),
                    manifest: man,
                    witness: WitnessKind::HarnessVirtual,
                    token: format!("tok-{seq}-{dt}").into_bytes(),
                    at: TimeBounds::new(
                        t,
                        t,
                        TimeEvidence {
                            source: TimeSource::Witness,
                            receipt: None,
                        },
                    )
                    .unwrap(),
                };
                let d = digest(&r).unwrap();
                assert!(
                    seen.insert(d.0),
                    "distinct receipts must produce distinct WitnessDigests"
                );
            }
        }
    }
}
