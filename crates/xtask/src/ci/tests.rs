//! `xtask::ci` unit tests (BD-021). Each runs in its own temporary git repository (left in place): a fixture tree
//! with `registries/hosts.toml` rows for this machine, a Cargo.lock, a `.gitignore` for `target/`, and steps that are
//! `sh -c` scripts, so the runner's order, exits, receipt and note are exercised without building anything. The real
//! check binary's runs (one planted fixture per check family, the real step list end to end) are in
//! `crates/xtask/tests/ci_e2e.rs`, run by `bash e2e/xtask_ci.sh`.

use super::*;
use std::path::{Path, PathBuf};
use std::process::Command;

const OS: &str = std::env::consts::OS;
const ARCH: &str = std::env::consts::ARCH;
const DATE: &str = "2026-11-30T00:00:00Z";

fn temp(tag: &str) -> PathBuf {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    let dir = std::env::temp_dir().join(format!("ffci-{tag}-{}-{nanos}", std::process::id()));
    fs::create_dir_all(&dir).expect("temp dir");
    dir
}

fn write(root: &Path, rel: &str, text: &str) {
    let p = root.join(rel);
    fs::create_dir_all(p.parent().expect("parent")).expect("mkdir");
    fs::write(p, text).expect("write");
}

fn g(repo: &Path, args: &[&str]) -> String {
    git_line(repo, args).expect("git")
}

fn hosts_toml(extra: &str) -> String {
    format!(
        "[[host]]\nid = \"local-1\"\nkind = \"local\"\nos = \"{OS}\"\narch = \"{ARCH}\"\n\n\
         [[host]]\nid = \"build-1\"\nkind = \"build\"\nos = \"{OS}\"\narch = \"{ARCH}\"\n\n\
         [[host]]\nid = \"other-os\"\nkind = \"build\"\nos = \"plan9\"\narch = \"{ARCH}\"\n\n\
         [[host]]\nid = \"other-arch\"\nkind = \"build\"\nos = \"{OS}\"\narch = \"sparc\"\n{extra}"
    )
}

fn commit(repo: &Path, message: &str) -> String {
    g(repo, &["add", "-A"]);
    let out = Command::new("git")
        .arg("-C")
        .arg(repo)
        .args([
            "commit",
            "-q",
            "--allow-empty",
            "--no-gpg-sign",
            "-m",
            message,
        ])
        .env("GIT_AUTHOR_DATE", DATE)
        .env("GIT_COMMITTER_DATE", DATE)
        .output()
        .expect("git commit");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    g(repo, &["rev-parse", "HEAD"])
}

/// A fixture checkout with one commit; returns (repo, that commit).
fn fixture(tag: &str, extra_files: usize) -> (PathBuf, String) {
    let repo = temp(tag);
    write(&repo, ".gitignore", "target/\n");
    write(&repo, "Cargo.lock", "# fixture lock\nversion = 4\n");
    write(&repo, gates::HOSTS_TOML, &hosts_toml(""));
    write(&repo, "README.md", "fixture\n");
    for i in 0..extra_files {
        write(&repo, &format!("docs/f{i}.md"), &format!("file {i}\n"));
    }
    g(&repo, &["init", "-q", "-b", "main"]);
    g(&repo, &["config", "user.name", "ci-fixture"]);
    g(&repo, &["config", "user.email", "fixture@example.invalid"]);
    let c = commit(&repo, "fixture");
    (repo, c)
}

fn sh(script: &str) -> Vec<String> {
    vec!["sh".to_owned(), "-c".to_owned(), script.to_owned()]
}

fn fake_xtask(tag: &str, bytes: &[u8]) -> PathBuf {
    let p = temp(tag).join("xtask");
    fs::write(&p, bytes).expect("fake xtask");
    p
}

fn ctx_with(repo: &Path, host: Option<&str>, toolchain: &str, xtask: PathBuf) -> Ctx {
    Ctx {
        repo: repo.to_path_buf(),
        host: host.map(str::to_owned),
        os: OS.to_owned(),
        arch: ARCH.to_owned(),
        argv: vec!["xtask".to_owned(), "ci".to_owned()],
        tools: Tools {
            xtask,
            cargo: "cargo".to_owned(),
            toolchain: sh(&format!("echo '{toolchain}'")),
        },
    }
}

fn ctx(repo: &Path, host: Option<&str>) -> Ctx {
    ctx_with(
        repo,
        host,
        "rustc 1.0.0-fixture",
        fake_xtask("xtask", b"fake xtask binary\n"),
    )
}

fn step(name: &str, script: &str) -> Step {
    Step {
        name: name.to_owned(),
        argv: sh(script),
        closure: None,
    }
}

fn closure_step(name: &str, script: &str, closure: &str) -> Step {
    Step {
        closure: Some(closure.to_owned()),
        ..step(name, script)
    }
}

fn passing_steps() -> Vec<Step> {
    vec![
        step("check-a", "echo checked"),
        closure_step("cargo-test-main", "echo tests", "main"),
        closure_step("cargo-test-ingest", "echo ingest tests", "ingest"),
        step("planted", "true"),
    ]
}

fn refused_240(r: &Result<Ran, Refusal>, needle: &str) {
    let e = r.as_ref().expect_err("a refusal");
    assert_eq!(e.exit, 8, "{e:?}");
    assert!(
        e.line.starts_with("FFOREST-REF-240 GateRecordRejected: ") && e.line.contains(needle),
        "{e:?}"
    );
}

fn note(repo: &Path, commit: &str) -> Option<Vec<u8>> {
    read_note(repo, NOTES_REF, commit).expect("read note")
}

/// Replace `commit`'s note with `bytes` (a tampered or crafted receipt).
fn set_note(repo: &Path, commit: &str, bytes: &[u8]) {
    let p = temp("note").join("note.ndjson");
    fs::write(&p, bytes).expect("note file");
    let blob = g(repo, &["hash-object", "-w", "--", &p.to_string_lossy()]);
    g(
        repo,
        &[
            "notes", "--ref", NOTES_REF, "add", "-f", "-C", &blob, commit,
        ],
    );
}

/// The receipt with host and closure timings blanked (what may differ between two runs of one commit).
fn normalized(r: &Receipt) -> Receipt {
    let mut r = r.clone();
    r.header.host.clear();
    for t in &mut r.close.closures {
        t.start.clear();
        t.end.clear();
    }
    r
}

// ------------------------------------------------------------------------------------------------ the run

#[test]
fn clean_fixture_exits_0() {
    let (repo, c) = fixture("clean", 0);
    let cx = ctx(&repo, Some("local-1"));
    let ran = run(&cx, &passing_steps()).expect("a clean run");
    assert_eq!(ran.exit, 0);
    let h = &ran.receipt.header;
    assert_eq!(h.commit, c);
    assert_eq!(h.tree, g(&repo, &["rev-parse", "HEAD^{tree}"]));
    assert_eq!(h.argv, ["xtask", "ci"]);
    assert_eq!(h.toolchain, "rustc 1.0.0-fixture");
    assert_eq!(
        h.cargo_lock_sha256,
        sha256::hex(&fs::read(repo.join("Cargo.lock")).expect("lock"))
    );
    assert_eq!(
        h.xtask_sha256,
        sha256::hex(&fs::read(&cx.tools.xtask).expect("xtask"))
    );
    assert_eq!(h.host, "local-1");
    assert_eq!(
        (ran.receipt.close.exit, ran.receipt.close.failing.len()),
        (0, 0)
    );
    assert_eq!(ran.receipt.steps.len(), 4);
    assert!(
        ran.receipt
            .steps
            .iter()
            .all(|s| s.exit == 0 && s.refusal.is_none())
    );
    assert_eq!(note(&repo, &c), Some(ran.bytes.clone()));
}

#[test]
fn dirty_tree_refuses_240() {
    // An untracked file.
    let (repo, c) = fixture("dirty-untracked", 0);
    write(&repo, "stray.txt", "untracked\n");
    refused_240(
        &run(&ctx(&repo, Some("local-1")), &passing_steps()),
        "dirty tree",
    );
    assert_eq!(note(&repo, &c), None, "no receipt for a dirty tree");
    // A modified tracked file.
    let (repo, c) = fixture("dirty-modified", 0);
    write(&repo, "README.md", "edited\n");
    refused_240(
        &run(&ctx(&repo, Some("local-1")), &passing_steps()),
        "dirty tree",
    );
    assert_eq!(note(&repo, &c), None);
}

#[test]
fn step_that_dirties_the_checkout_leaves_no_receipt() {
    let (repo, c) = fixture("dirtying-step", 0);
    let r = run(
        &ctx(&repo, Some("local-1")),
        &[step("check-a", "echo x > written.txt")],
    );
    refused_240(&r, "a step changed the checkout");
    assert_eq!(note(&repo, &c), None);
}

#[test]
fn clean_commit_change_cannot_certify_the_original_candidate() {
    for script in [
        "git commit -q --no-gpg-sign --allow-empty -m moved",
        "echo changed >> README.md && git commit -q --no-gpg-sign -am moved",
    ] {
        let (repo, original) = fixture("moved", 0);
        let r = run(&ctx(&repo, Some("local-1")), &[step("advance", script)]);
        let moved = candidate(&repo)
            .expect("step left a clean commit")
            .commit
            .hex();
        assert_ne!(original, moved);
        refused_240(&r, &format!("from {original} to {moved}"));
        assert_eq!(note(&repo, &original), None);
        assert_eq!(note(&repo, &moved), None);
        let dir = repo.join(RUN_DIR).join(original).join("run-1-local-1");
        assert!(dir.join("01-advance.stdout").is_file());
        assert!(!dir.join("receipt.ndjson").exists());
    }
}

#[test]
fn next_step_never_runs_on_a_different_commit() {
    let (repo, original) = fixture("between-steps", 0);
    let r = run(
        &ctx(&repo, Some("local-1")),
        &[
            step(
                "advance",
                "git commit -q --no-gpg-sign --allow-empty -m moved",
            ),
            step("later", "echo ran > target/later"),
        ],
    );
    refused_240(&r, "HEAD changed before later");
    assert!(!repo.join("target/later").exists());
    assert_eq!(note(&repo, &original), None);
}

#[test]
fn clean_status_cannot_hide_changed_files_or_a_replaced_xtask() {
    for (script, reason) in [
        (
            "git update-index --assume-unchanged README.md && echo changed >> README.md",
            "differs from HEAD",
        ),
        (
            "echo changed > target/fixture-xtask",
            "changed the xtask binary",
        ),
    ] {
        let (repo, c) = fixture("hidden-edit", 0);
        write(&repo, "target/fixture-xtask", "original");
        let ctx = ctx_with(
            &repo,
            Some("local-1"),
            "fixture",
            repo.join("target/fixture-xtask"),
        );
        let r = run(&ctx, &[step("edit", script)]);
        require_clean(&repo).expect("git status alone misses the change");
        refused_240(&r, reason);
        assert_eq!(note(&repo, &c), None);
        assert!(
            !repo
                .join(RUN_DIR)
                .join(c)
                .join("run-1-local-1/receipt.ndjson")
                .exists()
        );
    }
}

#[test]
fn unregistered_host_refuses_240() {
    let (repo, c) = fixture("host-unregistered", 0);
    refused_240(
        &run(&ctx(&repo, Some("nowhere")), &passing_steps()),
        "has no registries/hosts.toml row",
    );
    assert_eq!(note(&repo, &c), None);
}

#[test]
fn host_os_mismatch_refuses_240() {
    let (repo, _) = fixture("host-os", 0);
    refused_240(
        &run(&ctx(&repo, Some("other-os")), &passing_steps()),
        "field os",
    );
}

#[test]
fn host_arch_mismatch_refuses_240() {
    let (repo, _) = fixture("host-arch", 0);
    refused_240(
        &run(&ctx(&repo, Some("other-arch")), &passing_steps()),
        "field arch",
    );
}

#[test]
fn missing_fforest_host_env_refuses_240() {
    let (repo, c) = fixture("host-unset", 0);
    refused_240(
        &run(&ctx(&repo, None), &passing_steps()),
        "FFOREST_HOST is unset",
    );
    assert_eq!(note(&repo, &c), None);
}

// ------------------------------------------------------------------------------------------------ the order

fn real_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

#[test]
fn step_order_matches_31_10() {
    let s = steps(&real_root());
    let names: Vec<&str> = s.iter().map(|s| s.name.as_str()).collect();
    assert_eq!(
        names,
        [
            "check-allowlist",
            "check-layers",
            "check-contracts",
            "check-names",
            "check-refusals",
            "check-registries",
            "check-close-reasons",
            "check-stack",
            "check-runtime-ids",
            "check-pins",
            "check-features",
            "check-caps",
            "check-deny",
            "check-licences",
            "check-crossings",
            "check-formats",
            "check-lifts",
            "check-verbs",
            "check-claims",
            "check-dry-run",
            "check-mcp-clusters",
            "check-parity",
            "check-partners",
            "check-artifacts",
            "check-programs",
            "cargo-test-main",
            "cargo-test-ingest",
            "planted",
        ]
    );
    let argv = |n: &str| s.iter().find(|x| x.name == n).expect(n).argv.join(" ");
    assert_eq!(argv("check-verbs"), "xtask check-verbs --static");
    assert_eq!(argv("cargo-test-main"), "cargo test --locked");
    assert_eq!(
        argv("cargo-test-ingest"),
        "cargo test --locked --manifest-path ingest/Cargo.toml"
    );
    assert_eq!(argv("planted"), "xtask planted");
    let closures: Vec<Option<&str>> = s.iter().map(|x| x.closure.as_deref()).collect();
    assert_eq!(
        closures.iter().flatten().copied().collect::<Vec<_>>(),
        ["main", "ingest"]
    );
}

#[test]
fn only_main_tests_put_both_cargo_directories_on_the_checkout() {
    let tools = Tools::current().unwrap();
    let root = real_root();
    let target = root.join("target/ci/tests-main");
    let build = Path::new("{workspace-root}/target/ci/tests-main");
    let mut seen = false;
    for step in steps(&root) {
        let cmd = tools.step_command(&step, &root).unwrap();
        let main = step.name == "cargo-test-main";
        seen |= main;
        for (key, expected) in [
            ("CARGO_TARGET_DIR", target.as_path()),
            ("CARGO_BUILD_BUILD_DIR", build),
        ] {
            let value = cmd.get_envs().find(|(name, _)| *name == key);
            assert_eq!(
                value.map(|(_, v)| v),
                main.then_some(Some(expected.as_os_str())),
                "{} {key}",
                step.name
            );
        }
    }
    assert!(seen);
}

#[test]
fn check_artifacts_is_a_step() {
    let s = steps(&real_root());
    let i = s
        .iter()
        .position(|x| x.name == "check-artifacts")
        .expect("check-artifacts");
    // BD-626's place: after BD-620 check-partners and before BD-635 check-programs.
    assert_eq!(s[i - 1].name, "check-partners");
    assert_eq!(s[i + 1].name, "check-programs");
}

#[test]
fn schedule_is_not_a_step() {
    assert!(steps(&real_root())
        .iter()
        .all(|x| !x.name.contains("schedule") && !x.argv.iter().any(|a| a.contains("schedule"))));
}

#[test]
fn registered_later_step_takes_bead_position() {
    let mut table = CHECKS.to_vec();
    table.push(CiStep {
        name: "wp08-planted-exploits",
        bead: "BD-287",
        argv: &[
            "cargo",
            "test",
            "--locked",
            "-p",
            "fforest-verify",
            "--release",
            "--features",
            "t-layer",
            "--test",
            "planted_exploit",
        ],
        produces: &[],
        consumes: &[],
    });
    table.push(CiStep {
        name: "wp08-power-kat",
        bead: "BD-283",
        argv: &[
            "cargo",
            "test",
            "--locked",
            "-p",
            "fforest-verify",
            "--release",
            "--",
            "power_kat",
        ],
        produces: &[],
        consumes: &[],
    });
    let ordered = order_of(&table);
    let names: Vec<&str> = ordered.iter().map(|c| c.name).collect();
    let at = |n: &str| names.iter().position(|x| *x == n).expect(n);
    assert_eq!(at("wp08-power-kat"), at("check-claims") + 1);
    assert_eq!(at("wp08-planted-exploits"), at("check-claims") + 2);
    assert_eq!(at("check-dry-run"), at("check-claims") + 3);
    assert_eq!(at("check-mcp-clusters"), at("check-claims") + 4);
    assert_eq!(at("check-parity"), at("check-claims") + 5);
    assert_eq!(at("check-partners"), at("check-claims") + 6);
    assert_eq!(at("check-artifacts"), at("check-claims") + 7);
    assert_eq!(at("check-programs"), at("check-claims") + 8);
    // A cargo row runs its own command line, not `xtask cargo …`.
    let kat = Step::of(ordered[at("wp08-power-kat")]);
    assert_eq!(
        kat.argv.join(" "),
        "cargo test --locked -p fforest-verify --release -- power_kat"
    );
    assert_eq!(Step::of(ordered[0]).argv, ["xtask", "check-allowlist"]);
}

// ------------------------------------------------------------------------------------------------ exits

#[test]
fn every_step_runs_after_failure() {
    let (repo, _) = fixture("every-step", 0);
    let ran = run(
        &ctx(&repo, Some("local-1")),
        &[
            step("a", "exit 7"),
            step("b", "echo b"),
            step("c", "exit 8"),
            step(
                "d",
                "mkdir -p target && echo ran > target/d-ran && echo ran",
            ),
        ],
    )
    .expect("a run");
    let exits: Vec<i32> = ran.receipt.steps.iter().map(|s| s.exit).collect();
    assert_eq!(exits, [7, 0, 8, 0]);
    assert!(repo.join("target/d-ran").is_file(), "the last step ran");
    assert_eq!(ran.receipt.steps[3].stdout_sha256, sha256::hex(b"ran\n"));
}

#[test]
fn exit_is_first_failing_steps_exit() {
    let (repo, _) = fixture("first-failing", 0);
    let ran = run(
        &ctx(&repo, Some("local-1")),
        &[step("a", "true"), step("b", "exit 7"), step("c", "exit 8")],
    )
    .expect("a run");
    assert_eq!(ran.exit, 7);
    assert_eq!(ran.receipt.close.exit, 7);
    assert_eq!(ran.receipt.close.failing, ["b", "c"]);
}

#[test]
fn exit_never_1() {
    let (repo, _) = fixture("never-1", 0);
    for (steps, recorded) in [
        (vec![step("one", "exit 1"), step("seven", "exit 7")], 1),
        (vec![step("killed", "kill -9 $$")], -1),
        (
            vec![Step {
                name: "missing".to_owned(),
                argv: vec!["/nonexistent/ffci-program".to_owned()],
                closure: None,
            }],
            -1,
        ),
    ] {
        let ran = run(&ctx(&repo, Some("local-1")), &steps).expect("a run");
        assert_eq!(ran.receipt.steps[0].exit, recorded);
        assert_eq!((ran.exit, ran.receipt.close.exit), (8, 8));
    }
    assert_eq!(run_exit(&[0, 0]), 0);
    assert_eq!(run_exit(&[0, 1, 7]), 8);
    assert_eq!(run_exit(&[0, 101, 8]), 101);
}

// ------------------------------------------------------------------------------------------------ the receipt

#[test]
fn receipt_p8_ndjson_lines() {
    let (repo, _) = fixture("p8", 0);
    let ran = run(
        &ctx(&repo, Some("local-1")),
        &[
            step("check-a", "echo fine"),
            step(
                "check-b",
                "echo 'FFOREST-REF-523 NotOnAllowlist: planted' >&2; echo 'FFOREST-REF-218 later' >&2; exit 8",
            ),
            closure_step("cargo-test-main", "echo tests", "main"),
        ],
    )
    .expect("a run");
    let lines: Vec<&[u8]> = ran.bytes[..ran.bytes.len() - 1]
        .split(|b| *b == b'\n')
        .collect();
    assert_eq!(lines.len(), 1 + 3 + 1);
    for l in &lines {
        let v = p8::decode(l).expect("P-8 line");
        assert_eq!(p8::encode(&v).expect("encode"), l.to_vec(), "canonical");
    }
    let key_set = |l: &[u8]| keys(&p8::decode(l).expect("P-8")).join(",");
    assert_eq!(key_set(lines[0]), HEADER_KEYS.join(","));
    assert_eq!(key_set(lines[1]), STEP_KEYS.join(","));
    assert_eq!(key_set(lines[4]), CLOSE_KEYS.join(","));
    let s = &ran.receipt.steps;
    assert_eq!(
        (s[0].refusal, s[1].refusal, s[2].refusal),
        (None, Some(523), None)
    );
    assert!(String::from_utf8_lossy(lines[1]).contains("\"refusal\":null"));
    assert_eq!(decode(&ran.bytes), Ok(vec![ran.receipt.clone()]));
    assert_eq!(consistent(&ran.receipt), Ok(()));
    // The step outputs the digests cover are kept beside the receipt.
    assert_eq!(
        sha256::hex(&fs::read(ran.dir.join("02-check-b.stderr")).expect("stderr kept")),
        s[1].stderr_sha256
    );
}

#[test]
fn closure_timing_rfc3339_utc_z() {
    let (repo, _) = fixture("timing", 0);
    let ran = run(
        &ctx(&repo, Some("local-1")),
        &[
            step("check-a", "true"),
            closure_step("cargo-test-main", "true", "main"),
            closure_step("cargo-test-main-more", "true", "main"),
            closure_step("cargo-test-ingest", "true", "ingest"),
        ],
    )
    .expect("a run");
    let c = &ran.receipt.close.closures;
    assert_eq!(
        c.iter().map(|t| t.closure.as_str()).collect::<Vec<_>>(),
        ["main", "ingest"]
    );
    for t in c {
        assert!(is_utc_second(&t.start) && is_utc_second(&t.end), "{t:?}");
        assert!(t.start <= t.end);
    }
    for bad in [
        "2026-11-30T00:00:00",
        "2026-11-30 00:00:00Z",
        "2026-11-30T00:00:00.5Z",
        "2026-11-30T00:00:00+00:00",
    ] {
        assert!(!is_utc_second(bad), "{bad}");
    }
}

#[test]
fn receipt_written_as_git_note_refs_notes_fforest_ci() {
    let (repo, c) = fixture("note", 0);
    let tree_before = g(&repo, &["ls-tree", "-r", "HEAD"]);
    let first = run(&ctx(&repo, Some("local-1")), &passing_steps()).expect("run 1");
    let shown = git(&repo, &["notes", "--ref", NOTES_REF, "show", &c]).expect("git notes show");
    assert_eq!(shown, first.bytes);
    // The working tree and HEAD are unchanged; the receipt never enters the tree.
    assert_eq!(
        g(&repo, &["status", "--porcelain", "--untracked-files=all"]),
        ""
    );
    assert_eq!(g(&repo, &["rev-parse", "HEAD"]), c);
    assert_eq!(g(&repo, &["ls-tree", "-r", "HEAD"]), tree_before);
    // A second host's run appends its receipt to the same note.
    let second = run(&ctx(&repo, Some("build-1")), &passing_steps()).expect("run 2");
    let both = note(&repo, &c).expect("note");
    assert_eq!(both, [first.bytes.clone(), second.bytes.clone()].concat());
    assert_eq!(decode(&both).expect("two receipts").len(), 2);
}

#[test]
fn receipts_agree_except_host_and_timings() {
    let (repo, _) = fixture("agree", 2);
    let xtask = fake_xtask("agree-xtask", b"xtask build 1\n");
    let a = run(
        &ctx_with(&repo, Some("local-1"), "rustc 1.0.0-fixture", xtask.clone()),
        &passing_steps(),
    )
    .expect("local run");
    let b = run(
        &ctx_with(&repo, Some("build-1"), "rustc 1.0.0-fixture", xtask.clone()),
        &passing_steps(),
    )
    .expect("build run");
    assert_eq!(compare(&a.receipt, &b.receipt), Vec::<String>::new());
    assert_eq!(
        output_differences(&a.receipt, &b.receipt),
        Vec::<String>::new()
    );
    assert_ne!(a.receipt.header.host, b.receipt.header.host);
    assert_eq!(normalized(&a.receipt), normalized(&b.receipt));
    // Another toolchain, or another xtask binary, fails the comparison.
    let t = run(
        &ctx_with(&repo, Some("build-1"), "rustc 1.0.1-other", xtask),
        &passing_steps(),
    )
    .expect("toolchain run");
    assert!(
        compare(&a.receipt, &t.receipt)
            .iter()
            .any(|d| d.starts_with("header toolchain"))
    );
    let other = fake_xtask("agree-xtask-2", b"xtask build 2\n");
    let x = run(
        &ctx_with(&repo, Some("build-1"), "rustc 1.0.0-fixture", other),
        &passing_steps(),
    )
    .expect("xtask run");
    let d = compare(&a.receipt, &x.receipt);
    assert_eq!(d.len(), 1, "{d:?}");
    assert!(d[0].starts_with("header xtask_sha256"));
}

#[test]
fn consecutive_runs_identical_but_host_and_timings() {
    // Property: for any clean commit, two consecutive runs differ only in host and closure timings. Commits vary
    // in content and steps in exits and output.
    for i in 0..4_usize {
        let (repo, _) = fixture(&format!("property-{i}"), i * 3);
        let steps: Vec<Step> = (0..=i)
            .map(|k| {
                let code = if (i + k) % 3 == 0 { 0 } else { 2 + k };
                closure_step(
                    &format!("s{k}"),
                    &format!("echo out{k}; echo err{k} >&2; exit {code}"),
                    if k % 2 == 0 { "main" } else { "ingest" },
                )
            })
            .collect();
        let xtask = fake_xtask("property-xtask", format!("xtask {i}").as_bytes());
        let a = run(
            &ctx_with(&repo, Some("local-1"), "rustc p", xtask.clone()),
            &steps,
        )
        .expect("run a");
        let b = run(&ctx_with(&repo, Some("build-1"), "rustc p", xtask), &steps).expect("run b");
        assert_eq!(normalized(&a.receipt), normalized(&b.receipt), "commit {i}");
    }
}

#[test]
fn xtask_digest_is_running_binary() {
    let exe = std::env::current_exe().expect("current exe");
    assert_eq!(Tools::current().expect("tools").xtask, exe);
    let (repo, _) = fixture("digest", 0);
    let ran = run(
        &ctx_with(&repo, Some("local-1"), "rustc d", exe.clone()),
        &[step("a", "true")],
    )
    .expect("a run");
    assert_eq!(
        ran.receipt.header.xtask_sha256,
        sha256::hex(&fs::read(&exe).expect("read exe"))
    );
}

#[test]
fn malformed_notes_refuse_to_decode() {
    let (repo, _) = fixture("decode", 0);
    let ran = run(&ctx(&repo, Some("local-1")), &passing_steps()).expect("a run");
    let text = String::from_utf8(ran.bytes.clone()).expect("utf8");
    let lines: Vec<&str> = text.lines().collect();
    let join = |ls: &[&str]| {
        ls.iter()
            .map(|l| format!("{l}\n"))
            .collect::<String>()
            .into_bytes()
    };
    // No closing line; a step outside a receipt; a missing final newline; an unknown line; a bad timing.
    assert!(decode(&join(&lines[..lines.len() - 1])).is_err());
    assert!(decode(&join(&lines[1..])).is_err());
    assert!(decode(text.trim_end().as_bytes()).is_err());
    assert!(decode(b"{\"x\":1}\n").is_err());
    let bad_time = text.replace("Z\"", "\"");
    assert!(decode(bad_time.as_bytes()).is_err());
    // A closing line that does not follow from its steps is inconsistent.
    let mut r = ran.receipt.clone();
    r.steps[0].exit = 7;
    assert!(consistent(&r).is_err());
}

#[test]
fn union_merged_notes_decode() {
    // dsr brings the build host's receipts in with `git notes merge -s union`, which joins notes with a blank line.
    let (repo, c) = fixture("union", 0);
    let ran = run(&ctx(&repo, Some("local-1")), &passing_steps()).expect("local run");
    let mut remote = ran.receipt.clone();
    remote.header.host = "build-1".to_owned();
    let p = temp("union-note").join("remote.ndjson");
    fs::write(&p, encode(&remote).expect("encode")).expect("remote note file");
    let blob = g(&repo, &["hash-object", "-w", "--", &p.to_string_lossy()]);
    g(
        &repo,
        &[
            "notes",
            "--ref",
            "refs/notes/fforest-ci-remote",
            "add",
            "-C",
            &blob,
            &c,
        ],
    );
    g(
        &repo,
        &[
            "notes",
            "--ref",
            NOTES_REF,
            "merge",
            "-q",
            "-s",
            "union",
            "refs/notes/fforest-ci-remote",
        ],
    );
    let merged = note(&repo, &c).expect("merged note");
    assert!(
        merged.windows(2).any(|w| w == b"\n\n"),
        "union joins with a blank line"
    );
    let rs = decode(&merged).expect("the merged note decodes");
    assert_eq!(
        rs.iter()
            .map(|r| r.header.host.as_str())
            .collect::<Vec<_>>(),
        ["local-1", "build-1"]
    );
    assert_eq!(compare(&rs[0], &rs[1]), Vec::<String>::new());
    // A blank line inside a receipt is still malformed.
    let mut inside = ran.bytes.clone();
    let first_nl = inside.iter().position(|b| *b == b'\n').expect("a line");
    inside.insert(first_nl + 1, b'\n');
    assert!(decode(&inside).is_err());
}

// ------------------------------------------------------------------------------------------------ verify-receipt

/// What a canonical rebuild of any fixture commit gives on this machine: [`ctx`]'s toolchain and fake xtask bytes.
/// The real rebuild ([`rebuild_at`]) needs a real workspace; crates/xtask/tests/ci_e2e.rs runs it.
fn fixture_rebuilt(_: &str) -> Result<Rebuilt, String> {
    Ok(Rebuilt {
        toolchain: "rustc 1.0.0-fixture".to_owned(),
        xtask_sha256: sha256::hex(b"fake xtask binary\n"),
    })
}

fn vfy(repo: &Path, old: &str, new: &str, notes: &str) -> Result<Vec<String>, Refusal> {
    verify_with(repo, old, new, notes, (OS, ARCH), &fixture_rebuilt)
}

fn verify_err(repo: &Path, old: &str, new: &str, needle: &str) {
    let e = vfy(repo, old, new, NOTES_REF).expect_err("a refusal");
    refusal_240(&e, needle);
}

fn refusal_240(e: &Refusal, needle: &str) {
    assert_eq!(e.exit, 8);
    assert!(
        e.line.starts_with("FFOREST-REF-240 GateRecordRejected: ") && e.line.contains(needle),
        "{e:?}"
    );
}

/// c0, then c1 with a passing receipt from local-1 (this machine's os/arch).
fn one_passing_receipt(tag: &str) -> (PathBuf, String, String) {
    let (repo, c0) = fixture(tag, 0);
    let c1 = commit(&repo, "c1");
    run(&ctx(&repo, Some("local-1")), &passing_steps()).expect("c1 run");
    (repo, c0, c1)
}

#[test]
fn verify_receipt_requires_a_run_with_distinct_steps_and_matching_timings() {
    let (repo, c0, c1) = one_passing_receipt("verify-structure");
    let original = decode(&note(&repo, &c1).unwrap()).unwrap().remove(0);
    let check = |reason: &str, change: fn(&mut Receipt)| {
        let mut bad = original.clone();
        change(&mut bad);
        set_note(&repo, &c1, &encode(&bad).unwrap());
        verify_err(&repo, &c0, &c1, reason);
    };
    check("argv must be xtask ci", |r| r.header.argv.truncate(1));
    check("no steps", |r| {
        r.steps.clear();
        r.close.closures.clear();
    });
    check("duplicate step", |r| r.steps.push(r.steps[0].clone()));
    check("missing step name or command", |r| r.steps[0].argv.clear());
    check("closure timings", |r| r.close.closures.swap(0, 1));
    check("closure timings", |r| r.close.closures.clear());
    set_note(&repo, &c1, &encode(&original).unwrap());
    assert_eq!(vfy(&repo, &c0, &c1, NOTES_REF), Ok(vec![c1]));
}

#[test]
fn verify_receipt_xtask_digest_mismatch_refuses_240() {
    let (repo, c0, c1) = one_passing_receipt("verify-xtask-mismatch");
    let other = sha256::hex(b"another xtask\n");
    let e = verify_with(&repo, &c0, &c1, NOTES_REF, (OS, ARCH), &|_: &str| {
        Ok(Rebuilt {
            toolchain: "rustc 1.0.0-fixture".to_owned(),
            xtask_sha256: other.clone(),
        })
    })
    .expect_err("a refusal");
    refusal_240(
        &e,
        &format!(
            "commit {c1}: receipt 1 (host local-1) binds xtask {}, the canonical build of {c1} here is {other}",
            sha256::hex(b"fake xtask binary\n")
        ),
    );
}

#[test]
fn verify_receipt_failing_receipt_with_other_xtask_refuses_240() {
    // Re-derivation covers every same-platform receipt, not only passing ones.
    let (repo, c0) = fixture("verify-failing-xtask", 0);
    let c1 = commit(&repo, "c1");
    run(&ctx(&repo, Some("local-1")), &[step("check-a", "exit 8")]).expect("a failing run");
    let e = verify_with(&repo, &c0, &c1, NOTES_REF, (OS, ARCH), &|_: &str| {
        Ok(Rebuilt {
            toolchain: "rustc 1.0.0-fixture".to_owned(),
            xtask_sha256: "0".repeat(64),
        })
    })
    .expect_err("a refusal");
    refusal_240(&e, "binds xtask");
}

#[test]
fn verify_receipt_other_toolchain_is_not_counted() {
    let (repo, c0, c1) = one_passing_receipt("verify-other-toolchain");
    let e = verify_with(&repo, &c0, &c1, NOTES_REF, (OS, ARCH), &|_: &str| {
        Ok(Rebuilt {
            toolchain: "rustc 9.9.9-other".to_owned(),
            xtask_sha256: sha256::hex(b"another xtask\n"),
        })
    })
    .expect_err("a refusal");
    refusal_240(
        &e,
        &format!(
            "commit {c1} has no passing receipt from a host registered in registries/hosts.toml whose xtask \
             SHA-256 re-derives here (host local-1 exit 0: toolchain `rustc 1.0.0-fixture`, this machine builds \
             with `rustc 9.9.9-other`)"
        ),
    );
}

#[test]
fn verify_receipt_other_platform_is_not_rederived() {
    let (repo, c0, c1) = one_passing_receipt("verify-other-platform");
    let calls = std::cell::Cell::new(0);
    let e = verify_with(&repo, &c0, &c1, NOTES_REF, ("plan9", ARCH), &|c: &str| {
        calls.set(calls.get() + 1);
        fixture_rebuilt(c)
    })
    .expect_err("a refusal");
    refusal_240(
        &e,
        &format!("host local-1 exit 0: built on {OS}/{ARCH}, not re-derivable on plan9/{ARCH}"),
    );
    assert_eq!(calls.get(), 0, "no rebuild for another platform's receipts");
}

#[test]
fn verify_receipt_rebuild_failure_is_not_counted() {
    let (repo, c0, c1) = one_passing_receipt("verify-rebuild-fails");
    let e = verify_with(&repo, &c0, &c1, NOTES_REF, (OS, ARCH), &|_: &str| {
        Err("cargo build exited 101".to_owned())
    })
    .expect_err("a refusal");
    refusal_240(
        &e,
        "host local-1 exit 0: the canonical xtask cannot be rebuilt here (cargo build exited 101)",
    );
}

#[test]
fn verify_receipt_rebuilds_once_per_commit() {
    let (repo, c0, c1) = one_passing_receipt("verify-once");
    run(&ctx(&repo, Some("build-1")), &passing_steps()).expect("second receipt on c1");
    let c2 = commit(&repo, "c2");
    run(&ctx(&repo, Some("local-1")), &passing_steps()).expect("c2 run");
    let asked = std::cell::RefCell::new(Vec::new());
    let ok = verify_with(&repo, &c0, &c2, NOTES_REF, (OS, ARCH), &|c: &str| {
        asked.borrow_mut().push(c.to_owned());
        fixture_rebuilt(c)
    });
    assert_eq!(ok, Ok(vec![c1.clone(), c2.clone()]));
    assert_eq!(
        *asked.borrow(),
        [c1, c2],
        "one rebuild per commit, oldest first"
    );
}

#[test]
fn canonical_build_args_drop_debug_info_and_incremental_state() {
    let args = XTASK_BUILD_ARGS.join(" ");
    for needed in [
        "build -q -p xtask --locked",
        "--config profile.dev.debug=0",
        "--config profile.dev.strip=true",
        "--config profile.dev.incremental=false",
    ] {
        assert!(args.contains(needed), "{args}");
    }
    assert_eq!(XTASK_BUILD_DIR, "target/ci/xtask");
}

#[test]
fn verify_receipt_accepts_passing_chain() {
    let (repo, c0) = fixture("verify-pass", 0);
    let c1 = commit(&repo, "c1");
    run(&ctx(&repo, Some("local-1")), &passing_steps()).expect("c1 run");
    let c2 = commit(&repo, "c2");
    run(&ctx(&repo, Some("build-1")), &passing_steps()).expect("c2 run");
    assert_eq!(
        vfy(&repo, &c0, &c2, NOTES_REF),
        Ok(vec![c1.clone(), c2.clone()])
    );
    assert_eq!(vfy(&repo, &c1, &c2, NOTES_REF), Ok(vec![c2.clone()]));
    // The pre-receive hook passes the pushed notes commit rather than the ref.
    let notes_tip = g(&repo, &["rev-parse", NOTES_REF]);
    assert_eq!(
        vfy(&repo, &c0, &c2, &notes_tip),
        Ok(vec![c1.clone(), c2.clone()])
    );
    // Nothing added: nothing to check.
    assert_eq!(vfy(&repo, &c2, &c2, NOTES_REF), Ok(Vec::new()));
    // A branch creation (old all zeros) checks the whole chain, commit 1 included, which has no receipt.
    verify_err(
        &repo,
        &"0".repeat(40),
        &c2,
        &format!("commit {c0} has no FMT-CIRECEIPT-1 receipt"),
    );
}

#[test]
fn verify_receipt_missing_note_refuses_240() {
    let (repo, c0) = fixture("verify-missing", 0);
    commit(&repo, "c1");
    run(&ctx(&repo, Some("local-1")), &passing_steps()).expect("c1 run");
    let c2 = commit(&repo, "c2");
    verify_err(
        &repo,
        &c0,
        &c2,
        &format!("commit {c2} has no FMT-CIRECEIPT-1 receipt"),
    );
}

#[test]
fn verify_receipt_failing_receipt_refuses_240() {
    let (repo, c0) = fixture("verify-failing", 0);
    let c1 = commit(&repo, "c1");
    run(&ctx(&repo, Some("local-1")), &[step("check-a", "exit 8")]).expect("a failing run");
    verify_err(
        &repo,
        &c0,
        &c1,
        &format!("commit {c1} has no passing receipt"),
    );
    // A passing receipt from another registered host for the same commit makes it acceptable.
    run(&ctx(&repo, Some("build-1")), &passing_steps()).expect("a passing run");
    assert_eq!(vfy(&repo, &c0, &c1, NOTES_REF), Ok(vec![c1]));
}

#[test]
fn verify_receipt_wrong_tree_refuses_240() {
    let (repo, c0) = fixture("verify-tree", 0);
    let c1 = commit(&repo, "c1");
    let ran = run(&ctx(&repo, Some("local-1")), &passing_steps()).expect("c1 run");
    let mut r = ran.receipt.clone();
    r.header.tree = "4b825dc642cb6eb9a060e54bf8d69288fbee4904".to_owned();
    set_note(&repo, &c1, &encode(&r).expect("encode"));
    verify_err(
        &repo,
        &c0,
        &c1,
        "binds tree 4b825dc642cb6eb9a060e54bf8d69288fbee4904",
    );
}

#[test]
fn dirty_receipt_rejected_240() {
    let (repo, c0) = fixture("verify-dirty", 0);
    let c1 = commit(&repo, "c1");
    let ran = run(&ctx(&repo, Some("local-1")), &passing_steps()).expect("c1 run");
    // A receipt claiming the tree of a dirty checkout (README edited and staged) is refused.
    write(&repo, "README.md", "edited after the commit\n");
    g(&repo, &["add", "README.md"]);
    let dirty_tree = g(&repo, &["write-tree"]);
    g(&repo, &["read-tree", "HEAD"]);
    write(&repo, "README.md", "fixture\n");
    assert_eq!(g(&repo, &["status", "--porcelain"]), "");
    let mut r = ran.receipt.clone();
    r.header.tree = dirty_tree.clone();
    set_note(&repo, &c1, &encode(&r).expect("encode"));
    verify_err(&repo, &c0, &c1, &format!("binds tree {dirty_tree}"));
    // So is one that names another commit, or another Cargo.lock.
    let mut r = ran.receipt.clone();
    r.header.commit = c0.clone();
    set_note(&repo, &c1, &encode(&r).expect("encode"));
    verify_err(&repo, &c0, &c1, &format!("binds commit {c0}"));
    let mut r = ran.receipt.clone();
    r.header.cargo_lock_sha256 = sha256::hex(b"another lock");
    set_note(&repo, &c1, &encode(&r).expect("encode"));
    verify_err(&repo, &c0, &c1, "binds Cargo.lock");
    // And a closing line edited to pass.
    let mut r = ran.receipt.clone();
    r.steps[0].exit = 8;
    set_note(&repo, &c1, &encode(&r).expect("encode"));
    verify_err(&repo, &c0, &c1, "closing line lists failing");
}

#[test]
fn verify_receipt_unregistered_host_refuses_240() {
    let (repo, c0) = fixture("verify-host", 0);
    // c1 registers its own host `ghost`; hosts.toml is read at <old>, so that row does not count for this update.
    // `ghost` is this machine's os/arch, so once registered its receipts re-derive here (the test runs on any host).
    let hosts = hosts_toml(&format!(
        "\n[[host]]\nid = \"ghost\"\nkind = \"build\"\nos = \"{OS}\"\narch = \"{ARCH}\"\n"
    ));
    write(&repo, gates::HOSTS_TOML, &hosts);
    let c1 = commit(&repo, "c1 adds host ghost");
    let ran = run(&ctx(&repo, Some("local-1")), &passing_steps()).expect("c1 run");
    let mut r = ran.receipt.clone();
    r.header.host = "ghost".to_owned();
    set_note(&repo, &c1, &encode(&r).expect("encode"));
    verify_err(
        &repo,
        &c0,
        &c1,
        &format!("commit {c1} has no passing receipt from a host registered"),
    );
    // Once c1 is the accepted tip, `ghost` is registered for the next update.
    let c2 = commit(&repo, "c2");
    let ran2 = run(&ctx(&repo, Some("local-1")), &passing_steps()).expect("c2 run");
    let mut r2 = ran2.receipt.clone();
    r2.header.host = "ghost".to_owned();
    set_note(&repo, &c2, &encode(&r2).expect("encode"));
    assert_eq!(vfy(&repo, &c1, &c2, NOTES_REF), Ok(vec![c2]));
}

#[test]
fn verify_receipt_checks_first_parent_only() {
    let (repo, c0) = fixture("verify-first-parent", 0);
    let c1 = commit(&repo, "c1");
    run(&ctx(&repo, Some("local-1")), &passing_steps()).expect("c1 run");
    g(&repo, &["checkout", "-q", "-b", "side"]);
    let side = commit(&repo, "side work without a receipt");
    g(&repo, &["checkout", "-q", "main"]);
    let out = Command::new("git")
        .arg("-C")
        .arg(&repo)
        .args(["merge", "-q", "--no-ff", "--no-edit", "side"])
        .env("GIT_AUTHOR_DATE", DATE)
        .env("GIT_COMMITTER_DATE", DATE)
        .output()
        .expect("git merge");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let merge = g(&repo, &["rev-parse", "HEAD"]);
    run(&ctx(&repo, Some("local-1")), &passing_steps()).expect("merge run");
    assert_eq!(vfy(&repo, &c0, &merge, NOTES_REF), Ok(vec![c1, merge]));
    assert_eq!(note(&repo, &side), None);
}

// ------------------------------------------------------------------------------------------------ no CI workflows

#[test]
fn github_workflows_planted_fails_523() {
    let tree = temp("workflows");
    planted::copy_tree(&real_root(), &tree).expect("copy the tree");
    let clean = crate::allowlist::check(&tree).expect("the clean copy checks");
    assert!(
        clean
            .refusals
            .iter()
            .all(|r| !r.message.contains(".github/workflows")),
        "{:?}",
        clean.refusals
    );
    write(&tree, ".github/workflows/ci.yml", "on: push\njobs: {}\n");
    let planted = crate::allowlist::check(&tree).expect("the planted copy checks");
    assert!(
        planted
            .refusals
            .iter()
            .any(|r| r.code == Some(523) && r.message.contains(".github/workflows/ci.yml")),
        "{:?}",
        planted.refusals
    );
}

#[test]
fn repository_has_no_github_workflows() {
    assert!(!real_root().join(".github/workflows").exists());
}
