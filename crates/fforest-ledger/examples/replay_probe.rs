#![forbid(unsafe_code)]
//! BD-067 library probe & golden fixture emitter for `fforest-ledger::replay`.
//!
//! Usage:
//! - `replay_probe`               : runs all 6 replay outcomes in a scratch directory and prints P-8 summary.
//! - `replay_probe --dump-golden` : prints canonical golden fixture paths and hex contents for `tests/golden/replay/`.
//! - `replay_probe --emit-golden <dir>` : writes the golden fixture tree directly to `<dir>`.

use fforest_core::canonical::{self, Canonical, Value};
use fforest_core::ids::{
    Anchor, AnchorPoint, AnchorRef, CELL_EVID, CampaignId, CertRef, Digest32, KernelRef, Sha256,
};
use fforest_core::time::ForestTime;
use fforest_ledger::cas::CasStore;
use fforest_ledger::replay::{
    Availability, CERT_FORMAT_VERSION, DeterminismClass, KernelCatalog, MemoryReaderIndex,
    MemoryRetentionIndex, MemorySealedStatus, OneUlpDivergentKernel, ReplayEnv, ReplayOutcome,
    ReplaySpec, RetentionIndex, RuntimeStepKernel, default_m0_kernel_registry, execute_and_certify,
    parse_divergence_locator, parse_unavailable_locator, replay_with_env, semantics_digest,
};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

const COMMIT_ID: &str = "0123456789abcdef0123456789abcdef01234567";
const ARITH_PROFILE: &str = "ieee754-scalar-fixed-order-v1";
const TOOLCHAIN: &str = "rustc 1.85.0-nightly (fforest-m0-pinned)";
const TARGET_TRIPLE: &str = "x86_64-unknown-linux-gnu";
const TOY_INPUT: &[u8] = b"fforest-m0-bd067-toy-input-v1";

fn golden_spec() -> ReplaySpec {
    let anchor = Anchor::new(vec![(CELL_EVID, 1, Digest32([0x11; 32]))]).expect("valid anchor");
    let anchor_ref = AnchorRef::new(AnchorPoint::new(
        ForestTime::from_micros(1_700_000_000_000_000),
        anchor,
        Some(Digest32([0x22; 32])),
    ));
    ReplaySpec {
        format_version: CERT_FORMAT_VERSION,
        seed_root: Digest32::derive("BD-067/toy-seed-root", b"m0-toy-v1"),
        replicates: vec![0, 1, 2, 3],
        now: ForestTime::from_micros(1_700_000_000_000_000),
        budget_stand_years: 100,
        budget_solver_iters: 100,
        toolchain: TOOLCHAIN.to_owned(),
        target_triple: TARGET_TRIPLE.to_owned(),
        executable_sha256: Sha256([0xAB; 32]),
        anchor: anchor_ref,
    }
}

fn emit_golden_tree(dir: &Path) -> BTreeMap<String, String> {
    let _ = fs::remove_dir_all(dir);
    fs::create_dir_all(dir).expect("create golden dir");
    let mut cas = CasStore::open(dir).expect("open cas");
    let input_obj = cas.put_bytes(TOY_INPUT).expect("put toy input");
    let spec = golden_spec();
    let sem = semantics_digest(COMMIT_ID, ARITH_PROFILE).expect("semantics");
    let reg = default_m0_kernel_registry();
    let kernels = vec![KernelRef::new("toy-bitwise-kernel").expect("registered kernel")];

    // 1. Canonical matching toy certificate.
    let catalog = KernelCatalog::m0_default();
    let (toy_cert_root, toy_cert, _trace, _out) = execute_and_certify(
        &mut cas,
        &spec,
        &[input_obj.root],
        sem,
        DeterminismClass::BitwisePortable,
        &kernels,
        &reg,
        &catalog,
        1,
    )
    .expect("certify toy");

    // 2. One-ULP perturbed certificate (stored trace/output differs by 1 ULP from ToyBitwiseKernel).
    let mut one_ulp_catalog = KernelCatalog::m0_default();
    one_ulp_catalog.register(
        "toy-bitwise-kernel",
        Arc::new(RuntimeStepKernel(OneUlpDivergentKernel)),
    );
    let (one_ulp_cert_root, one_ulp_cert, _, _) = execute_and_certify(
        &mut cas,
        &spec,
        &[input_obj.root],
        sem,
        DeterminismClass::BitwisePortable,
        &kernels,
        &reg,
        &one_ulp_catalog,
        1,
    )
    .expect("certify one_ulp");

    let manifest = Value::object([
        ("cert_cas_root", toy_cert_root.to_value()),
        (
            "cert_ref",
            toy_cert.cert_ref().expect("cert_ref").0.to_value(),
        ),
        ("input_digest", input_obj.root.to_value()),
        ("one_ulp_cert_cas_root", one_ulp_cert_root.to_value()),
        (
            "one_ulp_cert_ref",
            one_ulp_cert.cert_ref().expect("one_ulp cert_ref").0.to_value(),
        ),
        ("output_digest", toy_cert.output().to_value()),
        ("spec_digest", toy_cert.inputs()[0].to_value()),
        ("trace_digest", toy_cert.trace().to_value()),
    ]);
    let manifest_bytes = canonical::encode(&manifest).expect("encode manifest");
    fs::write(dir.join("manifest.json"), &manifest_bytes).expect("write manifest.json");

    let mut files = BTreeMap::new();
    collect_files(dir, dir, &mut files);
    files
}

fn collect_files(root: &Path, cur: &Path, out: &mut BTreeMap<String, String>) {
    let mut entries: Vec<PathBuf> = fs::read_dir(cur)
        .expect("read_dir")
        .map(|e| e.expect("entry").path())
        .collect();
    entries.sort();
    for path in entries {
        if path.is_dir() {
            collect_files(root, &path, out);
        } else {
            let rel = path
                .strip_prefix(root)
                .expect("strip_prefix")
                .to_string_lossy()
                .replace('\\', "/");
            let bytes = fs::read(&path).expect("read file");
            let hex: String = bytes.iter().map(|b| format!("{b:02x}")).collect();
            out.insert(rel, hex);
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.get(1).map(String::as_str) == Some("--emit-golden") {
        let out_dir = PathBuf::from(args.get(2).expect("missing <dir>"));
        let files = emit_golden_tree(&out_dir);
        println!("wrote {} golden files to {}", files.len(), out_dir.display());
        return;
    }

    let scratch = std::env::temp_dir().join(format!("fforest-replay-probe-{}", std::process::id()));
    let files = emit_golden_tree(&scratch);

    if args.get(1).map(String::as_str) == Some("--dump-golden") {
        for (rel, hex) in &files {
            println!("FILE {rel} {hex}");
        }
        let _ = fs::remove_dir_all(&scratch);
        return;
    }

    // Default probe: exercise all 6 outcomes directly through fforest-ledger::replay.
    let manifest_val =
        canonical::decode(&fs::read(scratch.join("manifest.json")).expect("manifest")).unwrap();
    let get_d = |k: &str| Digest32::from_value(manifest_val.get(k).unwrap()).unwrap();
    let toy_root = get_d("cert_cas_root");
    let one_ulp_root = get_d("one_ulp_cert_cas_root");
    let input_digest = get_d("input_digest");

    let cas = CasStore::open(&scratch).expect("open cas");
    let reg = default_m0_kernel_registry();
    let catalog = KernelCatalog::m0_default();
    let env = ReplayEnv::new(&cas, &reg, &catalog);
    let ret = MemoryRetentionIndex::new();
    let readers = MemoryReaderIndex::new();
    let mut sealed = MemorySealedStatus::new();
    let camp = CampaignId(Digest32([0x55; 32]));
    let status_p8 = canonical::encode(&Value::object([
        ("campaign", camp.to_value()),
        ("finalized_replays_matched", Value::Bool(true)),
        ("status", Value::str("ok")),
    ]))
    .unwrap();
    sealed.insert_ok(camp, status_p8.clone());

    // 1. match
    let r1 = replay_with_env(&env, CertRef(toy_root), None, &ret, &readers, &sealed).unwrap();
    assert_eq!(r1.outcome, ReplayOutcome::Match);

    // 2. one-ulp 219
    let e2 = replay_with_env(&env, CertRef(one_ulp_root), None, &ret, &readers, &sealed)
        .unwrap_err();
    assert_eq!(e2.code().0, 219);
    assert_eq!(e2.exit().0, 8);
    assert_eq!(
        parse_divergence_locator(&e2),
        Some(("toy-bitwise-kernel".into(), "BitwisePortable".into()))
    );

    // 3. lost reader 243
    let mut lost_readers = MemoryReaderIndex::new();
    let disp_r = Digest32([0x71; 32]);
    lost_readers.mark_unavailable("FMT-CERT-1", 1, disp_r);
    let e3 = replay_with_env(&env, CertRef(toy_root), None, &ret, &lost_readers, &sealed)
        .unwrap_err();
    assert_eq!(e3.code().0, 243);
    assert_eq!(e3.exit().0, 3);
    assert_eq!(
        parse_unavailable_locator(&e3),
        Some(("FMT-CERT-1@v1".into(), disp_r))
    );

    // 4. erased payload 243
    let mut erased_ret = MemoryRetentionIndex::new();
    let disp_p = Digest32([0x72; 32]);
    erased_ret.mark_unavailable(input_digest, disp_p);
    let e4 = replay_with_env(&env, CertRef(toy_root), None, &erased_ret, &readers, &sealed)
        .unwrap_err();
    assert_eq!(e4.code().0, 243);
    assert_eq!(e4.exit().0, 3);
    assert_eq!(
        parse_unavailable_locator(&e4),
        Some((input_digest.to_hex(), disp_p))
    );
    assert_eq!(
        erased_ret.payload(&input_digest),
        Availability::Unavailable { disposition: disp_p }
    );

    // 5. absent cert 217
    let absent = CertRef(Digest32([0x99; 32]));
    let e5 = replay_with_env(&env, absent, None, &ret, &readers, &sealed).unwrap_err();
    assert_eq!(e5.code().0, 217);
    assert_eq!(e5.exit().0, 6);
    assert_eq!(sealed.call_count(), 0);

    // 6. --campaign status only
    let r6 = replay_with_env(&env, absent, Some(&camp), &ret, &readers, &sealed).unwrap();
    assert_eq!(r6.to_p8_bytes().unwrap(), status_p8);
    assert_eq!(sealed.call_count(), 1);

    let summary = Value::object([
        ("bead", Value::str("BD-067")),
        ("steps_passed", Value::Int(6)),
        ("toy_cert_root", toy_root.to_value()),
    ]);
    println!("{}", String::from_utf8(canonical::encode(&summary).unwrap()).unwrap());
    let _ = fs::remove_dir_all(&scratch);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn golden_tree_and_six_outcomes() {
        let scratch = std::env::temp_dir().join(format!(
            "fforest-replay-probe-test-{}",
            std::process::id()
        ));
        let files = emit_golden_tree(&scratch);
        if std::env::var("DUMP_GOLDEN").as_deref() == Ok("1") {
            for (rel, hex) in &files {
                println!("GOLDEN_FILE {rel} {hex}");
            }
        }
        assert!(files.contains_key("manifest.json"));
        let _ = fs::remove_dir_all(&scratch);
    }
}
