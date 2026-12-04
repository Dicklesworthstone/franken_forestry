//! BD-066 `cert_probe`: exercises FMT-CERT-1 certificates, determinism classes,
//! CAS stored-output digest verification, and `registries/kernels.toml` parsing
//! (steps 1-6 of `e2e/cert.sh`; step 7 invokes `xtask check-det` directly).

use fforest_core::canonical::{self, Value};
use fforest_core::ids::{Digest32, KernelRef, Sha256};
use fforest_core::kernelctl::DeterminismClass;
use fforest_core::sha256::sha256;
use fforest_ledger::cas::CasStore;
use fforest_ledger::replay::{
    Certificate, CertificateDraft, KernelRegistry, TraceEntry, build_digest, require,
    seed_plan_id, semantics_digest, trace_root, verify_stored_output,
};
use std::fs;
use std::path::{Path, PathBuf};

const COMMIT_ID: &str = "0c02079000000000000000000000000000000000";
const ARITH_PROFILE: &str = "ieee754-det-v1";
const TOOLCHAIN: &str = "nightly-2026-08-31";
const TRIPLE: &str = "x86_64-unknown-linux-gnu";
const GOLDEN_BITWISE_REF: &str =
    "815d55c21baab5383847365b1b04d9283538633c029db307aaf7bf10eb7ba6e2";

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
        ("bead", Value::str("BD-066")),
        ("exit_code", Value::Int(i128::from(exit_code))),
        ("expected", Value::str(expected)),
        ("input_sha256", Value::str(hex(&sha256(input).0))),
        ("observed", Value::str(observed)),
        ("step", Value::str(step)),
        ("ts", Value::str("0000-00-00T00:00:00Z")),
        ("verdict", Value::str(if pass { "pass" } else { "fail" })),
    ]);
    let line = String::from_utf8(canonical::encode(&obj).expect("encode step json")).unwrap();
    println!("{line}");
}

fn fixture_draft(class: DeterminismClass, kernel: &str, output: Digest32) -> CertificateDraft {
    let entries = vec![
        TraceEntry {
            step: 0,
            kernel: KernelRef::new("toy-bitwise-kernel").unwrap(),
            class: DeterminismClass::BitwisePortable,
            output: Digest32([0x10; 32]),
        },
        TraceEntry {
            step: 1,
            kernel: KernelRef::new("toy-bitwise-kernel").unwrap(),
            class: DeterminismClass::BitwisePortable,
            output: Digest32([0x20; 32]),
        },
    ];
    CertificateDraft {
        inputs: vec![Digest32([0x01; 32]), Digest32([0x02; 32])],
        semantics: semantics_digest(COMMIT_ID, ARITH_PROFILE).unwrap(),
        build: build_digest(TOOLCHAIN, TRIPLE, Sha256([0xAA; 32])).unwrap(),
        seed_plan: seed_plan_id(Digest32([0xBB; 32]), &[7, 2, 0, 1]),
        class,
        kernels: vec![KernelRef::new(kernel).unwrap()],
        output,
        trace: trace_root(&entries).unwrap(),
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() != 3 {
        eprintln!("usage: cert_probe <kernels_toml_path> <scratch_dir>");
        std::process::exit(2);
    }
    let kernels_path = Path::new(&args[1]);
    let scratch_dir = PathBuf::from(&args[2]);
    let kernels_bytes = fs::read(kernels_path).expect("read registries/kernels.toml");
    let reg = KernelRegistry::parse("registries/kernels.toml", &kernels_bytes)
        .expect("parse registries/kernels.toml");

    let mut all_ok = true;

    // Step 1: Build and show toy BitwisePortable certificate + golden digest.
    let toy = Certificate::new(
        fixture_draft(
            DeterminismClass::BitwisePortable,
            "toy-bitwise-kernel",
            Digest32([0xCC; 32]),
        ),
        &[],
        &reg,
    )
    .expect("construct toy BitwisePortable certificate");
    let toy_bytes = toy.encode().expect("encode toy cert");
    let toy_ref = toy.cert_ref().expect("hash toy cert").0.to_string();
    let ok1 = toy.class() == DeterminismClass::BitwisePortable && toy_ref == GOLDEN_BITWISE_REF;
    all_ok &= ok1;
    emit(
        "1_build_toy_certificate",
        &toy_bytes,
        &format!("class=BitwisePortable cert_ref={GOLDEN_BITWISE_REF}"),
        &format!("class={:?} cert_ref={toy_ref}", toy.class()),
        ok1,
        if ok1 { 0 } else { 8 },
    );

    // Step 2: Require Exact on a BitwisePortable certificate -> 220, exit 3.
    let err2 = require(&toy, DeterminismClass::Exact).unwrap_err();
    let ok2 = err2.code.0 == 220 && err2.exit == 3;
    all_ok &= ok2;
    emit(
        "2_require_exact_220",
        b"require(BitwisePortable,Exact)",
        "FFOREST-REF-220 exit=3",
        &format!("{} exit={}", err2.code, err2.exit),
        ok2,
        err2.exit,
    );

    // Step 3: Cite an unlisted kernel -> 220, exit 3.
    let err3 = Certificate::new(
        fixture_draft(
            DeterminismClass::BitwisePortable,
            "unlisted-toy-kernel",
            Digest32([0xCC; 32]),
        ),
        &[],
        &reg,
    )
    .unwrap_err();
    let ok3 = err3.code.0 == 220 && err3.exit == 3;
    all_ok &= ok3;
    emit(
        "3_unlisted_kernel_220",
        b"unlisted-toy-kernel",
        "FFOREST-REF-220 exit=3",
        &format!("{} exit={}", err3.code, err3.exit),
        ok3,
        err3.exit,
    );

    // Step 4: Store output in CAS, flip a stored byte, and verify -> 218, exit 8.
    let cas_root = scratch_dir.join("cas");
    fs::create_dir_all(&cas_root).expect("mkdir cas");
    let mut cas = CasStore::open(&cas_root).expect("open cas");
    let payload = b"per-isa-schedule-output-bytes";
    let stored_root = cas.put_bytes(payload).expect("put payload").root;
    let per_isa = Certificate::new(
        fixture_draft(
            DeterminismClass::DeterministicPerIsa,
            "toy-per-isa-kernel",
            stored_root,
        ),
        &[],
        &reg,
    )
    .expect("build per-isa cert");
    assert_eq!(
        verify_stored_output(&per_isa, &cas, 1 << 20).unwrap(),
        payload
    );
    // Flip a byte in the stored CAS object file on disk.
    let obj_path = cas.object_path(stored_root);
    let mut raw = fs::read(&obj_path).expect("read cas object");
    let last = raw.len() - 1;
    raw[last] ^= 0xFF;
    fs::write(&obj_path, &raw).expect("tamper cas object");
    let err4 = verify_stored_output(&per_isa, &cas, 1 << 20).unwrap_err();
    let ok4 = err4.code.0 == 218 && err4.exit == 8;
    all_ok &= ok4;
    emit(
        "4_flipped_stored_output_218",
        &raw,
        "FFOREST-REF-218 exit=8",
        &format!("{} exit={}", err4.code, err4.exit),
        ok4,
        err4.exit,
    );

    // Step 5: Attempt a ThreadVariant certificate -> refused 220, exit 3.
    let err5 = Certificate::new(
        fixture_draft(
            DeterminismClass::ThreadVariant,
            "toy-bitwise-kernel",
            Digest32([0xCC; 32]),
        ),
        &[],
        &reg,
    )
    .unwrap_err();
    let ok5 = err5.code.0 == 220 && err5.exit == 3;
    all_ok &= ok5;
    emit(
        "5_thread_variant_refused_220",
        b"ThreadVariant",
        "FFOREST-REF-220 exit=3",
        &format!("{} exit={}", err5.code, err5.exit),
        ok5,
        err5.exit,
    );

    // Step 6: Load a kernels.toml fixture with duplicate `philox` words -> 218, exit 8.
    let dup_toml = br#"
[[kernel]]
id = "alpha-kernel"
philox = 777
class = "Exact"
isa_math = false
simd = false
parallel_reduction = false
cost_ns_per_unit = 10

[[kernel]]
id = "beta-kernel"
philox = 777
class = "BitwisePortable"
isa_math = false
simd = false
parallel_reduction = false
cost_ns_per_unit = 10
"#;
    let err6 = KernelRegistry::parse("dup-philox.toml", dup_toml).unwrap_err();
    let ok6 = err6.code.0 == 218 && err6.exit == 8;
    all_ok &= ok6;
    emit(
        "6_duplicate_philox_218",
        dup_toml,
        "FFOREST-REF-218 exit=8",
        &format!("{} exit={}", err6.code, err6.exit),
        ok6,
        err6.exit,
    );

    if !all_ok {
        std::process::exit(8);
    }
}
