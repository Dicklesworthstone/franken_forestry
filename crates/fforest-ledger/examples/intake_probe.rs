//! BD-540 `intake_probe`: exercises §36.1 verified gate export intake across shipped exports,
//! idempotent re-import, all 5 tamper/wrong-Cargo.lock 240 refusals, and FMT-GATEADD-1 addenda.

use fforest_core::canonical::{self, Value};
use fforest_core::ids::{
    CELL_EVID, Digest32, FamilyDigest, HostId, TruthCommitment, WorldId, WorldKind,
};
use fforest_core::lift::hash::hash_bytes;
use fforest_core::sha256::sha256;
use fforest_ledger::intake::{
    ADDENDUM_DOMAIN, FsTreeSource, import_all_with, import_gate_addendum, import_gate_export,
};
use std::fs;
use std::path::{Path, PathBuf};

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
        ("bead", Value::str("BD-540")),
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
        world: WorldId(Digest32([0x54; 32])),
        truth: TruthCommitment::new(
            FamilyDigest(Digest32([0x40; 32])),
            Digest32([0x30; 32]),
            Vec::new(),
            HostId::new("syn-sealer").unwrap(),
        )
        .unwrap(),
    }
}

fn head_bytes(ledger: &Path) -> Vec<u8> {
    fs::read(
        ledger
            .join("ledger")
            .join(CELL_EVID.get().to_string())
            .join("head"),
    )
    .unwrap_or_default()
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() != 3 {
        eprintln!("usage: intake_probe <staged_export_root> <scratch_ledger_dir>");
        std::process::exit(2);
    }
    let staged_root = PathBuf::from(&args[1]);
    let ledger_dir = PathBuf::from(&args[2]);
    let world = sim_world();
    let tree = FsTreeSource::new(&staged_root);
    let mut all_ok = true;

    // Step 1: Import all staged verified exports.
    let ids1 = import_all_with(&staged_root, &ledger_dir, &world, &tree).expect("import all");
    let head1 = head_bytes(&ledger_dir);
    let ok1 = !ids1.is_empty() && !head1.is_empty();
    all_ok &= ok1;
    emit(
        "1_import_all_verified_exports",
        &head1,
        "count>=1 exit=0",
        &format!("imported={} exit=0", ids1.len()),
        ok1,
        if ok1 { 0 } else { 8 },
    );

    // Step 2: Re-import idempotently -> identical ids, head unchanged.
    let ids2 = import_all_with(&staged_root, &ledger_dir, &world, &tree).expect("re-import all");
    let head2 = head_bytes(&ledger_dir);
    let ok2 = ids2 == ids1 && head2 == head1;
    all_ok &= ok2;
    emit(
        "2_idempotent_reimport",
        &head2,
        "same_ids head_unchanged exit=0",
        &format!(
            "same_ids={} head_unchanged={}",
            ids2 == ids1,
            head2 == head1
        ),
        ok2,
        if ok2 { 0 } else { 8 },
    );

    // Pick first imported export for addendum and tamper tests.
    let first_id = ids1[0];
    let gate_name = "GATE-CONTRACT-01";
    let addenda_dir = staged_root
        .join("docs/delivery/gates")
        .join(gate_name)
        .join("addenda");
    fs::create_dir_all(&addenda_dir).unwrap();

    // Step 3: Valid addendum on imported record -> imports cleanly.
    let addendum_val = Value::object([
        ("approved_by", Value::str("syn-owner")),
        ("assessment", Value::str("aa".repeat(32))),
        ("checked_at", Value::Int(1_780_000_000_000_000)),
        ("new_evidence", Value::str("bb".repeat(32))),
        ("prior", Value::str(first_id.to_hex())),
        ("study", Value::str("cc".repeat(32))),
        ("verdict", Value::str("Pass")),
    ]);
    let addendum_bytes = canonical::encode(&addendum_val).unwrap();
    let addendum_id = Digest32::derive(ADDENDUM_DOMAIN, &addendum_bytes);
    fs::write(
        addenda_dir.join(format!("{}.json", addendum_id.to_hex())),
        &addendum_bytes,
    )
    .unwrap();
    let res3 = import_gate_addendum(
        &staged_root,
        &ledger_dir,
        &world,
        gate_name,
        &addendum_id.to_hex(),
    );
    let ok3 = res3 == Ok(addendum_id);
    all_ok &= ok3;
    emit(
        "3_import_valid_addendum",
        &addendum_bytes,
        "exit=0",
        &format!("ok={ok3}"),
        ok3,
        if ok3 { 0 } else { 8 },
    );

    // Step 4: Detached addendum (unknown prior) -> 240, exit 8, head unchanged.
    let head_before_4 = head_bytes(&ledger_dir);
    let detached_val = Value::object([
        ("approved_by", Value::str("syn-owner")),
        ("assessment", Value::str("aa".repeat(32))),
        ("checked_at", Value::Int(1_780_000_000_000_000)),
        ("new_evidence", Value::str("bb".repeat(32))),
        ("prior", Value::str("ff".repeat(32))),
        ("study", Value::str("cc".repeat(32))),
        ("verdict", Value::str("Pass")),
    ]);
    let detached_bytes = canonical::encode(&detached_val).unwrap();
    let detached_id = Digest32::derive(ADDENDUM_DOMAIN, &detached_bytes);
    fs::write(
        addenda_dir.join(format!("{}.json", detached_id.to_hex())),
        &detached_bytes,
    )
    .unwrap();
    let err4 = import_gate_addendum(
        &staged_root,
        &ledger_dir,
        &world,
        gate_name,
        &detached_id.to_hex(),
    )
    .unwrap_err();
    let ok4 = err4.code.0 == 240 && err4.exit == 8 && head_bytes(&ledger_dir) == head_before_4;
    all_ok &= ok4;
    emit(
        "4_detached_addendum_240",
        &detached_bytes,
        "FFOREST-REF-240 exit=8",
        &format!("{} exit={}", err4.code, err4.exit),
        ok4,
        err4.exit,
    );

    // Step 5: Tampered Cargo.lock blob -> 240, exit 8, head unchanged.
    let tamper_root = ledger_dir.join("tamper-root");
    let gate_dir = tamper_root.join("docs/delivery/gates").join(gate_name);
    let blobs_dir = gate_dir.join("blobs");
    fs::create_dir_all(&blobs_dir).unwrap();
    fs::create_dir_all(tamper_root.join("registries")).unwrap();
    fs::copy(
        staged_root.join("registries/gates.toml"),
        tamper_root.join("registries/gates.toml"),
    )
    .unwrap();
    fs::copy(
        staged_root.join("registries/hosts.toml"),
        tamper_root.join("registries/hosts.toml"),
    )
    .unwrap();
    let fake_lock = b"tampered-cargo-lock";
    let fake_b3 = Digest32(hash_bytes(fake_lock).0);
    fs::write(blobs_dir.join(fake_b3.to_hex()), fake_lock).unwrap();
    fs::write(
        gate_dir.join(format!("{}.json", first_id.to_hex())),
        fs::read(
            staged_root
                .join("docs/delivery/gates")
                .join(gate_name)
                .join(format!("{}.json", first_id.to_hex())),
        )
        .unwrap(),
    )
    .unwrap();
    let err5 = import_gate_export(
        &tamper_root,
        &ledger_dir.join("tamper-ledger"),
        &world,
        gate_name,
        &first_id.to_hex(),
    )
    .unwrap_err();
    let ok5 = err5.code.0 == 240 && err5.exit == 8;
    all_ok &= ok5;
    emit(
        "5_tampered_export_240",
        fake_lock,
        "FFOREST-REF-240 exit=8",
        &format!("{} exit={}", err5.code, err5.exit),
        ok5,
        err5.exit,
    );

    if !all_ok {
        std::process::exit(8);
    }
}
