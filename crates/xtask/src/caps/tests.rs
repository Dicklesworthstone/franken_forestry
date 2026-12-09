//! BD-013 unit tests: in-memory fixture workspaces evaluated against the real `registries/layers.toml` and the real
//! `franken-stack.lock` rows (fixture rows replace a real row of the same id, or add one).

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use super::*;
use crate::layers::{Dep, DepKind, Target};
use crate::stack::{ClosureId, Pin, Posture};

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn row(id: &str, crates: &[&str], confined_to: &[&str]) -> FoundationRow {
    FoundationRow {
        id: id.into(),
        repo: id.to_lowercase(),
        posture: Posture::Consume,
        closure: Some(ClosureId::Main),
        pin: Pin::CratesIo {
            exact: "=1.0.0".into(),
        },
        crates: crates.iter().map(|c| (*c).to_owned()).collect(),
        features: vec![],
        confined_to: confined_to.iter().map(|c| (*c).to_owned()).collect(),
        licence_text_header: "MIT License".into(),
        licence_ruling: None,
        admitted: None,
        exit_condition: "permanent".into(),
    }
}

/// A fixture: packages, their files, fixture stack rows and the main workspace's lock dependencies.
#[derive(Default, Clone)]
struct Fx {
    files: BTreeMap<String, String>,
    packages: Vec<Package>,
    rows: Vec<FoundationRow>,
    lock: BTreeMap<String, BTreeSet<String>>,
}

impl Fx {
    /// A package `name` with normal dependencies `deps`; `files` are relative to `crates/<name>/` (`src/lib.rs` is the
    /// lib target, `tests/*.rs` test targets, `build.rs` a custom-build target).
    fn krate(mut self, name: &str, deps: &[&str], files: &[(&str, &str)]) -> Fx {
        let mut targets = vec![Target {
            name: name.replace('-', "_"),
            kind: TargetKind::Lib,
            src: format!("crates/{name}/src/lib.rs"),
        }];
        for (rel, text) in files {
            let src = format!("crates/{name}/{rel}");
            self.files.insert(src.clone(), (*text).to_owned());
            if let Some(stem) = rel
                .strip_prefix("tests/")
                .and_then(|r| r.strip_suffix(".rs"))
            {
                targets.push(Target {
                    name: stem.to_owned(),
                    kind: TargetKind::Test,
                    src,
                });
            } else if *rel == "build.rs" {
                targets.push(Target {
                    name: "build-script-build".to_owned(),
                    kind: TargetKind::CustomBuild,
                    src,
                });
            }
        }
        self.packages.push(Package {
            name: name.to_owned(),
            manifest: format!("crates/{name}/Cargo.toml"),
            deps: deps
                .iter()
                .map(|d| Dep {
                    package: (*d).to_owned(),
                    extern_name: d.replace('-', "_"),
                    kind: DepKind::Normal,
                })
                .collect(),
            targets,
        });
        self
    }

    fn row(mut self, r: FoundationRow) -> Fx {
        self.rows.push(r);
        self
    }

    fn lock(mut self, name: &str, deps: &[&str]) -> Fx {
        self.lock.insert(
            name.to_owned(),
            deps.iter().map(|d| (*d).to_owned()).collect(),
        );
        self
    }

    fn run(&self) -> Outcome {
        let registry = layers::load_registry(&repo()).expect("registries/layers.toml");
        let mut rows = runtime_ids::load_rows(&repo()).expect("franken-stack.lock");
        rows.retain(|r| !self.rows.iter().any(|f| f.id == r.id));
        rows.extend(self.rows.iter().cloned());
        let locks = BTreeMap::from([(String::new(), self.lock.clone())]);
        let read = |p: &str| self.files.get(p).cloned();
        evaluate(
            &Inputs {
                registry: &registry,
                packages: &self.packages,
                rows: &rows,
                locks: &locks,
            },
            &read,
        )
    }
}

/// A one-module crate: `<name>/src/lib.rs` declares `pub mod <module>;` whose text is `src`.
fn module(name: &str, deps: &[&str], module: &str, src: &str) -> Fx {
    Fx::default().krate(
        name,
        deps,
        &[
            ("src/lib.rs", &format!("pub mod {module};\n")),
            (&format!("src/{module}.rs"), src),
        ],
    )
}

fn growth(deps: &[&str], src: &str) -> Fx {
    module("fforest-growth", deps, "families", src)
}

/// The finding for canonical `path`, asserting its layer and that some rule starts with `rule`.
fn refused<'a>(o: &'a Outcome, path: &str, layer: &str, rule: &str) -> &'a Finding {
    let f = o
        .findings
        .iter()
        .find(|f| f.path == path)
        .unwrap_or_else(|| panic!("no finding for `{path}`: {:#?}", o.findings));
    assert_eq!(f.layer, layer, "{f}");
    assert!(f.rules.iter().any(|r| r.starts_with(rule)), "{f}");
    assert!(
        f.to_string()
            .starts_with("FFOREST-REF-516 CxOutsideRuntime: "),
        "{f}"
    );
    f
}

fn clean(o: &Outcome) {
    assert!(o.findings.is_empty(), "{:#?}", o.findings);
    assert!(o.occurrences > 0, "nothing resolved");
}

// ------------------------------------------------------------------------------------------------ runtime-only

#[test]
fn asupersync_cx_in_market_refused() {
    let o = module(
        "fforest-market",
        &["asupersync"],
        "market",
        "pub fn clear(cx: &asupersync::Cx) {}\n",
    )
    .run();
    let f = refused(&o, "asupersync::Cx", "K2", "runtime-only");
    assert_eq!(f.module, "fforest-market::market");
    assert!(
        f.rules.iter().any(|r| r.starts_with("confined:FF-AS-00")),
        "{f}"
    );
}

#[test]
fn asupersync_alias_refused() {
    let o = growth(
        &["asupersync"],
        "use asupersync as a;\npub fn f(cx: &a::Cx) {}\n",
    )
    .run();
    let f = refused(&o, "asupersync::Cx", "K1", "runtime-only");
    assert_eq!((f.written.as_str(), f.line), ("a::Cx", 2));
    refused(&o, "asupersync", "K1", "runtime-only");
}

#[test]
fn open_child_region_outside_runtime_refused() {
    let o = growth(
        &["fforest-runtime"],
        "pub fn f() { fforest_runtime::open_child_region(); }\n",
    )
    .run();
    refused(
        &o,
        "fforest-runtime::open_child_region",
        "K1",
        "runtime-only",
    );
}

#[test]
fn rand_in_growth_refused() {
    let o = growth(&["rand"], "pub fn f() -> u32 { rand::random() }\n").run();
    refused(&o, "rand::random", "K1", "runtime-only");
}

#[test]
fn rand_core_osrng_refused() {
    let o = growth(
        &["rand_core"],
        "use rand_core::OsRng;\npub fn f() { let _ = OsRng; }\n",
    )
    .run();
    refused(&o, "rand_core::OsRng", "K1", "runtime-only");
}

#[test]
fn getrandom_refused() {
    let o = growth(
        &["getrandom"],
        "pub fn f(b: &mut [u8]) { getrandom::getrandom(b).unwrap(); }\n",
    )
    .run();
    refused(&o, "getrandom::getrandom", "K1", "runtime-only");
}

#[test]
fn fastrand_alias_refused() {
    let o = growth(
        &["fastrand"],
        "use fastrand as fr;\npub fn f() -> u32 { fr::u32(..) }\n",
    )
    .run();
    let f = refused(&o, "fastrand::u32", "K1", "runtime-only");
    assert_eq!(f.written, "fr::u32");
}

// ------------------------------------------------------------------------------------------------ clock

#[test]
fn systemtime_now_in_ingest_sources_refused() {
    let o = module(
        "fforest-ingest",
        &[],
        "sources",
        "pub fn stamp() { let _ = std::time::SystemTime::now(); }\n",
    )
    .run();
    let f = refused(&o, "std::time::SystemTime::now", "V", "clock");
    assert_eq!(f.module, "fforest-ingest::sources");
}

#[test]
fn instant_now_alias_refused() {
    let o = growth(
        &[],
        "use std::time::Instant as I;\npub fn f() { let _ = I::now(); }\n",
    )
    .run();
    let f = refused(&o, "std::time::Instant::now", "K1", "clock");
    assert_eq!(f.written, "I::now");
}

// ------------------------------------------------------------------------------------------------ threads

#[test]
fn thread_spawn_in_growth_refused() {
    let o = growth(&[], "pub fn f() { std::thread::spawn(|| {}); }\n").run();
    refused(&o, "std::thread::spawn", "K1", "runtime-only");
}

#[test]
fn thread_builder_spawn_refused() {
    let o = growth(
        &[],
        "pub fn f() { std::thread::Builder::new().spawn(|| {}).unwrap(); }\n",
    )
    .run();
    refused(&o, "std::thread::Builder::new", "K1", "runtime-only");
}

#[test]
fn thread_builder_type_refused() {
    let o = growth(&[], "pub struct S {\n    b: std::thread::Builder,\n}\n").run();
    let f = refused(&o, "std::thread::Builder", "K1", "runtime-only");
    assert_eq!(f.line, 2);
}

#[test]
fn thread_builder_alias_refused() {
    let o = growth(
        &[],
        "use std::thread::Builder as B;\npub fn f() -> B { B::new() }\n",
    )
    .run();
    refused(&o, "std::thread::Builder::new", "K1", "runtime-only");
    refused(&o, "std::thread::Builder", "K1", "runtime-only");
}

#[test]
fn thread_scope_refused() {
    let o = growth(
        &[],
        "pub fn f() { std::thread::scope(|s| { let _ = s; }); }\n",
    )
    .run();
    refused(&o, "std::thread::scope", "K1", "runtime-only");
}

#[test]
fn thread_scope_in_runtime_passes() {
    let o = module(
        "fforest-runtime",
        &[],
        "pool",
        "pub fn f() { std::thread::scope(|s| { let _ = s; }); }\n",
    )
    .run();
    clean(&o);
}

// ------------------------------------------------------------------------------------------------ process

#[test]
fn command_in_growth_refused() {
    let o = growth(&[], "pub fn f() { std::process::Command::new(\"x\"); }\n").run();
    refused(&o, "std::process::Command::new", "K1", "process");
}

#[test]
fn command_via_reexport_refused() {
    let o = Fx::default()
        .krate(
            "fforest-growth",
            &[],
            &[
                ("src/lib.rs", "mod helper;\npub mod families;\n"),
                ("src/helper.rs", "pub use std::process::Command;\n"),
                (
                    "src/families.rs",
                    "use crate::helper::Command;\npub fn f() { Command::new(\"x\"); }\n",
                ),
            ],
        )
        .run();
    let f = refused(&o, "std::process::Command::new", "K1", "process");
    assert_eq!(
        (f.module.as_str(), f.written.as_str()),
        ("fforest-growth::families", "Command::new")
    );
}

// ------------------------------------------------------------------------------------------------ S0/K I/O

#[test]
fn env_var_in_growth_families_refused() {
    let o = growth(&[], "pub fn f() { let _ = std::env::var(\"X\"); }\n").run();
    let f = refused(&o, "std::env::var", "K1", "s0k-io");
    assert_eq!(f.module, "fforest-growth::families");
}

#[test]
fn env_read_outside_cfg_test_refused() {
    let o = growth(
        &[],
        "use std::env;\npub fn f() -> Option<String> { env::var(\"X\").ok() }\n",
    )
    .run();
    refused(&o, "std::env::var", "K1", "s0k-io");
    refused(&o, "std::env", "K1", "s0k-io");
}

#[test]
fn fs_read_in_claim_refused() {
    let o = module(
        "fforest-claim",
        &[],
        "load",
        "pub fn f() -> Vec<u8> { std::fs::read(\"x\").unwrap() }\n",
    )
    .run();
    refused(&o, "std::fs::read", "K0", "s0k-io");
}

#[test]
fn net_in_landbase_refused() {
    let o = module(
        "fforest-landbase",
        &[],
        "fetch",
        "pub fn f() { let _ = std::net::TcpStream::connect(\"a:1\"); }\n",
    )
    .run();
    refused(&o, "std::net::TcpStream::connect", "K0", "s0k-io");
}

#[test]
fn test_only_network_refused() {
    let o = growth(
        &[],
        "#[cfg(test)]\nmod tests {\n    #[test]\n    fn t() {\n        let _ = std::net::TcpListener::bind(\"127.0.0.1:0\");\n    }\n}\n",
    )
    .run();
    let f = refused(&o, "std::net::TcpListener::bind", "K1", "s0k-io: network");
    assert_eq!(f.line, 5);
}

#[test]
fn production_fixture_io_refused() {
    let o = growth(
        &[],
        "pub fn load() -> Vec<u8> {\n    std::fs::read(\"tests/fixtures/x\").unwrap()\n}\n",
    )
    .run();
    refused(
        &o,
        "std::fs::read",
        "K1",
        "s0k-io: file I/O in S0/K production code",
    );
}

// ------------------------------------------------------------------------------------------------ fixture predicate

fn in_test(body: &str) -> String {
    format!("#[cfg(test)]\nmod tests {{\n    #[test]\n    fn t() {{\n        {body}\n    }}\n}}\n")
}

#[test]
fn cfg_test_fixture_file_passes() {
    clean(&growth(&[], &in_test("let _ = std::fs::read(concat!(env!(\"CARGO_MANIFEST_DIR\"), \"/tests/fixtures/x\"));")).run());
}

#[test]
fn cfg_test_manifest_dir_fixture_passes() {
    let body = "let _ = std::fs::read(std::path::Path::new(env!(\"CARGO_MANIFEST_DIR\")).join(\"tests/fixtures/x\"));";
    clean(&growth(&[], &in_test(body)).run());
}

#[test]
fn cfg_test_relative_literal_passes() {
    clean(
        &growth(
            &[],
            &in_test("let _ = std::fs::read(\"tests/fixtures/x\");"),
        )
        .run(),
    );
}

#[test]
fn cfg_test_env_read_passes() {
    clean(&growth(&[], &in_test("let _ = std::env::var(\"X\");")).run());
}

#[test]
fn cfg_test_dotdot_path_refused() {
    let o = growth(&[], &in_test("let _ = std::fs::read(\"../x\");")).run();
    refused(
        &o,
        "std::fs::read",
        "K1",
        "s0k-io: not a local fixture file",
    );
}

#[test]
fn cfg_test_absolute_path_refused() {
    let o = growth(&[], &in_test("let _ = std::fs::read(\"/tmp/x\");")).run();
    refused(
        &o,
        "std::fs::read",
        "K1",
        "s0k-io: not a local fixture file",
    );
}

#[test]
fn cfg_test_computed_path_refused() {
    let o = growth(
        &[],
        &in_test("let n = 1; let _ = std::fs::read(format!(\"tests/{}\", n));"),
    )
    .run();
    refused(
        &o,
        "std::fs::read",
        "K1",
        "s0k-io: not a local fixture file",
    );
}

#[test]
fn include_bytes_in_k1_passes() {
    let o = growth(
        &[],
        "pub const X: &[u8] = include_bytes!(\"../tests/fixtures/x\");\npub const Y: &str = include_str!(\"/abs/y\");\n",
    )
    .run();
    assert!(o.findings.is_empty(), "{:#?}", o.findings);
}

#[test]
fn pub_cfg_test_item_refused() {
    let o = growth(
        &[],
        "#[cfg(test)]\npub fn helper() -> Vec<u8> {\n    std::fs::read(\"tests/fixtures/x\").unwrap()\n}\n",
    )
    .run();
    refused(
        &o,
        "std::fs::read",
        "K1",
        "s0k-io: file I/O in a pub #[cfg(test)] item",
    );
    // A pub helper inside a private test module is not private either.
    let o = growth(
        &[],
        "#[cfg(test)]\nmod tests {\n    pub fn helper() -> Vec<u8> {\n        std::fs::read(\"tests/fixtures/x\").unwrap()\n    }\n}\n",
    )
    .run();
    refused(&o, "std::fs::read", "K1", "s0k-io: file I/O in a pub");
}

#[test]
fn out_of_line_cfg_test_module_and_test_target_are_test_scope() {
    // `#[cfg(test)] mod tests;` carries the scope into tests.rs; an integration test target is test code.
    let o = Fx::default()
        .krate(
            "fforest-growth",
            &[],
            &[
                ("src/lib.rs", "#[cfg(test)]\nmod tests;\n"),
                ("src/tests.rs", "use std::fs;\n#[test]\nfn t() { let _ = fs::read(\"tests/fixtures/a\"); }\n"),
                ("tests/e2e.rs", "#[test]\nfn e() { let _ = std::fs::read(\"tests/fixtures/b\"); let _ = std::env::var(\"Y\"); }\n"),
            ],
        )
        .run();
    clean(&o);
}

// ------------------------------------------------------------------------------------------------ clean exceptions

#[test]
fn runtime_uses_asupersync_and_spawn_passes() {
    let o = module(
        "fforest-runtime",
        &["asupersync"],
        "exec",
        "use asupersync::Cx;\npub fn f(_: &Cx) { std::thread::spawn(|| {}); let _ = std::time::Instant::now(); }\n",
    )
    .run();
    clean(&o);
}

#[test]
fn ingest_clock_now_passes() {
    clean(
        &module(
            "fforest-ingest",
            &[],
            "clock",
            "pub fn now() { let _ = std::time::SystemTime::now(); }\n",
        )
        .run(),
    );
}

#[test]
fn ingest_mirror_command_passes() {
    clean(
        &module(
            "fforest-ingest",
            &[],
            "mirror",
            "pub fn f() { std::process::Command::new(\"git\"); }\n",
        )
        .run(),
    );
}

#[test]
fn xtask_command_and_clock_passes() {
    let o = Fx::default()
        .krate(
            "xtask",
            &[],
            &[(
                "src/lib.rs",
                "use std::process::Command;\npub fn f() { Command::new(\"cargo\"); let _ = std::time::Instant::now(); let _ = std::fs::read(\"x\"); let _ = std::env::var(\"Y\"); }\n",
            )],
        )
        .run();
    clean(&o);
}

#[test]
fn testpit_clock_passes() {
    let o = module(
        "fforest-verify",
        &[],
        "testpit",
        "pub fn f() { let _ = std::time::Instant::now(); std::process::Command::new(\"x\"); }\n",
    )
    .run();
    clean(&o);
}

#[test]
fn s1_ledger_fs_passes() {
    clean(
        &module(
            "fforest-ledger",
            &[],
            "store",
            "pub fn f(p: &std::path::Path) { let _ = std::fs::read(p); }\n",
        )
        .run(),
    );
}

#[test]
fn report_names_path_and_layer() {
    let o = growth(
        &[],
        "use std::time::SystemTime as Clock;\n\npub fn f() { let _ = Clock::now(); }\n",
    )
    .run();
    let f = refused(&o, "std::time::SystemTime::now", "K1", "clock");
    let line = f.to_string();
    for want in [
        "FFOREST-REF-516 CxOutsideRuntime: crates/fforest-growth/src/families.rs:3:",
        "`std::time::SystemTime::now` (written `Clock::now`)",
        "in fforest-growth::families (K1)",
        "clock:",
    ] {
        assert!(line.contains(want), "{line} lacks {want}");
    }
    let v = p8::decode(&json_report(&o)).unwrap();
    let fs = v.get("findings").and_then(p8::Value::as_array).unwrap();
    assert_eq!(fs[0].get("layer").and_then(p8::Value::as_str), Some("K1"));
    assert_eq!(fs[0].get("code"), Some(&p8::Value::Int(516)));
}

// ------------------------------------------------------------------------------------------------ entropy providers

#[test]
fn random_state_in_growth_refused() {
    let o = growth(
        &[],
        "use std::collections::hash_map::RandomState;\npub type H = std::hash::RandomState;\npub fn f() -> RandomState { RandomState::new() }\n",
    )
    .run();
    refused(
        &o,
        "std::collections::hash_map::RandomState",
        "K1",
        "entropy-provider",
    );
    refused(&o, "std::hash::RandomState", "K1", "entropy-provider");
    refused(
        &o,
        "std::collections::hash_map::RandomState::new",
        "K1",
        "entropy-provider",
    );
}

fn ahash_like() -> Fx {
    growth(
        &["ahash-like"],
        "pub fn f() { let _ = ahash_like::RandomState::new(); }\n",
    )
    .lock("ahash-like", &["getrandom"])
    .lock("getrandom", &[])
}

#[test]
fn getrandom_dependent_refused() {
    refused(
        &ahash_like().run(),
        "ahash-like::RandomState::new",
        "K1",
        "entropy-provider",
    );
}

#[test]
fn admitted_provider_passes() {
    clean(
        &ahash_like()
            .row(row("FF-AH-00", &["ahash-like"], &[]))
            .run(),
    );
}

#[test]
fn ff_as_00_lock_set_provider_passes() {
    clean(&ahash_like().lock("asupersync", &["ahash-like"]).run());
}

// ------------------------------------------------------------------------------------------------ build scripts

#[test]
fn build_rs_in_core_refused() {
    let o = Fx::default()
        .krate(
            "fforest-core",
            &[],
            &[("src/lib.rs", ""), ("build.rs", "fn main() {}\n")],
        )
        .run();
    let f = refused(&o, "fforest-core::build-script-build", "S0", "build-script");
    assert_eq!(f.file, "crates/fforest-core/build.rs");
}

#[test]
fn custom_build_target_in_claim_refused() {
    let mut fx = Fx::default().krate(
        "fforest-claim",
        &[],
        &[("src/lib.rs", ""), ("gen.rs", "fn main() {}\n")],
    );
    fx.packages[0].targets.push(Target {
        name: "build-script-gen".into(),
        kind: TargetKind::CustomBuild,
        src: "fforest-claim/gen.rs".into(),
    });
    refused(
        &fx.run(),
        "fforest-claim::build-script-gen",
        "K0",
        "build-script",
    );
}

#[test]
fn build_rs_in_ingest_passes() {
    let o = Fx::default()
        .krate(
            "fforest-ingest",
            &[],
            &[
                ("src/lib.rs", "pub fn f() {}\nfn g() { f(); }\n"),
                ("build.rs", "fn main() {}\n"),
            ],
        )
        .run();
    assert!(o.findings.is_empty(), "{:#?}", o.findings);
}

// ------------------------------------------------------------------------------------------------ capability paths

const CLAIM_CAP: &str = "pub struct TransformCap;\npub struct CalibrationEvidence;\npub struct VerifiedHumanAct;\n\
impl TransformCap {\n    pub fn assertion() -> Self { TransformCap }\n    pub fn leaf() -> Self { TransformCap }\n}\n\
impl CalibrationEvidence {\n    pub fn verified() -> Self { CalibrationEvidence }\n}\n\
impl VerifiedHumanAct {\n    pub fn verified() -> Self { VerifiedHumanAct }\n}\n";

/// fforest-claim (cap types re-exported at its root) plus a crate `name` whose module `module` holds `src`.
fn claim_and(name: &str, module: &str, src: &str) -> Fx {
    Fx::default()
        .krate(
            "fforest-claim",
            &[],
            &[
                ("src/lib.rs", "pub mod cap;\npub use cap::{CalibrationEvidence, TransformCap, VerifiedHumanAct};\n"),
                ("src/cap.rs", CLAIM_CAP),
            ],
        )
        .krate(
            name,
            &["fforest-claim"],
            &[
                ("src/lib.rs", &format!("pub mod {module};\n")),
                (&format!("src/{module}.rs"), src),
            ],
        )
}

const CE: &str = "pub fn f() { let _ = fforest_claim::CalibrationEvidence::verified(); }\n";
const VHA: &str = "pub fn f() { let _ = fforest_claim::VerifiedHumanAct::verified(); }\n";
const LEAF: &str = "pub fn f() { let _ = fforest_claim::TransformCap::leaf(); }\n";

#[test]
fn calibration_evidence_verified_in_ledger_passes() {
    clean(&claim_and("fforest-ledger", "calib", CE).run());
}

#[test]
fn calibration_evidence_verified_in_verify_passes() {
    clean(&claim_and("fforest-verify", "scores", CE).run());
}

#[test]
fn calibration_evidence_verified_in_growth_refused() {
    let o = claim_and("fforest-growth", "families", CE).run();
    let f = refused(
        &o,
        "fforest-claim::cap::CalibrationEvidence::verified",
        "K1",
        "capability-path",
    );
    assert_eq!(f.written, "fforest_claim::CalibrationEvidence::verified");
}

#[test]
fn verified_human_act_in_cli_refused() {
    refused(
        &claim_and("fforest-cli", "act", VHA).run(),
        "fforest-claim::cap::VerifiedHumanAct::verified",
        "U",
        "capability-path",
    );
}

#[test]
fn verified_called_in_claim_non_test_refused() {
    let o = Fx::default()
        .krate(
            "fforest-claim",
            &[],
            &[
                ("src/lib.rs", "pub mod cap;\npub mod mint;\npub use cap::CalibrationEvidence;\n"),
                ("src/cap.rs", CLAIM_CAP),
                ("src/mint.rs", "pub fn m() -> crate::CalibrationEvidence { crate::CalibrationEvidence::verified() }\n"),
            ],
        )
        .run();
    let f = refused(
        &o,
        "fforest-claim::cap::CalibrationEvidence::verified",
        "K0",
        "capability-path",
    );
    assert_eq!(f.module, "fforest-claim::mint");
    // The local, unqualified form in the defining module resolves too.
    let o = Fx::default()
        .krate(
            "fforest-claim",
            &[],
            &[
                ("src/lib.rs", "pub mod cap;\n"),
                ("src/cap.rs", &format!("{CLAIM_CAP}pub fn m() -> CalibrationEvidence {{ CalibrationEvidence::verified() }}\n")),
            ],
        )
        .run();
    refused(
        &o,
        "fforest-claim::cap::CalibrationEvidence::verified",
        "K0",
        "capability-path",
    );
}

#[test]
fn transform_cap_leaf_in_ingest_passes() {
    clean(&claim_and("fforest-ingest", "sources", LEAF).run());
}

#[test]
fn transform_cap_leaf_in_ledger_passes() {
    clean(&claim_and("fforest-ledger", "claims", LEAF).run());
}

#[test]
fn transform_cap_leaf_in_landbase_coverage_passes() {
    clean(&claim_and("fforest-landbase", "coverage", LEAF).run());
}

#[test]
fn transform_cap_leaf_in_landbase_view_refused() {
    let o = claim_and("fforest-landbase", "view", LEAF).run();
    let f = refused(
        &o,
        "fforest-claim::cap::TransformCap::leaf",
        "K0",
        "capability-path",
    );
    assert_eq!(f.module, "fforest-landbase::view");
}

#[test]
fn transform_cap_leaf_via_reexport_refused() {
    let o = claim_and(
        "fforest-growth",
        "families",
        "mod util {\n    pub use fforest_claim::TransformCap as Cap;\n}\npub fn f() { let _ = util::Cap::leaf(); }\n",
    )
    .run();
    let f = refused(
        &o,
        "fforest-claim::cap::TransformCap::leaf",
        "K1",
        "capability-path",
    );
    assert_eq!(f.written, "util::Cap::leaf");
}

#[test]
fn transform_cap_assertion_anywhere_passes() {
    clean(
        &claim_and(
            "fforest-growth",
            "families",
            "pub fn f() { let _ = fforest_claim::TransformCap::assertion(); }\n",
        )
        .run(),
    );
}

#[test]
fn verified_human_act_in_ledger_humanact_passes() {
    clean(&claim_and("fforest-ledger", "humanact", VHA).run());
}

#[test]
fn verified_human_act_in_ledger_witness_refused() {
    refused(
        &claim_and("fforest-ledger", "witness", VHA).run(),
        "fforest-claim::cap::VerifiedHumanAct::verified",
        "S1",
        "capability-path",
    );
}

#[test]
fn verified_human_act_in_verify_refused() {
    refused(
        &claim_and("fforest-verify", "scores", VHA).run(),
        "fforest-claim::cap::VerifiedHumanAct::verified",
        "K4",
        "capability-path",
    );
}

// ------------------------------------------------------------------------------------------------ confinement

#[test]
fn fsqlite_in_ingest_sources_passes() {
    clean(
        &module(
            "fforest-ingest",
            &["fsqlite"],
            "sources",
            "pub fn f(_: &fsqlite::Connection) {}\n",
        )
        .run(),
    );
}

#[test]
fn fsqlite_in_geo_gpkg_passes() {
    clean(
        &module(
            "fforest-geo",
            &["fsqlite"],
            "gpkg",
            "use fsqlite::Connection;\npub fn f(_: &Connection) {}\n",
        )
        .run(),
    );
}

#[test]
fn fsqlite_in_ingest_mirror_refused() {
    let o = module(
        "fforest-ingest",
        &["fsqlite"],
        "mirror",
        "pub fn f(_: &fsqlite::Connection) {}\n",
    )
    .run();
    let f = refused(&o, "fsqlite::Connection", "V", "confined:FF-SQL-00");
    assert!(
        f.to_string()
            .contains("fforest-geo::gpkg, fforest-ingest::sources"),
        "{f}"
    );
}

fn nix_ed() -> Vec<FoundationRow> {
    vec![
        row("FF-NIX-00", &["nix"], &["fforest-gym::peer"]),
        row(
            "FF-ED25519-00",
            &["ed25519-dalek"],
            &[
                "fforest-gym::arena",
                "fforest-ledger::witness",
                "fforest-ledger::humanact",
                "fforest-ledger::recovery_drill",
            ],
        ),
    ]
}

fn with_rows(fx: Fx, rows: Vec<FoundationRow>) -> Fx {
    rows.into_iter().fold(fx, Fx::row)
}

const NIX: &str = "pub fn f() { let _ = nix::unistd::getpid(); }\n";
const ED: &str = "use ed25519_dalek::VerifyingKey;\npub fn f(_: &VerifyingKey) {}\n";

#[test]
fn nix_in_gym_peer_passes() {
    clean(&with_rows(module("fforest-gym", &["nix"], "peer", NIX), nix_ed()).run());
}

#[test]
fn nix_in_gym_arena_refused() {
    let o = with_rows(module("fforest-gym", &["nix"], "arena", NIX), nix_ed()).run();
    refused(&o, "nix::unistd::getpid", "E", "confined:FF-NIX-00");
}

#[test]
fn ed25519_in_gym_arena_passes() {
    clean(
        &with_rows(
            module("fforest-gym", &["ed25519-dalek"], "arena", ED),
            nix_ed(),
        )
        .run(),
    );
}

#[test]
fn ed25519_in_ledger_witness_passes() {
    clean(
        &with_rows(
            module("fforest-ledger", &["ed25519-dalek"], "witness", ED),
            nix_ed(),
        )
        .run(),
    );
}

#[test]
fn ed25519_in_ledger_humanact_passes() {
    clean(
        &with_rows(
            module("fforest-ledger", &["ed25519-dalek"], "humanact", ED),
            nix_ed(),
        )
        .run(),
    );
}

#[test]
fn ed25519_in_recovery_drill_passes() {
    clean(
        &with_rows(
            module("fforest-ledger", &["ed25519-dalek"], "recovery_drill", ED),
            nix_ed(),
        )
        .run(),
    );
}

#[test]
fn ed25519_in_ledger_store_refused() {
    let o = with_rows(
        module("fforest-ledger", &["ed25519-dalek"], "store", ED),
        nix_ed(),
    )
    .run();
    let f = refused(
        &o,
        "ed25519-dalek::VerifyingKey",
        "S1",
        "confined:FF-ED25519-00",
    );
    assert_eq!(f.module, "fforest-ledger::store");
}

/// The plan's FF-NX-00 (B3D-WP-06a-114, parenthetical kept) and an FF-SCI-00 confined to named modules.
fn nx_sci() -> Vec<FoundationRow> {
    vec![
        row(
            "FF-NX-00",
            &["fnx-algorithms"],
            &[
                "fforest-woodflow (dispatch, post-GATE-WOOD-05)",
                "fforest-market::market::clearing (MinCostWelfare)",
            ],
        ),
        row("FF-SCI-00", &["fsci-*"], &["fforest-growth::fit"]),
    ]
}

const FNX: &str = "use fnx_algorithms::flow;\npub fn f() { flow::min_cost(); }\n";

#[test]
fn fnx_in_woodflow_passes() {
    clean(
        &with_rows(
            module("fforest-woodflow", &["fnx-algorithms"], "dispatch", FNX),
            nx_sci(),
        )
        .run(),
    );
}

#[test]
fn fnx_in_market_clearing_passes() {
    let o = with_rows(
        Fx::default().krate(
            "fforest-market",
            &["fnx-algorithms"],
            &[
                ("src/lib.rs", "pub mod market;\n"),
                ("src/market.rs", "pub mod clearing;\n"),
                ("src/market/clearing.rs", FNX),
            ],
        ),
        nx_sci(),
    )
    .run();
    clean(&o);
}

#[test]
fn fnx_algorithms_in_market_contracts_refused() {
    let o = with_rows(
        module("fforest-market", &["fnx-algorithms"], "contracts", FNX),
        nx_sci(),
    )
    .run();
    let f = refused(&o, "fnx-algorithms::flow", "K2", "confined:FF-NX-00");
    assert!(
        f.to_string()
            .contains("[fforest-woodflow, fforest-market::market::clearing]"),
        "{f}"
    );
    refused(
        &o,
        "fnx-algorithms::flow::min_cost",
        "K2",
        "confined:FF-NX-00",
    );
}

#[test]
fn fsci_outside_named_modules_refused() {
    let src = "pub fn f() { fsci_opt::minimize(); }\n";
    refused(
        &with_rows(growth(&["fsci-opt"], src), nx_sci()).run(),
        "fsci-opt::minimize",
        "K1",
        "confined:FF-SCI-00",
    );
    clean(
        &with_rows(
            module("fforest-growth", &["fsci-opt"], "fit", src),
            nx_sci(),
        )
        .run(),
    );
}

#[test]
fn confined_to_read_from_every_row() {
    let extra = row("FF-ZZ-00", &["zz-crate"], &["fforest-growth::zz"]);
    let src = "pub fn f() { zz_crate::go(); }\n";
    let o = growth(&["zz-crate"], src).row(extra.clone()).run();
    refused(&o, "zz-crate::go", "K1", "confined:FF-ZZ-00");
    clean(
        &module("fforest-growth", &["zz-crate"], "zz", src)
            .row(extra)
            .run(),
    );
    assert_eq!(
        confined_path("fforest-woodflow (dispatch, post-GATE-WOOD-05)"),
        "fforest-woodflow"
    );
}

// ------------------------------------------------------------------------------------------------ resolution details

#[test]
fn glob_through_super_and_bare_calls_resolve() {
    let o = Fx::default()
        .krate(
            "fforest-growth",
            &[],
            &[(
                "src/lib.rs",
                "use std::thread::spawn;\nuse std::time::*;\nmod inner {\n    use super::*;\n    pub fn f() { spawn(|| {}); let _ = SystemTime::now(); }\n}\n",
            )],
        )
        .run();
    let f = refused(&o, "std::thread::spawn", "K1", "runtime-only");
    assert!(
        o.findings
            .iter()
            .any(|g| g.module == "fforest-growth::inner" && g.path == "std::thread::spawn"),
        "{f}"
    );
    assert!(
        o.findings
            .iter()
            .any(|g| g.path == "std::time::SystemTime::now"),
        "{:#?}",
        o.findings
    );
}

#[test]
fn local_items_and_comments_do_not_resolve_to_std() {
    let o = growth(
        &[],
        "// std::thread::spawn(|| {});\npub struct Instant;\nimpl Instant { pub fn now() -> Self { Instant } }\n\
         pub fn f() { let _ = Instant::now(); let s = \"std::process::Command\"; let _ = s; }\n",
    )
    .run();
    assert!(o.findings.is_empty(), "{:#?}", o.findings);
}

#[test]
fn local_fixture_arg_forms() {
    let toks = |s: &str| {
        layers::lex(s)
            .into_iter()
            .map(|t| t.tok)
            .collect::<Vec<_>>()
    };
    for ok in [
        "\"tests/fixtures/a\"",
        "&\"a/b.toml\"",
        "concat!(env!(\"CARGO_MANIFEST_DIR\"), \"/tests/x\")",
        "std::path::PathBuf::from(env!(\"CARGO_MANIFEST_DIR\")).join(\"a\").join(\"b\")",
    ] {
        assert!(local_fixture_arg(&toks(ok)), "{ok}");
    }
    for bad in [
        "\"../x\"",
        "\"a/../../x\"",
        "\"/tmp/x\"",
        "p",
        "format!(\"a/{}\", n)",
        "env!(\"HOME\")",
        "concat!(\"/etc/\", \"x\")",
        "root().join(\"x\")",
    ] {
        assert!(!local_fixture_arg(&toks(bad)), "{bad}");
    }
}

#[test]
fn lock_deps_and_providers() {
    let lock = "version = 4\n\n[[package]]\nname = \"asupersync\"\nversion = \"0.7.0\"\ndependencies = [\n \"inner\",\n]\n\n\
[[package]]\nname = \"inner\"\nversion = \"1.0.0\"\ndependencies = [\n \"getrandom 0.2.15\",\n]\n\n\
[[package]]\nname = \"outer\"\nversion = \"1.0.0\"\ndependencies = [\"getrandom 0.3.1 (registry+https://github.com/rust-lang/crates.io-index)\"]\n\n\
[[package]]\nname = \"getrandom\"\nversion = \"0.2.15\"\n";
    let deps = lock_deps("Cargo.lock", lock.as_bytes()).unwrap();
    assert_eq!(deps["inner"], BTreeSet::from(["getrandom".to_owned()]));
    let rows = vec![row(
        "FF-AS-00",
        &["asupersync", "asupersync-*"],
        &["fforest-runtime"],
    )];
    // getrandom and inner sit in FF-AS-00's lock closure (asupersync -> inner -> getrandom); outer does not.
    assert_eq!(
        providers(&deps, &rows),
        BTreeSet::from(["outer".to_owned()])
    );
    let mut alone = deps.clone();
    alone.remove("asupersync");
    assert_eq!(
        providers(&alone, &rows),
        BTreeSet::from([
            "getrandom".to_owned(),
            "inner".to_owned(),
            "outer".to_owned()
        ])
    );
}

// ------------------------------------------------------------------------------------------------ property

/// xorshift64: a fixed-seed generator (no dependency).
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
}

/// The canonical paths a fixture reports.
fn reported(o: &Outcome) -> BTreeSet<String> {
    o.findings.iter().map(|f| f.path.clone()).collect()
}

#[test]
fn property_alias_and_reexport_chains_keep_reported_paths() {
    let imports = [
        ("std::process::Command", "@::new(\"x\");"),
        ("std::time::SystemTime", "let _ = @::now();"),
        ("std::thread::spawn", "@(|| {});"),
    ];
    let base_src = {
        let mut s = String::new();
        for (path, _) in imports {
            s.push_str(&format!("use {path};\n"));
        }
        s.push_str("pub fn f() {\n");
        for (path, call) in imports {
            let name = path.rsplit("::").next().unwrap();
            s.push_str(&format!("    {}\n", call.replace('@', name)));
        }
        s.push_str("}\n");
        s
    };
    let base = reported(
        &Fx::default()
            .krate("fforest-growth", &[], &[("src/lib.rs", &base_src)])
            .run(),
    );
    assert_eq!(base.len(), 4, "{base:?}");
    let mut rng = Rng(0x9e37_79b9_7f4a_7c15);
    for round in 0..40 {
        let mut s = String::new();
        let mut uses = String::new();
        let mut body = String::from("pub fn f() {\n");
        for (k, (path, call)) in imports.iter().enumerate() {
            // A chain of inline modules, each re-exporting the previous name under a fresh alias.
            let hops = rng.below(4) as usize;
            let mut prev = (*path).to_owned();
            for h in 0..hops {
                let alias = format!("A{k}x{h}x{}", rng.below(100));
                let target = if h == 0 {
                    prev.clone()
                } else if rng.below(2) == 0 {
                    format!("super::{prev}")
                } else {
                    format!("crate::{prev}")
                };
                s.push_str(&format!(
                    "pub mod m{k}h{h} {{\n    pub use {target} as {alias};\n}}\n"
                ));
                prev = format!("m{k}h{h}::{alias}");
            }
            let local = format!("L{k}r{round}");
            uses.push_str(&format!("use {prev} as {local};\n"));
            body.push_str(&format!("    {}\n", call.replace('@', &local)));
        }
        body.push_str("}\n");
        let src = format!("{s}{uses}{body}");
        let got = reported(
            &Fx::default()
                .krate("fforest-growth", &[], &[("src/lib.rs", &src)])
                .run(),
        );
        assert_eq!(got, base, "round {round}:\n{src}");
    }
}

// ------------------------------------------------------------------------------------------------ fit_no_io (BD-150)

#[test]
fn fit_no_io_std_fs_refused() {
    refused(
        &module("fforest-growth", &[], "fit", "pub fn f() { let _ = std::fs::read(\"a\"); }\n").run(),
        "std::fs::read",
        "K1",
        "fit_no_io",
    );
}

#[test]
fn fit_no_io_std_net_refused() {
    refused(
        &module("fforest-growth", &[], "fit", "pub fn f() { let _ = std::net::TcpStream::connect(\"127.0.0.1:1\"); }\n").run(),
        "std::net::TcpStream::connect",
        "K1",
        "fit_no_io",
    );
}

#[test]
fn fit_no_io_std_env_refused() {
    refused(
        &module("fforest-growth", &[], "fit", "pub fn f() { let _ = std::env::var(\"HOME\"); }\n").run(),
        "std::env::var",
        "K1",
        "fit_no_io",
    );
}

#[test]
fn fit_no_io_std_io_refused() {
    refused(
        &module("fforest-growth", &[], "fit", "pub fn f() { let _ = std::io::stdin(); }\n").run(),
        "std::io::stdin",
        "K1",
        "fit_no_io",
    );
}

#[test]
fn fit_no_io_std_process_refused() {
    refused(
        &module("fforest-growth", &[], "fit", "pub fn f() { let _ = std::process::Command::new(\"ls\"); }\n").run(),
        "std::process::Command::new",
        "K1",
        "fit_no_io",
    );
}

#[test]
fn fit_no_io_path_in_pub_sig_refused() {
    refused(
        &module("fforest-growth", &[], "fit", "use std::path::Path;\npub fn f(_x: u32, _p: &Path) {}\n").run(),
        "std::path::Path",
        "K1",
        "fit_no_io",
    );
}

#[test]
fn fit_no_io_pathbuf_in_pub_sig_refused() {
    refused(
        &module("fforest-growth", &[], "fit", "pub fn f() -> std::path::PathBuf { loop {} }\n").run(),
        "std::path::PathBuf",
        "K1",
        "fit_no_io",
    );
}

#[test]
fn fit_no_io_ingest_import_refused() {
    let o = Fx::default()
        .krate("fforest-ingest", &[], &[("src/lib.rs", "pub fn x() {}\n")])
        .krate(
            "fforest-growth",
            &["fforest-ingest"],
            &[
                ("src/lib.rs", "pub mod fit;\n"),
                ("src/fit.rs", "use fforest_ingest::x;\npub fn f() { x(); }\n"),
            ],
        )
        .run();
    refused(&o, "fforest-ingest::x", "K1", "fit_no_io");
}

#[test]
fn fit_no_io_aliased_fs_refused() {
    let o = Fx::default()
        .krate(
            "fforest-growth",
            &[],
            &[
                ("src/lib.rs", "mod helper { pub use std::fs as f; }\npub mod fit;\n"),
                ("src/fit.rs", "use crate::helper::f as my_fs;\npub fn load() { let _ = my_fs::read(\"x\"); }\n"),
            ],
        )
        .run();
    refused(&o, "std::fs::read", "K1", "fit_no_io");
}

#[test]
fn fit_no_io_test_target_refused() {
    let o = Fx::default()
        .krate(
            "fforest-growth",
            &[],
            &[
                ("src/lib.rs", "pub mod fit;\n"),
                ("src/fit.rs", "pub struct Clean;\n"),
                ("tests/fit_it.rs", "#[test]\nfn t() { let _ = std::fs::read(\"fixtures/a.bin\"); }\n"),
            ],
        )
        .run();
    refused(&o, "std::fs::read", "K1", "fit_no_io");
}

#[test]
fn fit_no_io_cfg_test_fixture_read_ok() {
    clean(
        &module(
            "fforest-growth",
            &[],
            "fit",
            "pub struct Clean;\n#[cfg(test)]\nmod tests {\n    #[test]\n    fn reads_fixture() {\n        let _ = std::fs::read(concat!(env!(\"CARGO_MANIFEST_DIR\"), \"/tests/fixtures/a.bin\"));\n    }\n}\n",
        )
        .run(),
    );
}
