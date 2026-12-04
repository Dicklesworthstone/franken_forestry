use super::*;
use fforest_core::ids::{
    Anchor, AnchorPoint, AnchorRef, CELL_EVID, FamilyDigest, HostId, RoleId, SessionId, TenantId,
    TruthCommitment, WorldId,
};
use fforest_core::time::{TimeBounds, TimeEvidence, TimeSource};
use std::fs;
use std::path::Path;

const HUMAN_SEED: [u8; 32] = [0x55; 32];
const GOLDEN_HUMAN_PUB: &str = "c6822637c7d310ec57627be00ba259d253749f4aaf644470cffbe53a35f73242";
const GOLDEN_HUMAN_KEY_ID: &str =
    "b4c1ece898ece24e24e601232f95c6a18971689a0dd669e6d78218537c21c389";
const GOLDEN_HUMAN_MSG_HEX: &str = "464d542d4c45444745522d312f68756d616e616374007b22616374223a22617070726f76652d666978747572652d63617365222c22656666656374697665223a313737323332333230303030303030302c2273636f7065223a2261616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161616161222c227375626a656374223a2262626262626262626262626262626262626262626262626262626262626262626262626262626262626262626262626262626262626262626262626262626262227d";
const GOLDEN_HUMAN_SIG: &str = "c3db98f14ecf4190cc06ac16b3b24201d168b7331d1f0845b6c20c8c9455726f8d11d5a9692b788d2b4bcf01fdb538239624b3899f9f1de030b29089a75eb101";

// 2026-03-01T00:00:00Z in microseconds
const EFFECTIVE_INSIDE: i64 = 1_772_323_200_000_000;

fn unhex(s: &str) -> Vec<u8> {
    assert_eq!(s.len() % 2, 0);
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap())
        .collect()
}

fn fixture_human_keys() -> HumanKeys {
    let toml = format!(
        r#"
[[key]]
person = "syn-alice"
key_id = "{GOLDEN_HUMAN_KEY_ID}"
public_key = "{GOLDEN_HUMAN_PUB}"
worlds = ["Sim"]
not_before = "2026-01-01T00:00:00Z"
not_after = "2027-01-01T00:00:00Z"
"#
    );
    HumanKeys::load(&toml).expect("load fixture human_keys.toml")
}

fn alice() -> Principal {
    Principal::Human {
        person: PersonId::new("syn-alice").unwrap(),
        role: RoleId::new("forester").unwrap(),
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

fn build_signed(
    seed: &[u8; 32],
    author: Option<Principal>,
    actor: Principal,
    effective: ForestTime,
    act: &str,
    kind: RecordKind,
) -> (LedgerRecord, Vec<u8>, HumanActBody) {
    let body = HumanActBody::sign_with_seed(
        seed,
        actor,
        Digest32([0xAA; 32]),
        Digest32([0xBB; 32]),
        effective,
        act,
    )
    .unwrap();
    let bytes = body.encode_p8().unwrap();
    let root = cas::root(&bytes).unwrap();
    let rec = LedgerRecord {
        cell: CELL_EVID,
        epoch: 1,
        seq: 1,
        prev: Digest32([0; 32]),
        body: root,
        cites: Vec::new(),
        kind,
        author,
        recorded: TimeBounds::new(
            effective,
            effective,
            TimeEvidence {
                source: TimeSource::HostClock,
                receipt: None,
            },
        )
        .unwrap(),
    };
    (rec, bytes, body)
}

mod humanact {
    use super::*;

    #[test]
    fn valid_act_mints() {
        let keys = fixture_human_keys();
        let (rec, bytes, body) = build_signed(
            &HUMAN_SEED,
            Some(alice()),
            alice(),
            ForestTime::from_micros(EFFECTIVE_INSIDE),
            "approve-fixture-case",
            RecordKind::HumanAct,
        );
        let verified = verify(&rec, &bytes, &keys, &sim_world()).expect("valid act mints");
        assert_eq!(verified.act(), HumanActId(rec.digest().unwrap()));
        assert_eq!(verified.signer(), &alice());
        assert_eq!(verified.scope(), body.scope);
    }

    #[test]
    fn wrong_kind_247() {
        let keys = fixture_human_keys();
        let (rec, bytes, _) = build_signed(
            &HUMAN_SEED,
            Some(alice()),
            alice(),
            ForestTime::from_micros(EFFECTIVE_INSIDE),
            "approve-fixture-case",
            RecordKind::ClaimCommit,
        );
        let err = verify(&rec, &bytes, &keys, &sim_world()).unwrap_err();
        assert_eq!((err.code.0, err.exit), (247, 7));
    }

    #[test]
    fn author_actor_mismatch_247() {
        let keys = fixture_human_keys();
        let bob = Principal::Human {
            person: PersonId::new("syn-bob").unwrap(),
            role: RoleId::new("forester").unwrap(),
        };
        let (rec, bytes, _) = build_signed(
            &HUMAN_SEED,
            Some(bob),
            alice(),
            ForestTime::from_micros(EFFECTIVE_INSIDE),
            "approve-fixture-case",
            RecordKind::HumanAct,
        );
        let err = verify(&rec, &bytes, &keys, &sim_world()).unwrap_err();
        assert_eq!((err.code.0, err.exit), (247, 7));
    }

    #[test]
    fn non_human_actor_247() {
        let keys = fixture_human_keys();
        let agent = Principal::Agent {
            program: "claude".to_owned(),
            model: "opus".to_owned(),
            version: "1".to_owned(),
            session: SessionId::new("syn-s1").unwrap(),
        };
        let (rec, bytes, _) = build_signed(
            &HUMAN_SEED,
            Some(agent.clone()),
            agent,
            ForestTime::from_micros(EFFECTIVE_INSIDE),
            "approve-fixture-case",
            RecordKind::HumanAct,
        );
        let err = verify(&rec, &bytes, &keys, &sim_world()).unwrap_err();
        assert_eq!((err.code.0, err.exit), (247, 7));
    }

    #[test]
    fn no_key_row_247() {
        let keys = fixture_human_keys();
        let charlie = Principal::Human {
            person: PersonId::new("syn-charlie").unwrap(),
            role: RoleId::new("forester").unwrap(),
        };
        let (rec, bytes, _) = build_signed(
            &HUMAN_SEED,
            Some(charlie.clone()),
            charlie,
            ForestTime::from_micros(EFFECTIVE_INSIDE),
            "approve-fixture-case",
            RecordKind::HumanAct,
        );
        let err = verify(&rec, &bytes, &keys, &sim_world()).unwrap_err();
        assert_eq!((err.code.0, err.exit), (247, 7));

        // Shipped empty registries/human_keys.toml parses and refuses 247 until owner supplies rows.
        let shipped = fs::read_to_string(
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../registries/human_keys.toml"),
        )
        .expect("read shipped registries/human_keys.toml");
        let empty = HumanKeys::load(&shipped).expect("parse shipped human_keys.toml");
        assert!(empty.rows().is_empty());
        let (rec_a, bytes_a, _) = build_signed(
            &HUMAN_SEED,
            Some(alice()),
            alice(),
            ForestTime::from_micros(EFFECTIVE_INSIDE),
            "approve-fixture-case",
            RecordKind::HumanAct,
        );
        let err_empty = verify(&rec_a, &bytes_a, &empty, &sim_world()).unwrap_err();
        assert_eq!((err_empty.code.0, err_empty.exit), (247, 7));
    }

    #[test]
    fn key_id_mismatch_247() {
        let keys = fixture_human_keys();
        let other_seed = [0x99; 32];
        let (rec, bytes, _) = build_signed(
            &other_seed,
            Some(alice()),
            alice(),
            ForestTime::from_micros(EFFECTIVE_INSIDE),
            "approve-fixture-case",
            RecordKind::HumanAct,
        );
        let err = verify(&rec, &bytes, &keys, &sim_world()).unwrap_err();
        assert_eq!((err.code.0, err.exit), (247, 7));
    }

    #[test]
    fn world_not_listed_247() {
        let keys = fixture_human_keys();
        let (rec, bytes, _) = build_signed(
            &HUMAN_SEED,
            Some(alice()),
            alice(),
            ForestTime::from_micros(EFFECTIVE_INSIDE),
            "approve-fixture-case",
            RecordKind::HumanAct,
        );
        let replay = WorldKind::Replay {
            as_of: AnchorRef::new(AnchorPoint::new(
                ForestTime::from_micros(EFFECTIVE_INSIDE),
                Anchor::default(),
                None,
            )),
        };
        let err = verify(&rec, &bytes, &keys, &replay).unwrap_err();
        assert_eq!((err.code.0, err.exit), (247, 7));
    }

    #[test]
    fn window_bounds_247() {
        let keys = fixture_human_keys();
        let not_before = parse_rfc3339_utc("2026-01-01T00:00:00Z").unwrap();
        let not_after = parse_rfc3339_utc("2027-01-01T00:00:00Z").unwrap();

        // Before not_before -> refuses 247
        let (r_before, b_before, _) = build_signed(
            &HUMAN_SEED,
            Some(alice()),
            alice(),
            ForestTime::from_micros(not_before.as_micros() - 1),
            "approve-fixture-case",
            RecordKind::HumanAct,
        );
        assert_eq!(verify(&r_before, &b_before, &keys, &sim_world()).unwrap_err().code.0, 247);

        // Exactly at not_before -> passes (closed lower bound)
        let (r_lo, b_lo, _) = build_signed(
            &HUMAN_SEED,
            Some(alice()),
            alice(),
            not_before,
            "approve-fixture-case",
            RecordKind::HumanAct,
        );
        assert!(verify(&r_lo, &b_lo, &keys, &sim_world()).is_ok());

        // Inside -> passes
        let (r_in, b_in, _) = build_signed(
            &HUMAN_SEED,
            Some(alice()),
            alice(),
            ForestTime::from_micros(EFFECTIVE_INSIDE),
            "approve-fixture-case",
            RecordKind::HumanAct,
        );
        assert!(verify(&r_in, &b_in, &keys, &sim_world()).is_ok());

        // Exactly at not_after -> refuses 247 (half-open upper bound)
        let (r_hi, b_hi, _) = build_signed(
            &HUMAN_SEED,
            Some(alice()),
            alice(),
            not_after,
            "approve-fixture-case",
            RecordKind::HumanAct,
        );
        assert_eq!(verify(&r_hi, &b_hi, &keys, &sim_world()).unwrap_err().code.0, 247);
    }

    #[test]
    fn bad_signature_247() {
        let keys = fixture_human_keys();
        let (mut rec, _, mut body) = build_signed(
            &HUMAN_SEED,
            Some(alice()),
            alice(),
            ForestTime::from_micros(EFFECTIVE_INSIDE),
            "approve-fixture-case",
            RecordKind::HumanAct,
        );
        // Flip one signature byte
        body.signature[0] ^= 0x01;
        let bad_bytes = body.encode_p8().unwrap();
        rec.body = cas::root(&bad_bytes).unwrap();
        let err1 = verify(&rec, &bad_bytes, &keys, &sim_world()).unwrap_err();
        assert_eq!((err1.code.0, err1.exit), (247, 7));

        // Signature over a different `act` string
        let (mut rec2, _, mut body2) = build_signed(
            &HUMAN_SEED,
            Some(alice()),
            alice(),
            ForestTime::from_micros(EFFECTIVE_INSIDE),
            "approve-fixture-case",
            RecordKind::HumanAct,
        );
        body2.act = "approve-other-case".to_owned();
        let bad_act_bytes = body2.encode_p8().unwrap();
        rec2.body = cas::root(&bad_act_bytes).unwrap();
        let err2 = verify(&rec2, &bad_act_bytes, &keys, &sim_world()).unwrap_err();
        assert_eq!((err2.code.0, err2.exit), (247, 7));
    }

    #[test]
    fn signing_bytes_golden() {
        let (pk, kid) = synthetic_keypair(&HUMAN_SEED);
        assert_eq!(pk, unhex(GOLDEN_HUMAN_PUB).as_slice());
        assert_eq!(kid.to_string(), GOLDEN_HUMAN_KEY_ID);

        let (_, _, body) = build_signed(
            &HUMAN_SEED,
            Some(alice()),
            alice(),
            ForestTime::from_micros(EFFECTIVE_INSIDE),
            "approve-fixture-case",
            RecordKind::HumanAct,
        );
        let msg = body.signing_bytes().unwrap();
        assert_eq!(msg, unhex(GOLDEN_HUMAN_MSG_HEX));
        assert_eq!(body.signature.as_slice(), unhex(GOLDEN_HUMAN_SIG).as_slice());
    }

    #[test]
    fn real_world_325() {
        // Real world refuses 325 (exit 7) BEFORE any key lookup (even with empty keys!).
        let empty_keys = HumanKeys::default();
        let (rec, bytes, _) = build_signed(
            &HUMAN_SEED,
            Some(alice()),
            alice(),
            ForestTime::from_micros(EFFECTIVE_INSIDE),
            "approve-fixture-case",
            RecordKind::HumanAct,
        );
        let real = WorldKind::Real {
            tenant: TenantId::new("syn-a").unwrap(),
        };
        let err = verify(&rec, &bytes, &empty_keys, &real).unwrap_err();
        assert_eq!((err.code.0, err.exit), (325, 7));
    }

    #[test]
    fn only_mint_site() {
        // Confirm `VerifiedHumanAct::verified` appears in production fforest-ledger code ONLY in
        // `crates/fforest-ledger/src/humanact.rs` (also statically enforced by `xtask check-caps`).
        let src_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let mut stack = vec![src_dir];
        let mut hits = Vec::new();
        while let Some(dir) = stack.pop() {
            for entry in fs::read_dir(&dir).unwrap().flatten() {
                let p = entry.path();
                if p.is_dir() {
                    stack.push(p);
                } else if p.extension().and_then(|s| s.to_str()) == Some("rs") {
                    let name = p.file_name().and_then(|s| s.to_str()).unwrap_or("");
                    if name == "tests.rs" {
                        continue;
                    }
                    let txt = fs::read_to_string(&p).unwrap();
                    if txt.contains("VerifiedHumanAct::verified") {
                        hits.push(p.strip_prefix(env!("CARGO_MANIFEST_DIR")).unwrap().to_path_buf());
                    }
                }
            }
        }
        assert_eq!(hits, vec![Path::new("src/humanact.rs")]);
    }
}
