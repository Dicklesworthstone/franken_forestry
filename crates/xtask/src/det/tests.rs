use super::*;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_DIR: AtomicU64 = AtomicU64::new(0);

fn scratch_tree(tag: &str, kernels_toml: &str, files: &[(&str, &str)]) -> PathBuf {
    let root = std::env::temp_dir().join(format!(
        "xtask_check_det_{tag}_{}_{}",
        std::process::id(),
        NEXT_DIR.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(root.join("registries")).unwrap();
    fs::write(root.join("registries/kernels.toml"), kernels_toml).unwrap();

    // Provide a minimal valid layers.toml declaring fforest-core and fforest-demo.
    let layers_toml = r#"
[[module]]
path = "fforest-core"
layer = "S0"
closure = "main"
unlock = "M0"

[[module]]
path = "fforest-demo"
layer = "K1"
closure = "main"
unlock = "M0"
"#;
    fs::write(root.join("registries/layers.toml"), layers_toml).unwrap();

    for (rel, body) in files {
        let p = root.join(rel);
        if let Some(parent) = p.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        fs::write(&p, body).unwrap();
    }
    root
}

const SAMPLE_KERNELS: &str = r#"
[[kernel]]
id = "demo-bp"
philox = 100
class = "BitwisePortable"
isa_math = false
simd = false
parallel_reduction = false
cost_ns_per_unit = 10

[[kernel]]
id = "demo-per-isa"
philox = 101
class = "DeterministicPerIsa"
isa_math = true
simd = false
parallel_reduction = false
cost_ns_per_unit = 10
"#;

const DEMO_CARGO: &str = r#"
[package]
name = "fforest-demo"
version = "0.0.0"
edition = "2024"

[dependencies]
fforest-core = { path = "../fforest-core" }
"#;

mod check_det {
    use super::*;

    #[test]
    fn planted_f64_sin_246() {
        let root = scratch_tree(
            "f64_sin",
            SAMPLE_KERNELS,
            &[
                ("crates/fforest-demo/Cargo.toml", DEMO_CARGO),
                (
                    "crates/fforest-demo/src/lib.rs",
                    "// kernel: demo-bp\npub fn run(x: f64) -> f64 {\n    f64::sin(x)\n}\n",
                ),
            ],
        );
        let o = check(&root).unwrap();
        let _ = fs::remove_dir_all(&root);
        assert_eq!(o.findings.len(), 1, "expected 1 finding, got {:?}", o.findings);
        assert_eq!(o.findings[0].file, "crates/fforest-demo/src/lib.rs");
        assert_eq!(o.findings[0].line, 3);
        assert_eq!(o.findings[0].kernel, "demo-bp");
        assert!(format!("{}", o.findings[0]).contains("FFOREST-REF-246"));
    }

    #[test]
    fn undeclared_dependency_246() {
        let root = scratch_tree(
            "undecl_dep",
            SAMPLE_KERNELS,
            &[
                ("crates/fforest-demo/Cargo.toml", DEMO_CARGO),
                (
                    "crates/fforest-demo/src/lib.rs",
                    "pub fn call() { let _ = KernelId::new(\"ghost-kernel\"); }\n",
                ),
            ],
        );
        let o = check(&root).unwrap();
        let _ = fs::remove_dir_all(&root);
        assert!(
            o.findings
                .iter()
                .any(|f| f.kernel == "ghost-kernel" && format!("{f}").contains("FFOREST-REF-246")),
            "expected 246 for undeclared kernel, got {:?}",
            o.findings
        );
    }

    #[test]
    fn banned_set_covered() {
        // One planted call per banned family (f32 and f64): trig, hyperbolic, exp, log, powf/powi,
        // sin_cos, cbrt, hypot, mul_add.
        let families: &[(&str, &str)] = &[
            ("trig_f64", "f64::sin(x)"),
            ("trig_f32", "f32::cos(y)"),
            ("hyp_f64", "f64::sinh(x)"),
            ("hyp_f32", "f32::tanh(y)"),
            ("exp_f64", "x.exp()"),
            ("log_f32", "y.ln()"),
            ("powf_f64", "x.powf(2.0)"),
            ("powi_f32", "y.powi(3)"),
            ("sin_cos", "x.sin_cos()"),
            ("cbrt", "f64::cbrt(x)"),
            ("hypot", "x.hypot(1.0)"),
            ("mul_add", "x.mul_add(2.0, 1.0)"),
        ];
        for (tag, expr) in families {
            let src = format!("// kernel: demo-bp\npub fn f(x: f64, y: f32) {{ let _ = {expr}; }}\n");
            let root = scratch_tree(
                tag,
                SAMPLE_KERNELS,
                &[
                    ("crates/fforest-demo/Cargo.toml", DEMO_CARGO),
                    ("crates/fforest-demo/src/lib.rs", &src),
                ],
            );
            let o = check(&root).unwrap();
            let _ = fs::remove_dir_all(&root);
            assert!(
                !o.findings.is_empty(),
                "banned family `{tag}` (`{expr}`) must refuse 246"
            );
        }
    }

    #[test]
    fn each_banned_method_246() {
        for &m in &BANNED_METHODS {
            let src = format!("// kernel: demo-bp\npub fn f(x: f64) {{ let _ = f64::{m}(x); }}\n");
            let root = scratch_tree(
                &format!("m_{m}"),
                SAMPLE_KERNELS,
                &[
                    ("crates/fforest-demo/Cargo.toml", DEMO_CARGO),
                    ("crates/fforest-demo/src/lib.rs", &src),
                ],
            );
            let o = check(&root).unwrap();
            let _ = fs::remove_dir_all(&root);
            assert!(
                !o.findings.is_empty(),
                "banned method `{m}` must refuse 246"
            );
        }
    }

    #[test]
    fn planted_powf_via_alias_246() {
        // Test BOTH direct `use f64::powf as my_pow;` AND cross-module `pub use` re-export!
        let root = scratch_tree(
            "alias_powf",
            SAMPLE_KERNELS,
            &[
                ("crates/fforest-demo/Cargo.toml", DEMO_CARGO),
                (
                    "crates/fforest-demo/src/reexp.rs",
                    "pub use f64::powf as exported_pow;\n",
                ),
                (
                    "crates/fforest-demo/src/lib.rs",
                    "mod reexp;\nuse crate::reexp::exported_pow;\n// kernel: demo-bp\npub fn run(x: f64) -> f64 {\n    exported_pow(x, 2.0)\n}\n",
                ),
            ],
        );
        let o = check(&root).unwrap();
        let _ = fs::remove_dir_all(&root);
        assert!(
            o.findings
                .iter()
                .any(|f| f.file == "crates/fforest-demo/src/lib.rs" && f.line == 5 && f.message.contains("powf")),
            "powf via pub use re-export must refuse 246, got {:?}",
            o.findings
        );
    }

    #[test]
    fn undeclared_kernel_call_246() {
        let root = scratch_tree(
            "undecl_kcall",
            SAMPLE_KERNELS,
            &[
                ("crates/fforest-demo/Cargo.toml", DEMO_CARGO),
                (
                    "crates/fforest-demo/src/lib.rs",
                    "pub fn run() { let _ = KernelRef::new(\"unlisted-growth-kernel\"); }\n",
                ),
            ],
        );
        let o = check(&root).unwrap();
        let _ = fs::remove_dir_all(&root);
        assert!(
            o.findings
                .iter()
                .any(|f| f.kernel == "unlisted-growth-kernel"),
            "undeclared KernelRef must refuse 246, got {:?}",
            o.findings
        );
    }

    #[test]
    fn undeclared_crate_edge_246() {
        let bad_cargo = r#"
[package]
name = "fforest-demo"
version = "0.0.0"
edition = "2024"

[dependencies]
fforest-core = { path = "../fforest-core" }
rogue_math = "1.0"
"#;
        let root = scratch_tree(
            "undecl_crate",
            SAMPLE_KERNELS,
            &[
                ("crates/fforest-demo/Cargo.toml", bad_cargo),
                (
                    "crates/fforest-demo/src/lib.rs",
                    "// kernel: demo-bp\nuse rogue_math::fast_sin;\npub fn run(x: f64) -> f64 { fast_sin(x) }\n",
                ),
            ],
        );
        let o = check(&root).unwrap();
        let _ = fs::remove_dir_all(&root);
        assert!(
            o.findings
                .iter()
                .any(|f| f.message.contains("rogue_math") && f.kernel == "demo-bp"),
            "undeclared crate edge must refuse 246, got {:?}",
            o.findings
        );
    }

    #[test]
    fn lift_det_allowed() {
        let root = scratch_tree(
            "lift_det_ok",
            SAMPLE_KERNELS,
            &[
                ("crates/fforest-core/Cargo.toml", "[package]\nname = \"fforest-core\"\n"),
                (
                    "crates/fforest-core/src/lift/det.rs",
                    "pub fn sin(x: f64) -> f64 { x.mul_add(1.0, 0.0) }\n",
                ),
                ("crates/fforest-demo/Cargo.toml", DEMO_CARGO),
                (
                    "crates/fforest-demo/src/lib.rs",
                    "// kernel: demo-bp\nuse fforest_core::lift::det;\npub fn run(x: f64) -> f64 { det::sin(x) }\n",
                ),
            ],
        );
        let o = check(&root).unwrap();
        let _ = fs::remove_dir_all(&root);
        assert!(
            o.findings.is_empty(),
            "lift::det calls must pass check-det, got {:?}",
            o.findings
        );
    }

    #[test]
    fn scope_bitwise_portable_only() {
        let root = scratch_tree(
            "per_isa_scope",
            SAMPLE_KERNELS,
            &[
                ("crates/fforest-demo/Cargo.toml", DEMO_CARGO),
                (
                    "crates/fforest-demo/src/lib.rs",
                    "// kernel: demo-per-isa\npub fn run(x: f64) -> f64 { f64::sin(x) }\n",
                ),
            ],
        );
        let o = check(&root).unwrap();
        let _ = fs::remove_dir_all(&root);
        assert!(
            o.findings.is_empty(),
            "f64::sin reachable only from DeterministicPerIsa kernel must not be flagged: {:?}",
            o.findings
        );
    }

    #[test]
    fn clean_tree_exits_0() {
        let repo_root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .parent()
            .unwrap();
        let o = check(repo_root).unwrap();
        assert!(
            o.findings.is_empty(),
            "shipped tree must scan clean under check-det, got {:?}",
            o.findings
        );
        assert!(o.rows >= 3);
    }

    #[test]
    fn shipped_planted_fixtures_refuse_246() {
        let repo_root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .parent()
            .unwrap();
        for (fixture_id, expected_needle) in [
            ("det-f64-sin", "f64::sin"),
            ("det-undeclared-kernel", "unlisted-planted-kernel"),
        ] {
            let fx_dir = repo_root.join("tests/planted").join(fixture_id);
            let fx = crate::planted::load_fixture_dir(&fx_dir, fixture_id)
                .unwrap_or_else(|e| panic!("load fixture {fixture_id}: {e}"));
            assert_eq!(fx.expect.check, "check-det");
            assert_eq!(fx.expect.code, Some(246));
            assert_eq!(fx.expect.exit, 8);
            assert_eq!(fx.expect.needle.as_deref(), Some(expected_needle));

            let scratch = std::env::temp_dir().join(format!(
                "xtask_planted_det_{fixture_id}_{}_{}",
                std::process::id(),
                NEXT_DIR.fetch_add(1, Ordering::Relaxed)
            ));
            let _ = fs::remove_dir_all(&scratch);
            fs::create_dir_all(scratch.join("registries")).unwrap();
            fs::copy(
                repo_root.join("registries/kernels.toml"),
                scratch.join("registries/kernels.toml"),
            )
            .unwrap();
            fs::copy(
                repo_root.join("registries/layers.toml"),
                scratch.join("registries/layers.toml"),
            )
            .unwrap();
            // Copy fforest-ledger (minimal slice needed for overlay apply & scan).
            let ledger_src = scratch.join("crates/fforest-ledger/src");
            fs::create_dir_all(&ledger_src).unwrap();
            fs::copy(
                repo_root.join("crates/fforest-ledger/Cargo.toml"),
                scratch.join("crates/fforest-ledger/Cargo.toml"),
            )
            .unwrap();
            fs::copy(
                repo_root.join("crates/fforest-ledger/src/replay.rs"),
                ledger_src.join("replay.rs"),
            )
            .unwrap();

            crate::planted::apply(&fx, &scratch, &Vec::new()).expect("apply planted fixture");
            let o = check(&scratch).expect("run check-det on planted fixture");
            let _ = fs::remove_dir_all(&scratch);
            assert!(
                o.findings.iter().any(|f| {
                    let s = format!("{f}");
                    s.contains("FFOREST-REF-246") && s.contains(expected_needle)
                }),
                "planted fixture `{fixture_id}` must refuse 246 with `{expected_needle}`, got {:?}",
                o.findings
            );
        }
    }
}
