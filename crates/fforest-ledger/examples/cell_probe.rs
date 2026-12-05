//! BD-063 `cell_probe`: exercises G-LEDGER (valid cite, 217 dangling, 218 tampered CAS,
//! 214 stale basis naming superseded dep) and `fforest_ledger::humanact::verify` (valid Sim act
//! mints `VerifiedHumanAct`, tampered signature refuses `247` exit 7).

use fforest_core::canonical::{self, Value};
use fforest_core::cas;
use fforest_core::ids::{
    Anchor, CELL_EVID, Digest32, FamilyDigest, HostId, PersonId, Principal, RoleId,
    TruthCommitment, WorldId, WorldKind,
};
use fforest_core::sha256::sha256;
use fforest_core::time::{ForestTime, TimeBounds, TimeEvidence, TimeSource};
use fforest_ledger::cas::CasStore;
use fforest_ledger::humanact::{HumanActBody, HumanKeys, verify as verify_act};
use fforest_ledger::ledger::guard::check_commit_on_disk;
use fforest_ledger::ledger::store::StoreOptions;
use fforest_ledger::ledger::{
    CommittedHead, LedgerRecord, RecordKind, encode_frame, encode_head, encode_segment_header,
    record_digest,
};
use std::fs;
use std::path::{Path, PathBuf};

const HUMAN_SEED: [u8; 32] = [0x55; 32];
const GOLDEN_HUMAN_PUB: &str = "c6822637c7d310ec57627be00ba259d253749f4aaf644470cffbe53a35f73242";
const GOLDEN_HUMAN_KEY_ID: &str =
    "b4c1ece898ece24e24e601232f95c6a18971689a0dd669e6d78218537c21c389";
const EFFECTIVE_INSIDE: i64 = 1_772_323_200_000_000;

fn hex(bytes: &[u8]) -> String {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        out.push(DIGITS[(b >> 4) as usize] as char);
        out.push(DIGITS[(b & 0x0f) as usize] as char);
    }
    out
}

fn emit(step: &str, input: &[u8], expected: &str, observed: &str, pass: bool, exit_code: u8) {
    let obj = Value::object([
        ("bead", Value::str("BD-063")),
        ("exit_code", Value::Int(i128::from(exit_code))),
        ("expected", Value::str(expected)),
        ("input_sha256", Value::str(hex(&sha256(input).0))),
        ("observed", Value::str(observed)),
        ("step", Value::str(step)),
        ("ts", Value::str("0000-00-00T00:00:00Z")),
        ("verdict", Value::str(if pass { "pass" } else { "fail" })),
    ]);
    let line = String::from_utf8(canonical::encode(&obj).unwrap()).unwrap();
    println!("{line}");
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

fn flush(dir: &Path, world: &WorldKind, records: &[LedgerRecord]) {
    let cell_dir = dir.join("ledger").join(CELL_EVID.get().to_string());
    let seg_dir = cell_dir.join("segments");
    fs::create_dir_all(&seg_dir).unwrap();
    let mut seg = encode_segment_header(world).unwrap();
    let mut prev = Digest32([0; 32]);
    for r in records {
        seg.extend_from_slice(&encode_frame(r).unwrap());
        prev = record_digest(r).unwrap();
    }
    fs::write(seg_dir.join("00000000000000000001.seg"), seg).unwrap();
    let head = CommittedHead::new(CELL_EVID, 1, records.len() as u64, prev).unwrap();
    fs::write(cell_dir.join("head"), encode_head(&head)).unwrap();
}

fn mk(seq: u64, prev: Digest32, body: Digest32, cites: Vec<Digest32>, kind: RecordKind, author: Option<Principal>) -> LedgerRecord {
    LedgerRecord {
        cell: CELL_EVID,
        epoch: 1,
        seq,
        prev,
        body,
        cites,
        kind,
        author,
        recorded: TimeBounds::new(
            ForestTime::from_micros(EFFECTIVE_INSIDE),
            ForestTime::from_micros(EFFECTIVE_INSIDE),
            TimeEvidence {
                source: TimeSource::HostClock,
                receipt: None,
            },
        )
        .unwrap(),
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() != 2 {
        eprintln!("usage: cell_probe <scratch_dir>");
        std::process::exit(2);
    }
    let root = PathBuf::from(&args[1]);
    let world = sim_world();
    let mut all_ok = true;

    // Step 1: Commit A and commit B with cites = [A] -> exit 0.
    let d1_dir = root.join("case1");
    let mut cas1 = CasStore::open(&d1_dir).unwrap();
    let ba = cas1.put_bytes(b"record-A").unwrap().root;
    let rec_a = mk(1, Digest32([0; 32]), ba, vec![], RecordKind::Resolution, None);
    let dig_a = record_digest(&rec_a).unwrap();
    flush(&d1_dir, &world, std::slice::from_ref(&rec_a));
    let anc_a = Anchor::new(vec![(CELL_EVID, 1, dig_a)]).unwrap();
    let bb = cas1.put_bytes(b"record-B").unwrap().root;
    let rec_b = mk(2, dig_a, bb, vec![dig_a], RecordKind::Resolution, None);
    let ok1 = check_commit_on_disk(&d1_dir, &world, &anc_a, std::slice::from_ref(&rec_b), &StoreOptions::default()).is_ok();
    let dig_b = record_digest(&rec_b).unwrap();
    flush(&d1_dir, &world, &[rec_a.clone(), rec_b.clone()]);
    let anc_b = Anchor::new(vec![(CELL_EVID, 2, dig_b)]).unwrap();
    all_ok &= ok1;
    emit("1_commit_a_and_b_citing_a", &dig_a.0, "exit=0", &format!("ok={ok1}"), ok1, if ok1 { 0 } else { 8 });

    // Step 2: Commit C with cites = [random digest] -> 217, exit 6.
    let rand_dig = Digest32([0xCA; 32]);
    let bc = cas1.put_bytes(b"record-C").unwrap().root;
    let rec_c = mk(3, dig_b, bc, vec![rand_dig], RecordKind::Resolution, None);
    let err2 = check_commit_on_disk(&d1_dir, &world, &anc_b, &[rec_c], &StoreOptions::default()).unwrap_err();
    let ok2 = err2.code.0 == 217 && err2.exit == 6;
    all_ok &= ok2;
    emit(
        "2_dangling_cite_217",
        &rand_dig.0,
        "FFOREST-REF-217 exit=6",
        &format!("{} exit={}", err2.code, err2.exit),
        ok2,
        err2.exit,
    );

    // Step 3: Tamper A's CAS body and commit D citing A -> 218, exit 8.
    let d3_dir = root.join("case3");
    let mut cas3 = CasStore::open(&d3_dir).unwrap();
    let ba3 = cas3.put_bytes(b"record-A").unwrap().root;
    flush(&d3_dir, &world, std::slice::from_ref(&rec_a));
    let obj_path = cas3.object_path(ba3);
    let mut raw = fs::read(&obj_path).unwrap();
    let last = raw.len() - 1;
    raw[last] ^= 0xFF;
    fs::write(&obj_path, &raw).unwrap();
    let bd = cas3.put_bytes(b"record-D").unwrap().root;
    let rec_d = mk(2, dig_a, bd, vec![dig_a], RecordKind::Resolution, None);
    let err3 = check_commit_on_disk(&d3_dir, &world, &anc_a, &[rec_d], &StoreOptions::default()).unwrap_err();
    let ok3 = err3.code.0 == 218 && err3.exit == 8;
    all_ok &= ok3;
    emit(
        "3_tampered_cas_218",
        &raw,
        "FFOREST-REF-218 exit=8",
        &format!("{} exit={}", err3.code, err3.exit),
        ok3,
        err3.exit,
    );

    // Step 4: Supersede A with A' and commit E citing A -> 214, exit 6, naming A.
    let ba_prime = cas1.put_bytes(b"record-A-prime").unwrap().root;
    let rec_sup = mk(3, dig_b, ba_prime, vec![dig_a], RecordKind::Supersede, None);
    let dig_sup = record_digest(&rec_sup).unwrap();
    flush(&d1_dir, &world, &[rec_a, rec_b, rec_sup]);
    let anc_sup = Anchor::new(vec![(CELL_EVID, 3, dig_sup)]).unwrap();
    let be = cas1.put_bytes(b"record-E").unwrap().root;
    let rec_e = mk(4, dig_sup, be, vec![dig_a], RecordKind::Resolution, None);
    let err4 = check_commit_on_disk(&d1_dir, &world, &anc_sup, &[rec_e], &StoreOptions::default()).unwrap_err();
    let ok4 = err4.code.0 == 214 && err4.exit == 6 && err4.message.contains(&dig_a.to_hex());
    all_ok &= ok4;
    emit(
        "4_superseded_stale_214",
        &dig_a.0,
        "FFOREST-REF-214 exit=6 names=A",
        &format!("{} exit={} names_a={}", err4.code, err4.exit, err4.message.contains(&dig_a.to_hex())),
        ok4,
        err4.exit,
    );

    // Step 5: Signed HumanAct in Sim verifies and mints VerifiedHumanAct -> exit 0.
    let keys_toml = format!(
        "[[key]]\nperson = \"syn-alice\"\nkey_id = \"{GOLDEN_HUMAN_KEY_ID}\"\npublic_key = \"{GOLDEN_HUMAN_PUB}\"\nworlds = [\"Sim\"]\nnot_before = \"2026-01-01T00:00:00Z\"\nnot_after = \"2027-01-01T00:00:00Z\"\n"
    );
    let keys = HumanKeys::load(&keys_toml).unwrap();
    let alice = Principal::Human {
        person: PersonId::new("syn-alice").unwrap(),
        role: RoleId::new("forester").unwrap(),
    };
    let mut act_body = HumanActBody::sign_with_seed(
        &HUMAN_SEED,
        alice.clone(),
        Digest32([0xAA; 32]),
        Digest32([0xBB; 32]),
        ForestTime::from_micros(EFFECTIVE_INSIDE),
        "approve-fixture-case",
    )
    .unwrap();
    let act_bytes = act_body.encode_p8().unwrap();
    let act_rec = mk(
        1,
        Digest32([0; 32]),
        cas::root(&act_bytes).unwrap(),
        vec![],
        RecordKind::HumanAct,
        Some(alice.clone()),
    );
    let ver5 = verify_act(&act_rec, &act_bytes, &keys, &world);
    let ok5 = ver5.is_ok();
    all_ok &= ok5;
    emit(
        "5_verify_act_sim_ok",
        &act_bytes,
        "verified exit=0",
        &format!("verified={ok5} exit={}", if ok5 { 0 } else { 7 }),
        ok5,
        if ok5 { 0 } else { 7 },
    );

    // Step 6: Flip one signature byte -> 247, exit 7.
    act_body.signature[0] ^= 0x01;
    let bad_bytes = act_body.encode_p8().unwrap();
    let bad_rec = mk(
        1,
        Digest32([0; 32]),
        cas::root(&bad_bytes).unwrap(),
        vec![],
        RecordKind::HumanAct,
        Some(alice),
    );
    let err6 = verify_act(&bad_rec, &bad_bytes, &keys, &world).unwrap_err();
    let ok6 = err6.code.0 == 247 && err6.exit == 7;
    all_ok &= ok6;
    emit(
        "6_verify_act_bad_sig_247",
        &bad_bytes,
        "FFOREST-REF-247 exit=7",
        &format!("{} exit={}", err6.code, err6.exit),
        ok6,
        err6.exit,
    );

    if !all_ok {
        std::process::exit(8);
    }
}
