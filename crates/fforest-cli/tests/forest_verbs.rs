//! `BD-186` §14.7 & §15.7 `forest` registry, envelope, CELL-EVID append, CAS `FitReceipt`,
//! `H_cal` holdout horizon, drain/capacity, reconcile chain, class-key admission, locked-name
//! `322`, Real-world `308`, non-settable parameter `621`, and `ADR-REG-07` search tests.

use fforest_claim::claim::{CalibrationFlag, NotCalibReason};
use fforest_cli::Output;
use fforest_cli::forest::{
    HoldoutGateRecord, async_job_accepted_value, calibration_for_horizon, guard_agent_settable_key,
    guard_agent_settable_value, inventory_drain_report, load_fit_receipt_from_cas,
    next_actions_for_regime_refusal, parse_reconcile_chain, persist_fit_receipt_in_cas,
    supersede_evidence_in_cell_evid,
};
use fforest_cli::verbs::generated::{built_verbs, run};
use fforest_core::canonical::{self, Canonical, Value, obj};
use fforest_core::data_contract::FIA_UNIT_INCHES;
use fforest_core::ids::{
    CELL_EVID, Digest32, EventRef, StandId, TenantId, VintageSplitId, WorldKind,
};
use fforest_core::kernelctl::DeterminismClass;
use fforest_core::money::wide::WideFrac;
use fforest_core::registry::{self, Table, Value as TomlValue};
use fforest_core::time::{CivilDate, ForestTime, TimeBounds, TimeEvidence, TimeSource};
use fforest_core::units::{BasisSet, ExactQty, ProductClass, QtyValue, Ratio};
use fforest_growth::families::DataLineage;
use fforest_growth::fit::cluster::Cr1Covariance;
use fforest_growth::fit::contract::{FIT_RECEIPT_DOMAIN, FitReceipt};
use fforest_growth::fit::{
    GrowthEstimand, GrowthEstimatorKind, GrowthFitContract, HeightChangeRule, MortalityEstimand,
};
use fforest_growth::inventory::AgeProductCell;
use fforest_growth::inventory::belief::{CUSTOM_GROWTH_EVIDENCE, Evidence, fmt_belief};
use fforest_growth::inventory::reconcile::ChainLink;
use fforest_growth::inventory::rollforward::{RollForward, UNIT_ROLLFORWARD_VOLUME};
use fforest_growth::state::Period;
use fforest_ledger::ledger::RecordKind;
use fforest_ledger::ledger::store::{CellJournal, StoreOptions};
use fforest_market::regime::search::{
    FULL_GRAMMAR_SPEC_DRAWS, MAX_FINALISTS, REGIME_SEARCH_HOLDOUT_DOMAIN, RegimeGrammar,
    RegimeSearchConfig, RegimeSearchOutcome, SearchAdvantageEvaluator, derive_holdout_seed_root,
    expanded_grammar_count, run_regime_search,
};
use fforest_market::regime::{
    Action, AgeWindow, RegimeCurrency, RegimeSpec, SimEditionTable, ThinKind, ThinTarget, Trigger,
    encode_spec,
};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

const SHADOW: &str = "shadow:forest-verbs-test";

#[path = "support/class_compile.rs"]
mod class_compile;
#[path = "support/cruise.rs"]
mod cruise;
mod support;
use support::TestDir;

impl TestDir {
    fn str(&self) -> &str {
        self.path().to_str().expect("utf8 path")
    }
}

#[test]
fn same_label_stores_are_private_and_cleaned_independently() {
    let first = TestDir::new("isolation");
    let marker = first.path().join("keep");
    fs::write(&marker, b"first").unwrap();
    let second = TestDir::new("isolation");
    assert_ne!(first.path(), second.path());
    assert_eq!(
        second.path().parent(),
        Some(Path::new(env!("CARGO_TARGET_TMPDIR")))
    );
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(
            fs::metadata(second.path()).unwrap().permissions().mode() & 0o077,
            0
        );
    }
    let path = second.path().to_owned();
    fs::write(path.join("keep"), b"second").unwrap();
    drop(second);
    assert!(!path.try_exists().unwrap());
    assert_eq!(fs::read(marker).unwrap(), b"first");
}

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .expect("repo root")
        .to_path_buf()
}

fn invoke(args: &[&str], env_world: Option<&str>) -> Output {
    let owned: Vec<String> = args.iter().map(|s| (*s).to_owned()).collect();
    run(&owned, env_world)
}

fn parse_stdout(out: &Output) -> Value {
    let trimmed = out.stdout.strip_suffix(b"\n").unwrap_or(&out.stdout);
    canonical::decode(trimmed).unwrap_or_else(|e| {
        panic!(
            "stdout not canonical JSON: {e}\nstdout={}\nstderr={}",
            String::from_utf8_lossy(&out.stdout),
            out.stderr
        )
    })
}

fn assert_refusal(out: &Output, expected_code: u16, expected_exit: u8) -> Value {
    assert_eq!(
        out.exit, expected_exit,
        "expected exit {expected_exit}, got {} (stderr={})",
        out.exit, out.stderr
    );
    let val = parse_stdout(out);
    assert_eq!(
        val.get("code").and_then(Value::as_str),
        Some(format!("FFOREST-REF-{expected_code:03}").as_str()),
        "expected code {expected_code}: {val:?}"
    );
    val
}

fn assert_six_no_claim_flags_false(env: &Value) {
    let flags = env.get("flags").expect("envelope has `flags`");
    for key in [
        "execution_authorized",
        "regulatory_compliance_claim",
        "certification_conformance_claim",
        "carbon_verification_claim",
        "consultation_adequacy_claim",
        "inventory_disclosure_claim",
    ] {
        assert_eq!(
            flags.get(key),
            Some(&Value::Bool(false)),
            "no-claim flag `{key}` must be strictly false"
        );
    }
}

fn load_forest_verb_tables() -> Vec<Table> {
    let path = repo_root().join("registries/verbs.toml");
    let bytes = fs::read(&path).expect("read registries/verbs.toml");
    let doc = registry::parse("registries/verbs.toml", &bytes).expect("parse verbs.toml");
    let Some(TomlValue::Array(items)) = doc.root.get("verb") else {
        panic!("missing [[verb]] array");
    };
    items
        .iter()
        .filter_map(|item| match item {
            TomlValue::Table(t)
                if matches!(t.get("cluster"), Some(TomlValue::Str(c)) if c == "forest") =>
            {
                Some(t.clone())
            }
            _ => None,
        })
        .collect()
}

fn req_str<'a>(t: &'a Table, key: &str) -> &'a str {
    match t.get(key) {
        Some(TomlValue::Str(s)) => s.as_str(),
        other => panic!("expected string `{key}`, got {other:?}"),
    }
}

fn req_int(t: &Table, key: &str) -> i64 {
    match t.get(key) {
        Some(TomlValue::Int(n)) => *n,
        other => panic!("expected int `{key}`, got {other:?}"),
    }
}

fn req_bool(t: &Table, key: &str) -> bool {
    match t.get(key) {
        Some(TomlValue::Bool(b)) => *b,
        other => panic!("expected bool `{key}`, got {other:?}"),
    }
}

fn req_strs(t: &Table, key: &str) -> Vec<String> {
    match t.get(key) {
        Some(TomlValue::Array(items)) => items
            .iter()
            .map(|v| match v {
                TomlValue::Str(s) => s.clone(),
                other => panic!("expected string in `{key}`, got {other:?}"),
            })
            .collect(),
        other => panic!("expected string array `{key}`, got {other:?}"),
    }
}

fn arg_names(t: &Table) -> Vec<String> {
    match t.get("arg") {
        Some(TomlValue::Array(items)) => items
            .iter()
            .map(|v| match v {
                TomlValue::Table(a) => req_str(a, "name").to_owned(),
                other => panic!("expected arg table, got {other:?}"),
            })
            .collect(),
        None => Vec::new(),
        other => panic!("unexpected arg field: {other:?}"),
    }
}

fn mcp_profile_cluster(t: &Table) -> (String, String) {
    let Some(TomlValue::Table(m)) = t.get("mcp") else {
        panic!("missing [verb.mcp] on {}", req_str(t, "name"));
    };
    (
        req_str(m, "profile").to_owned(),
        req_str(m, "cluster").to_owned(),
    )
}

// ------------------------------------------------------------------------------------------------ registry tests

#[test]
fn verbs_toml_rows_forest_21() {
    let rows = load_forest_verb_tables();
    assert_eq!(rows.len(), 21, "expected exactly 21 forest rows");
    let names: Vec<&str> = rows.iter().map(|t| req_str(t, "name")).collect();
    let mut sorted = names.clone();
    sorted.sort();
    assert_eq!(names, sorted, "forest rows must be canonically sorted");
    for row in &rows {
        let (profile, _) = mcp_profile_cluster(row);
        assert_eq!(
            profile,
            "land",
            "forest row {} must use MCP profile `land`",
            req_str(row, "name")
        );
    }
}

#[test]
fn mcp_subclusters_7_each() {
    let rows = load_forest_verb_tables();
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    for row in &rows {
        let (_, cluster) = mcp_profile_cluster(row);
        *counts.entry(cluster).or_insert(0) += 1;
    }
    assert_eq!(
        counts.len(),
        3,
        "expected 3 forest MCP sub-clusters: {counts:?}"
    );
    assert_eq!(counts.get("forest.inventory"), Some(&7));
    assert_eq!(counts.get("forest.growth"), Some(&7));
    assert_eq!(counts.get("forest.regime"), Some(&7));
}

#[test]
fn async_verbs_take_wait_and_async() {
    let rows = load_forest_verb_tables();
    let expected: BTreeSet<&str> = [
        "forest growth fit",
        "forest growth skill test",
        "forest inventory voi",
        "forest regime search",
    ]
    .into_iter()
    .collect();
    let mut observed = BTreeSet::new();
    for row in &rows {
        let name = req_str(row, "name");
        let latency = req_str(row, "latency_class");
        let args = arg_names(row);
        if latency == "async_job" {
            observed.insert(name);
            assert!(args.iter().any(|a| a == "--wait"), "{name} missing --wait");
            assert!(
                args.iter().any(|a| a == "--async"),
                "{name} missing --async"
            );
        }
    }
    assert_eq!(observed, expected);
}

#[test]
fn async_job_rows_default_timeout_30() {
    let rows = load_forest_verb_tables();
    let mut checked = 0usize;
    for row in &rows {
        let name = req_str(row, "name");
        if matches!(
            name,
            "forest growth fit"
                | "forest growth skill test"
                | "forest inventory voi"
                | "forest regime search"
        ) {
            assert_eq!(req_str(row, "latency_class"), "async_job", "{name}");
            assert_eq!(req_int(row, "default_timeout_s"), 30, "{name}");
            assert_eq!(req_str(row, "dry_run"), "n/a", "{name}");
            assert_eq!(req_str(row, "idempotency"), "principal+inputs", "{name}");
            checked += 1;
        }
    }
    assert_eq!(checked, 4);
}

#[test]
fn verbs_toml_forest_row_values() {
    let rows = load_forest_verb_tables();
    let by_name: BTreeMap<&str, &Table> = rows.iter().map(|r| (req_str(r, "name"), r)).collect();

    // (name, milestone, kind, latency, timeout, dry_run, idempotency, pagination, worlds_len)
    let spec: [_; 21] = [
        (
            "forest growth contrast",
            "M1",
            "read",
            "bounded_sync",
            120,
            "n/a",
            "",
            false,
            4,
        ),
        (
            "forest growth family show",
            "M0",
            "read",
            "fast_sync",
            10,
            "n/a",
            "",
            true,
            4,
        ),
        (
            "forest growth fit",
            "M1",
            "commit",
            "async_job",
            30,
            "n/a",
            "principal+inputs",
            false,
            4,
        ),
        (
            "forest growth forecast register",
            "M1",
            "commit",
            "bounded_sync",
            120,
            "available",
            "principal+inputs",
            false,
            4,
        ),
        (
            "forest growth project",
            "M0",
            "read",
            "bounded_sync",
            120,
            "n/a",
            "",
            false,
            4,
        ),
        (
            "forest growth skill test",
            "M1",
            "commit",
            "async_job",
            30,
            "n/a",
            "principal+inputs",
            false,
            4,
        ),
        (
            "forest growth validity",
            "M1",
            "read",
            "bounded_sync",
            120,
            "n/a",
            "",
            false,
            4,
        ),
        (
            "forest inventory assimilate",
            "M0",
            "commit",
            "bounded_sync",
            120,
            "available",
            "principal+inputs",
            false,
            4,
        ),
        (
            "forest inventory cut",
            "M0",
            "commit",
            "bounded_sync",
            120,
            "available",
            "principal+inputs",
            false,
            4,
        ),
        (
            "forest inventory drain",
            "M1",
            "read",
            "fast_sync",
            10,
            "n/a",
            "",
            false,
            4,
        ),
        (
            "forest inventory reconcile",
            "M1",
            "read",
            "bounded_sync",
            120,
            "n/a",
            "",
            false,
            4,
        ),
        (
            "forest inventory rollforward",
            "M1",
            "read",
            "fast_sync",
            10,
            "n/a",
            "",
            false,
            4,
        ),
        (
            "forest inventory show",
            "M0",
            "read",
            "fast_sync",
            10,
            "n/a",
            "",
            false,
            4,
        ),
        (
            "forest inventory voi",
            "M2",
            "read",
            "async_job",
            30,
            "n/a",
            "principal+inputs",
            false,
            4,
        ),
        (
            "forest regime check",
            "M0",
            "commit",
            "bounded_sync",
            120,
            "available",
            "principal+inputs",
            false,
            3,
        ),
        (
            "forest regime compare",
            "M1",
            "read",
            "bounded_sync",
            120,
            "n/a",
            "",
            false,
            3,
        ),
        (
            "forest regime compile",
            "M0",
            "commit",
            "bounded_sync",
            120,
            "available",
            "principal+inputs",
            false,
            3,
        ),
        (
            "forest regime explain",
            "M0",
            "explain",
            "fast_sync",
            10,
            "n/a",
            "",
            false,
            3,
        ),
        (
            "forest regime flip",
            "M1",
            "read",
            "bounded_sync",
            120,
            "n/a",
            "",
            false,
            3,
        ),
        (
            "forest regime search",
            "M1",
            "read",
            "async_job",
            30,
            "n/a",
            "principal+inputs",
            false,
            3,
        ),
        (
            "forest regime treatments",
            "M0",
            "read",
            "fast_sync",
            10,
            "n/a",
            "",
            false,
            3,
        ),
    ];

    for (name, ms, kind, lat, timeout, dry, idem, page, wlen) in spec {
        let row = by_name
            .get(name)
            .unwrap_or_else(|| panic!("missing {name}"));
        assert_eq!(req_str(row, "milestone"), ms, "{name} milestone");
        assert_eq!(req_str(row, "kind"), kind, "{name} kind");
        assert_eq!(req_str(row, "latency_class"), lat, "{name} latency");
        assert_eq!(req_int(row, "default_timeout_s"), timeout, "{name} timeout");
        assert_eq!(req_str(row, "dry_run"), dry, "{name} dry_run");
        assert_eq!(req_str(row, "idempotency"), idem, "{name} idempotency");
        assert_eq!(
            req_bool(row, "pagination_supported"),
            page,
            "{name} pagination"
        );
        assert!(
            !req_bool(row, "batch_stdin_supported"),
            "{name} batch_stdin"
        );
        assert!(
            !req_bool(row, "confirm_digest_required"),
            "{name} confirm_digest"
        );
        assert_eq!(req_str(row, "action_class"), "", "{name} action_class");

        let worlds = req_strs(row, "worlds");
        assert_eq!(worlds.len(), wlen, "{name} worlds");
        if wlen == 3 {
            assert_eq!(
                worlds,
                vec!["sim", "replay", "shadow"],
                "{name} regime worlds"
            );
        } else {
            assert_eq!(
                worlds,
                vec!["sim", "replay", "shadow", "real"],
                "{name} growth/inv worlds"
            );
        }

        let dot = name.replace(' ', ".");
        assert_eq!(
            req_str(row, "input_schema"),
            format!("{dot}.input"),
            "{name}"
        );
        assert_eq!(
            req_str(row, "output_schema"),
            format!("{dot}.output"),
            "{name}"
        );
        let refusals = req_strs(row, "refusals");
        assert!(
            refusals.iter().any(|r| r == "FFOREST-REF-114"),
            "{name} must list FFOREST-REF-114"
        );
    }
}

#[test]
fn regime_search_row_async_job() {
    let rows = load_forest_verb_tables();
    let row = rows
        .iter()
        .find(|r| req_str(r, "name") == "forest regime search")
        .expect("forest regime search row");
    assert_eq!(req_str(row, "latency_class"), "async_job");
    assert_eq!(req_str(row, "kind"), "read");
    assert_eq!(req_str(row, "idempotency"), "principal+inputs");
    assert_eq!(req_int(row, "default_timeout_s"), 30);

    let accepted = async_job_accepted_value("forest regime search", Digest32([0x5Au8; 32]), 30);
    assert_eq!(
        accepted.get("status").and_then(Value::as_str),
        Some("job.accepted")
    );
    let job = accepted.get("job").expect("JobView");
    let job_id = job.get("job_id").and_then(Value::as_str).expect("job_id");
    assert!(job_id.starts_with("JOB-"), "job_id={job_id}");
    assert_eq!(job.get("wait_s"), Some(&Value::Int(30)));
    assert_eq!(
        job.get("verb").and_then(Value::as_str),
        Some("forest regime search")
    );
    let next = accepted
        .get("next_actions")
        .and_then(Value::as_array)
        .expect("next_actions");
    assert_eq!(
        next.first().and_then(Value::as_str),
        Some(format!("fforest job status {job_id}").as_str())
    );
    assert_six_no_claim_flags_false(&accepted);
}

// ------------------------------------------------------------------------------------------------ locked-name & world guards

#[test]
fn inventory_voi_locked_before_m2_322() {
    // Absent from built_verbs() and top-level help discovery.
    assert!(
        !built_verbs()
            .iter()
            .any(|v| v.name == "forest inventory voi"),
        "forest inventory voi must not appear in built_verbs before M2"
    );
    let help = invoke(&["--help"], None);
    assert_eq!(help.exit, 0);
    let help_text = std::str::from_utf8(&help.stdout).unwrap();
    assert!(!help_text.contains("forest inventory voi"));

    // Direct invocation and --help refuse FFOREST-REF-322 (exit 2).
    let out = invoke(
        &[
            "forest",
            "inventory",
            "voi",
            "--card",
            "c1",
            "--measurement",
            "m1",
            "--stands",
            "S1",
            "--world",
            SHADOW,
            "--json",
        ],
        None,
    );
    assert_refusal(&out, 322, 2);

    let help_voi = invoke(&["forest", "inventory", "voi", "--help"], None);
    assert_refusal(&help_voi, 322, 2);
}

#[test]
fn regime_real_world_refused_308() {
    let dir = TestDir::new("real308");
    let cases: [&[&str]; 4] = [
        &[
            "forest",
            "regime",
            "check",
            "--spec",
            "x.json",
            "--world",
            "real:public",
            "--json",
        ],
        &[
            "forest",
            "regime",
            "compile",
            "--spec",
            "x.json",
            "--class",
            "k",
            "--cut",
            SIM_HEX,
            "--world",
            "real:public",
            "--json",
        ],
        &[
            "forest",
            "regime",
            "treatments",
            "--stand-type",
            "k",
            "--world",
            "real:public",
            "--json",
        ],
        &[
            "forest",
            "regime",
            "explain",
            "COL-1111111111111111111111111111111111111111111111111111111111111111",
            "--store",
            dir.str(),
            "--world",
            "real:public",
            "--json",
        ],
    ];
    for args in cases {
        let out = invoke(args, None);
        assert_refusal(&out, 308, 7);
    }
}

// ------------------------------------------------------------------------------------------------ fixtures

#[path = "../examples/forest_stand/fixture.rs"]
mod fixture;
use fixture::{
    SIM_HEX, SIM_WORLD, legal_sim_thin_regime, sample_thin_card_envelope, sim_world_obj,
};

fn setup_store(dir: &TestDir) {
    fixture::setup_store(dir.path()).unwrap();
}

fn supply_stand(dir: &TestDir, class: &str, dbh: f64) -> String {
    supply_horizon(dir, class, dbh, 2)
}

fn supply_horizon(dir: &TestDir, class: &str, dbh: f64, horizon: u16) -> String {
    setup_store(dir);
    let out = invoke(
        &[
            "forest",
            "inventory",
            "cut",
            "--as-of",
            "2026-01-01T00:00:00Z",
            "--store",
            dir.str(),
            "--world",
            SIM_WORLD,
            "--json",
        ],
        None,
    );
    assert_eq!(out.exit, 0, "{}", out.stderr);
    let cut = parse_stdout(&out).get("evidence_cut").unwrap().clone();
    let forest = dir.path().join("forest");
    let stand = fixture::stand(&cut, class, dbh, horizon);
    fs::write(
        forest.join("stands/S1.json"),
        canonical::encode(&stand).unwrap(),
    )
    .unwrap();
    cut.as_str().unwrap().to_owned()
}

fn stage_regime(dir: &TestDir, spec: &RegimeSpec) -> String {
    let path = dir.path().join("forest/regimes");
    fs::create_dir_all(&path).unwrap();
    fs::write(
        path.join(format!("{}.json", spec.id.0.to_hex())),
        encode_spec(spec).unwrap(),
    )
    .unwrap();
    spec.id.0.to_hex()
}

// Fresh process for every call, with the same isolated store. The storage marker
// exercises test-only admission, not host qualification.
fn process(dir: &TestDir, argv: &[&str], world: &str) -> Output {
    process_at(dir, argv, world, "1767225601000000")
}

fn process_at(dir: &TestDir, argv: &[&str], world: &str, clock: &str) -> Output {
    let marker = Digest32([0xee; 32]).to_hex();
    process_with_storage(dir, argv, world, clock, Some(&marker))
}

fn process_with_storage(
    dir: &TestDir,
    argv: &[&str],
    world: &str,
    clock: &str,
    marker: Option<&str>,
) -> Output {
    let args = ["forest"]
        .into_iter()
        .chain(argv.iter().copied())
        .chain(["--store", dir.str(), "--world", world, "--json"])
        .map(str::to_owned)
        .collect::<Vec<_>>();
    let out = fforest_runtime::run_subprocess_with_env(
        Path::new(env!("CARGO_BIN_EXE_fforest")),
        &args,
        None,
        &[
            ("FFOREST_STORAGE_EVIDENCE", marker),
            ("FFOREST_LEDGER_CLOCK_US", Some(clock)),
            ("FFOREST_PRINCIPAL", None),
            ("FFOREST_CARDS", None),
        ],
    )
    .unwrap();
    Output {
        exit: u8::try_from(out.exit_code.expect("normal exit")).unwrap(),
        stdout: out.stdout,
        stderr: String::from_utf8(out.stderr).unwrap(),
    }
}
fn successful(out: Output) -> Value {
    assert_eq!(out.exit, 0, "{}", out.stderr);
    let v = parse_stdout(&out);
    assert_six_no_claim_flags_false(&v);
    v
}
fn store_contents(dir: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    let mut contents = BTreeMap::new();
    for item in fs::read_dir(dir).unwrap() {
        let p = item.unwrap().path();
        if p.is_dir() {
            contents.insert(p.clone(), Vec::new());
            contents.extend(store_contents(&p));
        } else {
            contents.insert(p.clone(), fs::read(p).unwrap());
        }
    }
    contents
}

#[test]
fn process_unwritable_evidence_leaves_no_tally_cut_or_cas_payload() {
    let dir = TestDir::new("no-evidence-writer");
    setup_store(&dir);
    let prior = successful(process(
        &dir,
        &["inventory", "cut", "--as-of", "1767225599000000"],
        SIM_WORLD,
    ));
    let file = dir.path().join("plot.json");
    fs::write(
        &file,
        br#"{"CruisePlot":{"design":{"Cruise":{"plot_ac":0.0625,"points":1,"prism_baf":null}},"tally":[[]]}}"#,
    )
    .unwrap();
    let mut args = vec![
        "inventory",
        "assimilate",
        "--cut",
        prior.get("evidence_cut").unwrap().as_str().unwrap(),
        "--evidence",
        file.to_str().unwrap(),
    ];
    let before = store_contents(dir.path());
    let call =
        |args: &[&str]| process_with_storage(&dir, args, SIM_WORLD, "1767225600000000", None);
    assert_refusal(&call(&args), 245, 5);
    assert_eq!(store_contents(dir.path()), before);
    args.push("--dry-run");
    successful(call(&args));
    assert_eq!(store_contents(dir.path()), before);
}

#[test]
fn process_projection_and_explanation_use_the_same_physical_run() {
    let dir = TestDir::new("compile-process");
    let key = "loblolly:si70:age15:planted";
    let spec = legal_sim_thin_regime();
    let spec_file = dir.path().join("regime.json");
    fs::write(&spec_file, encode_spec(&spec).unwrap()).unwrap();
    let spec_path = spec_file.to_str().unwrap();
    let cut = supply_stand(&dir, key, 10.0);
    let base = dir.path().join("forest");
    fs::write(
        base.join("cards.json"),
        canonical::encode(&Value::Array(vec![
            sample_thin_card_envelope(key).to_value(),
        ]))
        .unwrap(),
    )
    .unwrap();
    // Dropping establishment used to be the "positive" fixture. It must fail.
    let illegal = RegimeSpec::new(
        spec.steps[1..].to_vec(),
        spec.edition.clone(),
        spec.currency,
        spec.continuation,
    )
    .unwrap();
    let invalid = dir.path().join("illegal.json");
    fs::write(&invalid, encode_spec(&illegal).unwrap()).unwrap();
    let before = store_contents(dir.path());
    assert_refusal(
        &process(
            &dir,
            &["regime", "check", "--spec", invalid.to_str().unwrap()],
            SIM_WORLD,
        ),
        140,
        3,
    );
    assert_eq!(store_contents(dir.path()), before);
    let checked = successful(process(
        &dir,
        &["regime", "check", "--spec", spec_path],
        SIM_WORLD,
    ));
    let id = checked
        .get("payload")
        .unwrap()
        .get("regime_id")
        .unwrap()
        .as_str()
        .unwrap();
    let project = |stand: &str, cut: &str| {
        process(
            &dir,
            &[
                "growth",
                "project",
                "--stand",
                stand,
                "--cut",
                cut,
                "--regime",
                id,
                "--currency",
                "cubic",
                "--horizon",
                "2y",
            ],
            SIM_WORLD,
        )
    };
    let compile = [
        "regime", "compile", "--spec", spec_path, "--stand", "S1", "--cut", &cut,
    ];
    let before = store_contents(dir.path());
    assert_refusal(&project("S2", &cut), 217, 6);
    assert_refusal(&project("S1", SIM_HEX), 217, 6);
    let projected = successful(project("S1", &cut));
    let p = projected.get("payload").unwrap();
    let mut dry = compile.to_vec();
    dry.push("--dry-run");
    let preview = successful(process(&dir, &dry, SIM_WORLD));
    let class = [
        "regime",
        "compile",
        "--spec",
        spec_path,
        "--class",
        key,
        "--cut",
        &cut,
        "--dry-run",
    ];
    assert_eq!(successful(process(&dir, &class, SIM_WORLD)), preview);
    assert_eq!(store_contents(dir.path()), before);
    let committed = successful(process(&dir, &compile, SIM_WORLD));
    let c = committed.get("payload").unwrap();
    assert_eq!(
        c.get("column_id"),
        preview.get("payload").unwrap().get("column_id")
    );
    assert_eq!(p.get("column_ref"), c.get("column_ref"));
    let col_id = c.get("column_id").unwrap().as_str().unwrap();
    let explain = || process(&dir, &["regime", "explain", col_id], SIM_WORLD);
    let cold = successful(explain());
    let e = cold.get("payload").unwrap();
    assert_eq!(e.get("rotation"), Some(&Value::Null));
    assert_eq!(
        p.get("cash_events")
            .expect("projection dropped the dated activity quantities"),
        e.get("cash_events").unwrap()
    );
    assert_eq!(p.get("priced"), Some(&Value::Bool(false)));
    let production = p.get("production").unwrap();
    assert_eq!(c.get("production"), Some(production));
    assert_eq!(e.get("production"), Some(production));
    assert_eq!(
        preview.get("payload").unwrap().get("production"),
        Some(production)
    );
    assert_eq!(production.get("unit"), Some(&Value::str("ft3/ac")));
    assert_eq!(production.get("conversion"), Some(&Value::str("native")));
    assert_eq!(e.get("terminal_state"), p.get("terminal_state"));
    assert_eq!(e.get("step_witnesses"), p.get("step_witnesses"));
    assert_eq!(e.get("triggers_fired"), p.get("events"));
    assert_eq!(e.get("cards_used").unwrap().as_array().unwrap().len(), 1);
    let events = p.get("events").unwrap().as_array().unwrap();
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].get("step_idx"), Some(&Value::Int(1)));
    let steps = p.get("step_witnesses").unwrap().as_array().unwrap();
    assert_eq!(steps.len(), 3);
    let flows = |key: &str| {
        steps[0]
            .get("balance")
            .unwrap()
            .get(key)
            .unwrap()
            .as_array()
            .unwrap()
            .iter()
            .map(|v| f64::from_value(v).unwrap())
            .sum::<f64>()
    };
    assert!(flows("opening") > 0.0 && flows("removals") > 0.0);
    let grown = flows("opening") - flows("removals") + flows("accretion");
    assert!(flows("accretion") > 0.0 && flows("mortality") > 0.0);
    assert!((flows("mortality") - grown * (1.0 - 0.98_f64.powf(0.2))).abs() < 1e-10);
    assert_eq!(flows("reclass_in"), 0.0);
    assert_eq!(flows("reclass_out"), 0.0);
    let residual = flows("opening") + flows("accretion")
        - flows("mortality")
        - flows("removals")
        - flows("closing");
    // The underlying 701 check runs on the unadjusted projected flows. In
    // addition, reconcile the signed f32 storage effect to absolute tolerance.
    assert!(residual.abs() / flows("opening") < 1e-6);
    let storage = flows("storage_adjustment");
    assert!(storage.abs() < 0.001);
    assert!((flows("accretion") - 104.303617).abs() < 1e-6);
    assert!((flows("mortality") - 8.278913).abs() < 1e-6);
    assert!((storage - 0.000061698).abs() < 1e-9);
    let residual = residual + storage;
    assert!(residual.abs() < 1e-6, "volume residual {residual}");
    verify_production(p);
    let alternative = fixture::unthinned_regime();
    let path = dir.path().join("unthinned.json");
    fs::write(&path, encode_spec(&alternative).unwrap()).unwrap();
    let hold = successful(process(
        &dir,
        &[
            "regime",
            "compile",
            "--spec",
            path.to_str().unwrap(),
            "--stand",
            "S1",
            "--cut",
            &cut,
        ],
        SIM_WORLD,
    ));
    let alt = hold.get("payload").unwrap();
    let hold_id = alt.get("column_id").unwrap().as_str().unwrap();
    assert_ne!(hold_id, col_id);
    let saved = successful(process(&dir, &["regime", "explain", hold_id], SIM_WORLD));
    let h = saved.get("payload").unwrap();
    verify_production(h);
    let unthinned = h.get("production").unwrap();
    assert_eq!(alt.get("production"), Some(unthinned));
    assert_eq!(unthinned.get("basis"), production.get("basis"));
    assert_eq!(unthinned.get("opening"), production.get("opening"));
    assert_eq!(
        f64::from_value(unthinned.get("removals").unwrap()).unwrap(),
        0.0
    );
    assert!(
        h.get("triggers_fired")
            .unwrap()
            .as_array()
            .unwrap()
            .is_empty()
    );
    assert_eq!(successful(explain()), cold);
    eprintln!("S1 unthinned, same opening. Replayed {hold_id}.");
    eprintln!(
        "S1 at age 15, first balance in ft3/ac. Opening {:.6}, accretion {:.6}, mortality {:.6}, thin {:.6}, storage {storage:.9}, closing {:.6}, residual {residual:.3e}. One event over two years. Replayed {col_id}.",
        flows("opening"),
        flows("accretion"),
        flows("mortality"),
        flows("removals"),
        flows("closing")
    );
    for selector in [
        vec!["--stand", "S1", "--support", "stand"],
        vec!["--ownership", "--support", "ownership"],
    ] {
        let mut args = vec!["inventory", "show", "--quantity", "ba,tpa,vol"];
        args.extend(selector.iter().copied());
        let value = successful(process(&dir, &args, SIM_WORLD));
        let target = value.get("payload").unwrap().get("target").unwrap();
        let rows = target.get("stands").unwrap().as_array().unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(
            rows[0].get("belief").unwrap(),
            production.get("basis").unwrap().get("belief").unwrap()
        );
        let q = rows[0].get("measurements").unwrap().as_array().unwrap();
        let measurement = |i: usize| f64::from_value(q[i].get("value").unwrap()).unwrap();
        assert!((measurement(0) - 220.0 * 100.0 * std::f64::consts::PI / 576.0).abs() < 1e-8);
        assert_eq!(measurement(1), 220.0);
        assert_eq!(measurement(2), flows("opening"));
        let products = q[2]
            .get("by_product")
            .expect("inventory discarded the opening product mix")
            .as_array()
            .unwrap();
        let saved = unthinned.get("by_product").unwrap().as_array().unwrap();
        assert_eq!(products.len(), 6);
        assert_eq!(products.len(), saved.len());
        for (read, compiled) in products.iter().zip(saved) {
            assert_eq!(read.get("product"), compiled.get("product"));
            assert_eq!(read.get("value"), compiled.get("opening"));
            assert_eq!(read.get("total"), None);
        }
        assert!(q[..2].iter().all(|m| m.get("by_product").is_none()));
        assert_eq!(
            rows[0].get("state"),
            None,
            "raw stand documents must not escape the adapter"
        );
        if selector[0] == "--ownership" {
            assert_eq!(
                target.get("missing_stands"),
                Some(&Value::Array(vec![Value::str("S2")]))
            );
        }
    }
    assert_eq!(supply_stand(&dir, key, 11.0), cut);
    let changed = successful(project("S1", &cut));
    for k in [
        "terminal_state",
        "receipt_digest",
        "step_witnesses",
        "production",
    ] {
        assert_ne!(
            changed.get("payload").unwrap().get(k),
            p.get(k),
            "{k} did not respond to diameter"
        );
    }
    assert_eq!(successful(explain()), cold);
    fs::write(base.join(format!("columns/{col_id}.json")), b"{}").unwrap();
    assert_refusal(&explain(), 218, 8);
    supply_stand(&dir, key, 10.0);
    let damaged = store_contents(dir.path());
    assert_refusal(&process(&dir, &compile, SIM_WORLD), 218, 8);
    assert_eq!(store_contents(dir.path()), damaged);
    let second = fs::read_to_string(base.join("stands/S1.json"))
        .unwrap()
        .replace("\"S1\"", "\"S2\"");
    fs::write(base.join("stands/S2.json"), second).unwrap();
    let batch = successful(process(&dir, &class, SIM_WORLD));
    assert_eq!(
        batch
            .get("payload")
            .unwrap()
            .get("columns")
            .unwrap()
            .as_array()
            .unwrap()
            .len(),
        2
    );
    fs::write(base.join(format!("cuts/{cut}.json")), b"{}").unwrap();
    assert_refusal(&project("S1", &cut), 218, 8);
}

#[test]
fn process_rotations_replay_committed_cuts_and_successor_stock() {
    let dir = TestDir::new("rotations");
    let key = "loblolly:si70:age15:planted";
    let cut = supply_horizon(&dir, key, 10.0, fixture::ROTATION_YEARS);
    fs::write(
        dir.path().join("forest/cards.json"),
        canonical::encode(&Value::Array(vec![
            sample_thin_card_envelope(key).to_value(),
        ]))
        .unwrap(),
    )
    .unwrap();
    let path = dir.path().join("regime.json");
    let compile = || {
        process(
            &dir,
            &[
                "regime",
                "compile",
                "--stand",
                "S1",
                "--cut",
                &cut,
                "--spec",
                path.to_str().unwrap(),
            ],
            SIM_WORLD,
        )
    };
    let mut last_cut = None;
    for (spec, thin) in [
        (legal_sim_thin_regime(), true),
        (fixture::unthinned_regime(), false),
    ] {
        let spec = fixture::rotations(spec);
        let id = stage_regime(&dir, &spec);
        fs::write(&path, encode_spec(&spec).unwrap()).unwrap();
        let before = store_contents(dir.path());
        let projection = successful(process(
            &dir,
            &[
                "growth",
                "project",
                "--stand",
                "S1",
                "--cut",
                &cut,
                "--regime",
                &id,
                "--currency",
                "cubic",
                "--horizon",
                "49y",
            ],
            SIM_WORLD,
        ));
        let p = projection.get("payload").unwrap();
        verify_production(p);
        assert_eq!(store_contents(dir.path()), before);
        let compiled = successful(compile());
        let c = compiled.get("payload").unwrap();
        let col = c.get("column_id").unwrap().as_str().unwrap();
        assert_eq!(
            col.strip_prefix("COL-"),
            p.get("receipt_digest").unwrap().as_str()
        );
        let saved = store_contents(dir.path());
        let cold = successful(process(&dir, &["regime", "explain", col], SIM_WORLD));
        assert_eq!(store_contents(dir.path()), saved);
        let e = cold.get("payload").unwrap();
        let file = dir
            .path()
            .join("forest/columns")
            .join(format!("{col}.json"));
        let record = canonical::decode(&saved[&file]).unwrap();
        let core = record.get("column").unwrap();
        assert_eq!(e.get("regime_id"), Some(&spec.id.to_value()));
        assert_eq!(e.get("validity"), core.get("validity"));
        assert_eq!(e.get("cash_events"), core.get("cash"));
        assert!(e.get("cash_events").unwrap().as_array().unwrap().len() >= 7);
        check_rehashed_columns(&dir, &file, &record);
        for field in ["production", "terminal_state", "rotation", "column_ref"] {
            assert_eq!(p.get(field), c.get(field));
            assert_eq!(p.get(field), e.get(field));
        }
        assert_eq!(e.get("step_witnesses"), p.get("step_witnesses"));
        assert_eq!(
            e.get("obligations_created")
                .unwrap()
                .as_array()
                .unwrap()
                .len(),
            2
        );
        let r = e.get("rotation").unwrap();
        let harvests = r.get("harvests").unwrap().as_array().unwrap();
        let plantings = r.get("plantings").unwrap().as_array().unwrap();
        assert_eq!(harvests.len(), 2 + usize::from(thin));
        assert_eq!(plantings.len(), 2);
        let amount = |v: &Value, k| f64::from_value(v.get(k).unwrap()).unwrap();
        for (i, (year, dose)) in [(2041, 500.0), (2073, 600.0)].into_iter().enumerate() {
            let h = &harvests[i + usize::from(thin)];
            let b = &plantings[i];
            assert_eq!(h.get("kind").unwrap().as_str(), Some("FinalHarvest"));
            assert_eq!(
                h.get("cut_on").unwrap().get("year"),
                Some(&Value::Int(year))
            );
            assert_eq!(amount(h, "opening_tpa"), amount(h, "removed_tpa"));
            assert!(amount(h, "removed_tpa") > 0.0);
            assert_eq!(amount(h, "residual_tpa"), 0.0);
            assert_eq!(
                b.get("planted_on").unwrap().get("year"),
                Some(&Value::Int(year + 1))
            );
            assert_eq!(
                b.get("established_on").unwrap().get("year"),
                Some(&Value::Int(year + 2))
            );
            assert_eq!(amount(b, "planted_tpa"), dose);
            assert_eq!(amount(b, "stored_tpa"), dose * 0.90);
            assert!((amount(b, "loss_tpa") - dose * 0.10).abs() < 1e-10);
        }
        let n = amount(harvests.last().unwrap(), "removed_tpa");
        assert!((n - 450.0 * 0.98_f64.powi(6)).abs() < 0.001);
        if let Some(prev) = last_cut {
            assert_eq!(prev, n);
        }
        last_cut = Some(n);
        eprintln!(
            "S1 rotations thin={thin} second cut={n} trees/ac, age-one stock 450 and 540. Replayed {col}."
        );
    }
    // The spec is statically legal. Its declared deadline expires one day
    // before the planting boundary, so compilation must fail before persistence.
    let mut late = fixture::rotations(legal_sim_thin_regime());
    if let fforest_market::regime::Action::Regenerate { within_d, .. } = &mut late.steps[3].1 {
        *within_d = 364;
    }
    let late = RegimeSpec::new(late.steps, late.edition, late.currency, late.continuation).unwrap();
    fs::write(&path, encode_spec(&late).unwrap()).unwrap();
    let before = store_contents(dir.path());
    assert_refusal(&compile(), 141, 3);
    assert_eq!(store_contents(dir.path()), before);
}

// Recompute the outer digest to exercise the inner checks. All mutations
// start from the same good column in a disposable store.
fn check_rehashed_columns(dir: &TestDir, file: &Path, record: &Value) {
    fn member<'a>(v: &'a mut Value, key: &str) -> &'a mut Value {
        let Value::Object(fields) = v else {
            panic!("expected object")
        };
        &mut fields.iter_mut().find(|(k, _)| k == key).unwrap().1
    }
    let check = |change: fn(&mut Value), message: &str| {
        let mut forged = record.clone();
        change(&mut forged);
        let bytes = canonical::encode(&forged).unwrap();
        let changed = format!(
            "COL-{}",
            Digest32::derive("fforest.forest.compilation", &bytes).to_hex()
        );
        fs::write(file.with_file_name(format!("{changed}.json")), bytes).unwrap();
        let before = store_contents(dir.path());
        let refused = process(dir, &["regime", "explain", &changed], SIM_WORLD);
        assert_refusal(&refused, 218, 8);
        assert!(refused.stderr.contains(message), "{}", refused.stderr);
        assert_eq!(store_contents(dir.path()), before);
    };
    check(
        |v| *member(member(v, "column"), "cash") = Value::Array(vec![]),
        "activities",
    );
    check(
        |v| *member(member(v, "production"), "unit") = Value::str("tons/ac"),
        "saved unit",
    );
    check(
        |v| *member(member(v, "production"), "standing") = Value::Int(100000),
        "saved standing",
    );
    check(
        |v| {
            let Value::Array(products) = member(member(v, "production"), "by_product") else {
                unreachable!()
            };
            products.swap(0, 1);
        },
        "saved by_product",
    );
    check(
        |v| {
            let Value::Array(steps) = member(v, "step_witnesses") else {
                unreachable!()
            };
            *member(&mut steps[0], "digest") = Digest32([0; 32]).to_value();
        },
        "step digest",
    );
    check(
        |v| {
            let Value::Array(steps) = member(v, "step_witnesses") else {
                unreachable!()
            };
            steps.swap(0, 1);
        },
        "discontinuous",
    );
    check(
        |v| {
            let Value::Array(steps) = member(v, "step_witnesses") else {
                unreachable!()
            };
            steps.pop();
        },
        "growth boundary",
    );
    check(
        |v| {
            let Value::Array(steps) = member(v, "step_witnesses") else {
                unreachable!()
            };
            let balance = member(&mut steps[0], "balance");
            *member(balance, "closing") = Value::Array(vec![Value::Int(100000); 6]);
            let digest =
                Digest32::derive("fforest.forest.step", &canonical::encode(balance).unwrap());
            *member(&mut steps[0], "digest") = digest.to_value();
        },
        "701",
    );
}

/// Rebuild all six rows from the persisted per-period arrays, without the
/// production helper used by the command. Count the closing stock only once.
#[test]
fn process_production_uses_pinned_cards_and_replays_after_registry_change() {
    use fforest_growth::inventory::contrast::PhysicalCurrency;
    for (kind, flag, unit, coefficients) in [
        (
            PhysicalCurrency::GreenTons,
            "tons",
            "green short ton/ac",
            [0.70, 0.75, 0.80, 0.85, 0.90, 0.95],
        ),
        (
            PhysicalCurrency::BiomassCarbonStock,
            "biomass",
            "tC/ac",
            [0.10, 0.11, 0.12, 0.13, 0.14, 0.15],
        ),
    ] {
        let dir = TestDir::new(flag);
        let key = "loblolly:si70:age15:planted";
        let cut = supply_horizon(&dir, key, 10.0, fixture::ROTATION_YEARS);
        let opening = dir.path().join("forest/stands/S1.json");
        let mut stand = canonical::decode(&fs::read(&opening).unwrap()).unwrap();
        fixture::supply_conversions(dir.path(), &mut stand).unwrap();
        let write = |v: &Value| fs::write(&opening, canonical::encode(v).unwrap()).unwrap();
        write(&stand);
        fs::write(
            dir.path().join("forest/cards.json"),
            canonical::encode(&Value::Array(vec![
                sample_thin_card_envelope(key).to_value(),
            ]))
            .unwrap(),
        )
        .unwrap();
        let spec = fixture::in_currency(fixture::rotations(legal_sim_thin_regime()), kind);
        let id = stage_regime(&dir, &spec);
        let path = dir.path().join("regime.json");
        fs::write(&path, encode_spec(&spec).unwrap()).unwrap();
        let project = || {
            process(
                &dir,
                &[
                    "growth",
                    "project",
                    "--stand",
                    "S1",
                    "--cut",
                    &cut,
                    "--regime",
                    &id,
                    "--currency",
                    flag,
                    "--horizon",
                    "49y",
                ],
                SIM_WORLD,
            )
        };
        let compile = || {
            process(
                &dir,
                &[
                    "regime",
                    "compile",
                    "--stand",
                    "S1",
                    "--cut",
                    &cut,
                    "--spec",
                    path.to_str().unwrap(),
                ],
                SIM_WORLD,
            )
        };
        let before = store_contents(dir.path());
        let projected = successful(project());
        assert_eq!(store_contents(dir.path()), before);
        let p = projected.get("payload").unwrap();
        verify_production(p);
        let cubic = p.get("production").unwrap();
        assert_eq!(cubic.get("conversion"), Some(&Value::str("applied")));
        let converted = cubic.get("converted").unwrap();
        assert_eq!(converted.get("unit"), Some(&Value::str(unit)));
        let cards = converted.get("cards").unwrap().as_array().unwrap();
        assert_eq!(cards.len(), 6);
        let rows = |v: &Value| v.get("by_product").unwrap().as_array().unwrap().to_vec();
        let cubic_rows = rows(cubic);
        let result = rows(converted);
        assert_eq!(result.len(), 6);
        let number = |v: &Value, k: &str| f64::from_value(v.get(k).unwrap()).unwrap();
        for field in ["opening", "standing", "removals"] {
            let mut total = 0.;
            for (i, coefficient) in coefficients.iter().enumerate() {
                assert_eq!(cards[i].get("product"), cubic_rows[i].get("product"));
                assert_eq!(result[i].get("product"), cubic_rows[i].get("product"));
                let expected = number(&cubic_rows[i], field) * 0.3048_f64.powi(3) * coefficient;
                assert!((number(&result[i], field) - expected).abs() < 1e-10);
                total += expected;
            }
            assert!((number(converted, field) - total).abs() < 1e-10);
        }
        assert!(
            (number(converted, "standing_plus_removals")
                - number(converted, "standing")
                - number(converted, "removals"))
            .abs()
                < 1e-10
        );

        // Every explicit selection must be usable before creating a column.
        let pins = stand
            .get("production_cards")
            .unwrap()
            .get(kind.as_str())
            .unwrap()
            .as_array()
            .unwrap();
        let other_kind = if flag == "tons" {
            "BiomassCarbonStock"
        } else {
            "GreenTons"
        };
        let other_cards = stand
            .get("production_cards")
            .unwrap()
            .get(other_kind)
            .unwrap()
            .clone();
        for (invalid, code, exit) in [
            (Value::Array(vec![]), 109, 3),
            (Value::Array(vec![pins[0].clone(); 2]), 109, 3),
            (Value::Array(vec![pins[5].clone()]), 109, 3),
            (Value::Array(vec![Value::str("broken-pin")]), 218, 8),
            (other_cards, 105, 3),
        ] {
            let mut bad = stand.clone();
            let Value::Object(fields) = &mut bad else {
                unreachable!()
            };
            fields
                .iter_mut()
                .find(|(k, _)| k == "production_cards")
                .unwrap()
                .1 = obj([(kind.as_str(), invalid)]);
            write(&bad);
            let before = store_contents(dir.path());
            let refused = compile();
            assert_refusal(&refused, code, exit);
            assert_eq!(before, store_contents(dir.path()));
        }
        write(&stand);
        let built = successful(compile());
        let c = built.get("payload").unwrap();
        let col = c.get("column_id").unwrap().as_str().unwrap();
        assert_eq!(
            col.strip_prefix("COL-"),
            p.get("receipt_digest").unwrap().as_str()
        );
        assert_eq!(c.get("production"), Some(cubic));
        // Change only the same-id card's coefficient using another valid form.
        let file = |i| {
            dir.path()
                .join(format!("cards/synthetic-{}-{i}.json", kind.as_str()))
        };
        let mut changed = canonical::decode(&fs::read(file(0)).unwrap()).unwrap();
        let other = canonical::decode(&fs::read(file(1)).unwrap()).unwrap();
        let Value::Object(fields) = &mut changed else {
            unreachable!()
        };
        fields.iter_mut().find(|(k, _)| k == "form").unwrap().1 =
            other.get("form").unwrap().clone();
        fs::write(file(0), canonical::encode(&changed).unwrap()).unwrap();
        let saved = store_contents(dir.path());
        for failure in [project(), compile()] {
            assert_refusal(&failure, 109, 3);
        }
        assert_eq!(store_contents(dir.path()), saved);
        fs::copy(file(1), dir.path().join("cards/duplicate.json")).unwrap();
        let with_duplicate = store_contents(dir.path());
        let failure = compile();
        assert_refusal(&failure, 109, 3);
        assert!(failure.stderr.contains("duplicate conversion card id"));
        let cold = successful(process(&dir, &["regime", "explain", col], SIM_WORLD));
        assert_eq!(cold.get("payload").unwrap().get("production"), Some(cubic));
        assert_eq!(store_contents(dir.path()), with_duplicate);
    }
}

fn verify_production(payload: &Value) {
    let s = payload.get("production").unwrap();
    let steps = payload.get("step_witnesses").unwrap().as_array().unwrap();
    let by_product = s.get("by_product").unwrap().as_array().unwrap();
    assert_eq!(by_product.len(), 6);
    let mut total = 0.0;
    for (index, row) in by_product.iter().enumerate() {
        let flow = |step: &Value, key| {
            let vector = step
                .get("balance")
                .unwrap()
                .get(key)
                .unwrap()
                .as_array()
                .unwrap();
            f64::from_value(&vector[index]).unwrap()
        };
        let opening = flow(&steps[0], "opening");
        let standing = flow(steps.last().unwrap(), "closing");
        let removals = steps.iter().map(|step| flow(step, "removals")).sum::<f64>();
        assert_eq!(
            row.get("product"),
            Some(&fforest_growth::state::PRODUCTS[index].to_value())
        );
        for (key, value) in [
            ("opening", opening),
            ("standing", standing),
            ("removals", removals),
        ] {
            assert_eq!(f64::from_value(row.get(key).unwrap()).unwrap(), value);
        }
        total += standing + removals;
    }
    let actual = f64::from_value(s.get("standing_plus_removals").unwrap()).unwrap();
    assert!((total - actual).abs() < 1e-9);
}

#[test]
fn process_correction_cites_the_record_and_preserves_historical_cuts() {
    let dir = TestDir::new("correction");
    setup_store(&dir);
    let file = dir.path().join("input.json");
    let event = |tag| Evidence::Disturbance {
        event: EventRef(Digest32([tag; 32])),
    };
    let correct = |target: Digest32, replacement: Value| {
        obj([
            ("kind", Value::str("Supersede")),
            ("replacement", replacement),
            ("supersedes", target.to_value()),
        ])
    };
    let save = |input: Value| fs::write(&file, canonical::encode(&input).unwrap()).unwrap();
    let append = |cut: &Value, t: &str, dry: bool| {
        let mut args = vec![
            "inventory",
            "assimilate",
            "--cut",
            cut.get("evidence_cut").unwrap().as_str().unwrap(),
            "--evidence",
            file.to_str().unwrap(),
        ];
        if dry {
            args.push("--dry-run");
        }
        process_at(&dir, &args, SHADOW, t)
    };
    let digest = |result: &Value, index: usize| {
        let ids = result
            .get("payload")
            .unwrap()
            .get("appended_records")
            .unwrap();
        Digest32::from_value(&ids.as_array().unwrap()[index]).unwrap()
    };
    let t1 = "1767225601000000";
    let t2 = "1767225602000000";
    let t3 = "1767225603000000";
    let empty = successful(process(
        &dir,
        &["inventory", "cut", "--as-of", "1767225600000000"],
        SHADOW,
    ));
    save(event(1).to_value());
    let one = successful(append(&empty, t1, false));
    let first = digest(&one, 0);
    let correction = correct(first, event(2).to_value());
    save(Value::Array(vec![event(3).to_value(), correction.clone()]));
    let before = store_contents(dir.path());
    let preview = successful(append(&one, t2, true));
    assert_eq!(store_contents(dir.path()), before);
    let two = successful(append(&one, t2, false));
    assert_eq!(preview.get("evidence_cut"), two.get("evidence_cut"));
    assert_eq!(digest(&preview, 1), digest(&two, 1));
    let second = digest(&two, 1);
    let after = store_contents(dir.path());
    assert_refusal(&append(&one, t3, false), 238, 6);
    assert_eq!(store_contents(dir.path()), after);

    let next = correct(second, event(4).to_value());
    for (bad, code, exit) in [
        (correction, 238, 6),
        (correct(Digest32([77; 32]), event(2).to_value()), 217, 6),
        (Value::Array(vec![next.clone(), next.clone()]), 238, 6),
        (
            correct(second, obj([("kind", Value::str("CachedProjection"))])),
            706,
            3,
        ),
        (
            correct(second, obj([("kind", Value::str("FvsOutput"))])),
            709,
            3,
        ),
        (
            correct(second, obj([("site_index", Value::Int(40))])),
            621,
            7,
        ),
        (
            obj([
                ("kind", Value::str("Supersede")),
                ("replacement", event(4).to_value()),
            ]),
            218,
            8,
        ),
    ] {
        save(bad);
        let saved = store_contents(dir.path());
        for dry in [true, false] {
            assert_refusal(&append(&two, t3, dry), code, exit);
            assert_eq!(store_contents(dir.path()), saved);
        }
    }
    save(next);
    let three = successful(append(&two, t3, false));
    let world = WorldKind::Shadow {
        tenant: TenantId::new("forest-verbs-test").unwrap(),
    };
    let journal = CellJournal::open(dir.path(), CELL_EVID, world, StoreOptions::default()).unwrap();
    journal.verify().unwrap();
    let records = journal.records().unwrap();
    assert_eq!(records.len(), 4);
    let cas = fforest_ledger::cas::CasStore::open(dir.path()).unwrap();
    for (row, (tag, id, cites)) in records.iter().zip([
        (1, first, vec![]),
        (3, digest(&two, 0), vec![]),
        (2, second, vec![first]),
        (4, digest(&three, 0), vec![second]),
    ]) {
        assert_eq!(row.digest().unwrap(), id);
        assert_eq!(row.cites, cites);
        assert_eq!(
            cas.get(row.body, 4096).unwrap(),
            fmt_belief::encode(&event(tag)).unwrap()
        );
    }
    for (t, cut, n) in [(t1, one, 1), (t2, two, 3), (t3, three, 4)] {
        let replay = successful(process(
            &dir,
            &["inventory", "cut", "--as-of", t, "--dry-run"],
            SHADOW,
        ));
        assert_eq!(replay.get("evidence_cut"), cut.get("evidence_cut"));
        assert_eq!(
            replay.get("payload").unwrap().get("event_count"),
            Some(&Value::Int(n))
        );
        eprintln!("Rebuilt cut at {t} with {n} records and intact prior bodies");
    }
}

#[test]
fn process_assimilation_reproduces_the_committed_cut() {
    let dir = TestDir::new("batch");
    setup_store(&dir);
    let take = |t: &str| successful(process(&dir, &["inventory", "cut", "--as-of", t], SHADOW));
    let old = take("1767225600000000");
    let prior = old.get("evidence_cut").unwrap().as_str().unwrap();
    let events = Value::Array(
        [31, 32]
            .into_iter()
            .map(|i| {
                Evidence::Disturbance {
                    event: EventRef(Digest32([i; 32])),
                }
                .to_value()
            })
            .collect(),
    );
    let file = dir.path().join("input.json");
    fs::write(&file, canonical::encode(&events).unwrap()).unwrap();
    let argv = [
        "inventory",
        "assimilate",
        "--cut",
        prior,
        "--evidence",
        file.to_str().unwrap(),
    ];
    let mut dry = argv.to_vec();
    dry.push("--dry-run");
    let before = store_contents(dir.path());
    let preview = successful(process(&dir, &dry, SHADOW));
    assert_eq!(store_contents(dir.path()), before);
    let committed = successful(process(&dir, &argv, SHADOW));
    let p = committed.get("payload").unwrap();
    for k in ["new_cut", "appended_records"] {
        assert_eq!(p.get(k), preview.get("payload").unwrap().get(k));
    }
    let rebuilt = take("1767225601000000");
    assert_eq!(p.get("new_cut"), rebuilt.get("evidence_cut"));
    assert_eq!(
        rebuilt.get("payload").unwrap().get("event_count"),
        Some(&Value::Int(2))
    );
    let after = store_contents(dir.path());
    assert_refusal(&process(&dir, &argv, SHADOW), 238, 6);
    assert_eq!(store_contents(dir.path()), after);
    eprintln!(
        "Rebuilt cut {} from two committed CELL-EVID records. The preview matched and the stale cut was refused.",
        p.get("new_cut").unwrap().as_str().unwrap()
    );
}

fn inventory_event(dir: &TestDir, tag: u8) -> (PathBuf, PathBuf) {
    let bytes = fmt_belief::encode(&Evidence::Disturbance {
        event: EventRef(Digest32([tag; 32])),
    })
    .unwrap();
    let input = dir.path().join(format!("event-{tag}.json"));
    fs::write(&input, &bytes).unwrap();
    let cas = fforest_ledger::cas::CasStore::open(dir.path()).unwrap();
    (
        input,
        cas.object_path(fforest_core::cas::root(&bytes).unwrap()),
    )
}

#[test]
fn process_evidence_cut_checks_only_visible_bodies_and_recovers_after_repair() {
    let dir = TestDir::new("body");
    setup_store(&dir);
    let cut = |t: &str| {
        process(
            &dir,
            &["inventory", "cut", "--as-of", t, "--dry-run"],
            SHADOW,
        )
    };
    let initial = successful(process(
        &dir,
        &["inventory", "cut", "--as-of", "1767225600000000"],
        SHADOW,
    ));
    let append = |prior: &Value, file: &Path, time| {
        let id = prior.get("evidence_cut").unwrap().as_str().unwrap();
        process_at(
            &dir,
            &[
                "inventory",
                "assimilate",
                "--cut",
                id,
                "--evidence",
                file.to_str().unwrap(),
            ],
            SHADOW,
            time,
        )
    };
    let (first, _) = inventory_event(&dir, 11);
    let one = successful(append(&initial, &first, "1767225601000000"));
    let (second, body) = inventory_event(&dir, 12);
    let two = successful(append(&one, &second, "1767225602000000"));
    let healthy = store_contents(dir.path());
    let backup = dir.path().join("held-body");
    fs::rename(&body, &backup).unwrap();
    let missing = store_contents(dir.path());
    assert_refusal(&cut("1767225602000000"), 218, 8);
    assert_refusal(&append(&two, &first, "1767225603000000"), 218, 8);
    assert_eq!(
        successful(cut("1767225601000000")).get("evidence_cut"),
        one.get("evidence_cut")
    );
    assert_eq!(store_contents(dir.path()), missing);
    fs::rename(&backup, &body).unwrap();
    let original = fs::read(&body).unwrap();
    let mut changed = original.clone();
    *changed.last_mut().unwrap() ^= 1;
    fs::write(&body, changed).unwrap();
    let damaged = store_contents(dir.path());
    assert_refusal(&cut("1767225602000000"), 218, 8);
    assert_eq!(store_contents(dir.path()), damaged);
    fs::write(&body, original).unwrap();
    assert_eq!(
        successful(cut("1767225602000000")).get("evidence_cut"),
        two.get("evidence_cut")
    );
    assert_eq!(store_contents(dir.path()), healthy);
}

#[test]
fn process_evidence_equal_clock_cannot_invalidate_prior_cut() {
    let dir = TestDir::new("equal-clock");
    let prior = supply_stand(&dir, "Sim", 12.0);
    let (input, _) = inventory_event(&dir, 1);
    let argv = [
        "inventory",
        "assimilate",
        "--cut",
        &prior,
        "--evidence",
        input.to_str().unwrap(),
    ];
    let mut dry = argv.to_vec();
    dry.push("--dry-run");
    let before = store_contents(dir.path());
    for args in [&dry[..], &argv[..]] {
        assert_refusal(
            &process_at(&dir, args, SIM_WORLD, "1767225600000000"),
            110,
            2,
        );
    }
    assert_eq!(store_contents(dir.path()), before);
    successful(process(&dir, &argv, SIM_WORLD));
    let old = successful(process(
        &dir,
        &[
            "inventory",
            "cut",
            "--as-of",
            "1767225600000000",
            "--dry-run",
        ],
        SIM_WORLD,
    ));
    assert_eq!(
        old.get("evidence_cut").unwrap().as_str(),
        Some(prior.as_str())
    );
}

#[test]
fn process_evidence_batch_enforces_the_single_item_guards_before_any_append() {
    let dir = TestDir::new("guard");
    let prior = supply_stand(&dir, "Sim", 12.0);
    let file = dir.path().join("batch.json");
    for (kind, code) in [("CachedProjection", 706), ("FvsOutput", 709)] {
        let batch = Value::Array(vec![
            Evidence::Disturbance {
                event: EventRef(Digest32([23; 32])),
            }
            .to_value(),
            obj([("kind", Value::str(kind))]),
        ]);
        fs::write(&file, canonical::encode(&batch).unwrap()).unwrap();
        let before = store_contents(dir.path());
        let out = process(
            &dir,
            &[
                "inventory",
                "assimilate",
                "--cut",
                &prior,
                "--evidence",
                file.to_str().unwrap(),
            ],
            SIM_WORLD,
        );
        assert_refusal(&out, code, 3);
        assert_eq!(store_contents(dir.path()), before);
    }
}

#[test]
fn process_evidence_cut_rejects_a_valid_cas_object_with_the_wrong_schema() {
    use fforest_ledger::ledger::LedgerRecord;
    use fforest_ledger::ledger::store::StorageModel;

    let dir = TestDir::new("bad-schema");
    setup_store(&dir);
    let mut journal = CellJournal::open(
        dir.path(),
        CELL_EVID,
        sim_world_obj(),
        StoreOptions {
            storage_model: StorageModel::RecordedExt4LinuxX86_64 {
                evidence: Digest32([0xee; 32]),
            },
            ..Default::default()
        },
    )
    .unwrap();
    let head = journal.genesis().unwrap();
    let mut cas = fforest_ledger::cas::CasStore::open(dir.path()).unwrap();
    let body = cas.put_bytes(br#"{"Disturbance":{}}"#).unwrap().root;
    let t = ForestTime::from_micros(1767225600000000);
    let record = LedgerRecord {
        cell: CELL_EVID,
        epoch: head.epoch(),
        seq: 1,
        prev: head.digest(),
        body,
        cites: vec![],
        kind: RecordKind::Custom(CUSTOM_GROWTH_EVIDENCE),
        author: None,
        recorded: TimeBounds::new(
            t,
            t,
            TimeEvidence {
                source: TimeSource::HostClock,
                receipt: None,
            },
        )
        .unwrap(),
    };
    let anchor = journal.anchor().unwrap();
    journal
        .append(head.expected(), &anchor, &[record], |_| Ok(()))
        .unwrap();
    journal.verify().unwrap();
    let before = store_contents(dir.path());
    let out = process(
        &dir,
        &["inventory", "cut", "--as-of", "1767225600000000"],
        SIM_WORLD,
    );
    assert_refusal(&out, 218, 8);
    assert_eq!(store_contents(dir.path()), before);
}

#[test]
fn process_evidence_loss_blocks_inventory_and_compilation_on_the_affected_cut() {
    let dir = TestDir::new("stand-event");
    setup_store(&dir);
    let start = successful(process(
        &dir,
        &["inventory", "cut", "--as-of", "1767225599000000"],
        SIM_WORLD,
    ));
    let prior = start.get("evidence_cut").unwrap().as_str().unwrap();
    let (file, body) = inventory_event(&dir, 52);
    let ev = canonical::decode(&fs::read(&file).unwrap()).unwrap();
    fs::write(
        &file,
        canonical::encode(&Value::Array(vec![ev.clone(), ev])).unwrap(),
    )
    .unwrap();
    let appended = successful(process_at(
        &dir,
        &[
            "inventory",
            "assimilate",
            "--cut",
            prior,
            "--evidence",
            file.to_str().unwrap(),
        ],
        SIM_WORLD,
        "1767225600000000",
    ));
    let cut = appended.get("evidence_cut").unwrap();
    let rebuilt = successful(process(
        &dir,
        &["inventory", "cut", "--as-of", "1767225600000000"],
        SIM_WORLD,
    ));
    assert_eq!(rebuilt.get("evidence_cut"), Some(cut));
    let payload = rebuilt.get("payload").unwrap();
    assert_eq!(payload.get("event_count"), Some(&Value::Int(2)));
    assert_eq!(payload.get("verified_event_bodies"), Some(&Value::Int(1)));
    let key = "loblolly:si70:age15:planted";
    let forest = dir.path().join("forest");
    fs::write(
        forest.join("stands/S1.json"),
        canonical::encode(&fixture::stand(cut, key, 10.0, 2)).unwrap(),
    )
    .unwrap();
    fs::write(
        forest.join("cards.json"),
        canonical::encode(&Value::Array(vec![
            sample_thin_card_envelope(key).to_value(),
        ]))
        .unwrap(),
    )
    .unwrap();
    let spec = dir.path().join("regime.json");
    fs::write(&spec, encode_spec(&legal_sim_thin_regime()).unwrap()).unwrap();
    let compile = [
        "regime",
        "compile",
        "--spec",
        spec.to_str().unwrap(),
        "--stand",
        "S1",
        "--cut",
        cut.as_str().unwrap(),
        "--dry-run",
    ];
    let show = [
        "inventory",
        "show",
        "--stand",
        "S1",
        "--quantity",
        "ba,tpa,vol",
        "--support",
        "stand",
    ];
    let expected = successful(process(&dir, &compile, SIM_WORLD));
    let opening = successful(process(&dir, &show, SIM_WORLD));
    let backup = dir.path().join("held");
    fs::rename(&body, &backup).unwrap();
    let before = store_contents(dir.path());
    for args in [&show[..], &compile[..]] {
        assert_refusal(&process(&dir, args, SIM_WORLD), 218, 8);
    }
    assert_eq!(store_contents(dir.path()), before);
    fs::rename(&backup, &body).unwrap();
    assert_eq!(successful(process(&dir, &compile, SIM_WORLD)), expected);
    assert_eq!(successful(process(&dir, &show, SIM_WORLD)), opening);
    eprintln!(
        "Two events sharing one verified CAS body. Both stand reads refused its loss and matched after repair."
    );
}

// ------------------------------------------------------------------------------------------------ envelope & M0 verb tests

#[test]
fn growth_envelope_fields_present() {
    let dir = TestDir::new("grow-env");
    setup_store(&dir);
    let cut_out = invoke(
        &[
            "forest",
            "inventory",
            "cut",
            "--as-of",
            "2026-01-01T00:00:00Z",
            "--store",
            dir.str(),
            "--world",
            SHADOW,
            "--json",
        ],
        None,
    );
    assert_eq!(cut_out.exit, 0, "{}", cut_out.stderr);
    let val = parse_stdout(&cut_out);
    for field in [
        "realization_set",
        "spec_hash",
        "evidence_cut",
        "calibration_flag",
        "h_cal",
        "validity",
        "forms",
        "data_lineages",
        "certified",
        "flip_margins",
        "ess",
        "preferred",
        "next_actions",
    ] {
        assert!(
            val.get(field).is_some(),
            "missing growth envelope field `{field}`"
        );
    }
    let validity = val.get("validity").unwrap();
    assert!(validity.get("in").is_some());
    assert!(validity.get("out_share").is_some());
    assert_six_no_claim_flags_false(&val);
}

#[test]
fn regime_envelope_fields_present() {
    let dir = TestDir::new("reg-env");
    setup_store(&dir);
    let spec = legal_sim_thin_regime();
    let spec_path = dir.path().join("regime.json");
    fs::write(&spec_path, encode_spec(&spec).unwrap()).unwrap();

    let out = invoke(
        &[
            "forest",
            "regime",
            "check",
            "--spec",
            spec_path.to_str().unwrap(),
            "--store",
            dir.str(),
            "--world",
            SIM_WORLD,
            "--json",
        ],
        None,
    );
    assert_eq!(out.exit, 0, "{}", out.stderr);
    let val = parse_stdout(&out);
    for field in [
        "legality",
        "validity",
        "verdict",
        "flips",
        "obligations",
        "next_actions",
    ] {
        assert!(
            val.get(field).is_some(),
            "missing regime envelope field `{field}`"
        );
    }
    assert!(val.get("validity").unwrap().get("out_share").is_some());
    assert_eq!(
        val.get("payload")
            .and_then(|p| p.get("cash"))
            .and_then(Value::as_array)
            .map(<[_]>::len),
        Some(0),
        "regime check must emit zero cash lines"
    );
    assert_six_no_claim_flags_false(&val);
}

#[test]
fn next_actions_after_143_suggests_treatments() {
    let stand_type = "loblolly:si70:age15:planted";
    assert_eq!(
        next_actions_for_regime_refusal(143, stand_type),
        vec![format!(
            "fforest forest regime treatments --stand-type {stand_type}"
        )]
    );

    let dir = TestDir::new("ref143");
    let cut = supply_stand(&dir, stand_type, 10.0);
    let spec = legal_sim_thin_regime();
    let spec_path = dir.path().join("regime.json");
    fs::write(&spec_path, encode_spec(&spec).unwrap()).unwrap();

    // No response cards loaded -> compile refuses 143 and points to `forest regime treatments`.
    let out = invoke(
        &[
            "forest",
            "regime",
            "compile",
            "--spec",
            spec_path.to_str().unwrap(),
            "--class",
            stand_type,
            "--cut",
            &cut,
            "--store",
            dir.str(),
            "--world",
            SIM_WORLD,
            "--json",
        ],
        None,
    );
    assert_refusal(&out, 143, 3);
    assert!(
        out.stderr.contains(&format!(
            "fforest forest regime treatments --stand-type {stand_type}"
        )),
        "stderr missing treatments suggestion: {}",
        out.stderr
    );
}

#[test]
fn growth_project_rejects_priced_currency() {
    let dir = TestDir::new("currency");
    for priced in ["usd", "dollars", "lev", "npv", "cash"] {
        let out = invoke(
            &[
                "forest",
                "growth",
                "project",
                "--stand",
                "S1",
                "--cut",
                SIM_HEX,
                "--regime",
                "R1",
                "--horizon",
                "30y",
                "--currency",
                priced,
                "--store",
                dir.str(),
                "--world",
                SHADOW,
                "--json",
            ],
            None,
        );
        assert_refusal(&out, 110, 2);
    }

    let class = "loblolly:si70:age15:planted";
    let cut = supply_stand(&dir, class, 10.0);
    fs::write(
        dir.path().join("forest/cards.json"),
        canonical::encode(&Value::Array(vec![
            sample_thin_card_envelope(class).to_value(),
        ]))
        .unwrap(),
    )
    .unwrap();
    for physical in ["cubic", "tons", "envelope", "biomass"] {
        let source = legal_sim_thin_regime();
        let spec = RegimeSpec::new(
            source.steps,
            source.edition,
            RegimeCurrency::Physical(
                fforest_cli::forest::parse_physical_currency(physical).unwrap(),
            ),
            source.continuation,
        )
        .unwrap();
        let id = stage_regime(&dir, &spec);
        let out = invoke(
            &[
                "forest",
                "growth",
                "project",
                "--stand",
                "S1",
                "--cut",
                &cut,
                "--regime",
                &id,
                "--horizon",
                "2y",
                "--currency",
                physical,
                "--store",
                dir.str(),
                "--world",
                SIM_WORLD,
                "--json",
            ],
            None,
        );
        assert_eq!(out.exit, 0, "currency `{physical}` failed: {}", out.stderr);
        let val = parse_stdout(&out);
        let payload = val.get("payload").unwrap();
        assert_eq!(payload.get("priced"), Some(&Value::Bool(false)));
        verify_production(payload);
        let summary = payload.get("production").unwrap();
        assert_eq!(summary.get("unit"), Some(&Value::str("ft3/ac")));
        let conversion = if matches!(physical, "biomass" | "tons") {
            "conversion_cards_required"
        } else {
            "native"
        };
        assert_eq!(summary.get("conversion"), Some(&Value::str(conversion)));
        assert_eq!(
            payload
                .get("step_witnesses")
                .unwrap()
                .as_array()
                .unwrap()
                .len(),
            3
        );
        assert_eq!(payload.get("events").unwrap().as_array().unwrap().len(), 1);
    }
}

#[test]
fn may_not_set_site_index_621() {
    for forbidden in ["site_index", "--site-index", "PLANT", "MANAGED", "SDImax"] {
        let err = guard_agent_settable_key(forbidden).expect_err("must refuse 621");
        assert_eq!(err.code, Some(621));
        assert_eq!(err.exit, 7);
    }
    let bad_val = obj([("site_index", Value::Int(75))]);
    let err = guard_agent_settable_value(&bad_val).expect_err("must refuse 621");
    assert_eq!(err.code, Some(621));
    assert_eq!(err.exit, 7);

    // End-to-end through `forest growth project` when stand JSON contains `site_index`.
    let dir = TestDir::new("ref621");
    let stands_dir = dir.path().join("forest/stands");
    fs::create_dir_all(&stands_dir).unwrap();
    let bad_bytes = canonical::encode(&obj([("site_index", Value::Int(80))])).unwrap();
    fs::write(stands_dir.join("S621.json"), bad_bytes).unwrap();
    let out = invoke(
        &[
            "forest",
            "growth",
            "project",
            "--stand",
            "S621",
            "--cut",
            SIM_HEX,
            "--regime",
            "R1",
            "--horizon",
            "20y",
            "--currency",
            "cubic",
            "--store",
            dir.str(),
            "--world",
            SHADOW,
            "--json",
        ],
        None,
    );
    assert_refusal(&out, 621, 7);
}

#[test]
fn reconcile_chain_mill_refused_110() {
    let ok = parse_reconcile_chain("cruise,scale").expect("cruise,scale accepted");
    assert_eq!(ok, vec![ChainLink::Cruise, ChainLink::Scale]);

    let err = parse_reconcile_chain("cruise,scale,mill").expect_err("mill refused");
    assert_eq!(err.code, Some(110));
    assert_eq!(err.exit, 2);
}

#[test]
fn stand_type_and_class_take_class_key() {
    let dir = TestDir::new("class-key");
    let exact_key = "loblolly:si70:age15:planted";
    let prefix_key = "loblolly:si70:age15";
    let cut = supply_stand(&dir, exact_key, 10.0);
    let cards_path = dir.path().join("cards.json");
    let card_list = Value::Array(vec![
        sample_thin_card_envelope(exact_key).to_value(),
        sample_thin_card_envelope(prefix_key).to_value(),
    ]);
    fs::write(&cards_path, canonical::encode(&card_list).unwrap()).unwrap();

    // `regime treatments --stand-type` uses exact string equality (B3D-WP-05b-14).
    let tr_out = invoke(
        &[
            "forest",
            "regime",
            "treatments",
            "--stand-type",
            exact_key,
            "--cards",
            cards_path.to_str().unwrap(),
            "--store",
            dir.str(),
            "--world",
            SIM_WORLD,
            "--json",
        ],
        None,
    );
    assert_eq!(tr_out.exit, 0, "{}", tr_out.stderr);
    let tr_val = parse_stdout(&tr_out);
    let cards = tr_val
        .get("payload")
        .and_then(|p| p.get("cards"))
        .and_then(Value::as_array)
        .expect("cards array");
    assert_eq!(cards.len(), 1, "must match exact class_key only");
    assert!(cards[0].get("lineage").is_some());
    assert!(cards[0].get("band").is_some());
    assert!(cards[0].get("box").is_some());
    assert!(cards[0].get("source").is_some());

    // `regime compile --class` accepts the same class_key and persists a column that `regime explain` reads.
    let spec = legal_sim_thin_regime();
    let spec_path = dir.path().join("regime.json");
    fs::write(&spec_path, encode_spec(&spec).unwrap()).unwrap();
    let cmp_out = invoke(
        &[
            "forest",
            "regime",
            "compile",
            "--spec",
            spec_path.to_str().unwrap(),
            "--class",
            exact_key,
            "--cut",
            &cut,
            "--cards",
            cards_path.to_str().unwrap(),
            "--store",
            dir.str(),
            "--world",
            SIM_WORLD,
            "--json",
        ],
        None,
    );
    assert_eq!(cmp_out.exit, 0, "{}", cmp_out.stderr);
    let cmp_val = parse_stdout(&cmp_out);
    let col_id = cmp_val
        .get("payload")
        .and_then(|p| p.get("column_id"))
        .and_then(Value::as_str)
        .expect("column_id");
    assert!(col_id.starts_with("COL-"));

    let exp_out = invoke(
        &[
            "forest",
            "regime",
            "explain",
            col_id,
            "--store",
            dir.str(),
            "--world",
            SIM_WORLD,
            "--json",
        ],
        None,
    );
    assert_eq!(exp_out.exit, 0, "{}", exp_out.stderr);
    let exp_val = parse_stdout(&exp_out);
    let payload = exp_val.get("payload").unwrap();
    assert_eq!(
        payload.get("column_id").and_then(Value::as_str),
        Some(col_id)
    );
    assert_eq!(
        payload
            .get("cards_used")
            .and_then(Value::as_array)
            .map(<[_]>::len),
        Some(1)
    );
    assert_eq!(
        payload
            .get("triggers_fired")
            .and_then(Value::as_array)
            .map(<[_]>::len),
        Some(1),
        "only the age-15 thin actually fired"
    );
    assert!(payload.get("observations_read").is_some());
    assert!(payload.get("obligations_created").is_some());
    assert_six_no_claim_flags_false(&exp_val);
}

#[test]
fn inventory_verbs_append_evidence_to_cell_evid() {
    let dir = TestDir::new("cell-evid");
    setup_store(&dir);
    let cut_out = invoke(
        &[
            "forest",
            "inventory",
            "cut",
            "--as-of",
            "2026-01-01T00:00:00Z",
            "--store",
            dir.str(),
            "--world",
            SHADOW,
            "--json",
        ],
        None,
    );
    assert_eq!(cut_out.exit, 0, "{}", cut_out.stderr);
    let cut_hex = parse_stdout(&cut_out)
        .get("evidence_cut")
        .and_then(Value::as_str)
        .expect("evidence_cut")
        .to_owned();

    let ev1 = Evidence::Disturbance {
        event: EventRef(Digest32([0xA1; 32])),
    };
    let ev_path = dir.path().join("ev1.json");
    fs::write(&ev_path, fmt_belief::encode(&ev1).unwrap()).unwrap();

    // Explicit fixture storage model and clock, never inferred for a live invocation.
    let evidence = Digest32([0xee; 32]);
    let storage = evidence.to_hex();
    let env = [
        ("FFOREST_STORAGE_EVIDENCE", storage.as_str()),
        ("FFOREST_LEDGER_CLOCK_US", "1767225601000000"),
    ];
    let assim = fforest_cli::with_test_env(&env, || {
        invoke(
            &[
                "forest",
                "inventory",
                "assimilate",
                "--cut",
                &cut_hex,
                "--evidence",
                ev_path.to_str().unwrap(),
                "--store",
                dir.str(),
                "--world",
                SHADOW,
                "--json",
            ],
            None,
        )
    });
    assert_eq!(assim.exit, 0, "{}", assim.stderr);
    let assim_val = parse_stdout(&assim);
    let rec1_hex = assim_val
        .get("payload")
        .and_then(|p| p.get("appended_records"))
        .and_then(Value::as_array)
        .and_then(|a| a.first())
        .and_then(Value::as_str)
        .expect("appended record digest");
    let rec1_digest = Digest32::from_hex_full(rec1_hex).unwrap();

    let world = WorldKind::Shadow {
        tenant: TenantId::new("forest-verbs-test").unwrap(),
    };
    let journal = CellJournal::open(
        dir.path(),
        CELL_EVID,
        world.clone(),
        StoreOptions::default(),
    )
    .expect("open CELL-EVID");
    let recs = journal.records().unwrap();
    assert_eq!(recs.len(), 1);
    assert_eq!(recs[0].kind, RecordKind::Custom(CUSTOM_GROWTH_EVIDENCE));
    assert_eq!(recs[0].author, None);
    assert_eq!(recs[0].digest().unwrap(), rec1_digest);

    // Correction appends a Supersede citing rec1 while leaving rec1 intact (no edit/delete path).
    let ev2 = Evidence::Disturbance {
        event: EventRef(Digest32([0xA2; 32])),
    };
    let t = ForestTime::from_civil(CivilDate::new(2026, 2, 1).unwrap(), 0).unwrap();
    let recorded = TimeBounds::new(
        t,
        t,
        TimeEvidence {
            source: TimeSource::Mirror,
            receipt: None,
        },
    )
    .unwrap();
    let rec2_digest = supersede_evidence_in_cell_evid(
        dir.path(),
        world.clone(),
        StoreOptions {
            storage_model: fforest_ledger::ledger::store::StorageModel::RecordedExt4LinuxX86_64 {
                evidence,
            },
            ..Default::default()
        },
        rec1_digest,
        &ev2,
        recorded,
    )
    .expect("supersede appends");
    let recs_after = journal.records().unwrap();
    assert_eq!(recs_after.len(), 2);
    assert_eq!(recs_after[0].digest().unwrap(), rec1_digest);
    assert_eq!(recs_after[1].digest().unwrap(), rec2_digest);
    assert_eq!(
        recs_after[1].kind,
        RecordKind::Custom(CUSTOM_GROWTH_EVIDENCE)
    );
    assert_eq!(recs_after[1].cites, vec![rec1_digest]);

    // Submitting a cached projection refuses 706; FVS oracle output refuses 709.
    let proj_path = dir.path().join("proj.json");
    fs::write(
        &proj_path,
        canonical::encode(&obj([("kind", Value::str("CachedProjection"))])).unwrap(),
    )
    .unwrap();
    let r706 = invoke(
        &[
            "forest",
            "inventory",
            "assimilate",
            "--cut",
            &cut_hex,
            "--evidence",
            proj_path.to_str().unwrap(),
            "--store",
            dir.str(),
            "--world",
            SHADOW,
            "--json",
        ],
        None,
    );
    assert_refusal(&r706, 706, 3);

    let fvs_path = dir.path().join("fvs.json");
    fs::write(
        &fvs_path,
        canonical::encode(&obj([("kind", Value::str("FvsOutput"))])).unwrap(),
    )
    .unwrap();
    let r709 = invoke(
        &[
            "forest",
            "inventory",
            "assimilate",
            "--cut",
            &cut_hex,
            "--evidence",
            fvs_path.to_str().unwrap(),
            "--store",
            dir.str(),
            "--world",
            SHADOW,
            "--json",
        ],
        None,
    );
    assert_refusal(&r709, 709, 3);
}

#[test]
fn growth_fit_persists_fit_receipt_in_cas() {
    let dir = TestDir::new("fitrec");
    let contract = GrowthFitContract {
        estimand: GrowthEstimand::SurvivorConditional,
        estimator: GrowthEstimatorKind::LatentEndpointEiv {
            meas_sd: QtyValue {
                v: 0.1,
                unit: FIA_UNIT_INCHES,
                bases: BasisSet::new(),
            },
            rounding: QtyValue {
                v: 0.1,
                unit: FIA_UNIT_INCHES,
                bases: BasisSet::new(),
            },
        },
        mortality_estimand: MortalityEstimand::IndependentCensoring {
            assumption: "unharvested plots censored independently".to_owned(),
        },
        includes_nonpositive: true,
        height_change_rule: HeightChangeRule::ExcludeAndCount,
    };
    let receipt = FitReceipt {
        contract,
        lineage: DataLineage::OwnerPlots {
            set: fforest_core::ids::CorpusId(Digest32([0x44; 32])),
        },
        form: Digest32([0x55; 32]),
        stems: 1200,
        pairs: 450,
        counties: 18,
        cv_nll_path: vec![120.5, 118.2],
        params: vec![0.15, -0.02],
        cr1_cov: Cr1Covariance {
            dim: 2,
            clusters: 18,
            entries: vec![0.01, 0.0, 0.0, 0.02],
        },
        recovery: Some(Digest32([0x66; 32])),
        determinism: DeterminismClass::BitwisePortable,
        converged: true,
    };
    let expected_digest = Digest32::derive(FIT_RECEIPT_DOMAIN, &receipt.to_p8().unwrap());
    let persisted = persist_fit_receipt_in_cas(dir.path(), &receipt).expect("persist in CAS");
    assert_eq!(persisted.fit_receipt_digest, expected_digest);
    let loaded = load_fit_receipt_from_cas(dir.path(), expected_digest).expect("reload from CAS");
    assert_eq!(loaded, receipt);
}

#[test]
fn growth_contrast_uses_latest_holdout_record() {
    let split = VintageSplitId(Digest32([0x77; 32]));
    let record = HoldoutGateRecord {
        passed: true,
        h_cal_y: 15,
        epoch_split: split,
    };
    assert_eq!(
        calibration_for_horizon(10, Some(record)),
        (15, CalibrationFlag::HindcastOnly { split })
    );
    assert_eq!(
        calibration_for_horizon(15, Some(record)),
        (15, CalibrationFlag::HindcastOnly { split })
    );
    assert_eq!(
        calibration_for_horizon(20, Some(record)),
        (
            15,
            CalibrationFlag::NotCalibratable {
                reason: NotCalibReason::HorizonBeyondRecord,
            }
        )
    );
}

#[test]
fn growth_contrast_h_cal_zero_without_holdout_record() {
    for horizon in [1u16, 5, 15, 30] {
        assert_eq!(
            calibration_for_horizon(horizon, None),
            (
                0,
                CalibrationFlag::NotCalibratable {
                    reason: NotCalibReason::HorizonBeyondRecord,
                }
            )
        );
    }
    let failed = HoldoutGateRecord {
        passed: false,
        h_cal_y: 15,
        epoch_split: VintageSplitId(Digest32([0x88; 32])),
    };
    assert_eq!(
        calibration_for_horizon(5, Some(failed)),
        (
            0,
            CalibrationFlag::NotCalibratable {
                reason: NotCalibReason::HorizonBeyondRecord,
            }
        )
    );
}

#[test]
fn inventory_drain_against_opening_stock_over_5y() {
    let qty = |whole: i128| ExactQty {
        mantissa: whole * 1_000_000,
        scale: 6,
        unit: UNIT_ROLLFORWARD_VOLUME,
    };
    let period = Period {
        from: ForestTime::from_civil(CivilDate::new(2025, 1, 1).unwrap(), 0).unwrap(),
        years: 5,
    };
    let row_harvested = RollForward {
        cell: AgeProductCell::new(StandId::new("S1").unwrap(), 4, ProductClass::Sawlog).unwrap(),
        period,
        opening: qty(1000),
        growth: qty(200),
        mortality: qty(40),
        harvest: qty(100),
        remeasure: qty(0),
        reclass_in: qty(0),
        reclass_out: qty(0),
        closing: qty(1060),
    };
    let row_unharvested = RollForward {
        cell: AgeProductCell::new(StandId::new("S1").unwrap(), 2, ProductClass::Pulpwood).unwrap(),
        period,
        opening: qty(500),
        growth: qty(150),
        mortality: qty(25),
        harvest: qty(0),
        remeasure: qty(0),
        reclass_in: qty(0),
        reclass_out: qty(0),
        closing: qty(625),
    };
    let report = inventory_drain_report(&[row_harvested, row_unharvested]).expect("drain report");
    assert_eq!(report.len(), 2);

    // Age class 2 (drain == 0 -> growth_to_drain None; capacity = 500 / 5 = 100).
    let r0 = &report[0];
    assert_eq!(r0.age_class, 2);
    assert_eq!(r0.drain, qty(0));
    assert_eq!(r0.mortality, qty(25));
    assert_eq!(r0.growth_to_drain, None);
    assert_eq!(r0.normalized_capacity_per_y, WideFrac::integer(100));

    // Age class 4 (drain == 100 -> growth/drain = 2/1; mortality separate 40; capacity = 1000 / 5 = 200).
    let r1 = &report[1];
    assert_eq!(r1.age_class, 4);
    assert_eq!(r1.growth, qty(200));
    assert_eq!(r1.drain, qty(100));
    assert_eq!(r1.mortality, qty(40));
    assert_eq!(r1.growth_to_drain, Some(Ratio::from_parts(2, 1).unwrap()));
    assert_eq!(r1.normalized_capacity_per_y, WideFrac::integer(200));
}

#[test]
fn forest_growth_family_show_redacts_sealed_members_and_paginates() {
    let dir = TestDir::new("family-show");
    setup_store(&dir);
    let fam_dir = dir.path().join("forest/families");
    fs::create_dir_all(&fam_dir).unwrap();
    let doc = obj([
        ("axis", Value::str("diameter")),
        (
            "members",
            Value::Array(vec![
                obj([
                    ("id", Value::str("m-fvs-sn-v1")),
                    ("sealed", Value::Bool(false)),
                    ("weight", Value::Float(0.6)),
                ]),
                obj([
                    ("hash", Value::str(SIM_HEX)),
                    ("sealed", Value::Bool(true)),
                    ("secret_params", Value::str("MUST-NEVER-LEAK")),
                ]),
            ]),
        ),
    ]);
    fs::write(
        fam_dir.join("diameter.json"),
        canonical::encode(&doc).unwrap(),
    )
    .unwrap();

    let out = invoke(
        &[
            "forest",
            "growth",
            "family",
            "show",
            "--axis",
            "diameter",
            "--limit",
            "2",
            "--cursor",
            "0",
            "--store",
            dir.str(),
            "--world",
            SHADOW,
            "--json",
        ],
        None,
    );
    assert_eq!(out.exit, 0, "{}", out.stderr);
    let raw = std::str::from_utf8(&out.stdout).unwrap();
    assert!(
        !raw.contains("MUST-NEVER-LEAK"),
        "sealed member leaked: {raw}"
    );
    assert!(raw.contains(SIM_HEX), "sealed member hash missing: {raw}");
    let secret = Value::str("MUST-NEVER-LEAK");
    for entry in [
        obj([("secret", secret.clone())]),
        obj([("sealed", Value::str("false")), ("secret", secret.clone())]),
        obj([("sealed", Value::Bool(true)), ("hash", secret.clone())]),
        obj([
            ("sealed", Value::Bool(true)),
            ("hash", obj([("secret", secret.clone())])),
        ]),
    ] {
        let doc = obj([
            ("axis", Value::str("diameter")),
            ("members", Value::Array(vec![entry])),
        ]);
        fs::write(
            fam_dir.join("diameter.json"),
            canonical::encode(&doc).unwrap(),
        )
        .unwrap();
        let out = process(
            &dir,
            &["growth", "family", "show", "--axis", "diameter"],
            SHADOW,
        );
        assert_refusal(&out, 218, 8);
        assert!(!out.stderr.contains("MUST-NEVER-LEAK"));
        assert!(
            !String::from_utf8(out.stdout)
                .unwrap()
                .contains("MUST-NEVER-LEAK")
        );
    }
}

// ------------------------------------------------------------------------------------------------ BD-186 search unit tests

struct DeterministicLinearEvaluator {
    means: BTreeMap<fforest_core::ids::RegimeId, f64>,
    race_calls_after_holdout: usize,
    holdout_started: bool,
    holdout_draws_seen: usize,
}

impl DeterministicLinearEvaluator {
    fn new(means: BTreeMap<fforest_core::ids::RegimeId, f64>) -> Self {
        Self {
            means,
            race_calls_after_holdout: 0,
            holdout_started: false,
            holdout_draws_seen: 0,
        }
    }
}

impl SearchAdvantageEvaluator for DeterministicLinearEvaluator {
    fn eval_race_draw(
        &mut self,
        spec: &RegimeSpec,
        draw_idx: usize,
    ) -> Result<f64, fforest_core::refusal::Refusal> {
        if self.holdout_started {
            self.race_calls_after_holdout += 1;
        }
        let base = self.means.get(&spec.id).copied().unwrap_or(0.0);
        let wobble = if draw_idx.is_multiple_of(2) {
            0.05
        } else {
            -0.05
        };
        Ok(base + wobble)
    }

    fn eval_holdout_draw(
        &mut self,
        spec: &RegimeSpec,
        draw_idx: usize,
    ) -> Result<f64, fforest_core::refusal::Refusal> {
        self.holdout_started = true;
        self.holdout_draws_seen += 1;
        let base = self.means.get(&spec.id).copied().unwrap_or(0.0);
        let wobble = if draw_idx.is_multiple_of(2) {
            0.03
        } else {
            -0.03
        };
        Ok(base + wobble)
    }
}

fn search_grammar(n_options: usize) -> RegimeGrammar {
    let base = legal_sim_thin_regime();
    let choices: Vec<Option<(Trigger, Action)>> = (0..n_options)
        .map(|i| {
            let ba = 50 + u16::try_from(i).unwrap();
            Some((
                Trigger::Age(15),
                Action::Thin {
                    kind: ThinKind::FromBelow,
                    target: ThinTarget::ResidualBaFt2Ac(ba),
                    window: AgeWindow::new(12, 22).unwrap(),
                },
            ))
        })
        .collect();
    RegimeGrammar {
        incumbent: base.id,
        base,
        options: vec![(1, choices)],
    }
}

#[test]
fn search_race_keeps_quarter_then_half_ties_by_id() {
    let grammar = search_grammar(12);
    let editions = SimEditionTable::load_builtin().unwrap();
    let world = sim_world_obj();
    let cfg = RegimeSearchConfig {
        editions: &editions,
        world: &world,
        cards: None,
        stand_ctx: None,
        seed_root: Digest32([0x11; 32]),
    };
    let mut eval = DeterministicLinearEvaluator::new(BTreeMap::new());
    let out = run_regime_search(&grammar, &cfg, &mut eval, |_, _, _| Ok((None, None)))
        .expect("race succeeds");
    // 12 legal specs -> ceil(12/4) = 3 -> ceil(3/2) = 2 finalists; all tied -> smallest spec ids win!
    assert_eq!(out.report.legal, 12);
    assert_eq!(out.finalist_ids.len(), 2);
    assert!(out.finalist_ids[0] < out.finalist_ids[1]);
    assert_eq!(out.frozen_winner_id, Some(out.finalist_ids[0]));
}

#[test]
fn search_freeze_before_holdout() {
    let grammar = search_grammar(16);
    let editions = SimEditionTable::load_builtin().unwrap();
    let world = sim_world_obj();
    let cfg = RegimeSearchConfig {
        editions: &editions,
        world: &world,
        cards: None,
        stand_ctx: None,
        seed_root: Digest32([0x22; 32]),
    };
    let mut eval = DeterministicLinearEvaluator::new(BTreeMap::new());
    let out = run_regime_search(&grammar, &cfg, &mut eval, |_, _, _| Ok((None, None)))
        .expect("search succeeds");
    assert_eq!(
        eval.race_calls_after_holdout, 0,
        "race must freeze before holdout"
    );
    assert_ne!(out.report.race, out.report.holdout);
    assert!(out.finalist_ids.len() <= MAX_FINALISTS);
    assert!(eval.holdout_draws_seen > 0);
}

#[test]
fn search_holdout_seed_blake3_seed_root_holdout() {
    let seed = Digest32([0x42; 32]);
    let expected = Digest32::derive(
        REGIME_SEARCH_HOLDOUT_DOMAIN,
        &canonical::encode(&obj([
            ("domain", Value::str("holdout")),
            ("seed_root", seed.to_value()),
        ]))
        .unwrap(),
    );
    assert_eq!(derive_holdout_seed_root(seed).unwrap(), expected);
}

#[test]
fn search_incumbent_retained() {
    let grammar = search_grammar(4);
    let expected_incumbent = grammar.incumbent;
    let editions = SimEditionTable::load_builtin().unwrap();
    let world = sim_world_obj();
    let cfg = RegimeSearchConfig {
        editions: &editions,
        world: &world,
        cards: None,
        stand_ctx: None,
        seed_root: Digest32([0x33; 32]),
    };
    let mut eval = DeterministicLinearEvaluator::new(BTreeMap::new());
    let out: RegimeSearchOutcome =
        run_regime_search(&grammar, &cfg, &mut eval, |_, _, _| Ok((None, None)))
            .expect("search succeeds");
    assert_eq!(out.report.incumbent, expected_incumbent);
}

#[test]
fn search_4097_refused_139() {
    let base = legal_sim_thin_regime();
    let choices: Vec<Option<(Trigger, Action)>> = (0..4097u16)
        .map(|i| {
            Some((
                Trigger::Age(15),
                Action::Thin {
                    kind: ThinKind::FromBelow,
                    target: ThinTarget::ResidualBaFt2Ac(50 + (i % 200)),
                    window: AgeWindow::new(12, 22).unwrap(),
                },
            ))
        })
        .collect();
    let huge = RegimeGrammar {
        incumbent: base.id,
        base,
        options: vec![(1, choices)],
    };
    let err_count = expanded_grammar_count(&huge).expect_err("4,097 specs must refuse 139");
    assert_eq!(err_count.code().0, 139);
    assert_eq!(err_count.exit().0, 2);

    let editions = SimEditionTable::load_builtin().unwrap();
    let world = sim_world_obj();
    let cfg = RegimeSearchConfig {
        editions: &editions,
        world: &world,
        cards: None,
        stand_ctx: None,
        seed_root: Digest32([0x44; 32]),
    };
    let mut eval = DeterministicLinearEvaluator::new(BTreeMap::new());
    let err = run_regime_search(&huge, &cfg, &mut eval, |_, _, _| Ok((None, None)))
        .expect_err("4,097 specs must refuse 139");
    assert_eq!(err.code().0, 139);
    assert_eq!(err.exit().0, 2);
}

#[test]
fn search_spec_draws_98816() {
    assert_eq!(FULL_GRAMMAR_SPEC_DRAWS, 98_816);
}
