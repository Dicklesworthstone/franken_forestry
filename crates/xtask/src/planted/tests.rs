use super::*;
use crate::stack;

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// A fresh temp directory (left in place).
fn temp(tag: &str) -> PathBuf {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    let dir = std::env::temp_dir().join(format!("ffplanted-{tag}-{}-{nanos}", std::process::id()));
    fs::create_dir_all(&dir).expect("temp dir");
    dir
}

fn write(path: &Path, text: &str) {
    fs::create_dir_all(path.parent().expect("parent")).expect("mkdir");
    fs::write(path, text).expect("write");
}

/// Every §30.11/§31.10 negative BD-020's Pinned specifics quote: (fixture, owner bead, check, code, pending owner).
/// (fixture, owner bead, check, code, pending owner).
type Listed = (
    &'static str,
    &'static str,
    &'static str,
    Option<u16>,
    Option<&'static str>,
);

const LISTED: [Listed; 65] = [
    (
        "fsqlite-in-main",
        "BD-011",
        "check-runtime-ids",
        Some(515),
        None,
    ),
    (
        "two-asupersync-ids-in-closure",
        "BD-011",
        "check-runtime-ids",
        Some(515),
        None,
    ),
    (
        "admitted-ff-as-00-zero-main-ids",
        "BD-011",
        "check-runtime-ids",
        Some(515),
        None,
    ),
    (
        "feature-in-growth",
        "BD-012",
        "check-features",
        Some(517),
        None,
    ),
    (
        "asupersync-cx-in-market",
        "BD-013",
        "check-caps",
        Some(516),
        None,
    ),
    (
        "unrowed-rider-crate",
        "BD-014",
        "check-deny",
        Some(518),
        None,
    ),
    (
        "riderless-release",
        "BD-015",
        "check-licences",
        Some(269),
        None,
    ),
    (
        "unlisted-exchange-format",
        "BD-117",
        "check-crossings",
        Some(522),
        Some("BD-117"),
    ),
    (
        "unskipped-duplicate",
        "BD-014",
        "check-deny",
        Some(518),
        None,
    ),
    (
        "systemtime-in-ingest-sources",
        "BD-013",
        "check-caps",
        Some(516),
        None,
    ),
    (
        "env-var-in-growth-families",
        "BD-013",
        "check-caps",
        Some(516),
        None,
    ),
    ("abbreviated-pin", "BD-012", "check-pins", Some(529), None),
    ("unreachable-pin", "BD-012", "check-pins", Some(529), None),
    (
        "test-edge-forbidden-feature",
        "BD-750",
        "admit-probe",
        Some(518),
        Some("BD-750"),
    ),
    (
        "metadata-only-admission",
        "BD-750",
        "admit-probe",
        Some(518),
        Some("BD-750"),
    ),
    (
        "p7-goldens-fsci",
        "BD-077",
        "check-substrate",
        None,
        Some("BD-077"),
    ),
    (
        "p7-replay-threads",
        "BD-077",
        "check-substrate",
        None,
        Some("BD-077"),
    ),
    ("unlisted-bin", "BD-004", "check-allowlist", Some(523), None),
    (
        "github-workflows",
        "BD-004",
        "check-allowlist",
        Some(523),
        None,
    ),
    ("early-carbon", "BD-004", "check-allowlist", Some(523), None),
    ("early-authd", "BD-004", "check-allowlist", Some(523), None),
    (
        "m3-verb-handler",
        "BD-004",
        "check-allowlist",
        Some(523),
        None,
    ),
    (
        "unauthorized-slot-12",
        "BD-004",
        "check-allowlist",
        Some(523),
        None,
    ),
    ("slot-13", "BD-004", "check-allowlist", Some(523), None),
    // BD-024: GATE-LAYER-01's controls (§31.10, the bead's planted layer fixtures; the reverse ones run with
    // `check-layers --full-graph`).
    (
        "layer-qualified-back-edge",
        "BD-005",
        "check-layers",
        Some(524),
        None,
    ),
    (
        "layer-alias-reexport",
        "BD-005",
        "check-layers",
        Some(524),
        None,
    ),
    (
        "layer-cargo-cycle",
        "BD-005",
        "check-layers",
        Some(524),
        None,
    ),
    (
        "layer-reverse-regime-schedule",
        "BD-005",
        "check-layers",
        Some(524),
        None,
    ),
    (
        "layer-reverse-schedule-value",
        "BD-005",
        "check-layers",
        Some(524),
        None,
    ),
    (
        "layer-reverse-woodflow-capital",
        "BD-005",
        "check-layers",
        Some(524),
        None,
    ),
    (
        "runtime-import-in-growth",
        "BD-005",
        "check-layers",
        Some(524),
        None,
    ),
    (
        "changed-lift-byte",
        "BD-017",
        "check-lifts",
        Some(519),
        None,
    ),
    (
        "retired-crate-prefix",
        "BD-002",
        "check-names",
        Some(523),
        None,
    ),
    (
        "contract-missing-heading",
        "BD-003",
        "check-contracts",
        Some(525),
        None,
    ),
    (
        "contract-unknown-refusal",
        "BD-003",
        "check-contracts",
        Some(525),
        None,
    ),
    (
        "reg-plan-row-without-registry-row",
        "BD-008",
        "check-registries",
        Some(528),
        None,
    ),
    (
        "reg-registry-row-without-citation",
        "BD-008",
        "check-registries",
        Some(528),
        None,
    ),
    (
        "reg-uncited-literal-path",
        "BD-008",
        "check-registries",
        Some(528),
        None,
    ),
    (
        "reg-gate-row-without-section-36-gate",
        "BD-008",
        "check-registries",
        Some(528),
        None,
    ),
    (
        "reg-gate-missing-past-milestone",
        "BD-008",
        "check-registries",
        Some(528),
        None,
    ),
    ("lift-drift-l01", "BD-017", "check-lifts", Some(519), None),
    ("lift-drift-l02", "BD-017", "check-lifts", Some(519), None),
    ("lift-drift-l03", "BD-017", "check-lifts", Some(519), None),
    ("lift-drift-l04", "BD-017", "check-lifts", Some(519), None),
    (
        "lift-drift-l05-expansion",
        "BD-017",
        "check-lifts",
        Some(519),
        None,
    ),
    (
        "lift-drift-l05-predicates",
        "BD-017",
        "check-lifts",
        Some(519),
        None,
    ),
    ("lift-drift-l06", "BD-017", "check-lifts", Some(519), None),
    ("lift-drift-l08", "BD-017", "check-lifts", Some(519), None),
    (
        "lift-altered-origin-blob",
        "BD-017",
        "check-lifts",
        Some(519),
        None,
    ),
    (
        "lift-excluded-line-survives",
        "BD-017",
        "check-lifts",
        Some(519),
        None,
    ),
    ("lift-header-edit", "BD-017", "check-lifts", Some(519), None),
    (
        "lift-failed-golden",
        "BD-017",
        "check-lifts",
        Some(519),
        None,
    ),
    (
        "fa-dash-in-market",
        "BD-500",
        "check-runtime-ids",
        Some(563),
        None,
    ),
    (
        "fa-exact-name",
        "BD-500",
        "check-runtime-ids",
        Some(563),
        None,
    ),
    (
        "fa-repo-source",
        "BD-500",
        "check-runtime-ids",
        Some(563),
        None,
    ),
    (
        "fa-in-ingest-lock",
        "BD-500",
        "check-runtime-ids",
        Some(563),
        None,
    ),
    (
        "fa-transitive",
        "BD-500",
        "check-runtime-ids",
        Some(563),
        None,
    ),
    (
        "fa-underscore-name",
        "BD-500",
        "check-runtime-ids",
        Some(563),
        None,
    ),
    (
        "fa-uppercase-name",
        "BD-500",
        "check-runtime-ids",
        Some(563),
        None,
    ),
    ("det-f64-sin", "BD-066", "check-det", Some(246), None),
    (
        "det-undeclared-kernel",
        "BD-066",
        "check-det",
        Some(246),
        None,
    ),
    (
        "never-named-path-522",
        "BD-076",
        "check-crossings",
        Some(522),
        None,
    ),
    (
        "aliased-never-named-522",
        "BD-076",
        "check-crossings",
        Some(522),
        None,
    ),
    (
        "ingest-fsqlite-cx-522",
        "BD-076",
        "check-crossings",
        Some(522),
        None,
    ),
    (
        "kernel-asupersync-import-516",
        "BD-076",
        "check-caps",
        Some(516),
        None,
    ),
];

/// The positive controls: the clean tree, and xtask passing as Tooling.
const CONTROLS: [&str; 2] = ["clean-tree", "xtask-tooling-bin"];

fn fixtures() -> Vec<Fixture> {
    load_fixtures(&repo())
        .expect("tests/planted")
        .into_iter()
        .map(|f| f.expect("a well-formed fixture (id, message)"))
        .collect()
}

fn fixture(id: &str) -> Fixture {
    fixtures()
        .into_iter()
        .find(|f| f.id == id)
        .ok_or(id)
        .expect("a fixture with this id")
}

#[test]
fn fixture_build_isolates_verifier_dependencies_and_both_cargo_directories() {
    assert!(!fixture_touches_lift_crates(&fixture("clean-tree")));
    for id in [
        "changed-lift-byte",
        "retired-refusal-prefix",
        "det-f64-sin",
        "admitted-ff-as-00-zero-main-ids",
    ] {
        assert!(fixture_touches_lift_crates(&fixture(id)), "{id}");
    }
    let mut cmd = Command::new("cargo");
    let target = Path::new("scratch/changed-lift-byte.target");
    for key in ["CARGO_TARGET_DIR", "CARGO_BUILD_BUILD_DIR"] {
        cmd.env(key, "shared");
    }
    fixture_build(&mut cmd, target);
    for key in ["CARGO_TARGET_DIR", "CARGO_BUILD_BUILD_DIR"] {
        assert!(
            cmd.get_envs()
                .any(|(k, v)| k == key && v == Some(target.as_os_str()))
        );
    }
}

#[test]
fn lift_cache_excludes_both_workspaces_and_embedded_golden_inputs() {
    for rel in [
        "Cargo.toml.edit",
        ".cargo/config.toml.plant",
        "ingest/Cargo.toml.edit",
        "ingest/Cargo.lock.plant",
        "ingest/crates/fforest-geo/src/vector/golden.rs.edit",
        "ingest/crates/fforest-geo/tests/golden/lift/L-05/origin.json.edit",
        "crates/fforest-core/build.rs.plant",
        "crates/fforest-core/tests/fixtures/gate_time_01/calendar_oracle_1900_2200.json.edit",
        "registries/gates.toml.edit",
        "registries/lifts.toml.edit",
        "tests/golden/assessment/assessment_full.json.edit",
    ] {
        assert!(lift_build_input(rel), "{rel}");
    }
    assert!(!lift_build_input("crates/fforest-market/src/lib.rs.edit"));
}

#[test]
fn a_changed_build_environment_bypasses_registry_copies() {
    for path in [
        ".cargo/config.plant",
        "ingest/.cargo/config.toml.edit",
        "rust-toolchain.toml.edit",
        "crates/fforest-core/build.rs.plant",
        "franken-stack.lock.edit",
    ] {
        let mut fx = fixture("clean-tree");
        fx.dir = temp("config");
        write(&fx.dir.join(path), "changed");
        assert!(!registry::eligible(&fx), "{path}");
        fs::remove_dir_all(fx.dir).unwrap();
    }
    assert!(registry::eligible(&fixture("lift-failed-golden")));
}

#[test]
fn registry_copies_are_private_and_never_supply_a_workspace_package() {
    let root = temp("registry");
    let seed = root.join(registry::DIR);
    let source = root.join("clean");
    let target = root.join("target");
    let lock = fs::read_to_string(repo().join("Cargo.lock")).unwrap();
    let ingest = fs::read_to_string(repo().join("ingest/Cargo.lock")).unwrap();
    write(&source.join("Cargo.lock"), &lock);
    write(&source.join("ingest/Cargo.lock"), &ingest);
    let dep = "debug/build/asupersync/hash/out/dep";
    let local = "debug/build/fforest-core/hash/out/bin";
    let unknown = "debug/build/unlisted/hash/out/bin";
    for path in [dep, local, unknown] {
        write(&target.join(path), "source");
    }
    registry::capture(&seed, &source, &target);
    assert!(seed.join(dep).exists());
    assert!(!seed.join(local).exists() && !seed.join(unknown).exists());
    for id in [
        "lift-failed-golden",
        "clean-tree",
        "lift-drift-l05-expansion",
    ] {
        let private = root.join(format!("{id}.target"));
        registry::restore(&seed, &source, &private);
        assert!(!private.join(local).exists() && !private.join(unknown).exists());
        assert_eq!(fs::read_to_string(private.join(dep)).unwrap(), "source");
        write(&private.join(dep), id);
        write(&private.join(local), id);
        assert_eq!(fs::read_to_string(seed.join(dep)).unwrap(), "source");
    }
    let cold = root.join("cold.target");
    write(&source.join("ingest/Cargo.lock"), "unreadable lock");
    registry::restore(&seed, &source, &cold);
    assert!(!cold.exists());
    write(&source.join("ingest/Cargo.lock"), &ingest);
    let changed = lock.replacen("version = \"0.7.0\"", "version = \"0.7.1\"", 1);
    assert_ne!(lock, changed);
    write(&source.join("Cargo.lock"), &changed);
    registry::restore(&seed, &source, &cold);
    assert!(!cold.exists());
    for name in ["added-path", "asupersync"] {
        let changed = format!("{lock}\n[[package]]\nname = \"{name}\"\nversion = \"1.0.0\"\n");
        write(&source.join("Cargo.lock"), &changed);
        let private = root.join(format!("{name}.target"));
        registry::restore(&seed, &source, &private);
        assert_eq!(private.join(dep).exists(), name == "added-path");
    }
    fs::remove_dir_all(root).unwrap();
}

#[cfg(unix)]
#[test]
fn an_incomplete_registry_copy_is_discarded_before_cargo_runs() {
    let root = temp("incomplete");
    let seed = root.join(registry::DIR);
    let target = root.join("private.target");
    for lock in ["Cargo.lock", "ingest/Cargo.lock"] {
        write(
            &seed.join(lock),
            &fs::read_to_string(repo().join(lock)).unwrap(),
        );
    }
    let dir = seed.join("debug/build/asupersync");
    write(&dir.join("partial"), "not enough");
    std::os::unix::fs::symlink("partial", dir.join("link")).unwrap();
    registry::restore(&seed, &repo(), &target);
    assert!(!target.exists() && !target.with_extension("seeding").exists());
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn every_listed_negative_has_a_fixture() {
    let all = fixtures();
    for (id, owner, check, code, pending) in LISTED {
        let f = all
            .iter()
            .find(|f| f.id == id)
            .unwrap_or_else(|| panic!("listed negative `{id}` has no fixture"));
        assert_eq!(f.expect.owner_bead, owner, "{id} owner");
        assert_eq!(f.expect.check, check, "{id} check");
        assert_eq!(f.expect.code, code, "{id} code");
        assert_eq!(f.expect.pending.as_deref(), pending, "{id} pending");
        assert!(f.expect.exit != 0, "{id} is a negative");
    }
    // The names item covers both retired prefixes.
    assert_eq!(fixture("retired-refusal-prefix").expect.code, Some(523));
    let known: BTreeSet<&str> = LISTED
        .iter()
        .map(|l| l.0)
        .chain(CONTROLS)
        .chain(["retired-refusal-prefix"])
        .collect();
    for f in &all {
        assert!(
            known.contains(f.id.as_str()),
            "fixture {} is not in the table",
            f.id
        );
    }
    for c in CONTROLS {
        let f = fixture(c);
        assert_eq!(
            (f.expect.code, f.expect.exit),
            (None, 0),
            "{c} is a positive control"
        );
    }
}

#[test]
fn expect_toml_parses() {
    assert_eq!(fixtures().len(), LISTED.len() + CONTROLS.len() + 1);
    let ok = "description = \"d\"\nowner_bead = \"BD-011\"\ncheck = \"check-runtime-ids\"\ncode = 515\nexit = 8\n";
    let e = parse_expect("x", ok.as_bytes()).expect("parses");
    assert_eq!((e.code, e.exit, e.pending), (Some(515), 8, None));
    for (bad, why) in [
        (format!("{ok}color = \"red\"\n"), "unexpected key `color`"),
        (ok.replace("BD-011", "BD-11"), "not a BD-NNN id"),
        (
            ok.replace("exit = 8", "exit = 0"),
            "a refusal `code` needs a nonzero `exit`",
        ),
        (
            ok.replace("code = 515\n", ""),
            "a refusal `code` needs a nonzero `exit`",
        ),
        (
            ok.replace("code = 515", "code = 5150"),
            "is not a refusal code",
        ),
        (ok.replace("exit = 8\n", ""), "`exit` is missing"),
        (
            ok.replace("check = \"check-runtime-ids\"\n", ""),
            "`check` is missing",
        ),
        (
            format!("{ok}pending = \"soon\"\n"),
            "`pending` \"soon\" is not a BD-NNN id",
        ),
        (
            format!("{ok}args = \"--json\"\n"),
            "`args` must be an array of strings",
        ),
        (ok.replace("exit = 8", "exit = 8\nexit = 7"), "Duplicate"),
    ] {
        let err = parse_expect("x", bad.as_bytes()).expect_err(why);
        assert!(
            err.to_lowercase().contains(&why.to_lowercase()) || err.contains(why),
            "{err} / {why}"
        );
    }
    // A pending negative may leave its code to the activating bead, but not its exit.
    let pending = "description = \"d\"\nowner_bead = \"BD-077\"\ncheck = \"check-substrate\"\nexit = 8\npending = \"BD-077\"\n";
    assert_eq!(
        parse_expect("x", pending.as_bytes()).expect("pending").code,
        None
    );
    let err =
        parse_expect("x", pending.replace("exit = 8", "exit = 0").as_bytes()).expect_err("exit 0");
    assert!(err.contains("nonzero"), "{err}");
}

fn ran(argv: &[&str], exit: i32, output: &str) -> Ran {
    Ran {
        step: Step::Xtask(argv.iter().map(|s| (*s).to_owned()).collect()),
        exit,
        output: output.to_owned(),
    }
}

fn negative(code: u16, needle: Option<&str>) -> Fixture {
    Fixture {
        id: "f".to_owned(),
        dir: PathBuf::new(),
        expect: Expect {
            description: "d".to_owned(),
            owner_bead: "BD-011".to_owned(),
            check: "check-runtime-ids".to_owned(),
            code: Some(code),
            exit: 8,
            needle: needle.map(str::to_owned),
            ..Expect::default()
        },
    }
}

#[test]
fn owning_code_asserted() {
    let f = negative(515, Some("brings its own runtime"));
    let right = "FFOREST-REF-515 SecondRuntimeId: main: fsqlite brings its own runtime\n";
    let pass = judge(
        &f,
        &[
            ran(&["check-allowlist"], 0, ""),
            ran(&["check-runtime-ids"], 8, right),
        ],
    );
    assert_eq!(pass.status, Status::Pass, "{}", pass.observed);
    // Another check's code, the right code at the wrong exit, the code without the needle, or the code on a
    // different step's output: each is a fail, never a pass.
    for runs in [
        vec![
            ran(
                &["check-crossings"],
                8,
                "FFOREST-REF-522 ClosureCrossing: fsqlite",
            ),
            ran(&["check-runtime-ids"], 8, "FFOREST-REF-528 x"),
        ],
        vec![ran(&["check-runtime-ids"], 5, right)],
        vec![ran(
            &["check-runtime-ids"],
            8,
            "FFOREST-REF-515 SecondRuntimeId: 2 asupersync package ids",
        )],
        vec![
            ran(&["check-crossings"], 8, right),
            ran(&["check-runtime-ids"], 0, ""),
        ],
        vec![ran(&["check-allowlist"], 0, "")],
    ] {
        let o = judge(&f, &runs);
        assert_eq!(o.status, Status::Fail, "{runs:?} -> {}", o.observed);
    }
    // The observed text records every failing step's codes, so a second code (522 beside 515) is kept.
    let both = judge(
        &f,
        &[
            ran(&["check-runtime-ids"], 8, right),
            ran(&["check-crossings"], 8, "FFOREST-REF-522 ClosureCrossing"),
        ],
    );
    assert_eq!(both.status, Status::Pass);
    assert!(
        both.observed.contains("check-crossings exit 8 [522]"),
        "{}",
        both.observed
    );
    // The owner's last run decides (the extra `--artifact` run after the CI step).
    let mut lic = negative(269, Some("missing rider"));
    lic.expect.check = "check-licences".to_owned();
    lic.expect.exit = 7;
    let runs = [
        ran(&["check-licences"], 0, "check-licences: ok"),
        ran(
            &["check-licences", "--artifact", "a"],
            7,
            "FFOREST-REF-269 RiderConditionUnmet: missing rider: x",
        ),
    ];
    assert_eq!(judge(&lic, &runs).status, Status::Pass);
}

#[test]
fn positive_controls_need_every_step_zero() {
    let mut f = negative(515, Some("check-allowlist: ok"));
    f.expect.code = None;
    f.expect.exit = 0;
    f.expect.check = "check-allowlist".to_owned();
    let ok = [
        ran(&["check-allowlist"], 0, "check-allowlist: ok: active M0"),
        ran(&["check-names"], 0, ""),
    ];
    assert_eq!(judge(&f, &ok).status, Status::Pass);
    let other_fails = [
        ran(&["check-allowlist"], 0, "check-allowlist: ok"),
        ran(&["check-names"], 8, "x"),
    ];
    assert_eq!(judge(&f, &other_fails).status, Status::Fail);
    let mut ci = f.clone();
    ci.expect.check = "ci".to_owned();
    ci.expect.needle = None;
    assert_eq!(judge(&ci, &ok).status, Status::Pass);
    assert_eq!(judge(&ci, &other_fails).status, Status::Fail);
}

#[test]
fn nonzero_exit_is_first_failing_step() {
    let f = negative(515, None);
    let o = judge(
        &f,
        &[
            ran(&["check-allowlist"], 0, ""),
            ran(&["check-layers"], 5, "cannot read"),
            ran(
                &["check-runtime-ids"],
                8,
                "FFOREST-REF-515 SecondRuntimeId: x",
            ),
        ],
    );
    assert_eq!((o.exit, o.status), (Some(5), Status::Pass));
    let clean = judge(&f, &[ran(&["check-runtime-ids"], 0, "")]);
    assert_eq!((clean.exit, clean.status), (Some(0), Status::Fail));
}

#[test]
fn runs_ci_steps_1_2_and_owning_workspace_tests() {
    let e = fixture("changed-lift-byte").expect;
    let subst = vec![("origin".to_owned(), "/o".to_owned())];
    let steps = plan(&e, &subst);
    let gates: Vec<String> = steps.iter().take(3).map(Step::label).collect();
    assert_eq!(
        gates,
        ["check-allowlist", "check-layers", "check-contracts"]
    );
    assert_eq!(
        steps.len(),
        ci::CHECKS.len() + 2,
        "every registered check, the owner's run, step 3"
    );
    for c in ci::CHECKS {
        assert!(
            steps.contains(&Step::Xtask(
                c.argv.iter().map(|s| (*s).to_owned()).collect()
            )),
            "{}",
            c.name
        );
    }
    let rest: Vec<u32> = ci::order()
        .iter()
        .skip(3)
        .map(|c| ci::bead_number(c.bead).expect("bead"))
        .collect();
    assert!(
        rest.windows(2).all(|w| w[0] <= w[1]),
        "steps after the gate checks run in bead order: {rest:?}"
    );
    assert_eq!(
        steps[steps.len() - 2],
        Step::Xtask(vec!["check-lifts".into(), "--lift".into(), "L-08".into()])
    );
    // The owner's args take `{{name}}` substitutions. No committed fixture puts one in args since changed-lift-byte
    // moved to the real FF-SIM-00 pin, so a placeholder is set here.
    let placeholder = Expect {
        args: vec!["--origin".into(), "{{origin}}".into()],
        ..e.clone()
    };
    assert_eq!(
        plan(&placeholder, &subst)[steps.len() - 2],
        Step::Xtask(vec!["check-lifts".into(), "--origin".into(), "/o".into()])
    );
    assert_eq!(
        steps[steps.len() - 1],
        Step::CargoTest(
            [
                "-p",
                "xtask",
                "--lib",
                "--",
                "blake3_b3sum::golden_l08",
                "--exact"
            ]
            .map(String::from)
            .to_vec()
        )
    );
    // A fixture without args or test_args runs exactly the CI steps.
    assert_eq!(
        plan(&fixture("feature-in-growth").expect, &Vec::new()).len(),
        ci::CHECKS.len()
    );
}

#[test]
fn pending_never_counts_as_pass() {
    let open = BTreeSet::new();
    for f in fixtures().iter().filter(|f| f.expect.pending.is_some()) {
        let o = pending_outcome(f, &open).expect("pending");
        assert_eq!((o.status, o.exit), (Status::Pending, None), "{}", f.id);
    }
    // run_all never executes a pending fixture: the runner's binary does not exist.
    let runner = Runner {
        root: repo(),
        xtask: PathBuf::from("/nonexistent/xtask"),
        cargo: "/nonexistent/cargo".to_owned(),
        scratch: temp("pending-scratch"),
        beads: repo().join(BEADS),
    };
    let pending: Vec<Result<Fixture, Malformed>> = fixtures()
        .into_iter()
        .filter(|f| f.expect.pending.is_some())
        .map(Ok)
        .collect();
    let n = pending.len();
    let out = run_all(&runner, pending, &open);
    assert_eq!(out.len(), n);
    assert!(out.iter().all(|o| o.status == Status::Pending));
    let set: BTreeSet<(&str, usize)> = ["BD-750", "BD-117", "BD-077"]
        .iter()
        .map(|b| (*b, out.iter().filter(|o| o.owner_bead == *b).count()))
        .collect();
    assert_eq!(
        set,
        BTreeSet::from([("BD-750", 2), ("BD-117", 1), ("BD-077", 2)])
    );
}

/// A temp root holding one pending fixture owned by BD-117 and a tracker export with BD-117 open or closed.
fn pending_root(tag: &str, closed: bool) -> PathBuf {
    let root = temp(tag);
    let fx = root.join(DIR).join("unlisted-exchange-format");
    fs::create_dir_all(&fx).expect("fixture dir");
    fs::copy(
        repo()
            .join(DIR)
            .join("unlisted-exchange-format/expect.toml"),
        fx.join("expect.toml"),
    )
    .expect("expect.toml");
    let status = if closed { "closed" } else { "open" };
    write(
        &root.join(BEADS),
        &format!(
            "{{\"id\":\"ff-bd-117-4cu\",\"external_ref\":\"BD-117\",\"status\":\"{status}\",\"close_reason\":\"\"}}\n\
             {{\"id\":\"ff-bd-020-ndz\",\"external_ref\":\"BD-020\",\"status\":\"open\"}}\n"
        ),
    );
    root
}

fn results(root: &Path) -> Vec<p8::Value> {
    fs::read_to_string(root.join(RESULTS))
        .expect("results.ndjson")
        .lines()
        .map(|l| p8::decode(l.as_bytes()).expect("a P-8 line"))
        .collect()
}

#[test]
fn pending_with_closed_owner_fails_exit_8() {
    let root = pending_root("closed", true);
    let code = check_command(&["--root".to_owned(), root.display().to_string()]);
    assert_eq!(code, EXIT);
    let lines = results(&root);
    assert_eq!(lines.len(), 1);
    assert_eq!(
        lines[0].get("status").and_then(p8::Value::as_str),
        Some("fail")
    );
    assert!(
        lines[0]
            .get("observed")
            .and_then(p8::Value::as_str)
            .is_some_and(|o| o.contains("BD-117 is closed")),
        "{:?}",
        lines[0]
    );
}

#[test]
fn pending_with_open_owner_reports_pending() {
    let root = pending_root("open", false);
    assert_eq!(
        check_command(&["--root".to_owned(), root.display().to_string()]),
        0
    );
    let lines = results(&root);
    assert_eq!(lines.len(), 1);
    assert_eq!(
        lines[0].get("status").and_then(p8::Value::as_str),
        Some("pending")
    );
    assert_eq!(lines[0].get("exit"), Some(&p8::Value::Null));
}

#[test]
fn results_ndjson_line_per_fixture() {
    let root = pending_root("lines", false);
    let second = root.join(DIR).join("p7-replay-threads");
    fs::create_dir_all(&second).expect("dir");
    fs::copy(
        repo().join(DIR).join("p7-replay-threads/expect.toml"),
        second.join("expect.toml"),
    )
    .expect("copy");
    let out = root.join("elsewhere/results.ndjson");
    assert_eq!(
        check_command(&[
            "--root".into(),
            root.display().to_string(),
            "--out".into(),
            out.display().to_string()
        ]),
        0
    );
    let text = fs::read_to_string(&out).expect("results");
    let keys = [
        "check",
        "exit",
        "expected",
        "fixture",
        "observed",
        "owner_bead",
        "status",
    ];
    let mut fixtures_seen = Vec::new();
    for l in text.lines() {
        let v = p8::decode(l.as_bytes()).expect("canonical P-8");
        let obj = v.as_object().expect("object");
        assert_eq!(obj.keys().map(String::as_str).collect::<Vec<_>>(), keys);
        fixtures_seen.push(obj["fixture"].as_str().expect("fixture").to_owned());
    }
    assert_eq!(
        fixtures_seen,
        ["p7-replay-threads", "unlisted-exchange-format"]
    );
    // --only selects, and an unknown id is a load error.
    let only = root.join("only.ndjson");
    let args = |id: &str, o: &Path| {
        vec![
            "--root".into(),
            root.display().to_string(),
            "--only".into(),
            id.to_owned(),
            "--out".into(),
            o.display().to_string(),
        ]
    };
    assert_eq!(check_command(&args("p7-replay-threads", &only)), 0);
    assert_eq!(fs::read_to_string(&only).expect("only").lines().count(), 1);
    assert_eq!(check_command(&args("no-such-fixture", &only)), LOAD_EXIT);
    // A malformed fixture is a fail line, not a crash.
    let bad = root.join(DIR).join("broken");
    write(&bad.join("expect.toml"), "description = \"d\"\n");
    assert_eq!(
        check_command(&[
            "--root".into(),
            root.display().to_string(),
            "--out".into(),
            out.display().to_string()
        ]),
        EXIT
    );
    assert!(
        fs::read_to_string(&out)
            .expect("results")
            .contains("\"fixture\":\"broken\"")
    );
}

#[test]
fn both_515_arms_planted() {
    let two = fixture("two-asupersync-ids-in-closure");
    let edit =
        fs::read_to_string(two.dir.join("crates/fforest-runtime/Cargo.toml.edit")).expect("edit");
    assert!(
        edit.contains("asupersync-070")
            && edit.contains(
                "package = \"asupersync\", path = \"../../planted-vendor/asupersync-060\""
            )
    );
    let v070 = fs::read_to_string(
        two.dir
            .join("planted-vendor/asupersync-070/Cargo.toml.plant"),
    )
    .expect("070");
    let v060 = fs::read_to_string(
        two.dir
            .join("planted-vendor/asupersync-060/Cargo.toml.plant"),
    )
    .expect("060");
    assert!(v070.contains("name = \"asupersync\"\nversion = \"0.7.0\""));
    assert!(v060.contains("name = \"asupersync\"\nversion = \"0.6.0\""));
    assert_eq!(two.expect.relock, [""]);
    // The admitted arm: applied to the clean tree, franken-stack.lock's FF-AS-00 row decodes as admitted while
    // fforest-runtime drops its asupersync dependency and main relocks offline with zero asupersync ids.
    let adm = fixture("admitted-ff-as-00-zero-main-ids");
    let lock = applied(&adm, stack::LOCK);
    let doc = toml::parse(stack::LOCK, lock.as_bytes()).expect("subset");
    let rows = stack::decode(&doc).expect("decodes").foundations;
    let as00 = rows.iter().find(|r| r.id == "FF-AS-00").expect("FF-AS-00");
    assert!(as00.admitted.is_some(), "the fixture admits FF-AS-00");
    let rt_manifest = applied(&adm, "crates/fforest-runtime/Cargo.toml");
    assert!(
        !rt_manifest.contains("asupersync"),
        "the fixture removes asupersync from fforest-runtime:\n{rt_manifest}"
    );
    assert_eq!(adm.expect.relock, [""]);
    for f in [&two, &adm] {
        assert_eq!(
            (f.expect.code, f.expect.check.as_str()),
            (Some(515), "check-runtime-ids")
        );
    }
}

/// The text of `target` after applying `fx`'s edit to the clean tree's copy (placeholders filled with dummies).
fn applied(fx: &Fixture, target: &str) -> String {
    let spec = fs::read_to_string(fx.dir.join(format!("{target}.edit"))).expect("edit file");
    let subst: Subst = [
        ("origin", "/planted/origin"),
        ("origin_commit", "1111111111111111111111111111111111111111"),
        ("origin_tree", "2222222222222222222222222222222222222222"),
        ("local_commit", "3333333333333333333333333333333333333333"),
        ("local_tree", "4444444444444444444444444444444444444444"),
    ]
    .iter()
    .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
    .collect();
    let edits = parse_edits(&substitute(&spec, &subst)).expect("edits parse");
    apply_edits(
        &fs::read_to_string(repo().join(target)).expect("clean file"),
        &edits,
    )
    .expect("applies")
}

#[test]
fn forbidden_feature_fixture_enables_nightly_outcome_try() {
    let f = fixture("test-edge-forbidden-feature");
    assert_eq!(f.expect.pending.as_deref(), Some("BD-750"));
    let manifest = applied(&f, "crates/fforest-runtime/Cargo.toml");
    let (before_dev, dev) = manifest
        .split_once("[dev-dependencies]")
        .expect("a dev-dependencies table");
    assert!(dev.contains("asupersync = { version = \"=0.7.0\", default-features = false, features = [\"nightly-outcome-try\"] }"), "{manifest}");
    assert!(
        !before_dev.contains("nightly-outcome-try"),
        "the forbidden feature edge is test-only:\n{manifest}"
    );
    assert_eq!(
        manifest.matches("[dev-dependencies]").count(),
        1,
        "valid TOML with one [dev-dependencies] table:\n{manifest}"
    );
}

#[test]
fn every_fixture_applies_to_the_clean_tree() {
    for f in fixtures() {
        let scratch = temp(&format!("apply-{}", f.id));
        for rel in overlay_files(&f.dir).expect("overlay") {
            if let Some(target) = rel.strip_suffix(".edit") {
                fs::create_dir_all(scratch.join(target).parent().expect("parent")).expect("mkdir");
                fs::copy(repo().join(target), scratch.join(target))
                    .unwrap_or_else(|e| panic!("{}: {target}: {e}", f.id));
            }
        }
        let subst: Subst = [
            "origin",
            "origin_commit",
            "origin_tree",
            "local_commit",
            "local_tree",
        ]
        .iter()
        .map(|k| ((*k).to_owned(), "a".repeat(40)))
        .collect();
        apply(&f, &scratch, &subst).unwrap_or_else(|e| panic!("{}: {e}", f.id));
        let changed = overlay_files(&f.dir).expect("overlay").iter().any(|rel| {
            let target = rel.trim_end_matches(".plant").trim_end_matches(".edit");
            fs::read(scratch.join(target)).ok() != fs::read(repo().join(target)).ok()
        });
        let only_expect = overlay_files(&f.dir).expect("overlay").is_empty();
        assert!(
            changed || only_expect,
            "{}: the plant changes the tree",
            f.id
        );
        assert!(
            only_expect == (f.expect.check == "ci" || f.id.starts_with("p7-")),
            "{}: only the clean-tree control and the BD-077 P-7 fixtures have no overlay",
            f.id
        );
    }
}

#[test]
fn plants_decode_as_intended() {
    // abbreviated-pin: the stack decoder itself refuses 529.
    let lock = applied(&fixture("abbreviated-pin"), stack::LOCK);
    let err = stack::decode(&toml::parse(stack::LOCK, lock.as_bytes()).expect("subset"))
        .expect_err("529");
    assert_eq!(err.code, 529, "{err:?}");
    // unreachable-pin: a well-formed FF-FA-00 GitRev row at the local-only commit.
    let lock = applied(&fixture("unreachable-pin"), stack::LOCK);
    let rows = stack::decode(&toml::parse(stack::LOCK, lock.as_bytes()).expect("subset"))
        .expect("decodes")
        .foundations;
    let fa = rows
        .iter()
        .find(|r| r.id == "FF-FA-00")
        .expect("FF-FA-00 row");
    assert!(
        matches!(&fa.pin, stack::Pin::GitRev { pin, .. } if pins::hex_id(&pin.commit) == "3".repeat(40))
    );
    // riderless-release: the listed target's artifact digest is the planted archive's, which has no LICENSE.
    let f = fixture("riderless-release");
    let tar = fs::read(f.dir.join("release/fforest-0.1.0.tar.plant")).expect("tar");
    let targets = applied(&f, "registries/distribution_targets.toml");
    assert!(targets.contains(&crate::sha256::hex(&tar)));
    assert!(!String::from_utf8_lossy(&tar).contains("LICENSE"));
    // changed-lift-byte: the plant changes an IV word of L-08's target. The fixture replays the real FrankenSim origin
    // at the FF-SIM-00 pin: since the stack rows landed (7166b38) a lift row's rev must be that pin, so it has no
    // origin plants and no lifts.toml edit.
    let f = fixture("changed-lift-byte");
    assert!(applied(&f, "crates/xtask/src/blake3.rs").contains("0x6A09_E668,"));
    assert!(!f.dir.join("origin").exists());
    assert!(
        !f.dir
            .join(format!("{}.edit", crate::lifts::REGISTRY))
            .exists()
    );
}

#[test]
fn edit_grammar() {
    let edits =
        parse_edits("@@ after\n[b]\n@@ old\nx = 1\n@@ new\nx = 2\n@@ end\n").expect("parses");
    assert_eq!(
        apply_edits("[a]\nx = 1\n[b]\nx = 1\n", &edits).expect("applies"),
        "[a]\nx = 1\n[b]\nx = 2\n"
    );
    let plain = parse_edits("@@ old\nx = 1\n@@ new\ny\n@@ end\n").expect("parses");
    assert!(
        apply_edits("x = 1\nx = 1\n", &plain)
            .expect_err("twice")
            .contains("2 times")
    );
    assert!(
        apply_edits("z\n", &plain)
            .expect_err("absent")
            .contains("0 times")
    );
    assert!(
        parse_edits("@@ old\nx\n@@ new\ny\n")
            .expect_err("no end")
            .contains("no @@ end")
    );
    assert!(
        parse_edits("@@ sideways\n")
            .expect_err("tag")
            .contains("unknown tag")
    );
    assert_eq!(
        substitute("a {{origin}} {{x}}", &vec![("origin".into(), "/o".into())]),
        "a /o {{x}}"
    );
}

#[test]
fn codes_in_order_of_first_appearance() {
    let out = "FFOREST-REF-522 ClosureCrossing: a\nwarn\nFFOREST-REF-515 SecondRuntimeId: b (wraps FFOREST-REF-522)\nFFOREST-REF-12 short";
    assert_eq!(codes(out), [522, 515]);
    assert!(codes("check: ok").is_empty());
}

#[test]
fn scratch_files_are_replaced_never_written_through() {
    let dir = temp("links");
    let (a, b) = (dir.join("original"), dir.join("linked"));
    fs::write(&a, "clean\n").expect("write");
    fs::hard_link(&a, &b).expect("hard link");
    replace_file(&b, b"planted\n").expect("replace");
    assert_eq!(fs::read_to_string(&a).expect("a"), "clean\n");
    assert_eq!(fs::read_to_string(&b).expect("b"), "planted\n");
}

#[test]
fn scratch_copy_is_the_clean_tree_less_archives() {
    assert!(
        copied("Cargo.lock") && copied(".beads/issues.jsonl") && copied("planning/beads/beads.tsv")
    );
    for p in [
        "planning/snapshots/x.md",
        "planning/beads/.ee/x",
        "tests/planted/a/expect.toml",
        ".mor/run/x",
        "e2e/logs/a",
        ".rch-tmp/fforest-xtask-pins/bundle-1/HEAD",
    ] {
        assert!(!copied(p), "{p}");
    }
    let files = tree_files(&repo());
    for need in [
        "Cargo.toml",
        "Cargo.lock",
        "franken-stack.lock",
        "deny.toml",
        "LICENSE",
        "crates/xtask/src/blake3.rs",
        "registries/allowlist.toml",
    ] {
        assert!(files.iter().any(|f| f == need), "{need} is copied");
    }
    // The tracker export is copied when the tree has it (a build runner may not sync `.beads/`; then `--beads`
    // supplies the scratch trees' copy).
    let tracker = files.iter().any(|f| f == BEADS);
    assert_eq!(tracker, repo().join(BEADS).is_file());
    assert!(
        !files
            .iter()
            .any(|f| f.starts_with("target/") || f.starts_with("tests/planted/"))
    );
}

#[test]
fn a_fixture_repository_stores_only_what_the_fixture_changed() {
    let base = temp("shared-objects");
    let root = base.join("root");
    write(&root.join(BEADS), "{}\n");
    write(&root.join("kept.txt"), "kept\n");
    write(&root.join("edited.txt"), "before\n");
    let (clean, _) = commit_all(&root, true, "clean tree").expect("the clean tree's commit");
    let dir = base.join("fixture");
    write(&dir.join("edited.txt.plant"), "after\n");
    let runner = Runner {
        beads: root.join(BEADS),
        root,
        xtask: PathBuf::from("/nonexistent/xtask"),
        cargo: "/nonexistent/cargo".to_owned(),
        scratch: base.join("scratch"),
    };
    let fx = Fixture {
        id: "shared".to_owned(),
        dir,
        expect: Expect::default(),
    };
    let (tree, _, _) = runner.prepare(&fx).expect("prepare");
    let stored = |path: &str| {
        let id = git(&tree, &["rev-parse", &format!("HEAD:{path}")]).expect(path);
        let (dir, file) = id.split_at(2);
        tree.join(".git/objects").join(dir).join(file).is_file()
    };
    assert!(stored("edited.txt"), "the planted file is new");
    assert!(
        !stored("kept.txt"),
        "an unchanged file is not written again"
    );
    for (path, text) in [("edited.txt", "after"), ("kept.txt", "kept")] {
        let shown = git(&tree, &["show", &format!("HEAD:{path}")]).expect(path);
        assert_eq!(shown, text);
    }
    git(&tree, &["cat-file", "-e", &clean]).expect("the clean tree's history resolves");
}

#[test]
fn origin_ids_are_deterministic() {
    let f = fixture("unreachable-pin");
    let (one, two) = (temp("origin-a"), temp("origin-b"));
    let a = build_origin(&f, &one.join("o")).expect("origin a");
    let b = build_origin(&f, &two.join("o")).expect("origin b");
    let ids = |s: &Subst| {
        s.iter()
            .filter(|(k, _)| k != "origin")
            .cloned()
            .collect::<Vec<_>>()
    };
    assert_eq!(ids(&a), ids(&b), "same fixture, same commit and tree ids");
    let get = |k: &str| {
        a.iter()
            .find(|(n, _)| n == k)
            .map(|(_, v)| v.clone())
            .expect(k)
    };
    assert_ne!(get("origin_commit"), get("local_commit"));
    let o = one.join("o");
    assert!(
        git(
            &o,
            &["merge-base", "--is-ancestor", &get("local_commit"), "main"]
        )
        .is_err(),
        "main does not reach local-only"
    );
    assert_eq!(
        git(&o, &["rev-parse", "main"]).expect("main"),
        get("origin_commit")
    );
}

#[test]
fn tree_files_ignores_parent_git_when_nested_in_ignored_dir() {
    let parent = temp("tree-files-parent-git");
    fs::create_dir_all(parent.join(".rch-tmp/fixture/crates")).expect("dirs");
    fs::write(parent.join(".gitignore"), ".rch-tmp/\n").expect("gitignore");
    fs::write(parent.join("tracked.txt"), "ok\n").expect("tracked");
    fs::write(parent.join(".rch-tmp/fixture/crates/a.rs"), "pub fn f() {}\n").expect("nested");
    assert!(git(&parent, &["init", "-q", "-b", "main"]).is_ok());
    assert!(git(&parent, &["add", ".gitignore", "tracked.txt"]).is_ok());
    assert!(
        git(
            &parent,
            &[
                "-c",
                "user.name=t",
                "-c",
                "user.email=t@example.invalid",
                "commit",
                "-q",
                "-m",
                "init",
            ],
        )
        .is_ok()
    );
    let parent_files = tree_files(&parent);
    assert!(parent_files.iter().any(|f| f == "tracked.txt"));
    assert!(
        !parent_files.iter().any(|f| f.starts_with(".rch-tmp/")),
        "parent tree_files must exclude .rch-tmp/: {parent_files:?}"
    );
    let nested_files = tree_files(&parent.join(".rch-tmp/fixture"));
    assert_eq!(
        nested_files,
        vec!["crates/a.rs".to_owned()],
        "nested non-git fixture must not inherit parent .git / .gitignore"
    );
}
