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

    #[test]
    fn replay_idempotent() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/golden/replay");
        let manifest_val =
            canonical::decode(&fs::read(dir.join("manifest.json")).expect("golden manifest"))
                .unwrap();
        let cert_root = Digest32::from_value(manifest_val.get("cert_cas_root").unwrap()).unwrap();
        let cas = CasStore::open(&dir).unwrap();
        let reg = default_m0_kernel_registry();
        let catalog = KernelCatalog::m0_default();
        let env = ReplayEnv::new(&cas, &reg, &catalog);
        let ret = MemoryRetentionIndex::new();
        let readers = MemoryReaderIndex::new();
        let sealed = MemorySealedStatus::new();

        let r1 = replay_with_env(&env, CertRef(cert_root), None, &ret, &readers, &sealed).unwrap();
        let r2 = replay_with_env(&env, CertRef(cert_root), None, &ret, &readers, &sealed).unwrap();
        assert_eq!(r1.outcome, ReplayOutcome::Match);
        assert_eq!(r1.to_p8_bytes().unwrap(), r2.to_p8_bytes().unwrap());
    }

    #[test]
    fn thread_count_invariant() {
        let dir = scratch_dir("thread_count_invariant");
        let mut cas = CasStore::open(&dir).unwrap();
        let input_obj = cas.put_bytes(b"multi-replicate-thread-invariant").unwrap();
        let mut spec = super::replay::fixture_spec();
        spec.replicates = (0..16).collect();
        let sem = semantics_digest(COMMIT_ID, ARITH_PROFILE).unwrap();
        let reg = default_m0_kernel_registry();
        let catalog = KernelCatalog::m0_default();
        let kernels = vec![KernelRef::new("toy-bitwise-kernel").unwrap()];

        let (cert_root, _, _, _) = execute_and_certify(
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
        .unwrap();

        let ret = MemoryRetentionIndex::new();
        let readers = MemoryReaderIndex::new();
        let sealed = MemorySealedStatus::new();

        let mut env1 = ReplayEnv::new(&cas, &reg, &catalog);
        env1.workers = 1;
        let r1 = replay_with_env(&env1, CertRef(cert_root), None, &ret, &readers, &sealed).unwrap();

        let mut env4 = ReplayEnv::new(&cas, &reg, &catalog);
        env4.workers = 4;
        let r4 = replay_with_env(&env4, CertRef(cert_root), None, &ret, &readers, &sealed).unwrap();

        assert_eq!(r1.outcome, ReplayOutcome::Match);
        assert_eq!(r4.outcome, ReplayOutcome::Match);
        assert_eq!(r1.to_p8_bytes().unwrap(), r4.to_p8_bytes().unwrap());
        let _ = fs::remove_dir_all(&dir);
    }
}

mod replay {
    use super::*;
    use fforest_core::canonical::{self, Canonical, Value};
    use fforest_core::ids::{Anchor, AnchorPoint, AnchorRef, CELL_EVID, CampaignId};
    use fforest_core::refusal::Refusal;
    use fforest_core::time::ForestTime;
    use std::sync::Arc;

    pub(super) fn fixture_spec() -> ReplaySpec {
        let anchor =
            Anchor::new(vec![(CELL_EVID, 1, Digest32([0x11; 32]))]).expect("valid anchor");
        let anchor_ref = AnchorRef::new(AnchorPoint::new(
            ForestTime::from_micros(1_700_000_000_000_000),
            anchor,
            Some(Digest32([0x22; 32])),
        ));
        ReplaySpec {
            format_version: CERT_FORMAT_VERSION,
            seed_root: Digest32::derive("BD-067/test-seed", b"fixture-v1"),
            replicates: vec![0, 1, 2, 3],
            now: ForestTime::from_micros(1_700_000_000_000_000),
            budget_stand_years: 100,
            budget_solver_iters: 100,
            toolchain: TOOLCHAIN.to_owned(),
            target_triple: TRIPLE.to_owned(),
            executable_sha256: Sha256([0xAA; 32]),
            anchor: anchor_ref,
        }
    }

    fn golden_dir() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/golden/replay")
    }

    fn golden_manifest() -> Value {
        let bytes = fs::read(golden_dir().join("manifest.json")).expect("checked-in golden manifest");
        canonical::decode(&bytes).expect("valid P-8 golden manifest")
    }

    #[test]
    fn toy_match() {
        let dir = golden_dir();
        let manifest = golden_manifest();
        let cert_root = Digest32::from_value(manifest.get("cert_cas_root").unwrap()).unwrap();
        let cas = CasStore::open(&dir).unwrap();
        let reg = default_m0_kernel_registry();
        let catalog = KernelCatalog::m0_default();
        let env = ReplayEnv::new(&cas, &reg, &catalog);
        let ret = MemoryRetentionIndex::new();
        let readers = MemoryReaderIndex::new();
        let sealed = MemorySealedStatus::new();

        let report =
            replay_with_env(&env, CertRef(cert_root), None, &ret, &readers, &sealed).unwrap();
        assert_eq!(report.outcome, ReplayOutcome::Match);
        assert_eq!(report.class, Some(DeterminismClass::BitwisePortable));
        let val = report.to_value().unwrap();
        assert_eq!(val.get("outcome").and_then(Value::as_str), Some("match"));
        assert_eq!(
            val.get("certificate").and_then(Value::as_str),
            Some(cert_root.to_hex().as_str())
        );
        assert_eq!(sealed.call_count(), 0);
    }

    #[test]
    fn one_ulp_divergence_219() {
        let dir = golden_dir();
        let manifest = golden_manifest();
        let cert_root = Digest32::from_value(manifest.get("cert_cas_root").unwrap()).unwrap();
        let cas = CasStore::open(&dir).unwrap();
        let reg = default_m0_kernel_registry();
        let mut catalog = KernelCatalog::m0_default();
        catalog.register(
            "toy-bitwise-kernel",
            Arc::new(RuntimeStepKernel(OneUlpDivergentKernel)),
        );
        let env = ReplayEnv::new(&cas, &reg, &catalog);
        let ret = MemoryRetentionIndex::new();
        let readers = MemoryReaderIndex::new();
        let sealed = MemorySealedStatus::new();

        let err =
            replay_with_env(&env, CertRef(cert_root), None, &ret, &readers, &sealed).unwrap_err();
        assert_eq!(err.code(), RefusalCode(219));
        assert_eq!(err.exit().0, 8);
        assert_eq!(
            parse_divergence_locator(&err),
            Some(("toy-bitwise-kernel".into(), "BitwisePortable".into()))
        );
    }

    #[test]
    fn first_diverging_kernel_named() {
        let dir = scratch_dir("first_diverging_kernel");
        let mut cas = CasStore::open(&dir).unwrap();
        let input_obj = cas.put_bytes(b"two-kernel-input").unwrap();
        let spec = fixture_spec();
        let sem = semantics_digest(COMMIT_ID, ARITH_PROFILE).unwrap();
        let reg = default_m0_kernel_registry();
        let good_catalog = KernelCatalog::m0_default();
        let kernels = vec![
            KernelRef::new("exact-ledger-replay").unwrap(),
            KernelRef::new("toy-bitwise-kernel").unwrap(),
        ];

        let (cert_root, _, _, _) = execute_and_certify(
            &mut cas,
            &spec,
            &[input_obj.root],
            sem,
            DeterminismClass::BitwisePortable,
            &kernels,
            &reg,
            &good_catalog,
            1,
        )
        .unwrap();

        // Only the second kernel diverges; first kernel (exact-ledger-replay) still matches.
        let mut div_catalog = KernelCatalog::m0_default();
        div_catalog.register(
            "toy-bitwise-kernel",
            Arc::new(RuntimeStepKernel(OneUlpDivergentKernel)),
        );
        let env = ReplayEnv::new(&cas, &reg, &div_catalog);
        let err = replay_with_env(
            &env,
            CertRef(cert_root),
            None,
            &MemoryRetentionIndex::new(),
            &MemoryReaderIndex::new(),
            &MemorySealedStatus::new(),
        )
        .unwrap_err();
        assert_eq!(err.code(), RefusalCode(219));
        assert_eq!(err.exit().0, 8);
        assert_eq!(
            parse_divergence_locator(&err),
            Some(("toy-bitwise-kernel".into(), "BitwisePortable".into()))
        );
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn first_differing_entry_in_order() {
        let dir = scratch_dir("first_differing_entry");
        let mut cas = CasStore::open(&dir).unwrap();
        let input_obj = cas.put_bytes(b"six-step-input").unwrap();
        let spec = fixture_spec();
        let sem = semantics_digest(COMMIT_ID, ARITH_PROFILE).unwrap();
        let reg = default_m0_kernel_registry();
        let catalog = KernelCatalog::m0_default();
        // 6-step certificate (indices 0..5). Step 3 is exact-ledger-replay; step 5 is toy-bitwise-kernel.
        let kernels = vec![
            KernelRef::new("exact-ledger-replay").unwrap(),
            KernelRef::new("toy-bitwise-kernel").unwrap(),
            KernelRef::new("exact-ledger-replay").unwrap(),
            KernelRef::new("exact-ledger-replay").unwrap(),
            KernelRef::new("toy-bitwise-kernel").unwrap(),
            KernelRef::new("toy-bitwise-kernel").unwrap(),
        ];

        let (orig_root, orig_cert, mut entries, _) = execute_and_certify(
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
        .unwrap();

        // Perturb stored trace entries 3 AND 5 (keeping valid CAS root on a new cert):
        // 219 MUST name entry 3's kernel and class (first differing in trace order).
        entries[3].output.0[0] ^= 0x01;
        entries[5].output.0[0] ^= 0x01;
        let mod_trace_bytes = encode_trace(&entries).unwrap();
        let mod_trace_root = cas.put_bytes(&mod_trace_bytes).unwrap().root;
        let mod_cert = Certificate::new(
            CertificateDraft {
                inputs: orig_cert.inputs().to_vec(),
                semantics: orig_cert.semantics(),
                build: orig_cert.build(),
                seed_plan: orig_cert.seed_plan(),
                class: orig_cert.class(),
                kernels: orig_cert.kernels().to_vec(),
                output: orig_cert.output(),
                trace: mod_trace_root,
            },
            &[],
            &reg,
        )
        .unwrap();
        let mod_cert_root = cas.put_bytes(&mod_cert.encode().unwrap()).unwrap().root;

        let env = ReplayEnv::new(&cas, &reg, &catalog);
        let err = replay_with_env(
            &env,
            CertRef(mod_cert_root),
            None,
            &MemoryRetentionIndex::new(),
            &MemoryReaderIndex::new(),
            &MemorySealedStatus::new(),
        )
        .unwrap_err();
        assert_eq!(err.code(), RefusalCode(219));
        assert_eq!(err.exit().0, 8);
        assert_eq!(
            parse_divergence_locator(&err),
            Some(("exact-ledger-replay".into(), "Exact".into()))
        );

        // Re-execution with one fewer step (5 instead of 6) diverges at the missing step 5.
        let mut short_env = ReplayEnv::new(&cas, &reg, &catalog);
        short_env.max_reexecute_steps = Some(5);
        let err_short = replay_with_env(
            &short_env,
            CertRef(orig_root),
            None,
            &MemoryRetentionIndex::new(),
            &MemoryReaderIndex::new(),
            &MemorySealedStatus::new(),
        )
        .unwrap_err();
        assert_eq!(err_short.code(), RefusalCode(219));
        assert_eq!(err_short.exit().0, 8);
        assert_eq!(
            parse_divergence_locator(&err_short),
            Some(("toy-bitwise-kernel".into(), "BitwisePortable".into()))
        );
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn trace_root_recomputed() {
        let dir = scratch_dir("trace_root_recomputed");
        let mut cas = CasStore::open(&dir).unwrap();
        let input_obj = cas.put_bytes(b"trace-verify-input").unwrap();
        let spec = fixture_spec();
        let sem = semantics_digest(COMMIT_ID, ARITH_PROFILE).unwrap();
        let reg = default_m0_kernel_registry();
        let catalog = KernelCatalog::m0_default();
        let kernels = vec![KernelRef::new("toy-bitwise-kernel").unwrap()];

        let (cert_root, cert, entries, _) = execute_and_certify(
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
        .unwrap();
        assert_eq!(trace_root(&entries).unwrap(), cert.trace());

        // Flip one byte in the stored trace CAS object on disk -> refuses 218 (exit 8).
        let trace_hex = cert.trace().to_hex();
        let trace_path = dir.join("cas").join(&trace_hex[..2]).join(&trace_hex);
        let mut raw = fs::read(&trace_path).unwrap();
        raw[0] ^= 0xFF;
        fs::write(&trace_path, &raw).unwrap();

        let env = ReplayEnv::new(&cas, &reg, &catalog);
        let err = replay_with_env(
            &env,
            CertRef(cert_root),
            None,
            &MemoryRetentionIndex::new(),
            &MemoryReaderIndex::new(),
            &MemorySealedStatus::new(),
        )
        .unwrap_err();
        assert_eq!(err.code(), RefusalCode(218));
        assert_eq!(err.exit().0, 8);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn absent_cert_without_campaign_217() {
        let dir = golden_dir();
        let cas = CasStore::open(&dir).unwrap();
        let reg = default_m0_kernel_registry();
        let catalog = KernelCatalog::m0_default();
        let env = ReplayEnv::new(&cas, &reg, &catalog);
        let sealed = MemorySealedStatus::new();
        let absent = CertRef(Digest32([0x99; 32]));

        let err = replay_with_env(
            &env,
            absent,
            None,
            &MemoryRetentionIndex::new(),
            &MemoryReaderIndex::new(),
            &sealed,
        )
        .unwrap_err();
        assert_eq!(err.code(), RefusalCode(217));
        assert_eq!(err.exit().0, 6);
        assert_eq!(sealed.call_count(), 0);
    }

    #[test]
    fn campaign_returns_status_only() {
        let reg = default_m0_kernel_registry();
        let catalog = KernelCatalog::m0_default();
        // Deliberately pass cas: None so any CAS read would immediately fail.
        let env = ReplayEnv {
            cas: None,
            registry: &reg,
            catalog: &catalog,
            local_target: TRIPLE,
            workers: 1,
            expected_anchor: None,
            max_bytes: DEFAULT_REPLAY_MAX_BYTES,
            max_reexecute_steps: None,
        };
        let camp = CampaignId(Digest32([0x44; 32]));
        let status_bytes = canonical::encode(&Value::object([
            ("campaign", camp.to_value()),
            ("finalized_replays_matched", Value::Bool(true)),
            ("status", Value::str("ok")),
        ]))
        .unwrap();
        let mut sealed = MemorySealedStatus::new();
        sealed.insert_ok(camp, status_bytes.clone());

        let report = replay_with_env(
            &env,
            CertRef(Digest32([0xEE; 32])),
            Some(&camp),
            &MemoryRetentionIndex::new(),
            &MemoryReaderIndex::new(),
            &sealed,
        )
        .unwrap();
        assert_eq!(sealed.call_count(), 1);
        assert_eq!(report.to_p8_bytes().unwrap(), status_bytes);
        let val = report.to_value().unwrap();
        assert!(val.get("kernel").is_none());
        assert!(val.get("class").is_none());
    }

    #[test]
    fn retention_interface_drives_243() {
        let dir = golden_dir();
        let manifest = golden_manifest();
        let cert_root = Digest32::from_value(manifest.get("cert_cas_root").unwrap()).unwrap();
        let input_digest = Digest32::from_value(manifest.get("input_digest").unwrap()).unwrap();
        let cas = CasStore::open(&dir).unwrap();
        let reg = default_m0_kernel_registry();
        let catalog = KernelCatalog::m0_default();
        let env = ReplayEnv::new(&cas, &reg, &catalog);

        // 1. RetentionIndex returning Unavailable for an input gives 243 naming payload & disposition.
        let disp_p = Digest32([0xA1; 32]);
        let mut ret = MemoryRetentionIndex::new();
        ret.mark_unavailable(input_digest, disp_p);
        let err_p = replay_with_env(
            &env,
            CertRef(cert_root),
            None,
            &ret,
            &MemoryReaderIndex::new(),
            &MemorySealedStatus::new(),
        )
        .unwrap_err();
        assert_eq!(err_p.code(), RefusalCode(243));
        assert_eq!(err_p.exit().0, 3);
        assert_eq!(
            parse_unavailable_locator(&err_p),
            Some((input_digest.to_hex(), disp_p))
        );

        // 2. ReaderIndex returning Unavailable for the format version gives 243 naming format & disposition.
        let disp_r = Digest32([0xA2; 32]);
        let mut readers = MemoryReaderIndex::new();
        readers.mark_unavailable("FMT-CERT-1", 1, disp_r);
        let err_r = replay_with_env(
            &env,
            CertRef(cert_root),
            None,
            &MemoryRetentionIndex::new(),
            &readers,
            &MemorySealedStatus::new(),
        )
        .unwrap_err();
        assert_eq!(err_r.code(), RefusalCode(243));
        assert_eq!(err_r.exit().0, 3);
        assert_eq!(
            parse_unavailable_locator(&err_r),
            Some(("FMT-CERT-1@v1".into(), disp_r))
        );
    }

    #[test]
    fn lost_reader_243() {
        let dir = scratch_dir("lost_reader_243");
        let mut cas = CasStore::open(&dir).unwrap();
        // Store a certificate payload carrying archived format version 0 (pre-N-1).
        let mut archived_cert = vec![0u8, 0u8]; // u16le version 0
        archived_cert.extend_from_slice(b"archived-pre-n-minus-1-cert-body");
        let cert_root = cas.put_bytes(&archived_cert).unwrap().root;

        let disp = Digest32([0xB1; 32]);
        let mut readers = MemoryReaderIndex::new();
        readers.mark_unavailable("FMT-CERT-1", 0, disp);

        let reg = default_m0_kernel_registry();
        let catalog = KernelCatalog::m0_default();
        let env = ReplayEnv::new(&cas, &reg, &catalog);
        let err = replay_with_env(
            &env,
            CertRef(cert_root),
            None,
            &MemoryRetentionIndex::new(),
            &readers,
            &MemorySealedStatus::new(),
        )
        .unwrap_err();
        assert_eq!(err.code(), RefusalCode(243));
        assert_eq!(err.exit().0, 3);
        assert_eq!(
            parse_unavailable_locator(&err),
            Some(("FMT-CERT-1@v0".into(), disp))
        );
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn erased_payload_243() {
        let dir = scratch_dir("erased_payload_243");
        let mut cas = CasStore::open(&dir).unwrap();
        let input_obj = cas.put_bytes(b"erasable-payload").unwrap();
        let spec = fixture_spec();
        let sem = semantics_digest(COMMIT_ID, ARITH_PROFILE).unwrap();
        let reg = default_m0_kernel_registry();
        let catalog = KernelCatalog::m0_default();
        let kernels = vec![KernelRef::new("toy-bitwise-kernel").unwrap()];

        let (cert_root, cert, _, _) = execute_and_certify(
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
        .unwrap();

        // Erase the payload from CAS and record its tombstone disposition in RetentionIndex.
        let inp_hex = input_obj.root.to_hex();
        fs::remove_file(dir.join("cas").join(&inp_hex[..2]).join(&inp_hex)).unwrap();
        let tombstone = Digest32([0xC1; 32]);
        let mut ret = MemoryRetentionIndex::new();
        ret.mark_unavailable(input_obj.root, tombstone);

        let env = ReplayEnv::new(&cas, &reg, &catalog);
        let err = replay_with_env(
            &env,
            CertRef(cert_root),
            None,
            &ret,
            &MemoryReaderIndex::new(),
            &MemorySealedStatus::new(),
        )
        .unwrap_err();
        assert_eq!(err.code(), RefusalCode(243));
        assert_eq!(err.exit().0, 3);
        assert_eq!(
            parse_unavailable_locator(&err),
            Some((input_obj.root.to_hex(), tombstone))
        );
        // Original certificate commitment remains intact in CAS.
        let retained = Certificate::decode(&cas.get(cert_root, DEFAULT_REPLAY_MAX_BYTES).unwrap())
            .unwrap();
        assert_eq!(retained, cert);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn tampered_input_218() {
        let dir = scratch_dir("tampered_input_218");
        let mut cas = CasStore::open(&dir).unwrap();
        let input_obj = cas.put_bytes(b"tamper-me-input").unwrap();
        let spec = fixture_spec();
        let sem = semantics_digest(COMMIT_ID, ARITH_PROFILE).unwrap();
        let reg = default_m0_kernel_registry();
        let catalog = KernelCatalog::m0_default();
        let kernels = vec![KernelRef::new("toy-bitwise-kernel").unwrap()];

        let (cert_root, _, _, _) = execute_and_certify(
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
        .unwrap();

        // Corrupt the leaf blob of the data input on disk.
        let leaf_hex = input_obj.chunks[0].to_hex();
        let leaf_path = dir.join("cas").join(&leaf_hex[..2]).join(&leaf_hex);
        let mut bytes = fs::read(&leaf_path).unwrap();
        bytes[0] ^= 0x80;
        fs::write(&leaf_path, &bytes).unwrap();
        let before = bytes.clone();

        let env = ReplayEnv::new(&cas, &reg, &catalog);
        let err = replay_with_env(
            &env,
            CertRef(cert_root),
            None,
            &MemoryRetentionIndex::new(),
            &MemoryReaderIndex::new(),
            &MemorySealedStatus::new(),
        )
        .unwrap_err();
        assert_eq!(err.code(), RefusalCode(218));
        assert_eq!(err.exit().0, 8);
        // Corrupt bytes are never repaired in place.
        assert_eq!(fs::read(&leaf_path).unwrap(), before);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn missing_input_217() {
        let dir = scratch_dir("missing_input_217");
        let mut cas = CasStore::open(&dir).unwrap();
        let input_obj = cas.put_bytes(b"dangling-input").unwrap();
        let spec = fixture_spec();
        let sem = semantics_digest(COMMIT_ID, ARITH_PROFILE).unwrap();
        let reg = default_m0_kernel_registry();
        let catalog = KernelCatalog::m0_default();
        let kernels = vec![KernelRef::new("toy-bitwise-kernel").unwrap()];

        let (cert_root, _, _, _) = execute_and_certify(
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
        .unwrap();

        // Remove the input root object without any tombstone in RetentionIndex -> 217 (exit 6).
        let inp_hex = input_obj.root.to_hex();
        fs::remove_file(dir.join("cas").join(&inp_hex[..2]).join(&inp_hex)).unwrap();

        let env = ReplayEnv::new(&cas, &reg, &catalog);
        let err = replay_with_env(
            &env,
            CertRef(cert_root),
            None,
            &MemoryRetentionIndex::new(),
            &MemoryReaderIndex::new(),
            &MemorySealedStatus::new(),
        )
        .unwrap_err();
        assert_eq!(err.code(), RefusalCode(217));
        assert_eq!(err.exit().0, 6);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn anchor_ref_compared_whole() {
        let dir = scratch_dir("anchor_ref_whole");
        let mut cas = CasStore::open(&dir).unwrap();
        let input_obj = cas.put_bytes(b"anchor-whole-input").unwrap();
        let spec = fixture_spec();
        let sem = semantics_digest(COMMIT_ID, ARITH_PROFILE).unwrap();
        let reg = default_m0_kernel_registry();
        let catalog = KernelCatalog::m0_default();
        let kernels = vec![KernelRef::new("toy-bitwise-kernel").unwrap()];

        let (cert_root, _, _, _) = execute_and_certify(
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
        .unwrap();

        // Exact matching AnchorRef succeeds.
        let mut env_ok = ReplayEnv::new(&cas, &reg, &catalog);
        env_ok.expected_anchor = Some(&spec.anchor);
        assert_eq!(
            replay_with_env(
                &env_ok,
                CertRef(cert_root),
                None,
                &MemoryRetentionIndex::new(),
                &MemoryReaderIndex::new(),
                &MemorySealedStatus::new(),
            )
            .unwrap()
            .outcome,
            ReplayOutcome::Match
        );

        // Differing as-of timestamp is detected.
        let diff_at = AnchorRef::new(AnchorPoint::new(
            ForestTime::from_micros(spec.anchor.at().as_micros() + 1),
            spec.anchor.anchor().clone(),
            spec.anchor.witness(),
        ));
        let mut env_at = ReplayEnv::new(&cas, &reg, &catalog);
        env_at.expected_anchor = Some(&diff_at);
        let err_at = replay_with_env(
            &env_at,
            CertRef(cert_root),
            None,
            &MemoryRetentionIndex::new(),
            &MemoryReaderIndex::new(),
            &MemorySealedStatus::new(),
        )
        .unwrap_err();
        assert_eq!(err_at.code(), RefusalCode(219));

        // Differing optional witness digest is detected.
        let diff_witness = AnchorRef::new(AnchorPoint::new(
            spec.anchor.at(),
            spec.anchor.anchor().clone(),
            Some(Digest32([0x99; 32])),
        ));
        let mut env_w = ReplayEnv::new(&cas, &reg, &catalog);
        env_w.expected_anchor = Some(&diff_witness);
        let err_w = replay_with_env(
            &env_w,
            CertRef(cert_root),
            None,
            &MemoryRetentionIndex::new(),
            &MemoryReaderIndex::new(),
            &MemorySealedStatus::new(),
        )
        .unwrap_err();
        assert_eq!(err_w.code(), RefusalCode(219));

        // Absent witness vs present witness is detected.
        let no_witness = AnchorRef::new(AnchorPoint::new(
            spec.anchor.at(),
            spec.anchor.anchor().clone(),
            None,
        ));
        let mut env_nw = ReplayEnv::new(&cas, &reg, &catalog);
        env_nw.expected_anchor = Some(&no_witness);
        let err_nw = replay_with_env(
            &env_nw,
            CertRef(cert_root),
            None,
            &MemoryRetentionIndex::new(),
            &MemoryReaderIndex::new(),
            &MemorySealedStatus::new(),
        )
        .unwrap_err();
        assert_eq!(err_nw.code(), RefusalCode(219));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn per_isa_other_target_reports_digest_only() {
        let dir = scratch_dir("per_isa_other_target");
        let mut cas = CasStore::open(&dir).unwrap();
        let input_obj = cas.put_bytes(b"per-isa-input").unwrap();
        let mut spec = fixture_spec();
        spec.target_triple = "x86_64-unknown-linux-gnu".to_owned();
        let sem = semantics_digest(COMMIT_ID, ARITH_PROFILE).unwrap();
        let reg = default_m0_kernel_registry();
        let catalog = KernelCatalog::m0_default();
        let kernels = vec![KernelRef::new("toy-per-isa-kernel").unwrap()];

        let (cert_root, _, _, _) = execute_and_certify(
            &mut cas,
            &spec,
            &[input_obj.root],
            sem,
            DeterminismClass::DeterministicPerIsa,
            &kernels,
            &reg,
            &catalog,
            1,
        )
        .unwrap();

        // On another target triple, DeterministicPerIsa verifies stored digests only without re-executing.
        let empty_catalog = KernelCatalog::new();
        let mut env = ReplayEnv::new(&cas, &reg, &empty_catalog);
        env.local_target = "aarch64-apple-darwin";
        let report = replay_with_env(
            &env,
            CertRef(cert_root),
            None,
            &MemoryRetentionIndex::new(),
            &MemoryReaderIndex::new(),
            &MemorySealedStatus::new(),
        )
        .unwrap();
        assert_eq!(report.outcome, ReplayOutcome::DigestOnly);
        let val = report.to_value().unwrap();
        assert_eq!(
            val.get("outcome").and_then(Value::as_str),
            Some("digest_only")
        );
        assert_eq!(val.get("digest_only"), Some(&Value::Bool(true)));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn sealed_dispatches_to_status() {
        let reg = default_m0_kernel_registry();
        let catalog = KernelCatalog::m0_default();
        let env = ReplayEnv {
            cas: None,
            registry: &reg,
            catalog: &catalog,
            local_target: TRIPLE,
            workers: 1,
            expected_anchor: None,
            max_bytes: DEFAULT_REPLAY_MAX_BYTES,
            max_reexecute_steps: None,
        };
        let camp_ok = CampaignId(Digest32([0x61; 32]));
        let camp_div = CampaignId(Digest32([0x62; 32]));
        let status_ok = canonical::encode(&Value::object([
            ("campaign", camp_ok.to_value()),
            ("finalized_replays_matched", Value::Bool(true)),
            ("status", Value::str("ok")),
        ]))
        .unwrap();
        let sealed_219 = Refusal::at(RefusalCode(219), "sealer.campaign.status").unwrap();
        let mut sealed = MemorySealedStatus::new();
        sealed.insert_ok(camp_ok, status_ok.clone());
        sealed.insert_err(camp_div, sealed_219);

        // Matched sealed campaign returns status bytes only.
        let r = replay_with_env(
            &env,
            CertRef(Digest32([0x10; 32])),
            Some(&camp_ok),
            &MemoryRetentionIndex::new(),
            &MemoryReaderIndex::new(),
            &sealed,
        )
        .unwrap();
        assert_eq!(r.to_p8_bytes().unwrap(), status_ok);

        // Divergent sealed campaign returns 219 with no kernel, class, or sealed byte.
        let err = replay_with_env(
            &env,
            CertRef(Digest32([0x11; 32])),
            Some(&camp_div),
            &MemoryRetentionIndex::new(),
            &MemoryReaderIndex::new(),
            &sealed,
        )
        .unwrap_err();
        assert_eq!(err.code(), RefusalCode(219));
        assert_eq!(err.exit().0, 8);
        assert!(parse_divergence_locator(&err).is_none());
        assert!(!err.where_().as_str().contains("kernel"));
        assert!(!err.where_().as_str().contains("class"));
        assert_eq!(sealed.call_count(), 2);
    }
}
