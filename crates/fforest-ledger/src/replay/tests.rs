use super::*;
use crate::cas::CasStore;
use fforest_core::lift::philox::philox4x32_10;
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_DIR: AtomicU64 = AtomicU64::new(0);

fn scratch_dir(tag: &str) -> PathBuf {
    let parent = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/replay-tests");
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

fn shipped_registry() -> KernelRegistry {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../registries/kernels.toml");
    let bytes = fs::read(&path).expect("read registries/kernels.toml");
    KernelRegistry::parse("registries/kernels.toml", &bytes).expect("parse shipped kernels.toml")
}

const COMMIT_ID: &str = "0c02079000000000000000000000000000000000";
const ARITH_PROFILE: &str = "ieee754-det-v1";
const TOOLCHAIN: &str = "nightly-2026-08-31";
const TRIPLE: &str = "x86_64-unknown-linux-gnu";

const GOLDEN_SEMANTICS: &str = "ad7fc01ffbf8730f4c929877d89bf06c33298b2010fad6325203f81d5faded9b";
const GOLDEN_BUILD: &str = "267dca4bbd5e8d38f3704ee40a121c2e03e47ccb9278452fed5345bf4ad157b9";
const GOLDEN_SEED_PLAN: &str = "5e752bd8177c1da713f5493ca7447ca552b88a54d69c7b651d14778af6a1f436";
const GOLDEN_TRACE_ROOT: &str = "d9fd1d30c7b67ca13d2b4122e2d133f335a6231170015fbd0f01a3a9003abeaf";

const GOLDEN_EXACT_HEX: &str = "01000200000001010101010101010101010101010101010101010101010101010101010101010202020202020202020202020202020202020202020202020202020202020202ad7fc01ffbf8730f4c929877d89bf06c33298b2010fad6325203f81d5faded9b267dca4bbd5e8d38f3704ee40a121c2e03e47ccb9278452fed5345bf4ad157b95e752bd8177c1da713f5493ca7447ca552b88a54d69c7b651d14778af6a1f43600010000001300000065786163742d6c65646765722d7265706c6179ccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccd9fd1d30c7b67ca13d2b4122e2d133f335a6231170015fbd0f01a3a9003abeaf";
const GOLDEN_EXACT_REF: &str = "49ccdc0da448f5234d96e99e6e5d53d9e8293464d9a60ac6874f5ac5d9bcd012";

const GOLDEN_BITWISE_HEX: &str = "01000200000001010101010101010101010101010101010101010101010101010101010101010202020202020202020202020202020202020202020202020202020202020202ad7fc01ffbf8730f4c929877d89bf06c33298b2010fad6325203f81d5faded9b267dca4bbd5e8d38f3704ee40a121c2e03e47ccb9278452fed5345bf4ad157b95e752bd8177c1da713f5493ca7447ca552b88a54d69c7b651d14778af6a1f436010100000012000000746f792d626974776973652d6b65726e656cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccd9fd1d30c7b67ca13d2b4122e2d133f335a6231170015fbd0f01a3a9003abeaf";
const GOLDEN_BITWISE_REF: &str = "815d55c21baab5383847365b1b04d9283538633c029db307aaf7bf10eb7ba6e2";

const GOLDEN_PER_ISA_HEX: &str = "01000200000001010101010101010101010101010101010101010101010101010101010101010202020202020202020202020202020202020202020202020202020202020202ad7fc01ffbf8730f4c929877d89bf06c33298b2010fad6325203f81d5faded9b267dca4bbd5e8d38f3704ee40a121c2e03e47ccb9278452fed5345bf4ad157b95e752bd8177c1da713f5493ca7447ca552b88a54d69c7b651d14778af6a1f436020100000012000000746f792d7065722d6973612d6b65726e656cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccd9fd1d30c7b67ca13d2b4122e2d133f335a6231170015fbd0f01a3a9003abeaf";
const GOLDEN_PER_ISA_REF: &str = "d9f4af061c82190afbcaecf0a6ab45dc2068c6e5a07803576b1a0d0bc8df0e27";

fn fixture_trace_entries() -> Vec<TraceEntry> {
    vec![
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
    ]
}

fn fixture_draft(class: DeterminismClass, kernel: &str) -> CertificateDraft {
    CertificateDraft {
        inputs: vec![Digest32([0x01; 32]), Digest32([0x02; 32])],
        semantics: semantics_digest(COMMIT_ID, ARITH_PROFILE).unwrap(),
        build: build_digest(TOOLCHAIN, TRIPLE, Sha256([0xAA; 32])).unwrap(),
        seed_plan: seed_plan_id(Digest32([0xBB; 32]), &[7, 2, 0, 1]),
        class,
        kernels: vec![KernelRef::new(kernel).unwrap()],
        output: Digest32([0xCC; 32]),
        trace: trace_root(&fixture_trace_entries()).unwrap(),
    }
}

mod cert {
    use super::*;

    #[test]
    fn roundtrip_exact() {
        let reg = shipped_registry();
        let c = Certificate::new(
            fixture_draft(DeterminismClass::Exact, "exact-ledger-replay"),
            &[],
            &reg,
        )
        .unwrap();
        let bytes = c.encode().unwrap();
        assert_eq!(bytes, unhex(GOLDEN_EXACT_HEX));
        assert_eq!(c.cert_ref().unwrap().0.to_string(), GOLDEN_EXACT_REF);
        assert_eq!(Certificate::decode(&bytes).unwrap(), c);
    }

    #[test]
    fn roundtrip_bitwise_portable() {
        let reg = shipped_registry();
        let c = Certificate::new(
            fixture_draft(DeterminismClass::BitwisePortable, "toy-bitwise-kernel"),
            &[],
            &reg,
        )
        .unwrap();
        let bytes = c.encode().unwrap();
        assert_eq!(bytes, unhex(GOLDEN_BITWISE_HEX));
        assert_eq!(c.cert_ref().unwrap().0.to_string(), GOLDEN_BITWISE_REF);
        assert_eq!(Certificate::decode(&bytes).unwrap(), c);
    }

    #[test]
    fn roundtrip_deterministic_per_isa() {
        let reg = shipped_registry();
        let c = Certificate::new(
            fixture_draft(DeterminismClass::DeterministicPerIsa, "toy-per-isa-kernel"),
            &[],
            &reg,
        )
        .unwrap();
        let bytes = c.encode().unwrap();
        assert_eq!(bytes, unhex(GOLDEN_PER_ISA_HEX));
        assert_eq!(c.cert_ref().unwrap().0.to_string(), GOLDEN_PER_ISA_REF);
        assert_eq!(Certificate::decode(&bytes).unwrap(), c);
    }

    #[test]
    fn decode_malformed_218() {
        let good = unhex(GOLDEN_BITWISE_HEX);

        // 1. Unknown version
        let mut bad_ver = good.clone();
        bad_ver[0] = 2;
        assert_eq!(Certificate::decode(&bad_ver).unwrap_err().code, RefusalCode(218));
        assert_eq!(Certificate::decode(&bad_ver).unwrap_err().exit, 8);

        // 2. Short buffer
        assert_eq!(
            Certificate::decode(&good[..good.len() - 1]).unwrap_err().code,
            RefusalCode(218)
        );

        // 3. Trailing bytes
        let mut trailing = good.clone();
        trailing.push(0);
        assert_eq!(Certificate::decode(&trailing).unwrap_err().code, RefusalCode(218));

        // 4. Out-of-range class tag (offset = 2 + 4 + 64 + 96 = 166)
        let mut bad_class = good.clone();
        bad_class[166] = 9;
        assert_eq!(Certificate::decode(&bad_class).unwrap_err().code, RefusalCode(218));

        // 5. Invalid UTF-8 in KernelRef (starts at offset 166 + 1 + 4 + 4 = 175)
        let mut bad_utf8 = good.clone();
        bad_utf8[175] = 0xFF;
        assert_eq!(Certificate::decode(&bad_utf8).unwrap_err().code, RefusalCode(218));
    }

    #[test]
    fn thread_variant_never_certified() {
        let reg = shipped_registry();
        let err = Certificate::new(
            fixture_draft(DeterminismClass::ThreadVariant, "toy-per-isa-kernel"),
            &[],
            &reg,
        )
        .unwrap_err();
        assert_eq!(err.code, RefusalCode(220));
        assert_eq!(err.exit, 3);

        // Planted ThreadVariant tag (3) in wire bytes refuses 218 on decode (B3D-WP-02a-29).
        let mut planted = unhex(GOLDEN_BITWISE_HEX);
        planted[166] = 3;
        let dec_err = Certificate::decode(&planted).unwrap_err();
        assert_eq!(dec_err.code, RefusalCode(218));
        assert_eq!(dec_err.exit, 8);
    }

    #[test]
    fn class_is_bd041_type() {
        fn assert_same(_: fforest_core::kernelctl::DeterminismClass) {}
        let reg = shipped_registry();
        let c = Certificate::new(
            fixture_draft(DeterminismClass::Exact, "exact-ledger-replay"),
            &[],
            &reg,
        )
        .unwrap();
        assert_same(c.class());
    }

    #[test]
    fn certref_context_golden() {
        let raw = unhex(GOLDEN_BITWISE_HEX);
        let c = Certificate::decode(&raw).unwrap();
        let got = c.cert_ref().unwrap();
        assert_eq!(got.0, Digest32::derive("FMT-CERT-1", &raw));
        assert_eq!(got.0.to_string(), GOLDEN_BITWISE_REF);
    }

    #[test]
    fn component_digest_goldens() {
        let sem = semantics_digest(COMMIT_ID, ARITH_PROFILE).unwrap();
        assert_eq!(sem.0.to_string(), GOLDEN_SEMANTICS);

        let bld = build_digest(TOOLCHAIN, TRIPLE, Sha256([0xAA; 32])).unwrap();
        assert_eq!(bld.0.to_string(), GOLDEN_BUILD);

        let sp1 = seed_plan_id(Digest32([0xBB; 32]), &[7, 2, 0, 1]);
        let sp2 = seed_plan_id(Digest32([0xBB; 32]), &[0, 1, 2, 7]);
        assert_eq!(sp1, sp2);
        assert_eq!(sp1.0.to_string(), GOLDEN_SEED_PLAN);
    }

    #[test]
    fn trace_root_of_entries() {
        let entries = fixture_trace_entries();
        let root = trace_root(&entries).unwrap();
        assert_eq!(root.to_string(), GOLDEN_TRACE_ROOT);
        let encoded = encode_trace(&entries).unwrap();
        assert_eq!(decode_trace(&encoded).unwrap(), entries);
        assert_eq!(cas::root(&encoded).unwrap(), root);

        let mut swapped = entries.clone();
        swapped.swap(0, 1);
        assert_ne!(trace_root(&swapped).unwrap(), root);
    }

    #[test]
    fn consumer_needs_higher_220() {
        let reg = shipped_registry();
        let c_exact = Certificate::new(
            fixture_draft(DeterminismClass::Exact, "exact-ledger-replay"),
            &[],
            &reg,
        )
        .unwrap();
        let c_bp = Certificate::new(
            fixture_draft(DeterminismClass::BitwisePortable, "toy-bitwise-kernel"),
            &[],
            &reg,
        )
        .unwrap();
        let c_isa = Certificate::new(
            fixture_draft(DeterminismClass::DeterministicPerIsa, "toy-per-isa-kernel"),
            &[],
            &reg,
        )
        .unwrap();

        // All 6 stronger/weaker pairs (3 certifiable certs vs stronger needs + ThreadVariant check):
        let stronger_pairs = [
            (&c_bp, DeterminismClass::Exact),
            (&c_isa, DeterminismClass::Exact),
            (&c_isa, DeterminismClass::BitwisePortable),
        ];
        for (cert, needed) in stronger_pairs {
            let err = require(cert, needed).unwrap_err();
            assert_eq!(err.code, RefusalCode(220));
            assert_eq!(err.exit, 3);
            let refusal = err.as_refusal().unwrap();
            assert_eq!(refusal.code(), RefusalCode(220));
            assert_eq!(refusal.exit().0, 3);
            assert!(
                refusal.fix_hint().to_lowercase().contains("rerun"),
                "220 fix_hint should ask for higher-class rerun: {}",
                refusal.fix_hint()
            );
        }

        // Verify all 6 strict ordered pairs on DeterminismClass::satisfies too.
        let ordered = [
            DeterminismClass::Exact,
            DeterminismClass::BitwisePortable,
            DeterminismClass::DeterministicPerIsa,
            DeterminismClass::ThreadVariant,
        ];
        let mut strict_pairs = 0;
        for i in 0..ordered.len() {
            for j in (i + 1)..ordered.len() {
                assert!(ordered[i].satisfies(ordered[j]));
                assert!(!ordered[j].satisfies(ordered[i]));
                strict_pairs += 1;
            }
        }
        assert_eq!(strict_pairs, 6);

        // Equal or weaker needs pass.
        require(&c_exact, DeterminismClass::Exact).unwrap();
        require(&c_exact, DeterminismClass::BitwisePortable).unwrap();
        require(&c_exact, DeterminismClass::DeterministicPerIsa).unwrap();
        require(&c_exact, DeterminismClass::ThreadVariant).unwrap();
        require(&c_bp, DeterminismClass::BitwisePortable).unwrap();
        require(&c_bp, DeterminismClass::DeterministicPerIsa).unwrap();
        require(&c_isa, DeterminismClass::DeterministicPerIsa).unwrap();
    }

    #[test]
    fn transitive_cap() {
        let reg = shipped_registry();
        let per_isa = Certificate::new(
            fixture_draft(DeterminismClass::DeterministicPerIsa, "toy-per-isa-kernel"),
            &[],
            &reg,
        )
        .unwrap();

        // Exact kernel over a DeterministicPerIsa input CANNOT certify Exact or BitwisePortable.
        let err_exact = Certificate::new(
            fixture_draft(DeterminismClass::Exact, "exact-ledger-replay"),
            &[&per_isa],
            &reg,
        )
        .unwrap_err();
        assert_eq!(err_exact.code, RefusalCode(220));

        let err_bp = Certificate::new(
            fixture_draft(DeterminismClass::BitwisePortable, "exact-ledger-replay"),
            &[&per_isa],
            &reg,
        )
        .unwrap_err();
        assert_eq!(err_bp.code, RefusalCode(220));

        // Certifying at DeterministicPerIsa succeeds.
        let ok = Certificate::new(
            fixture_draft(DeterminismClass::DeterministicPerIsa, "exact-ledger-replay"),
            &[&per_isa],
            &reg,
        )
        .unwrap();
        assert_eq!(ok.class(), DeterminismClass::DeterministicPerIsa);
    }

    #[test]
    fn stored_output_digest_verified() {
        let dir = scratch_dir("stored_out");
        let mut cas = CasStore::open(&dir).unwrap();
        let payload = b"deterministic-per-isa-schedule-result";
        let obj = cas.put_bytes(payload).unwrap();

        let reg = shipped_registry();
        let mut draft = fixture_draft(DeterminismClass::DeterministicPerIsa, "toy-per-isa-kernel");
        draft.output = obj.root;
        let cert = Certificate::new(draft, &[], &reg).unwrap();

        assert_eq!(verify_stored_output(&cert, &cas, 1024).unwrap(), payload);

        // Flip one byte in the stored leaf blob -> refuses 218 (exit 8).
        let leaf_digest = obj.chunks[0];
        let hex = leaf_digest.to_string();
        let leaf_path = dir.join("cas").join(&hex[..2]).join(&hex);
        let mut corrupted = fs::read(&leaf_path).unwrap();
        corrupted[0] ^= 0xFF;
        fs::write(&leaf_path, &corrupted).unwrap();

        let err = verify_stored_output(&cert, &cas, 1024).unwrap_err();
        assert_eq!(err.code, RefusalCode(218));
        assert_eq!(err.exit, 8);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn per_isa_other_target_uses_stored_output() {
        let dir = scratch_dir("per_isa_target");
        let mut cas = CasStore::open(&dir).unwrap();
        let payload = b"linux-x86_64-schedule-bytes";
        let obj = cas.put_bytes(payload).unwrap();

        let reg = shipped_registry();
        let mut draft = fixture_draft(DeterminismClass::DeterministicPerIsa, "toy-per-isa-kernel");
        draft.output = obj.root;
        let cert = Certificate::new(draft, &[], &reg).unwrap();

        // Same triple: may recompute or use stored.
        let (action_same, _) = resolve_on_target(
            &cert,
            TOOLCHAIN,
            TRIPLE,
            Sha256([0xAA; 32]),
            TRIPLE,
            &cas,
            1024,
        )
        .unwrap();
        assert_eq!(action_same, TargetResolution::MayRecomputeOrUseStored);

        // Different triple: MUST use stored output verified by digest.
        let (action_other, bytes) = resolve_on_target(
            &cert,
            TOOLCHAIN,
            TRIPLE,
            Sha256([0xAA; 32]),
            "aarch64-apple-darwin",
            &cas,
            1024,
        )
        .unwrap();
        assert_eq!(action_other, TargetResolution::MustUseStoredByDigest);
        assert_eq!(bytes.unwrap(), payload);

        // Missing stored output on another triple refuses 218.
        let empty_dir = scratch_dir("per_isa_missing");
        let empty_cas = CasStore::open(&empty_dir).unwrap();
        let err = resolve_on_target(
            &cert,
            TOOLCHAIN,
            TRIPLE,
            Sha256([0xAA; 32]),
            "aarch64-apple-darwin",
            &empty_cas,
            1024,
        )
        .unwrap_err();
        assert_eq!(err.code, RefusalCode(218));
        let _ = fs::remove_dir_all(&dir);
        let _ = fs::remove_dir_all(&empty_dir);
    }

    #[test]
    fn fields_pinned() {
        let reg = shipped_registry();
        let base_draft = fixture_draft(DeterminismClass::BitwisePortable, "toy-bitwise-kernel");
        let base_ref = Certificate::new(base_draft.clone(), &[], &reg)
            .unwrap()
            .cert_ref()
            .unwrap();

        let mut d_inputs = base_draft.clone();
        d_inputs.inputs.push(Digest32([0x03; 32]));
        let mut d_sem = base_draft.clone();
        d_sem.semantics = SemanticsDigest(Digest32([0x51; 32]));
        let mut d_bld = base_draft.clone();
        d_bld.build = BuildDigest(Digest32([0x52; 32]));
        let mut d_sp = base_draft.clone();
        d_sp.seed_plan = SeedPlanId(Digest32([0x53; 32]));
        let mut d_cls = base_draft.clone();
        d_cls.class = DeterminismClass::DeterministicPerIsa;
        let mut d_kern = base_draft.clone();
        d_kern.kernels.push(KernelRef::new("exact-ledger-replay").unwrap());
        let mut d_out = base_draft.clone();
        d_out.output = Digest32([0x54; 32]);
        let mut d_tr = base_draft.clone();
        d_tr.trace = Digest32([0x55; 32]);

        let mut seen = BTreeSet::from([base_ref]);
        for mutated in [d_inputs, d_sem, d_bld, d_sp, d_cls, d_kern, d_out, d_tr] {
            let r = Certificate::new(mutated, &[], &reg)
                .unwrap()
                .cert_ref()
                .unwrap();
            assert_ne!(r, base_ref);
            assert!(seen.insert(r));
        }
        assert_eq!(seen.len(), 9);
    }
}

mod kernels {
    use super::*;

    #[test]
    fn unlisted_kernel_220() {
        let reg = shipped_registry();
        let err = Certificate::new(
            fixture_draft(DeterminismClass::BitwisePortable, "unlisted-kernel"),
            &[],
            &reg,
        )
        .unwrap_err();
        assert_eq!(err.code, RefusalCode(220));
        assert_eq!(err.exit, 3);
    }

    #[test]
    fn class_above_row_220() {
        let reg = shipped_registry();
        let err = Certificate::new(
            fixture_draft(DeterminismClass::Exact, "toy-bitwise-kernel"),
            &[],
            &reg,
        )
        .unwrap_err();
        assert_eq!(err.code, RefusalCode(220));
        assert_eq!(err.exit, 3);
    }

    #[test]
    fn duplicate_id_218() {
        let toml = b"\
[[kernel]]
id = \"alpha\"
philox = 1
class = \"Exact\"
isa_math = false
simd = false
parallel_reduction = false
cost_ns_per_unit = 1

[[kernel]]
id = \"alpha\"
philox = 2
class = \"Exact\"
isa_math = false
simd = false
parallel_reduction = false
cost_ns_per_unit = 1
";
        assert_eq!(
            KernelRegistry::parse("dup.toml", toml).unwrap_err().code,
            RefusalCode(218)
        );
    }

    #[test]
    fn duplicate_philox_218() {
        let toml = b"\
[[kernel]]
id = \"alpha\"
philox = 42
class = \"Exact\"
isa_math = false
simd = false
parallel_reduction = false
cost_ns_per_unit = 1

[[kernel]]
id = \"beta\"
philox = 42
class = \"BitwisePortable\"
isa_math = false
simd = false
parallel_reduction = false
cost_ns_per_unit = 1
";
        assert_eq!(
            KernelRegistry::parse("dup_philox.toml", toml).unwrap_err().code,
            RefusalCode(218)
        );
    }

    #[test]
    fn unsorted_rows_218() {
        let toml = b"\
[[kernel]]
id = \"zeta\"
philox = 1
class = \"Exact\"
isa_math = false
simd = false
parallel_reduction = false
cost_ns_per_unit = 1

[[kernel]]
id = \"alpha\"
philox = 2
class = \"Exact\"
isa_math = false
simd = false
parallel_reduction = false
cost_ns_per_unit = 1
";
        assert_eq!(
            KernelRegistry::parse("unsorted.toml", toml).unwrap_err().code,
            RefusalCode(218)
        );
    }

    #[test]
    fn non_slug_id_218() {
        let toml = b"\
[[kernel]]
id = \"Bad_Slug\"
philox = 1
class = \"Exact\"
isa_math = false
simd = false
parallel_reduction = false
cost_ns_per_unit = 1
";
        assert_eq!(
            KernelRegistry::parse("slug.toml", toml).unwrap_err().code,
            RefusalCode(218)
        );
    }

    #[test]
    fn cost_zero_218() {
        let toml = b"\
[[kernel]]
id = \"alpha\"
philox = 1
class = \"Exact\"
isa_math = false
simd = false
parallel_reduction = false
cost_ns_per_unit = 0
";
        assert_eq!(
            KernelRegistry::parse("cost0.toml", toml).unwrap_err().code,
            RefusalCode(218)
        );
    }

    #[test]
    fn class_spelling_218() {
        for bad in ["exact", "bitwise_portable", "deterministic_per_isa"] {
            let toml = format!(
                "[[kernel]]\nid = \"alpha\"\nphilox = 1\nclass = \"{bad}\"\nisa_math = false\nsimd = false\nparallel_reduction = false\ncost_ns_per_unit = 1\n"
            );
            assert_eq!(
                KernelRegistry::parse("cls.toml", toml.as_bytes())
                    .unwrap_err()
                    .code,
                RefusalCode(218)
            );
        }
        for good in ["Exact", "BitwisePortable", "DeterministicPerIsa", "ThreadVariant"] {
            let toml = format!(
                "[[kernel]]\nid = \"alpha\"\nphilox = 1\nclass = \"{good}\"\nisa_math = false\nsimd = false\nparallel_reduction = false\ncost_ns_per_unit = 1\n"
            );
            assert!(KernelRegistry::parse("cls.toml", toml.as_bytes()).is_ok());
        }
    }

    #[test]
    fn unsupported_toml_527() {
        let inline = b"meta = { a = 1 }\n";
        let err = KernelRegistry::parse("inline.toml", inline).unwrap_err();
        assert_eq!(err.code, RefusalCode(527));
        assert_eq!(err.exit, 8);
    }

    #[test]
    fn m0_rows_parse() {
        let reg = shipped_registry();
        assert!(reg.rows().len() >= 3);
        assert_eq!(
            reg.get("toy-bitwise-kernel").unwrap().class,
            DeterminismClass::BitwisePortable
        );
        assert_eq!(
            reg.get("exact-ledger-replay").unwrap().class,
            DeterminismClass::Exact
        );
        assert_eq!(
            reg.get("toy-per-isa-kernel").unwrap().class,
            DeterminismClass::DeterministicPerIsa
        );
    }
}

mod prop {
    use super::*;

    fn next_u32(stream: u32, step: &mut u32) -> u32 {
        let out = philox4x32_10([*step, stream, 0xBD066, 0], [0x6600_0001, 0x1234_5678])[0];
        *step += 1;
        out
    }

    #[test]
    fn class_lattice() {
        let reg = shipped_registry();
        let kernel_names = [
            "exact-ledger-replay",
            "toy-bitwise-kernel",
            "toy-per-isa-kernel",
        ];
        let mut step = 0u32;

        for trial in 0..40u32 {
            let mut dag: Vec<Certificate> = Vec::new();
            for node in 0..12usize {
                let k_count = 1 + (next_u32(trial, &mut step) as usize % 3);
                let mut kernels = Vec::with_capacity(k_count);
                let mut expected_cap = DeterminismClass::Exact;
                for _ in 0..k_count {
                    let kname = kernel_names[(next_u32(trial, &mut step) as usize) % kernel_names.len()];
                    expected_cap = class_cap(expected_cap, reg.get(kname).unwrap().class);
                    kernels.push(KernelRef::new(kname).unwrap());
                }

                let mut input_indices = BTreeSet::new();
                if !dag.is_empty() {
                    let in_count = next_u32(trial, &mut step) as usize % 4;
                    for _ in 0..in_count {
                        input_indices.insert(next_u32(trial, &mut step) as usize % dag.len());
                    }
                }
                let input_certs: Vec<&Certificate> = input_indices.iter().map(|&i| &dag[i]).collect();
                for ic in &input_certs {
                    expected_cap = class_cap(expected_cap, ic.class());
                }

                let derived = Certificate::effective_class(&input_certs, &kernels, &reg).unwrap();
                assert_eq!(derived, expected_cap);

                let draft = CertificateDraft {
                    inputs: input_certs.iter().map(|c| c.cert_ref().unwrap().0).collect(),
                    semantics: semantics_digest(COMMIT_ID, ARITH_PROFILE).unwrap(),
                    build: build_digest(TOOLCHAIN, TRIPLE, Sha256([0xAA; 32])).unwrap(),
                    seed_plan: seed_plan_id(Digest32([node as u8; 32]), &[0]),
                    class: derived,
                    kernels,
                    output: Digest32([node as u8; 32]),
                    trace: Digest32([0xDD; 32]),
                };
                let cert = Certificate::new(draft, &input_certs, &reg).unwrap();

                // Monotonicity of `require`: passes iff needed >= derived (weaker or equal).
                for needed in [
                    DeterminismClass::Exact,
                    DeterminismClass::BitwisePortable,
                    DeterminismClass::DeterministicPerIsa,
                    DeterminismClass::ThreadVariant,
                ] {
                    assert_eq!(require(&cert, needed).is_ok(), derived.satisfies(needed));
                }
                dag.push(cert);
            }
        }
    }

    #[test]
    fn cert_digest_injective() {
        let reg = shipped_registry();
        let mut seen = BTreeSet::new();
        for i in 0u8..4 {
            for j in 0u8..4 {
                for (cls, kern) in [
                    (DeterminismClass::Exact, "exact-ledger-replay"),
                    (DeterminismClass::BitwisePortable, "toy-bitwise-kernel"),
                    (DeterminismClass::DeterministicPerIsa, "toy-per-isa-kernel"),
                ] {
                    let draft = CertificateDraft {
                        inputs: vec![Digest32([i; 32])],
                        semantics: SemanticsDigest(Digest32([j; 32])),
                        build: BuildDigest(Digest32([i ^ j; 32])),
                        seed_plan: SeedPlanId(Digest32([i.wrapping_add(j); 32])),
                        class: cls,
                        kernels: vec![KernelRef::new(kern).unwrap()],
                        output: Digest32([0xCC; 32]),
                        trace: Digest32([0xDD; 32]),
                    };
                    let c = Certificate::new(draft, &[], &reg).unwrap();
                    let r = c.cert_ref().unwrap();
                    assert!(seen.insert(r), "digest collision");
                }
            }
        }
        assert_eq!(seen.len(), 4 * 4 * 3);
    }
}
