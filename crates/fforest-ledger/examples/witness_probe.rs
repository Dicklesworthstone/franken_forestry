//! BD-068 `witness_probe`: exercises FMT-WITNESS-1 receipts, GitReceive Ed25519 verification,
//! golden round-trip, tamper rejections (`218`), and `gate_eligible` (`225` Shadow vs Sim)
//! against a scratch ledger and local bare Git stand-in remote (no network).

use fforest_core::canonical::{self, Value};
use fforest_core::ids::{
    Anchor, CELL_EVID, Digest32, FamilyDigest, HostId, TenantId, TruthCommitment, WorldId,
    WorldKind,
};
use fforest_core::sha256::sha256;
use fforest_core::time::{ForestTime, TimeBounds, TimeEvidence, TimeSource};
use fforest_ledger::witness::{
    BundledHeads, GitReceiveToken, WitnessKeys, WitnessKind, WitnessReceipt, decode, encode,
    establish_anchor, gate_eligible, head_manifest, verify,
};
use std::fs;
use std::path::Path;

const SYNTH_SEED: [u8; 32] = [0x42; 32];
const REMOTE: &str = "witness-origin";
const RECV_US: i64 = 1_780_000_000_000_000;

const GOLDEN_RECEIPT_GIT_HEX: &str = "010001000000010003000000000000003333333333333333333333333333333333333333333333333333333333333333e37158d0618cc6b1b02f344cb1654e0e13228e8d422831aa05832d9467033df000d10000000100e37158d0618cc6b1b02f344cb1654e0e13228e8d422831aa05832d9467033df0280000003063303230373930303030303030303030303030303030303030303030303030303030303030303017000000726566732f68656164732f7769746e6573732d657669640040b38be65206003097e2dee2cb4a34b53840cdb705aed71067c36f68db0e0f559c3f3fa043315f1696230f41b74a72965fc3d00b08f07349c3398947dc0a0d1c9b3f566724e2e30e0a483e25b3078ba960c057ba698d35f49a3136dd668ae3c32d597088419d0c0040b38be65206000040b38be65206000100";
const GOLDEN_RECEIPT_VIRT_HEX: &str = "010001000000010003000000000000003333333333333333333333333333333333333333333333333333333333333333e37158d0618cc6b1b02f344cb1654e0e13228e8d422831aa05832d9467033df002130000006c61622d7669727475616c2d7469636b2d34320040b38be65206004082c28be65206000100";

fn hex(bytes: &[u8]) -> String {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        out.push(DIGITS[(b >> 4) as usize] as char);
        out.push(DIGITS[(b & 0x0f) as usize] as char);
    }
    out
}

fn unhex(s: &str) -> Vec<u8> {
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap())
        .collect()
}

fn emit(step: &str, input: &[u8], expected: &str, observed: &str, pass: bool, exit_code: u8) {
    let obj = Value::object([
        ("bead", Value::str("BD-068")),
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

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() != 4 {
        eprintln!("usage: witness_probe <witness_keys.toml> <commit_id> <refname>");
        std::process::exit(2);
    }
    let keys_text = fs::read_to_string(Path::new(&args[1])).expect("read witness_keys.toml");
    let keys = WitnessKeys::load(&keys_text).expect("load witness keys");
    let commit_id = &args[2];
    let refname = &args[3];

    let head = Anchor::new(vec![(CELL_EVID, 3, Digest32([0x33; 32]))]).unwrap();
    let manifest = head_manifest(&head);
    let recv = ForestTime::from_micros(RECV_US);
    let token = GitReceiveToken::sign_with_seed(&SYNTH_SEED, manifest, commit_id, refname, recv)
        .expect("sign receive receipt");
    let receipt = WitnessReceipt {
        head: head.clone(),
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
    };
    let heads = BundledHeads(std::slice::from_ref(&head));
    let mut all_ok = true;

    // Step 1: Build and verify receipt -> established, exit 0.
    let ap = establish_anchor(recv, &receipt, REMOTE, &heads, &keys);
    let ok1 = ap.as_ref().is_ok_and(|p| p.witness().is_some());
    all_ok &= ok1;
    let r_bytes = encode(&receipt).unwrap();
    emit(
        "1_verify_and_establish_anchor",
        &r_bytes,
        "established exit=0",
        &match &ap {
            Ok(p) => format!("established witness={:?} exit=0", p.witness().map(|d| d.to_string())),
            Err(e) => format!("err={e}"),
        },
        ok1,
        if ok1 { 0 } else { 8 },
    );

    // Step 2: Flip a token byte -> not established, nonzero exit.
    let mut bad_tok = receipt.clone();
    bad_tok.token[10] ^= 0x01;
    let err2 = establish_anchor(recv, &bad_tok, REMOTE, &heads, &keys).unwrap_err();
    let ok2 = err2.code.0 == 218 && err2.exit == 8;
    all_ok &= ok2;
    emit(
        "2_flipped_token_byte_rejected",
        &bad_tok.token,
        "not-established FFOREST-REF-218 exit=8",
        &format!("{} exit={}", err2.code, err2.exit),
        ok2,
        err2.exit,
    );

    // Step 3: Swap in another manifest -> not established, nonzero exit.
    let mut bad_man = receipt.clone();
    bad_man.manifest = Digest32([0xEE; 32]);
    let err3 = establish_anchor(recv, &bad_man, REMOTE, &heads, &keys).unwrap_err();
    let ok3 = err3.code.0 == 218 && err3.exit == 8;
    all_ok &= ok3;
    emit(
        "3_swapped_manifest_rejected",
        &bad_man.manifest.0,
        "not-established FFOREST-REF-218 exit=8",
        &format!("{} exit={}", err3.code, err3.exit),
        ok3,
        err3.exit,
    );

    // Step 4: Decode and re-encode both golden receipts -> identical bytes.
    let g_git = unhex(GOLDEN_RECEIPT_GIT_HEX);
    let g_virt = unhex(GOLDEN_RECEIPT_VIRT_HEX);
    let rt_git = encode(&decode(&g_git).unwrap()).unwrap();
    let rt_virt = encode(&decode(&g_virt).unwrap()).unwrap();
    let ok4 = rt_git == g_git && rt_virt == g_virt;
    all_ok &= ok4;
    emit(
        "4_golden_receipts_roundtrip",
        &g_git,
        "git+virtual identical bytes exit=0",
        &format!("git_eq={} virt_eq={}", rt_git == g_git, rt_virt == g_virt),
        ok4,
        if ok4 { 0 } else { 8 },
    );

    // Step 5: Tamper the token signature -> 218, exit 8.
    let mut bad_sig = receipt.clone();
    let last = bad_sig.token.len() - 1;
    bad_sig.token[last] ^= 0x80;
    let err5 = verify(&bad_sig, REMOTE, &heads, &keys).unwrap_err();
    let ok5 = err5.code.0 == 218 && err5.exit == 8;
    all_ok &= ok5;
    emit(
        "5_tampered_signature_218",
        &bad_sig.token,
        "FFOREST-REF-218 exit=8",
        &format!("{} exit={}", err5.code, err5.exit),
        ok5,
        err5.exit,
    );

    // Step 6: gate_eligible on Shadow when at.hi == earliest_available_lo -> 225, exit 3; Sim passes.
    let shadow = WorldKind::Shadow {
        tenant: TenantId::new("syn-shadow").unwrap(),
    };
    let sim = WorldKind::Sim {
        world: WorldId(Digest32([0x11; 32])),
        truth: TruthCommitment::new(
            FamilyDigest(Digest32([0x22; 32])),
            Digest32([0x33; 32]),
            Vec::new(),
            HostId::new("syn-sealer").unwrap(),
        )
        .unwrap(),
    };
    let err6 = gate_eligible(&receipt, &head, recv, &shadow, REMOTE, &keys).unwrap_err();
    let sim6 = gate_eligible(&receipt, &head, recv, &sim, REMOTE, &keys);
    let ok6 = err6.code.0 == 225 && err6.exit == 3 && sim6.is_ok();
    all_ok &= ok6;
    emit(
        "6_gate_eligible_shadow_225_sim_ok",
        &r_bytes,
        "shadow=225/3 sim=ok",
        &format!("shadow={}/{} sim_ok={}", err6.code, err6.exit, sim6.is_ok()),
        ok6,
        err6.exit,
    );

    if !all_ok {
        std::process::exit(8);
    }
}
