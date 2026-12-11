//! `xtask::layers` tests. Fixture tests write a temp-dir workspace and run the real check over it (`cargo metadata`
//! and the source scan); the 11×11 layer-pair property, the registry rules and the lexer cases run [`evaluate`] or
//! [`parse_registry`] over in-memory inputs.

use super::*;

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// A temp-dir fixture: workspaces (repository-relative root → members), the committed `layers.toml` and
/// `rust-toolchain.toml`.
struct Fx {
    root: PathBuf,
    ws: BTreeMap<String, Vec<String>>,
}

impl Fx {
    fn new(tag: &str) -> Fx {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("clock after 1970")
            .as_nanos();
        let root =
            std::env::temp_dir().join(format!("fflayers-{tag}-{}-{nanos}", std::process::id()));
        fs::create_dir_all(root.join("registries")).expect("temp dir");
        fs::copy(repo().join(LAYERS_TOML), root.join(LAYERS_TOML)).expect("copy layers.toml");
        fs::copy(
            repo().join("rust-toolchain.toml"),
            root.join("rust-toolchain.toml"),
        )
        .expect("copy toolchain");
        Fx {
            root,
            ws: BTreeMap::new(),
        }
    }

    fn write(&self, rel: &str, text: &str) {
        let p = self.root.join(rel);
        fs::create_dir_all(p.parent().expect("a parent")).expect("mkdir");
        fs::write(p, text).expect("write");
    }

    /// A main-workspace member `name` with `manifest` after its `[package]` table and `files` under its directory
    /// (an empty `src/lib.rs` when no `src/` file is given).
    fn krate(self, name: &str, manifest: &str, files: &[(&str, &str)]) -> Fx {
        self.member("", name, manifest, files)
    }

    fn member(mut self, ws: &str, name: &str, manifest: &str, files: &[(&str, &str)]) -> Fx {
        let dir = if ws.is_empty() {
            format!("crates/{name}")
        } else {
            format!("{ws}/crates/{name}")
        };
        self.write(
            &format!("{dir}/Cargo.toml"),
            &format!("[package]\nname = \"{name}\"\nversion = \"0.0.0\"\nedition = \"2024\"\npublish = false\n\n{manifest}\n"),
        );
        let mut has_src = false;
        for (rel, text) in files {
            self.write(&format!("{dir}/{rel}"), text);
            has_src |= rel.starts_with("src/");
        }
        if !has_src {
            self.write(&format!("{dir}/src/lib.rs"), "");
        }
        self.ws
            .entry(ws.to_owned())
            .or_default()
            .push(name.to_owned());
        self
    }

    /// Write the workspace manifests; returns the fixture root.
    fn finish(&self) -> &Path {
        for (ws, members) in &self.ws {
            let list = members
                .iter()
                .map(|m| format!("\"crates/{m}\""))
                .collect::<Vec<_>>()
                .join(", ");
            let exclude = if ws.is_empty() && self.ws.contains_key("ingest") {
                "exclude = [\"ingest\"]\n"
            } else {
                ""
            };
            let rel = if ws.is_empty() {
                "Cargo.toml".to_owned()
            } else {
                format!("{ws}/Cargo.toml")
            };
            self.write(
                &rel,
                &format!("[workspace]\nresolver = \"3\"\nmembers = [{list}]\n{exclude}"),
            );
        }
        &self.root
    }

    fn run(&self) -> Result<Outcome, LayersError> {
        check(self.finish())
    }

    fn ok(&self) -> Outcome {
        self.run().expect("the fixture check runs")
    }
}

fn deps(kind: &str, names: &[&str]) -> String {
    let rows: String = names
        .iter()
        .map(|n| format!("{n} = {{ path = \"../{n}\" }}\n"))
        .collect();
    format!("[{kind}]\n{rows}")
}

fn lines(o: &Outcome) -> Vec<String> {
    o.refusals.iter().map(ToString::to_string).collect()
}

/// Some 524 line contains every needle, and every refusal is 524 / exit 8.
fn has_524(o: &Outcome, needles: &[&str]) {
    let l = lines(o);
    assert!(
        l.iter()
            .any(|x| x.starts_with("FFOREST-REF-524 LayerBackEdge: ")
                && needles.iter().all(|n| x.contains(n))),
        "no 524 line with {needles:?} in {l:#?}"
    );
    assert!(
        o.refusals
            .iter()
            .all(|r| (r.code, r.exit()) == (Some(524), 8))
    );
}

fn clean(o: &Outcome) {
    assert_eq!(lines(o), Vec::<String>::new());
}

fn edge<'a>(o: &'a Outcome, from: &str, to: &str, via: &str) -> &'a GraphEdge {
    let found = o
        .graph
        .edges
        .iter()
        .find(|e| e.from == from && e.to == to && e.via == via);
    assert!(
        found.is_some(),
        "no edge {from} → {to} via {via} in {:#?}",
        o.graph.edges
    );
    found.expect("asserted above")
}

// ------------------------------------------------------------------------------------------------ negative

fn qualified_fixture(tag: &str) -> Fx {
    Fx::new(tag)
        .krate("fforest-ledger", "", &[("src/lib.rs", "pub struct Row;\n")])
        .krate(
            "fforest-growth",
            &deps("dependencies", &["fforest-ledger"]),
            &[("src/lib.rs", "pub fn f(_: fforest_ledger::Row) {}\n")],
        )
}

#[test]
fn qualified_back_edge_refused() {
    let o = qualified_fixture("qualified").ok();
    has_524(
        &o,
        &[
            "crates/fforest-growth/src/lib.rs:1: `fforest-growth` (K1) imports `fforest-ledger::Row` (S1) via path",
            "K1 may depend on S0, K0 only",
        ],
    );
    has_524(
        &o,
        &[
            "crates/fforest-growth/Cargo.toml: normal dependency `fforest-growth` (K1) → `fforest-ledger` (S1)",
        ],
    );
    assert_eq!(
        edge(&o, "fforest-growth", "fforest-ledger::Row", "path").verdict,
        "524"
    );
}

fn alias_fixture(tag: &str) -> Fx {
    Fx::new(tag)
        .krate("fforest-ledger", "", &[("src/lib.rs", "pub struct Row;\n")])
        .krate(
            "fforest-growth",
            &deps("dependencies", &["fforest-ledger"]),
            &[
                (
                    "src/lib.rs",
                    "pub mod a;\npub mod b;\nuse fforest_ledger as l;\npub fn f(_: l::Row) {}\n",
                ),
                ("src/a.rs", "pub use fforest_ledger::Row as R;\n"),
                ("src/b.rs", "use crate::a::R;\npub fn g(_: R) {}\n"),
            ],
        )
        .krate(
            "fforest-landbase",
            "[dependencies]\nl2 = { package = \"fforest-ledger\", path = \"../fforest-ledger\" }\n",
            &[("src/lib.rs", "use l2::Row;\n")],
        )
}

#[test]
fn alias_reexport_back_edge_refused() {
    let o = alias_fixture("alias").ok();
    has_524(
        &o,
        &["lib.rs:3: `fforest-growth` (K1) imports `fforest-ledger` (S1) via alias"],
    );
    has_524(
        &o,
        &["lib.rs:4: `fforest-growth` (K1) imports `fforest-ledger::Row` (S1) via alias"],
    );
    has_524(
        &o,
        &["a.rs:1: `fforest-growth::a::R` (K1) imports `fforest-ledger::Row` (S1) via reexport"],
    );
    has_524(
        &o,
        &["b.rs:1: `fforest-growth::b` (K1) imports `fforest-ledger::Row` (S1) via reexport"],
    );
    has_524(
        &o,
        &[
            "crates/fforest-landbase/src/lib.rs:1: `fforest-landbase` (K0) imports `fforest-ledger::Row` (S1) via alias",
        ],
    );
}

#[test]
fn unknown_layer_refused() {
    let fx = Fx::new("unknown-layer").krate("fforest-core", "", &[]);
    let text = fs::read_to_string(fx.root.join(LAYERS_TOML)).expect("read");
    let planted = text.replacen(
        "path = \"fforest-core\"\nlayer = \"S0\"",
        "path = \"fforest-core\"\nlayer = \"K5\"",
        1,
    );
    assert_ne!(planted, text);
    fx.write(LAYERS_TOML, &planted);
    let e = fx.run().expect_err("an unknown layer refuses");
    assert_eq!((e.code, e.exit()), (Some(524), 8));
    assert!(
        e.to_string().starts_with("FFOREST-REF-524 LayerBackEdge: "),
        "{e}"
    );
    assert!(
        e.to_string()
            .contains("module `fforest-core` has unknown layer `K5`"),
        "{e}"
    );
}

#[test]
fn unknown_path_refused() {
    let o = Fx::new("unknown-path")
        .krate("fforest-unlisted", "", &[("src/lib.rs", "pub struct X;\n")])
        .krate(
            "fforest-growth",
            &deps("dependencies", &["fforest-unlisted"]),
            &[("src/lib.rs", "use fforest_unlisted::X;\n")],
        )
        .ok();
    has_524(
        &o,
        &["crates/fforest-unlisted/Cargo.toml: package `fforest-unlisted` has no [[module]] row"],
    );
    has_524(
        &o,
        &["normal dependency `fforest-growth` (K1) → `fforest-unlisted` (unknown)"],
    );
    has_524(
        &o,
        &[
            "crates/fforest-growth/src/lib.rs:1: `fforest-growth` imports `fforest-unlisted::X`, whose package has no",
        ],
    );
}

#[test]
fn s0_cargo_cycle_refused() {
    let o = Fx::new("s0-cycle")
        .krate(
            "fforest-core",
            &deps("dev-dependencies", &["fforest-claim"]),
            &[],
        )
        .krate(
            "fforest-claim",
            &deps("dependencies", &["fforest-core"]),
            &[],
        )
        .ok();
    has_524(
        &o,
        &[
            "crates/fforest-core/Cargo.toml: dev dependency `fforest-core` (S0) → `fforest-claim` (K0)",
            "S0 may depend on std only",
        ],
    );
    assert_eq!(o.refusals.len(), 1, "{:#?}", lines(&o));
}

fn market_fixture(tag: &str, contracts: &str, slate: &str) -> Fx {
    Fx::new(tag).krate(
        "fforest-market",
        "",
        &[
            ("src/lib.rs", "pub mod market;\npub mod contracts;\npub mod woodflow;\npub mod regime;\npub mod value;\n"),
            ("src/market.rs", "pub struct Price;\n"),
            ("src/contracts.rs", contracts),
            ("src/woodflow.rs", "use crate::contracts::Sale;\nuse crate::market::Price;\npub struct Lot;\n"),
            ("src/regime.rs", "pub mod slate;\npub struct Rule;\n"),
            ("src/regime/slate.rs", slate),
            ("src/value.rs", "use crate::regime::slate::Slate;\nuse crate::regime::Rule;\npub struct Npv;\n"),
        ],
    )
}

#[test]
fn contracts_imports_woodflow_refused() {
    let o = market_fixture(
        "contracts-woodflow",
        "use crate::woodflow::Lot;\nuse crate::market::Price;\npub struct Sale;\n",
        "use crate::regime::Rule;\npub struct Slate;\n",
    )
    .ok();
    has_524(
        &o,
        &[
            "crates/fforest-market/src/contracts.rs:1: `fforest-market::contracts` (K2) imports `fforest-market::woodflow::Lot` (K2) via use",
            "a same-layer (K2) import with no [[edge]] row",
        ],
    );
    assert_eq!(
        o.refusals.len(),
        1,
        "woodflow → contracts/market and contracts → market are rows: {:#?}",
        lines(&o)
    );
}

#[test]
fn schedule_imports_value_refused() {
    // M0: `market::regime::slate` (the K3 schedule to be) importing `market::value` (K4).
    let o = market_fixture(
        "slate-value",
        "pub struct Sale;\n",
        "use crate::value::Npv;\npub struct Slate;\n",
    )
    .ok();
    has_524(
        &o,
        &[
            "slate.rs:1: `fforest-market::regime::slate` (K3) imports `fforest-market::value::Npv` (K4) via use",
            "K3 may depend on S0, K0, K1, K2 only",
        ],
    );
    // M2: the split crates.
    let o = Fx::new("schedule-value")
        .krate("fforest-value", "", &[("src/lib.rs", "pub struct Npv;\n")])
        .krate(
            "fforest-schedule",
            &deps("dependencies", &["fforest-value"]),
            &[("src/lib.rs", "use fforest_value::Npv;\n")],
        )
        .ok();
    has_524(
        &o,
        &["`fforest-schedule` (K3) imports `fforest-value::Npv` (K4) via use"],
    );
}

#[test]
fn woodflow_imports_capital_refused() {
    let o = Fx::new("woodflow-capital")
        .krate(
            "fforest-capital",
            "",
            &[("src/lib.rs", "pub struct Cap;\n")],
        )
        .krate(
            "fforest-woodflow",
            &deps("dependencies", &["fforest-capital"]),
            &[("src/lib.rs", "use fforest_capital::Cap;\n")],
        )
        .ok();
    has_524(
        &o,
        &["`fforest-woodflow` (K2) imports `fforest-capital::Cap` (K4) via use"],
    );
    has_524(
        &o,
        &["normal dependency `fforest-woodflow` (K2) → `fforest-capital` (K4)"],
    );
}

fn gym_fixture(tag: &str, env: &str) -> Fx {
    Fx::new(tag)
        .krate("fforest-ledger", "", &[("src/lib.rs", "pub struct Ledger;\n")])
        .krate(
            "fforest-gym",
            &deps("dependencies", &["fforest-ledger"]),
            &[
                ("src/lib.rs", "pub mod env;\npub mod arena;\npub use arena::seal;\n"),
                ("src/env.rs", env),
                ("src/arena.rs", "pub mod seal;\nuse fforest_ledger::Ledger;\npub struct Arena;\n"),
                ("src/arena/seal.rs", "pub struct Seal;\n"),
                (
                    "src/bin/fforest-sealer.rs",
                    "use fforest_ledger::Ledger;\nuse fforest_gym::arena::Arena;\nuse fforest_gym::env::Env;\nuse fforest_gym::seal::Seal;\nfn main() {}\n",
                ),
            ],
        )
}

#[test]
fn k4_gym_module_imports_s1_refused() {
    let o = gym_fixture(
        "gym-env-s1",
        "use fforest_ledger::Ledger;\npub struct Env;\n",
    )
    .ok();
    has_524(
        &o,
        &[
            "crates/fforest-gym/src/env.rs:1: `fforest-gym::env` (K4) imports `fforest-ledger::Ledger` (S1) via use",
            "K4 may depend on S0, K0, K1, K2, K3 only",
        ],
    );
    assert_eq!(o.refusals.len(), 1, "{:#?}", lines(&o));
    assert_eq!(
        edge(&o, "fforest-gym", "fforest-ledger", "cargo").verdict,
        "allowed",
        "the sealer bin needs the edge"
    );
}

#[test]
fn sealer_bin_e_imports_s1_allowed() {
    let o = gym_fixture("gym-sealer", "pub struct Env;\n").ok();
    clean(&o);
    let e = edge(
        &o,
        "fforest-gym::fforest-sealer",
        "fforest-ledger::Ledger",
        "use",
    );
    assert_eq!(
        (
            e.layer_from.as_str(),
            e.layer_to.as_str(),
            e.verdict.as_str()
        ),
        ("E", "S1", "allowed")
    );
    let arena = edge(&o, "fforest-gym::arena", "fforest-ledger::Ledger", "use");
    assert_eq!(
        (arena.layer_from.as_str(), arena.verdict.as_str()),
        ("E", "allowed")
    );
    // `pub use arena::seal;` at the K4 gym root defines the E alias `fforest-gym::seal` (an [[edge]] row), and the
    // sealer's `fforest_gym::seal::Seal` resolves through it.
    assert_eq!(
        edge(
            &o,
            "fforest-gym::seal",
            "fforest-gym::arena::seal",
            "reexport"
        )
        .verdict,
        "allowed"
    );
    assert_eq!(
        edge(
            &o,
            "fforest-gym::fforest-sealer",
            "fforest-gym::arena::seal::Seal",
            "reexport"
        )
        .verdict,
        "allowed"
    );
}

fn verify_fixture(tag: &str, verify_manifest: &str, files: &[(&str, &str)]) -> Fx {
    Fx::new(tag)
        .krate(
            "fforest-ledger",
            "",
            &[("src/lib.rs", "pub struct Ledger;\n")],
        )
        .krate("fforest-verify", verify_manifest, files)
}

#[test]
fn verify_tests_target_is_t() {
    let o = verify_fixture(
        "verify-tests-t",
        &deps("dev-dependencies", &["fforest-ledger"]),
        &[
            ("src/lib.rs", "pub mod gates;\npub mod scores;\n"),
            ("src/gates.rs", "pub struct Gate;\n"),
            ("src/scores.rs", "pub struct Score;\n"),
            (
                "tests/planted_exploit.rs",
                "use fforest_ledger::Ledger;\nuse fforest_verify::gates::Gate;\n",
            ),
        ],
    )
    .ok();
    clean(&o);
    let e = edge(
        &o,
        "fforest-verify::planted_exploit",
        "fforest-ledger::Ledger",
        "use",
    );
    assert_eq!(
        (
            e.layer_from.as_str(),
            e.layer_to.as_str(),
            e.verdict.as_str()
        ),
        ("T", "S1", "allowed")
    );
    assert_eq!(
        edge(&o, "fforest-verify", "fforest-ledger", "cargo").verdict,
        "allowed"
    );
    assert!(
        o.graph
            .targets
            .iter()
            .any(|t| t.krate == VERIFY && t.kind == "test" && t.target == "planted_exploit")
    );
}

#[test]
fn verify_normal_edge_to_s1_refused() {
    let o = verify_fixture(
        "verify-normal",
        &deps("dependencies", &["fforest-ledger"]),
        &[],
    )
    .ok();
    has_524(
        &o,
        &[
            "crates/fforest-verify/Cargo.toml: normal dependency `fforest-verify` (K4) → `fforest-ledger` (S1)",
        ],
    );
}

#[test]
fn verify_build_edge_to_s1_refused() {
    let o = verify_fixture(
        "verify-build",
        &deps("build-dependencies", &["fforest-ledger"]),
        &[("src/lib.rs", ""), ("build.rs", "fn main() {}\n")],
    )
    .ok();
    has_524(
        &o,
        &[
            "crates/fforest-verify/Cargo.toml: build dependency `fforest-verify` (K4) → `fforest-ledger` (S1)",
        ],
    );
}

#[test]
fn verify_lib_imports_ledger_refused() {
    let o = verify_fixture(
        "verify-lib",
        &deps("dev-dependencies", &["fforest-ledger"]),
        &[
            ("src/lib.rs", "pub mod gates;\n"),
            ("src/gates.rs", "use fforest_ledger::Ledger;\n"),
        ],
    )
    .ok();
    has_524(
        &o,
        &[
            "crates/fforest-verify/src/gates.rs:1: `fforest-verify::gates` (T) imports `fforest-ledger::Ledger` (S1) via use",
            "T library code never depends on S1",
        ],
    );
    assert_eq!(
        o.refusals.len(),
        1,
        "the dev edge itself is allowed: {:#?}",
        lines(&o)
    );
}

// ------------------------------------------------------------------------------------------------ positive

#[test]
fn clean_graph_zero_violations() {
    let o = check(&repo()).expect("the committed tree checks");
    clean(&o);
    for krate in [
        "xtask",
        "fforest-core",
        "fforest-gym",
        "fforest-geo",
        "fforest-ingest",
    ] {
        assert!(
            o.graph.targets.iter().any(|t| t.krate == krate),
            "{krate} has no target in the graph"
        );
    }
    assert!(o.graph.edges.iter().all(|e| e.verdict == "allowed"));
}

#[test]
fn every_layer_exercised() {
    let d = |names: &[&str]| deps("dependencies", names);
    let o = Fx::new("every-layer")
        .krate("fforest-core", "", &[("src/lib.rs", "pub struct Id;\n")])
        .krate(
            "fforest-claim",
            &d(&["fforest-core"]),
            &[("src/lib.rs", "use fforest_core::Id;\n")],
        )
        .krate(
            "fforest-growth",
            &d(&["fforest-claim", "fforest-core"]),
            &[(
                "src/lib.rs",
                "use fforest_claim::Claim;\npub fn f(_: fforest_core::Id) {}\n",
            )],
        )
        .krate(
            "fforest-market",
            &d(&["fforest-growth"]),
            &[("src/lib.rs", "use fforest_growth::Stand;\n")],
        )
        .krate(
            "fforest-schedule",
            &d(&["fforest-market"]),
            &[("src/lib.rs", "use fforest_market::regime::Rule;\n")],
        )
        .krate(
            "fforest-value",
            &d(&["fforest-schedule"]),
            &[("src/lib.rs", "use fforest_schedule::Slate;\n")],
        )
        .krate(
            "fforest-ledger",
            &d(&["fforest-value", "fforest-core"]),
            &[("src/lib.rs", "use fforest_value::Npv;\n")],
        )
        .krate(
            "fforest-score",
            &d(&["fforest-ledger", "fforest-value"]),
            &[("src/lib.rs", "use fforest_ledger::Ledger;\n")],
        )
        .krate(
            "fforest-geo",
            &d(&["fforest-growth", "fforest-claim"]),
            &[("src/lib.rs", "use fforest_growth::Stand;\n")],
        )
        .krate(
            "fforest-cli",
            &d(&["fforest-score", "fforest-ledger"]),
            &[("src/lib.rs", "use fforest_score::Score;\n")],
        )
        .krate(
            "xtask",
            &d(&["fforest-cli"]),
            &[("src/lib.rs", "use fforest_cli::Cli;\n")],
        )
        .ok();
    clean(&o);
    let from: BTreeSet<&str> = o
        .graph
        .edges
        .iter()
        .map(|e| e.layer_from.as_str())
        .collect();
    let to: BTreeSet<&str> = o.graph.edges.iter().map(|e| e.layer_to.as_str()).collect();
    let all: BTreeSet<&str> = from.union(&to).copied().collect();
    assert_eq!(
        all,
        Layer::ALL.iter().map(|l| l.name()).collect::<BTreeSet<_>>()
    );
}

#[test]
fn regime_schedule_value_order_allowed() {
    clean(
        &market_fixture(
            "regime-order",
            "pub struct Sale;\n",
            "use crate::regime::Rule;\npub struct Slate;\n",
        )
        .ok(),
    );
    let o = Fx::new("regime-order-m2")
        .krate(
            "fforest-market",
            "",
            &[
                ("src/lib.rs", "pub mod regime;\n"),
                ("src/regime.rs", "pub struct Rule;\n"),
            ],
        )
        .krate(
            "fforest-schedule",
            &deps("dependencies", &["fforest-market"]),
            &[("src/lib.rs", "use fforest_market::regime::Rule;\n")],
        )
        .krate(
            "fforest-value",
            &deps("dependencies", &["fforest-schedule", "fforest-market"]),
            &[(
                "src/lib.rs",
                "use fforest_schedule::Slate;\nuse fforest_market::regime::Rule;\n",
            )],
        )
        .krate(
            "fforest-capital",
            &deps("dependencies", &["fforest-value"]),
            &[("src/lib.rs", "use fforest_value::Npv;\n")],
        )
        .ok();
    clean(&o);
    assert_eq!(
        edge(&o, "fforest-capital", "fforest-value::Npv", "use").layer_from,
        "K4"
    );
}

#[test]
fn woodflow_capital_order_allowed() {
    let o = Fx::new("capital-woodflow")
        .krate(
            "fforest-woodflow",
            "",
            &[("src/lib.rs", "pub struct Lot;\n")],
        )
        .krate(
            "fforest-capital",
            &deps("dependencies", &["fforest-woodflow"]),
            &[("src/lib.rs", "use fforest_woodflow::Lot;\n")],
        )
        .ok();
    clean(&o);
}

#[test]
fn woodflow_imports_market_allowed() {
    let o = Fx::new("woodflow-market")
        .krate(
            "fforest-market",
            "",
            &[
                (
                    "src/lib.rs",
                    "pub mod market;\npub mod contracts;\npub mod woodflow;\n",
                ),
                ("src/market.rs", "pub struct Price;\n"),
                (
                    "src/contracts.rs",
                    "use crate::market::Price;\npub struct Sale;\n",
                ),
                (
                    "src/woodflow.rs",
                    "use crate::contracts::Sale;\nuse super::market::Price;\n",
                ),
            ],
        )
        .krate(
            "fforest-woodflow",
            &deps("dependencies", &["fforest-market"]),
            &[(
                "src/lib.rs",
                "use fforest_market::contracts::Sale;\nuse fforest_market::market::Price;\n",
            )],
        )
        .ok();
    clean(&o);
    assert_eq!(
        edge(
            &o,
            "fforest-market::woodflow",
            "fforest-market::market::Price",
            "use"
        )
        .verdict,
        "allowed"
    );
    assert_eq!(
        edge(&o, "fforest-woodflow", "fforest-market", "cargo").verdict,
        "allowed"
    );
}

#[test]
fn belief_imports_growth_edge_row_allowed() {
    let o = Fx::new("belief-growth")
        .krate(
            "fforest-growth",
            "",
            &[("src/lib.rs", "pub struct Stand;\n")],
        )
        .krate(
            "fforest-belief",
            &deps("dependencies", &["fforest-growth"]),
            &[("src/lib.rs", "use fforest_growth::Stand;\n")],
        )
        .ok();
    clean(&o);
    // The order is one way: growth importing belief is a same-layer edge no row states.
    let o = Fx::new("growth-belief")
        .krate(
            "fforest-belief",
            "",
            &[("src/lib.rs", "pub struct Belief;\n")],
        )
        .krate(
            "fforest-growth",
            &deps("dependencies", &["fforest-belief"]),
            &[("src/lib.rs", "use fforest_belief::Belief;\n")],
        )
        .ok();
    has_524(
        &o,
        &[
            "`fforest-growth` (K1) imports `fforest-belief::Belief` (K1) via use",
            "same-layer (K1)",
        ],
    );
}

// ------------------------------------------------------------------------------------------------ registry

#[test]
fn layers_toml_sorted() {
    let bytes = fs::read(repo().join(LAYERS_TOML)).expect("read");
    let reg = parse_registry(LAYERS_TOML, &bytes).expect("the committed registry decodes");
    assert!(reg.modules.len() >= 50 && !reg.edges.is_empty());
    for (path, layer) in [
        ("fforest-core::ids", Layer::S0),
        ("fforest-growth::cards::x", Layer::K0),
        ("fforest-market::regime::slate::Slate", Layer::K3),
        ("fforest-market::value", Layer::K4),
        ("fforest-gym::env::Env", Layer::K4),
        ("fforest-gym::fforest-sealer", Layer::E),
        ("fforest-verify::gates", Layer::T),
        ("fforest-verify::scores", Layer::K4),
        ("fforest-geo", Layer::V),
        ("xtask::layers", Layer::T),
    ] {
        assert_eq!(reg.row(path).map(|r| r.layer), Some(layer), "{path}");
    }
    let m = |p: &str| format!("[[module]]\npath = \"{p}\"\nlayer = \"K0\"\n\n");
    let unsorted = format!("{}{}", m("fforest-b"), m("fforest-a"));
    let e = parse_registry("t", unsorted.as_bytes()).expect_err("unsorted modules refuse");
    assert!(e.message.contains("must sort strictly by path"), "{e}");
    let dup = format!("{}{}", m("fforest-a"), m("fforest-a"));
    assert!(parse_registry("t", dup.as_bytes()).is_err());
    let edges = format!(
        "{}{}[[edge]]\nfrom = \"fforest-b\"\nto = \"fforest-a\"\n\n[[edge]]\nfrom = \"fforest-a\"\nto = \"fforest-b\"\n",
        m("fforest-a"),
        m("fforest-b")
    );
    let e = parse_registry("t", edges.as_bytes()).expect_err("unsorted edges refuse");
    assert!(
        e.message.contains("must sort strictly by (from, to)"),
        "{e}"
    );
}

#[test]
fn edge_rows_state_same_layer_orders_only() {
    let m = |p: &str, l: &str| format!("[[module]]\npath = \"{p}\"\nlayer = \"{l}\"\n\n");
    let cross = format!(
        "{}{}[[edge]]\nfrom = \"fforest-a\"\nto = \"fforest-b\"\n",
        m("fforest-a", "K0"),
        m("fforest-b", "S1")
    );
    let e = parse_registry("t", cross.as_bytes()).expect_err("an upward edge row refuses");
    assert!(e.message.contains("crosses layers (K0 → S1)"), "{e}");
    let both = format!(
        "{}{}[[edge]]\nfrom = \"fforest-a\"\nto = \"fforest-b\"\n\n[[edge]]\nfrom = \"fforest-b\"\nto = \"fforest-a\"\n",
        m("fforest-a", "K0"),
        m("fforest-b", "K0")
    );
    assert!(
        parse_registry("t", both.as_bytes())
            .expect_err("a two-way order refuses")
            .message
            .contains("both directions")
    );
    let orphan = format!(
        "{}[[edge]]\nfrom = \"fforest-a\"\nto = \"fforest-z\"\n",
        m("fforest-a", "K0")
    );
    assert!(parse_registry("t", orphan.as_bytes()).is_err());
    let extra = "[[module]]\npath = \"fforest-a\"\nlayer = \"K0\"\nnote = \"x\"\n";
    assert!(
        parse_registry("t", extra.as_bytes())
            .expect_err("unknown keys refuse")
            .message
            .contains("exactly `path`, `layer`")
    );
    let stray = "[[layer]]\npath = \"fforest-a\"\n";
    assert!(parse_registry("t", stray.as_bytes()).is_err());
}

// ------------------------------------------------------------------------------------------------ graph

#[test]
fn graph_targets_all_kinds_both_features() {
    let o = Fx::new("graph-kinds")
        .krate(
            "fforest-cli",
            "",
            &[
                ("src/lib.rs", ""),
                ("src/main.rs", "fn main() {}\n"),
                ("tests/t.rs", ""),
                ("benches/b.rs", "fn main() {}\n"),
                ("examples/e.rs", "fn main() {}\n"),
                ("build.rs", "fn main() {}\n"),
            ],
        )
        .ok();
    clean(&o);
    let t: Vec<(&str, &str)> = o
        .graph
        .targets
        .iter()
        .filter(|t| t.krate == "fforest-cli")
        .map(|t| (t.kind.as_str(), t.features.as_str()))
        .collect();
    assert_eq!(t.len(), 12, "{t:?}");
    for kind in ["lib", "bin", "test", "bench", "example", "custom-build"] {
        for f in ["default", "all"] {
            assert!(t.contains(&(kind, f)), "{kind} at {f} missing: {t:?}");
        }
    }
    let mut sorted = o.graph.targets.clone();
    sorted.sort();
    assert_eq!(sorted, o.graph.targets);
}

#[test]
fn graph_edges_sorted_and_tagged() {
    let o = alias_fixture("graph-sorted").ok();
    assert!(o.graph.edges.len() >= 5);
    for w in o.graph.edges.windows(2) {
        assert!(
            (&w[0].from, &w[0].to, &w[0].via) < (&w[1].from, &w[1].to, &w[1].via),
            "{w:?}"
        );
    }
    for e in &o.graph.edges {
        assert!(VIAS.contains(&e.via.as_str()), "{e:?}");
        assert!(e.verdict == "allowed" || e.verdict == "524", "{e:?}");
    }
    let vias: BTreeSet<&str> = o.graph.edges.iter().map(|e| e.via.as_str()).collect();
    assert_eq!(vias, ["alias", "cargo", "reexport"].into_iter().collect());
}

#[test]
fn graph_is_p8_canonical() {
    let fx = gym_fixture("graph-p8", "pub struct Env;\n");
    let o = fx.ok();
    let out = fx.root.join("out/layergraph.json");
    let digest = write_graph(&o.graph, &out).expect("write the graph");
    let bytes = fs::read(&out).expect("read the graph");
    let v = p8::decode(&bytes).expect("canonical P-8");
    assert_eq!(p8::encode(&v).expect("encode"), bytes);
    assert!(!bytes.contains(&b'\n') && !bytes.starts_with(b"{ "));
    assert_eq!(digest, graph_digest(&bytes));
    let edges = v.get("edges").and_then(p8::Value::as_array).expect("edges");
    assert_eq!(edges.len(), o.graph.edges.len());
    let keys: Vec<&str> = edges[0]
        .as_object()
        .expect("an object")
        .keys()
        .map(String::as_str)
        .collect();
    assert_eq!(
        keys,
        ["from", "layer_from", "layer_to", "to", "verdict", "via"]
    );
    let targets = v
        .get("targets")
        .and_then(p8::Value::as_array)
        .expect("targets");
    let keys: Vec<&str> = targets[0]
        .as_object()
        .expect("an object")
        .keys()
        .map(String::as_str)
        .collect();
    assert_eq!(keys, ["crate", "features", "kind", "target"]);
}

#[test]
fn graph_golden_digest() {
    let graph = LayerGraph {
        edges: vec![GraphEdge {
            from: "fforest-gym::env".to_owned(),
            layer_from: "K4".to_owned(),
            layer_to: "S1".to_owned(),
            to: "fforest-ledger::Row".to_owned(),
            verdict: "524".to_owned(),
            via: "use".to_owned(),
        }],
        targets: vec![GraphTarget {
            krate: "fforest-gym".to_owned(),
            features: "default".to_owned(),
            kind: "lib".to_owned(),
            target: "fforest_gym".to_owned(),
        }],
    };
    let bytes = encode_graph(&graph);
    assert_eq!(
        String::from_utf8(bytes.clone()).expect("UTF-8"),
        "{\"edges\":[{\"from\":\"fforest-gym::env\",\"layer_from\":\"K4\",\"layer_to\":\"S1\",\"to\":\"fforest-ledger::Row\",\
         \"verdict\":\"524\",\"via\":\"use\"}],\"targets\":[{\"crate\":\"fforest-gym\",\"features\":\"default\",\"kind\":\"lib\",\
         \"target\":\"fforest_gym\"}]}"
    );
    // `printf '%s' <bytes> | b3sum --no-names --derive-key FMT-LAYERGRAPH-1` (b3sum 1.8.7).
    assert_eq!(
        graph_digest(&bytes).to_hex(),
        "db5682067525f60416641047c554f67d1fbf1db3dc45bf04878f65da9981a71f"
    );
}

#[test]
fn graph_records_524_edge() {
    let fx = qualified_fixture("graph-524");
    let root = fx.finish().to_path_buf();
    let out = root.join("out/layergraph.json");
    let args: Vec<String> = [
        "--root",
        &root.to_string_lossy(),
        "--graph",
        &out.to_string_lossy(),
    ]
    .iter()
    .map(|s| (*s).to_owned())
    .collect();
    assert_eq!(check_command(&args), 8);
    let v =
        p8::decode(&fs::read(&out).expect("the graph is written on 524 too")).expect("canonical");
    let refused = v
        .get("edges")
        .and_then(p8::Value::as_array)
        .expect("edges")
        .iter()
        .any(|e| {
            e.get("verdict").and_then(p8::Value::as_str) == Some("524")
                && e.get("to").and_then(p8::Value::as_str) == Some("fforest-ledger::Row")
        });
    assert!(refused);
}

#[test]
fn graph_ingest_workspace_included() {
    let o = Fx::new("graph-ingest")
        .krate("fforest-core", "", &[])
        .member("ingest", "fforest-geo", "", &[])
        .member("ingest", "fforest-ingest", "", &[])
        .ok();
    clean(&o);
    for krate in ["fforest-core", "fforest-geo", "fforest-ingest"] {
        assert!(
            o.graph
                .targets
                .iter()
                .any(|t| t.krate == krate && t.kind == "lib" && t.features == "default"),
            "{krate}: {:?}",
            o.graph.targets
        );
    }
}

// ------------------------------------------------------------------------------------------------ property, lexer

fn pkg(name: &str, deps: &[&str]) -> Package {
    Package {
        name: name.to_owned(),
        manifest: format!("{name}/Cargo.toml"),
        deps: deps
            .iter()
            .map(|d| Dep {
                package: (*d).to_owned(),
                extern_name: d.replace('-', "_"),
                kind: DepKind::Normal,
            })
            .collect(),
        targets: vec![Target {
            name: name.replace('-', "_"),
            kind: TargetKind::Lib,
            src: format!("{name}/src/lib.rs"),
        }],
    }
}

/// The §31.5 "May depend on" column, transcribed from the plan table independently of [`Layer::may_depend_on`]
/// (T library code: everything but S1, B3D-WP-08-94).
const TABLE: &str = "S0:
K0: S0
K1: K0 S0
K2: K1 K0 S0
K3: K2 K1 K0 S0
K4: K3 K2 K1 K0 S0
S1: K0 K1 K2 K3 K4 S0
E: S1 K0 K1 K2 K3 K4 S0
V: K0 K1 S0
U: E S1 K0 K1 K2 K3 K4 S0
T: S0 K0 K1 K2 K3 K4 E V U";

/// For every pair of layers (a, b), a planted import a → b passes iff the table allows it; a same-layer pair passes
/// iff an [[edge]] row states the order.
#[test]
fn property_layer_pairs_11x11() {
    let table: BTreeMap<Layer, BTreeSet<Layer>> = TABLE
        .lines()
        .map(|l| {
            let (from, to) = l.split_once(':').expect("a row");
            let from = Layer::parse(from).expect("a layer");
            (
                from,
                to.split_whitespace()
                    .map(|t| Layer::parse(t).expect("a layer"))
                    .collect(),
            )
        })
        .collect();
    assert_eq!(table.len(), 11);
    let mut cases = 0;
    for &a in Layer::ALL {
        for &b in Layer::ALL {
            for with_edge in [false, true] {
                if with_edge && a != b {
                    continue;
                }
                let src = format!("p-{}-src", a.name().to_lowercase());
                let dst = format!("p-{}-dst", b.name().to_lowercase());
                let mut reg = Registry {
                    modules: vec![
                        ModuleRow {
                            path: src.clone(),
                            layer: a,
                        },
                        ModuleRow {
                            path: dst.clone(),
                            layer: b,
                        },
                    ],
                    edges: Vec::new(),
                };
                if with_edge {
                    reg.edges.push(EdgeRow {
                        from: src.clone(),
                        to: dst.clone(),
                    });
                }
                let files: BTreeMap<String, String> = [
                    (
                        format!("{src}/src/lib.rs"),
                        format!("use {}::Item;\n", dst.replace('-', "_")),
                    ),
                    (format!("{dst}/src/lib.rs"), String::new()),
                ]
                .into_iter()
                .collect();
                let read = |r: &str| files.get(r).cloned();
                let o = evaluate(&reg, &[pkg(&src, &[&dst]), pkg(&dst, &[])], &read);
                let expect = if a == b {
                    with_edge
                } else {
                    table[&a].contains(&b)
                };
                assert_eq!(
                    o.refusals.is_empty(),
                    expect,
                    "{a} → {b} (edge row {with_edge}): {:#?}",
                    lines(&o)
                );
                let e = edge(&o, &src, &format!("{dst}::Item"), "use");
                assert_eq!(
                    e.verdict,
                    if expect { "allowed" } else { "524" },
                    "{a} → {b}"
                );
                assert_eq!(
                    edge(&o, &src, &dst, "cargo").verdict,
                    e.verdict,
                    "{a} → {b}: the Cargo edge agrees"
                );
                cases += 1;
            }
        }
    }
    assert_eq!(cases, 121 + 11);
}

#[test]
fn lexer_skips_comments_and_literals_and_parses_use_trees() {
    let src = r##"// fforest_ledger::A in a comment
/* fforest_ledger::B /* nested */ fforest_ledger::C */
const S: &str = "fforest_ledger::D \" still a string";
const R: &str = r#"fforest_ledger::E "quoted""#;
const C: char = '"';
const Q: char = '\'';
const B: &[u8] = b"fforest_ledger::F";
fn f<'a>(x: &'a str) -> &'a str { x }
use fforest_core::{self as core, ids::{Id, Kind as K}, time::*};
pub(crate) use fforest_claim::Claim;
pub fn g(_: ::fforest_growth::Stand, _: Vec::<u8>) {}
mod inner { use super::*; }
"##;
    let (mods, decls) = parse_file("x/src/lib.rs", "x", src);
    assert!(decls.is_empty());
    assert_eq!(mods.len(), 2);
    let m = &mods[0];
    let uses: Vec<(String, Option<&str>, bool, bool, bool)> = m
        .uses
        .iter()
        .map(|u| {
            (
                u.segs.join("::"),
                u.bind.as_deref(),
                u.renamed,
                u.public,
                u.glob,
            )
        })
        .collect();
    assert_eq!(
        uses,
        [
            ("fforest_core".to_owned(), Some("core"), true, false, false),
            (
                "fforest_core::ids::Id".to_owned(),
                Some("Id"),
                false,
                false,
                false
            ),
            (
                "fforest_core::ids::Kind".to_owned(),
                Some("K"),
                true,
                false,
                false
            ),
            ("fforest_core::time".to_owned(), None, false, false, true),
            (
                "fforest_claim::Claim".to_owned(),
                Some("Claim"),
                false,
                true,
                false
            ),
        ]
    );
    let paths: Vec<String> = m.paths.iter().map(|(s, _)| s.join("|")).collect();
    assert_eq!(
        paths,
        ["::|fforest_growth|Stand"],
        "no path from a comment or literal"
    );
    assert_eq!(m.paths[0].1, 11);
    assert_eq!(mods[1].path, "x::inner");
    assert_eq!(mods[1].uses[0].segs, ["super"]);
    assert!(mods[1].uses[0].glob);
}

#[test]
fn module_tree_follows_mod_declarations() {
    let files: BTreeMap<&str, &str> = [
        ("p/src/lib.rs", "pub mod a;\nmod b;\n#[path = \"other/c_impl.rs\"]\nmod c;\nmod inline { pub mod deep; }\n"),
        ("p/src/a.rs", "pub mod child;\n"),
        ("p/src/a/child.rs", ""),
        ("p/src/b/mod.rs", "mod leaf;\n"),
        ("p/src/b/leaf.rs", ""),
        ("p/src/other/c_impl.rs", ""),
        ("p/src/inline/deep.rs", ""),
        ("p/src/unreached.rs", "use fforest_ledger::X;\n"),
    ]
    .into_iter()
    .collect();
    let read = |r: &str| files.get(r).map(|s| (*s).to_owned());
    let mods = scan_target("p", "p/src/lib.rs", &read);
    let got: BTreeSet<(String, String)> = mods
        .iter()
        .map(|m| (m.path.clone(), m.file.clone()))
        .collect();
    let want: BTreeSet<(String, String)> = [
        ("p", "p/src/lib.rs"),
        ("p::inline", "p/src/lib.rs"),
        ("p::a", "p/src/a.rs"),
        ("p::a::child", "p/src/a/child.rs"),
        ("p::b", "p/src/b/mod.rs"),
        ("p::b::leaf", "p/src/b/leaf.rs"),
        ("p::c", "p/src/other/c_impl.rs"),
        ("p::inline::deep", "p/src/inline/deep.rs"),
    ]
    .into_iter()
    .map(|(a, b)| (a.to_owned(), b.to_owned()))
    .collect();
    assert_eq!(got, want);
}

// ------------------------------------------------------------------------------------------------ GATE-LAYER-01 (BD-024)

/// A control run in-process: `check-layers <args>` in the scratch tree, printed exactly as the binary prints it.
fn in_process(scratch: &Path, args: &[String]) -> Result<controls::Output, String> {
    let (code, out, err) = run(args, scratch);
    Ok(controls::Output {
        exit: i32::from(code),
        stdout: out.into_bytes(),
        stderr: err.into_bytes(),
    })
}

fn no_controls(_: &Path, _: &[String]) -> Result<controls::Output, String> {
    panic!("no control runs without fixtures")
}

/// A fresh repository-relative graph path under `target/` for one measurement.
fn graph_out(tag: &str) -> PathBuf {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("clock after 1970")
        .as_nanos();
    PathBuf::from(format!(
        "target/gate-layer-test/{tag}-{}-{nanos}/layergraph.json",
        std::process::id()
    ))
}

/// The full-graph fixture, materialized, with each `(file, old, new)` applied (the old text occurs once), checked
/// against the committed registry.
fn full_graph_with(edits: &[(&str, &str, &str)]) -> Outcome {
    let reg = load_registry(&repo()).expect("layers.toml");
    let dir = materialize(&repo(), &repo().join(FULL_GRAPH)).expect("materialize");
    for (rel, old, new) in edits {
        let p = dir.join(rel);
        let text = fs::read_to_string(&p).expect("fixture file");
        assert_eq!(text.matches(old).count(), 1, "{rel}: {old:?}");
        fs::write(&p, text.replacen(old, new, 1)).expect("edit");
    }
    let pkgs = packages(&dir).expect("cargo metadata of the full graph");
    let read = |rel: &str| fs::read_to_string(dir.join(rel)).ok();
    evaluate(&reg, &pkgs, &read)
}

fn add_dep(krate: &str, dep: &str) -> (String, &'static str, String) {
    (
        format!("crates/{krate}/Cargo.toml"),
        "[dependencies]\n",
        format!("[dependencies]\n{dep} = {{ path = \"../{dep}\" }}\n"),
    )
}

/// How to bring the full-graph fixture back in line with registries/layers.toml. Until it is rerun after a [[module]]
/// or [[edge]] change, full_m0_m4_graph_zero_findings fails: a new row or order is not exercised, or a removed one
/// leaves an edge check-layers refuses.
const REGEN: &str = "the full-graph fixture is stale against registries/layers.toml: regenerate it with \
                     `python3 -I crates/xtask/tests/fixtures/layers/gen_full_graph.py` and commit it with the change";

#[test]
fn full_m0_m4_graph_zero_findings() {
    let o = check_full_graph(&repo(), &repo().join(FULL_GRAPH)).expect("the full graph checks");
    assert_eq!(lines(&o), Vec::<String>::new(), "{REGEN}");
    let reg = load_registry(&repo()).expect("layers.toml");
    let packages: BTreeSet<&str> = o.graph.targets.iter().map(|t| t.krate.as_str()).collect();
    let crate_rows: BTreeSet<&str> = reg
        .modules
        .iter()
        .map(|m| m.path.as_str())
        .filter(|p| !p.contains("::"))
        .collect();
    assert_eq!(
        packages, crate_rows,
        "one stub crate per package row; {REGEN}"
    );
    // Every [[module]] row is an endpoint of some module edge, and every [[edge]] order is exercised.
    for m in &reg.modules {
        assert!(
            o.graph.edges.iter().any(|e| e.via != "cargo"
                && [&e.from, &e.to]
                    .iter()
                    .any(|p| reg.row(p).is_some_and(|r| r.path == m.path))),
            "row {} is in no module edge; {REGEN}",
            m.path
        );
    }
    for r in &reg.edges {
        assert!(
            o.graph
                .edges
                .iter()
                .any(|e| e.via != "cargo" && within(&e.from, &r.from) && within(&e.to, &r.to)),
            "[[edge]] {} -> {} is not exercised; {REGEN}",
            r.from,
            r.to
        );
    }
    // The orders the bead names, and the layers the table lets each depend on.
    for (from, to) in [
        ("fforest-schedule", "fforest-market::regime"),
        ("fforest-value", "fforest-schedule"),
        ("fforest-capital", "fforest-woodflow"),
        ("fforest-capital", "fforest-value"),
        ("fforest-woodflow", "fforest-market::contracts"),
        ("fforest-market::regime::slate", "fforest-market::regime"),
        ("fforest-gym::seal", "fforest-gym::arena"),
        ("fforest-gym::fforest-sealer", "fforest-value"),
    ] {
        assert!(
            o.graph.edges.iter().any(|e| e.via != "cargo"
                && reg.row(&e.from).is_some_and(|r| r.path == from)
                && within(&e.to, to)
                && e.verdict == "allowed"),
            "no allowed edge {from} -> {to}"
        );
    }
    assert!(o.graph.edges.iter().all(|e| e.verdict == "allowed"));
    // Metamorphic: an allowed edge the crate order leaves out (market::value K4 -> schedule K3) keeps 0 findings.
    let (f, old, new) = add_dep("fforest-market", "fforest-schedule");
    let o = full_graph_with(&[
        (&f, old, &new),
        (
            "crates/fforest-market/src/value.rs",
            "pub struct MarketValue;",
            "use fforest_schedule::Schedule;\n\npub struct MarketValue;",
        ),
    ]);
    clean(&o);
    assert_eq!(
        edge(
            &o,
            "fforest-market::value",
            "fforest-schedule::Schedule",
            "use"
        )
        .verdict,
        "allowed"
    );
}

#[test]
fn layer_graph_edge_verdict_524_on_back_edge() {
    // Reversing each named order flips the full graph to 524; the reversed edge carries verdict 524.
    for (krate, dep, file, anchor, import, from, to) in [
        (
            "fforest-market",
            "fforest-schedule",
            "crates/fforest-market/src/regime.rs",
            "pub struct MarketRegime;",
            "use fforest_schedule::Schedule;",
            "fforest-market::regime",
            "fforest-schedule::Schedule",
        ),
        (
            "fforest-schedule",
            "fforest-value",
            "crates/fforest-schedule/src/lib.rs",
            "pub struct Schedule;",
            "use fforest_value::Value;",
            "fforest-schedule",
            "fforest-value::Value",
        ),
        (
            "fforest-woodflow",
            "fforest-capital",
            "crates/fforest-woodflow/src/lib.rs",
            "pub struct Woodflow;",
            "use fforest_capital::Capital;",
            "fforest-woodflow",
            "fforest-capital::Capital",
        ),
    ] {
        let (f, old, new) = add_dep(krate, dep);
        let added = format!("{import}\n\n{anchor}");
        let o = full_graph_with(&[(&f, old, &new), (file, anchor, &added)]);
        let (nf, nt) = (format!("`{from}`"), format!("imports `{to}`"));
        has_524(&o, &[nf.as_str(), nt.as_str(), "via use"]);
        assert_eq!(edge(&o, from, to, "use").verdict, "524", "{from} -> {to}");
    }
}

#[test]
fn layer_graph_sorted_and_p8_canonical() {
    let o = check_full_graph(&repo(), &repo().join(FULL_GRAPH)).expect("the full graph checks");
    let bytes = encode_graph(&o.graph);
    let v = p8::decode(&bytes).expect("canonical P-8");
    assert_eq!(p8::encode(&v).expect("encode"), bytes);
    for w in o.graph.edges.windows(2) {
        assert!(
            (&w[0].from, &w[0].to, &w[0].via) < (&w[1].from, &w[1].to, &w[1].via),
            "{w:?}"
        );
    }
    for w in o.graph.targets.windows(2) {
        assert!(w[0] < w[1], "{w:?}");
    }
    for e in &o.graph.edges {
        assert!(VIAS.contains(&e.via.as_str()), "{e:?}");
    }
    let vias: BTreeSet<&str> = o.graph.edges.iter().map(|e| e.via.as_str()).collect();
    assert!(
        ["cargo", "use", "reexport"]
            .iter()
            .all(|v| vias.contains(v)),
        "{vias:?}"
    );
    for t in &o.graph.targets {
        for f in ["default", "all"] {
            assert!(
                o.graph
                    .targets
                    .iter()
                    .any(
                        |u| (&u.krate, &u.kind, &u.target) == (&t.krate, &t.kind, &t.target)
                            && u.features == f
                    ),
                "{t:?} lacks {f}"
            );
        }
    }
    let kinds: BTreeSet<&str> = o.graph.targets.iter().map(|t| t.kind.as_str()).collect();
    assert_eq!(kinds, ["bin", "lib"].into_iter().collect());
}

#[test]
fn gate_measure_binds_layer_graph_digest() {
    let out = graph_out("digest");
    let doc =
        gate_measure(&repo(), Path::new(FULL_GRAPH), &[], &out, &no_controls).expect("measure");
    let bytes = fs::read(repo().join(&out)).expect("the written graph");
    let shown = out.to_string_lossy().into_owned();
    assert_eq!(
        doc.results[2],
        (
            "layer_graph".to_owned(),
            graph_digest(&bytes).to_hex(),
            true
        )
    );
    assert_eq!(
        doc.results[1],
        ("full_graph_findings".to_owned(), "0".to_owned(), true)
    );
    let tree = check(&repo()).expect("the tree checks");
    assert_eq!(
        doc.results[0],
        (
            "findings".to_owned(),
            tree.refusals.len().to_string(),
            tree.refusals.is_empty()
        )
    );
    assert_eq!(encode_graph(&tree.graph), bytes, "the graph is the tree's");
    assert_eq!(
        doc.thresholds,
        vec![("back_edges".to_owned(), "0".to_owned())]
    );
    for input in [
        LAYERS_TOML,
        "Cargo.toml",
        "ingest/Cargo.toml",
        "crates/xtask/tests/fixtures/layers/full_graph/Cargo.toml.fixture",
        shown.as_str(),
    ] {
        assert!(
            doc.inputs.iter().any(|i| i == input),
            "{input} not in {:?}",
            doc.inputs
        );
    }
    let mut sorted = doc.inputs.clone();
    sorted.sort();
    assert_eq!(sorted, doc.inputs);
    assert_eq!((doc.n, doc.n_eff, doc.synthetic), (1, None, false));
    assert!(doc.controls.is_empty());
    let p8_doc = gates::encode_measure_doc(&doc);
    assert_eq!(gates::parse_measure_doc(&p8_doc).expect("parses"), doc);
    // Metamorphic: measuring the same tree again gives the same graph digest.
    let again = gate_measure(
        &repo(),
        Path::new(FULL_GRAPH),
        &[],
        &graph_out("digest-again"),
        &no_controls,
    )
    .expect("measure");
    assert_eq!(again.results[2], doc.results[2]);
}

#[test]
fn gate_measure_controls_in_order() {
    let doc = gate_measure(
        &repo(),
        Path::new(FULL_GRAPH),
        &GATE_CONTROLS,
        &graph_out("controls"),
        &in_process,
    )
    .expect("measure");
    let got: Vec<(&str, i64, Option<i64>, i64)> = doc
        .controls
        .iter()
        .map(|c| (c.fixture.as_str(), c.expected, c.observed, c.exit))
        .collect();
    let want: Vec<(&str, i64, Option<i64>, i64)> = GATE_CONTROLS
        .iter()
        .map(|f| (*f, 524, Some(524), 8))
        .collect();
    assert_eq!(got, want);
    let digests: BTreeSet<[u8; 32]> = doc.controls.iter().map(|c| c.digest).collect();
    assert_eq!(
        digests.len(),
        GATE_CONTROLS.len(),
        "each control's output differs"
    );
    assert_eq!(
        doc.results[1],
        ("full_graph_findings".to_owned(), "0".to_owned(), true)
    );
    // A planted fixture of another check is refused, not recorded.
    let err = gate_measure(
        &repo(),
        Path::new(FULL_GRAPH),
        &["early-carbon"],
        &graph_out("controls-wrong"),
        &in_process,
    )
    .expect_err("an allowlist fixture");
    assert!(err.message.contains("not a check-layers control"), "{err}");
}

#[test]
fn full_graph_flag_checks_the_fixture() {
    let base = repo();
    let args: Vec<String> = ["--full-graph", FULL_GRAPH].map(str::to_owned).to_vec();
    let (code, out, err) = run(&args, &base);
    assert_eq!((code, err.as_str()), (0, ""), "{out}");
    assert!(
        out.starts_with(&format!(
            "check-layers: ok (full graph {FULL_GRAPH}): 34 packages"
        )),
        "{out}"
    );
    let (code, _, err) = run(&["--full-graph".to_owned()], &base);
    assert_eq!(code, 2, "{err}");
}

#[test]
fn growth_m2_split_and_no_price_back_edges_refused_524() {
    let reg = load_registry(&repo()).expect("layers.toml");
    let eval_case = |files: &[(&str, &str)], extra_pkgs: Vec<Package>, deps: &[&str]| {
        let map: BTreeMap<String, String> = files
            .iter()
            .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
            .collect();
        let mut pkgs = vec![Package {
            name: "fforest-growth".to_owned(),
            manifest: "crates/fforest-growth/Cargo.toml".to_owned(),
            deps: deps
                .iter()
                .map(|d| Dep {
                    package: (*d).to_owned(),
                    extern_name: d.replace('-', "_"),
                    kind: DepKind::Normal,
                })
                .collect(),
            targets: vec![Target {
                name: "fforest_growth".to_owned(),
                kind: TargetKind::Lib,
                src: "crates/fforest-growth/src/lib.rs".to_owned(),
            }],
        }];
        pkgs.extend(extra_pkgs);
        let read = |p: &str| map.get(p).cloned();
        evaluate(&reg, &pkgs, &read)
    };
    let stub_pkg = |name: &str| Package {
        name: name.to_owned(),
        manifest: format!("crates/{name}/Cargo.toml"),
        deps: vec![],
        targets: vec![Target {
            name: name.replace('-', "_"),
            kind: TargetKind::Lib,
            src: format!("crates/{name}/src/lib.rs"),
        }],
    };

    // 1. K0 fforest-growth::cards importing K1 fforest-growth::state -> 524.
    let o1 = eval_case(
        &[
            ("crates/fforest-growth/src/lib.rs", "pub mod state; pub mod cards;\n"),
            ("crates/fforest-growth/src/state.rs", "pub struct S;\n"),
            ("crates/fforest-growth/src/cards.rs", "use crate::state::S;\npub fn f(_: S) {}\n"),
        ],
        vec![],
        &[],
    );
    assert!(!o1.refusals.is_empty(), "cards -> state must be refused 524");

    // 2. fforest-growth::state importing fforest-growth::inventory -> 524.
    let o2 = eval_case(
        &[
            ("crates/fforest-growth/src/lib.rs", "pub mod state; pub mod inventory;\n"),
            ("crates/fforest-growth/src/inventory.rs", "pub struct B;\n"),
            ("crates/fforest-growth/src/state.rs", "use crate::inventory::B;\npub fn f(_: B) {}\n"),
        ],
        vec![],
        &[],
    );
    assert!(!o2.refusals.is_empty(), "state -> inventory must be refused 524");

    // 3. fforest-growth -> fforest-market (INV-GROW-16) -> 524.
    let o3 = eval_case(
        &[
            ("crates/fforest-growth/src/lib.rs", "pub fn f() { let _ = fforest_market::P; }\n"),
            ("crates/fforest-market/src/lib.rs", "pub const P: u32 = 1;\n"),
        ],
        vec![stub_pkg("fforest-market")],
        &["fforest-market"],
    );
    assert!(!o3.refusals.is_empty(), "growth -> market must be refused 524");

    // 4. fforest-growth -> fforest-carbon (INV-GROW-16) -> 524.
    let o4 = eval_case(
        &[
            ("crates/fforest-growth/src/lib.rs", "pub fn f() { let _ = fforest_carbon::C; }\n"),
            ("crates/fforest-carbon/src/lib.rs", "pub const C: u32 = 1;\n"),
        ],
        vec![stub_pkg("fforest-carbon")],
        &["fforest-carbon"],
    );
    assert!(!o4.refusals.is_empty(), "growth -> carbon must be refused 524");
}

#[test]
fn no_lev_algebra_in_regime() {
    // B3D-WP-05b-16 (BD-184): check-layers passes on the real workspace (including
    // `fforest-market::regime`), and a planted `fforest-market::regime` module importing
    // `fforest-market::value` (K2 -> K4) is refused with FFOREST-REF-524 (exit 8).
    let root = repo();
    let real = check(&root).expect("real repo check-layers");
    assert!(
        real.refusals.is_empty(),
        "real workspace must pass check-layers with zero refusals: {:?}",
        real.refusals
    );

    let reg = load_registry(&root).expect("layers.toml");
    let files: BTreeMap<String, String> = [
        (
            "crates/fforest-market/src/lib.rs",
            "pub mod regime;\npub mod value;\n",
        ),
        (
            "crates/fforest-market/src/value.rs",
            "pub fn land_expectation_value() -> i64 { 0 }\n",
        ),
        (
            "crates/fforest-market/src/regime.rs",
            "use crate::value::land_expectation_value;\npub fn bad() -> i64 { land_expectation_value() }\n",
        ),
    ]
    .into_iter()
    .map(|(k, v)| (k.to_owned(), v.to_owned()))
    .collect();
    let pkgs = vec![Package {
        name: "fforest-market".to_owned(),
        manifest: "crates/fforest-market/Cargo.toml".to_owned(),
        deps: vec![],
        targets: vec![Target {
            name: "fforest_market".to_owned(),
            kind: TargetKind::Lib,
            src: "crates/fforest-market/src/lib.rs".to_owned(),
        }],
    }];
    let read = |p: &str| files.get(p).cloned();
    let planted = evaluate(&reg, &pkgs, &read);
    assert!(
        !planted.refusals.is_empty(),
        "planted regime -> value import must be refused 524"
    );
    assert!(
        planted
            .refusals
            .iter()
            .all(|r| r.code == Some(524) && r.exit() == 8),
        "expected FFOREST-REF-524 exit 8, got {:?}",
        planted.refusals
    );
}
