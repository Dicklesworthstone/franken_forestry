//! BD-029 e2e: WP-00 exit — every xtask check wired from commit 1 (GATE-SCOPE-01, GATE-LAYER-01, GATE-CONTRACT-01,
//! GATE-REG-01, GATE-SUB-02), fixture bare repository `pre-receive` hook running `xtask ci verify-receipt <old> <new>`
//! (ADR-SCOPE-05 / OPEN-CI-1 default), `xtask schedule` runnable, `xtask check-close-reasons` clean over WP-00, and no
//! `.github/workflows`.
//!
//! Ignored by a plain `cargo test`: step 3 runs `xtask ci`, whose `cargo test --locked` step would otherwise run this
//! test again. `bash e2e/wp00_exit.sh` stages the tracker export (and git history bundle for remote rch workers), runs
//! this test with `--ignored --nocapture`, and collects the 14 `WP00-EXIT-E2E <json>` lines into
//! `${E2E_LOG_DIR:-target/e2e}/wp00_exit.ndjson`.
#![forbid(unsafe_code)]

mod gate_e2e;

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;

use gate_e2e::{Log, Run, observed};
use xtask::{artifacts, ci, gates, p8, planted};

const BEAD: &str = "BD-029";
const MARKER: &str = "WP00-EXIT-E2E";
const OS: &str = std::env::consts::OS;
const ARCH: &str = std::env::consts::ARCH;
const DATE: &str = "2026-12-03T00:00:00Z";

/// The five WP-00 gates, their owning beads, and their registered M0 scopes (§40.2, gate_beads.tsv).
const WP00_GATES: [(&str, &str, &str); 5] = [
    ("GATE-SCOPE-01", "BD-023", "repo"),
    ("GATE-LAYER-01", "BD-024", "repo"),
    ("GATE-CONTRACT-01", "BD-025", "repo"),
    ("GATE-REG-01", "BD-026", "repo"),
    ("GATE-SUB-02", "BD-027", "quarterly"),
];

const SCHEDULE_FIXTURE: &str = "seed = 20261130\nruns = 1000\nrework_q = \"1/5\"\ndefault_p50 = 3\ndefault_p90 = 9\n\n\
[caps]\nagent = 4\nowner = 1\nspecialist = 1\n";

fn git_cmd(dir: &Path, args: &[&str]) -> Run {
    let out = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .env("GIT_AUTHOR_DATE", DATE)
        .env("GIT_COMMITTER_DATE", DATE)
        .env("GIT_AUTHOR_NAME", "wp00-exit-e2e")
        .env("GIT_AUTHOR_EMAIL", "fixture@example.invalid")
        .env("GIT_COMMITTER_NAME", "wp00-exit-e2e")
        .env("GIT_COMMITTER_EMAIL", "fixture@example.invalid")
        .output()
        .expect("run git");
    Run {
        code: out.status.code().unwrap_or(-1),
        stdout: String::from_utf8_lossy(&out.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&out.stderr).into_owned(),
    }
}

fn git_ok(dir: &Path, args: &[&str]) -> String {
    let r = git_cmd(dir, args);
    assert_eq!(
        r.code,
        0,
        "git {args:?} in {} failed:\nstdout: {}\nstderr: {}",
        dir.display(),
        r.stdout,
        r.stderr
    );
    r.stdout.trim().to_owned()
}

fn run_xtask(dir: &Path, args: &[&str], host: Option<&str>, target: Option<&Path>) -> Run {
    let mut cmd = Command::new(gate_e2e::BIN);
    cmd.args(args)
        .current_dir(dir)
        .env_remove(gates::HOST_ENV)
        .env_remove(gates::MEASURE_ENV);
    if let Some(h) = host {
        cmd.env(gates::HOST_ENV, h);
    }
    if let Some(t) = target {
        // Stream the long run's progress separately from its single JSON row.
        // Keep nested fixture files under this test's scratch directory.
        let tmp = t.join("inner-tmp");
        fs::create_dir_all(&tmp).expect("inner temp dir");
        cmd.env("CARGO_TARGET_DIR", t)
            .env("TMPDIR", tmp)
            .env("CARGO_PROFILE_DEV_DEBUG", "0")
            .env("CARGO_INCREMENTAL", "0")
            .env("CARGO_BUILD_JOBS", "2")
            .env("RUST_TEST_THREADS", "2")
            .stderr(std::process::Stdio::inherit());
    }
    let out = cmd.output().expect("run xtask");
    Run {
        code: out.status.code().unwrap_or(-1),
        stdout: String::from_utf8_lossy(&out.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&out.stderr).into_owned(),
    }
}

fn find_single_export(repo: &Path, gate: &str) -> Option<(String, PathBuf, Vec<u8>)> {
    let dir = repo.join(gates::EXPORT_DIR).join(gate);
    let jsons: Vec<PathBuf> = gate_e2e::files(&dir)
        .into_iter()
        .filter(|p| p.extension().is_some_and(|e| e == "json"))
        .collect();
    if jsons.is_empty() {
        return None;
    }
    // Highest run / latest export if more than one exists.
    let mut best: Option<(i128, String, PathBuf, Vec<u8>)> = None;
    for p in jsons {
        let bytes = fs::read(&p).ok()?;
        let val = p8::decode(&bytes).ok()?;
        let run_no = val.get("run").and_then(p8::Value::as_int).unwrap_or(0);
        let id = p.file_stem()?.to_string_lossy().into_owned();
        if best.as_ref().is_none_or(|b| run_no >= b.0) {
            best = Some((run_no, id, p, bytes));
        }
    }
    best.map(|(_, id, p, b)| (id, p, b))
}

/// Attach a raw note string to `commit` under `refs/notes/fforest-ci` in `dir`.
fn write_raw_note(dir: &Path, commit: &str, content: &str) {
    let mut child = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(["hash-object", "-w", "--stdin"])
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .spawn()
        .expect("git hash-object");
    use std::io::Write;
    child
        .stdin
        .as_mut()
        .expect("stdin")
        .write_all(content.as_bytes())
        .expect("write note bytes");
    let out = child.wait_with_output().expect("wait hash-object");
    assert!(out.status.success(), "git hash-object failed");
    let blob = String::from_utf8_lossy(&out.stdout).trim().to_owned();
    git_ok(
        dir,
        &[
            "notes",
            "--ref",
            ci::NOTES_REF,
            "add",
            "-f",
            "-C",
            &blob,
            commit,
        ],
    );
}

fn push_ref(from: &Path, bare: &Path, refspec: &str) -> Run {
    git_cmd(from, &["push", bare.to_str().expect("utf8"), refspec])
}

#[test]
#[ignore = "runs xtask ci, whose `cargo test --locked` step would run this test again; run by e2e/wp00_exit.sh"]
fn wp00_exit_e2e() {
    let run = gate_e2e::run_dir("ffwp00-exit-e2e");
    fs::create_dir_all(&run).expect("run dir");
    let mut log = Log::new(MARKER, BEAD);
    let repo = gate_e2e::repo();
    let tracker_path = artifacts::tracker_export(&repo);
    let tracker_bytes = fs::read(&tracker_path).expect("tracker export");

    // Verify historical records from the same fixture that runs CI. The
    // recorded commits are read as objects, never checked out.
    let work = run.join("work");
    let copied = gate_e2e::checkout_with_gates(&work, BEAD);
    assert!(copied > 100, "fixture checkout copied {copied} files");
    // xtask writes its own Git note outside git_cmd's environment. Workers
    // need no global Git identity, and the caller's config stays untouched.
    git_ok(&work, &["config", "user.name", "wp00-exit-e2e"]);
    git_ok(&work, &["config", "user.email", "fixture@example.invalid"]);
    fs::create_dir_all(work.join(".beads")).expect("mkdir .beads");
    fs::write(work.join(artifacts::ISSUES), &tracker_bytes).expect("write tracker");
    planted::replace_file(
        &work.join(gates::HOSTS_TOML),
        format!(
            "# e2e fixture hosts (BD-029)\n\
             [[host]]\nid = \"wp00-local\"\nkind = \"local\"\nos = \"{OS}\"\narch = \"{ARCH}\"\n"
        )
        .as_bytes(),
    )
    .expect("hosts.toml");
    planted::attach_history(&repo, &work).expect("historical gate commits");

    // 1. five_gate_exports_verify
    let mut gate_ids = Vec::new();
    let mut all_verify_ok = true;
    let mut combined_exports = Vec::new();
    let mut scope01_id = String::new();
    for (gate, want_bead, _scope) in WP00_GATES {
        match find_single_export(&work, gate) {
            Some((id, path, bytes)) => {
                let decoded = p8::decode(&bytes).ok();
                let got_bead = gate_e2e::header_field(decoded.as_ref(), "bead");
                let r = run_xtask(
                    &work,
                    &["gate", "verify", path.to_str().expect("utf8")],
                    None,
                    None,
                );
                let ok = r.code == 0 && got_bead == want_bead;
                if !ok {
                    all_verify_ok = false;
                }
                if gate == "GATE-SCOPE-01" {
                    scope01_id = id.clone();
                }
                gate_ids.push(format!("{gate}={id} (bead={got_bead}, exit={})", r.code));
                combined_exports.extend_from_slice(&bytes);
            }
            None => {
                all_verify_ok = false;
                gate_ids.push(format!("{gate}=MISSING"));
            }
        }
    }
    log.emit(
        "five_gate_exports_verify",
        &combined_exports,
        "all 5 WP-00 gate exports exist, match plan bead ids, and pass `xtask gate verify` (exit 0)",
        &observed(gate_ids.join("; ")),
        all_verify_ok && gate_ids.len() == 5,
    );

    // 2. gate_closure_m0_five_closed
    let cl = run_xtask(
        &work,
        &[
            "gate",
            "closure",
            "--milestone",
            "M0",
            "--repo",
            work.to_str().expect("utf8"),
        ],
        None,
        None,
    );
    let mut closure_ok = cl.code == 0;
    let parsed_lines: Vec<p8::Value> = cl
        .stdout
        .lines()
        .filter(|l| !l.trim().is_empty())
        .filter_map(|l| p8::decode(l.as_bytes()).ok())
        .collect();
    for (gate, _bead, scope) in WP00_GATES {
        let found = parsed_lines.iter().any(|v| {
            v.get("gate").and_then(p8::Value::as_str) == Some(gate)
                && v.get("milestone").and_then(p8::Value::as_str) == Some("M0")
                && v.get("scope").and_then(p8::Value::as_str) == Some(scope)
                && v.get("verdict").and_then(p8::Value::as_str) == Some("Pass")
                && v.get("state").and_then(p8::Value::as_str) == Some("closed")
        });
        if !found {
            closure_ok = false;
        }
    }
    log.emit(
        "gate_closure_m0_five_closed",
        cl.stdout.as_bytes(),
        "xtask gate closure --milestone M0 reports all 5 WP-00 M0 runs closed with verdict Pass",
        &cl,
        closure_ok,
    );

    git_ok(&work, &["add", "-A"]);
    git_ok(
        &work,
        &[
            "commit",
            "-q",
            "--allow-empty",
            "--no-gpg-sign",
            "-m",
            "c0: wp00 exit base tree with fixture host and tracker",
        ],
    );
    let c0 = git_ok(&work, &["rev-parse", "HEAD"]);
    git_ok(
        &work,
        &[
            "commit",
            "-q",
            "--allow-empty",
            "--no-gpg-sign",
            "-m",
            "c1: candidate commit for WP-00 exit CI receipt",
        ],
    );
    let c1 = git_ok(&work, &["rev-parse", "HEAD"]);

    let c1_tree = git_ok(&work, &["rev-parse", &format!("{c1}^{{tree}}")]);

    // 3. xtask_ci_clean_exit_0
    let ci_target = run.join("ci-target");
    let ci_run = run_xtask(&work, &["ci"], Some("wp00-local"), Some(&ci_target));
    let note_bytes = ci::read_note(&work, ci::NOTES_REF, &c1)
        .ok()
        .flatten()
        .unwrap_or_default();
    let parsed_receipts = if note_bytes.is_empty() {
        Vec::new()
    } else {
        ci::decode(&note_bytes).unwrap_or_default()
    };
    let ok_ci = ci_run.code == 0
        && parsed_receipts.len() == 1
        && ci::consistent(&parsed_receipts[0]).is_ok()
        && parsed_receipts[0].header.commit == c1
        && parsed_receipts[0].header.tree == c1_tree
        && parsed_receipts[0].header.host == "wp00-local"
        && parsed_receipts[0].close.exit == 0;
    log.emit(
        "xtask_ci_clean_exit_0",
        &note_bytes,
        "xtask ci exits 0 on clean checkout and writes a passing FMT-CIRECEIPT-1 note under refs/notes/fforest-ci",
        &ci_run,
        ok_ci,
    );

    // 4. ci_steps_include_check_artifacts_and_cargo_tests
    let step_names: Vec<String> = parsed_receipts
        .first()
        .map(|r| r.steps.iter().map(|s| s.step.clone()).collect())
        .unwrap_or_default();
    let has_artifacts = step_names.iter().any(|s| s == "check-artifacts");
    let has_main_test = step_names.iter().any(|s| s == "cargo-test-main");
    let has_ingest_test = step_names.iter().any(|s| s == "cargo-test-ingest");
    let no_schedule = !step_names.iter().any(|s| s.contains("schedule"));
    let expected = ci::steps(&work);
    let steps_ok = has_artifacts
        && has_main_test
        && has_ingest_test
        && no_schedule
        && parsed_receipts.first().is_some_and(|r| {
            r.steps.len() == expected.len()
                && r.steps.iter().zip(&expected).all(|(actual, want)| {
                    actual.step == want.name && actual.argv == want.argv && actual.exit == 0
                })
        });
    log.emit(
        "ci_steps_include_check_artifacts_and_cargo_tests",
        &note_bytes,
        "receipt passes every registered command in order, including check-artifacts and both cargo suites, without schedule",
        &observed(format!(
            "steps ({}): [{}]",
            step_names.len(),
            step_names.join(", ")
        )),
        steps_ok,
    );

    // 5. schedule_runs
    let sched_dir = run.join("sched");
    fs::create_dir_all(sched_dir.join("registries")).expect("mkdir sched registries");
    fs::create_dir_all(sched_dir.join(".beads")).expect("mkdir sched beads");
    fs::write(sched_dir.join("registries/schedule.toml"), SCHEDULE_FIXTURE).expect("schedule.toml");
    fs::write(sched_dir.join(artifacts::ISSUES), &tracker_bytes).expect("sched tracker");
    git_ok(&sched_dir, &["init", "-q", "-b", "main"]);
    git_ok(&sched_dir, &["add", "-A"]);
    git_ok(
        &sched_dir,
        &["commit", "-q", "--no-gpg-sign", "-m", "sched"],
    );
    let sched_ok_run = run_xtask(
        &sched_dir,
        &["schedule", "--root", sched_dir.to_str().expect("utf8")],
        None,
        None,
    );
    let sched_owner_run = run_xtask(
        &repo,
        &["schedule", "--root", repo.to_str().expect("utf8")],
        None,
        None,
    );
    let sched_pass = sched_ok_run.code == 0
        && sched_ok_run.stdout.contains("forecast")
        && sched_owner_run.code == 8
        && sched_owner_run.stderr.contains("FFOREST-REF-218");
    log.emit(
        "schedule_runs",
        SCHEDULE_FIXTURE.as_bytes(),
        "xtask schedule exits 0 with fixture constants (and committed owner-unset schedule.toml refuses 218)",
        &sched_ok_run,
        sched_pass,
    );

    // 6. Fixture bare repository whose hooks/pre-receive runs `xtask ci verify-receipt "$old" "$new"`.
    let bare = run.join("bare.git");
    fs::create_dir_all(&bare).expect("mkdir bare");
    git_ok(&bare, &["init", "--bare", "-q", "-b", "main"]);
    // Seed bare with c0 BEFORE installing the pre-receive hook so refs/heads/main starts at c0.
    let seed_push = push_ref(&work, &bare, &format!("{c0}:refs/heads/main"));
    assert_eq!(seed_push.code, 0, "seed push failed: {}", seed_push.stderr);
    let hook_path = bare.join("hooks/pre-receive");
    let hook_body = format!(
        "#!/bin/sh\n\
         set -e\n\
         while read old new ref; do\n\
           case \"$ref\" in\n\
             refs/heads/main)\n\
               \"{}\" ci verify-receipt \"$old\" \"$new\" || exit 8\n\
               ;;\n\
           esac\n\
         done\n",
        gate_e2e::BIN
    );
    fs::write(&hook_path, &hook_body).expect("write pre-receive hook");
    fs::set_permissions(&hook_path, fs::Permissions::from_mode(0o755)).expect("chmod hook");

    // Each probe is a distinct child of c0 with the same tree as c1. Keep
    // HEAD at c1 so we can also prove a dirty run leaves its note intact.
    let candidate = |label: &str| git_ok(&work, &["commit-tree", &c1_tree, "-p", &c0, "-m", label]);
    let good_note_str = std::str::from_utf8(&note_bytes).expect("UTF-8 CI receipt");
    let send_note = |commit: &str, note: &str| {
        write_raw_note(&work, commit, note);
        let push = push_ref(&work, &bare, ci::NOTES_REF);
        assert_eq!(push.code, 0, "notes push failed: {}", push.stderr);
        assert_eq!(
            ci::read_note(&bare, ci::NOTES_REF, commit)
                .expect("read received note")
                .as_deref(),
            Some(note.as_bytes()),
            "the hook must examine the note under test"
        );
    };
    let refused = |push: &Run, commit: &str, reason: &str| {
        push.code == 1
            && push.stderr.contains("FFOREST-REF-240")
            && push.stderr.contains(commit)
            && push.stderr.contains(reason)
            && git_ok(&bare, &["rev-parse", "refs/heads/main"]) == c0
    };

    // 6a. pre_receive_no_receipt_refused_240
    let c_none = candidate("no-receipt");
    let p_none = push_ref(&work, &bare, &format!("{c_none}:refs/heads/main"));
    let ok_none = refused(&p_none, &c_none, "has no FMT-CIRECEIPT-1 receipt under");
    log.emit(
        "pre_receive_no_receipt_refused_240",
        c_none.as_bytes(),
        "push of commit without receipt is refused by pre-receive hook with FFOREST-REF-240",
        &p_none,
        ok_none,
    );

    // 6b. pre_receive_dirty_receipt_refused_240
    // Also verify `xtask ci` itself refuses a dirty tree with 240 and writes no note, then push a forged dirty note.
    let c_dirty = candidate("dirty-receipt");
    // Dirty a tracked file. .gitignore cannot hide that, but it did hide the earlier untracked
    // `wp00_dirty_probe.tmp` marker (`*.tmp` is ignored), so `xtask ci` saw a clean tree and ran in full.
    let dirt_path = work.join("Cargo.toml");
    let original = fs::read(&dirt_path).expect("read Cargo.toml");
    let mut dirtied = original.clone();
    dirtied.extend_from_slice(b"\n# wp00 exit e2e: dirty-tree probe\n");
    fs::write(&dirt_path, &dirtied).expect("dirty Cargo.toml");
    assert!(
        !git_ok(&work, &["status", "--porcelain"]).is_empty(),
        "the dirty-tree probe must make the checkout dirty"
    );
    let ci_dirty = run_xtask(&work, &["ci"], Some("wp00-local"), None);
    fs::write(&dirt_path, &original).expect("restore Cargo.toml");
    let dirty_note = good_note_str
        .replace(&c1, &c_dirty)
        .replace("\"host\":", "\"dirty\":true,\"host\":");
    send_note(&c_dirty, &dirty_note);
    let p_dirty = push_ref(&work, &bare, &format!("{c_dirty}:refs/heads/main"));
    let ok_dirty = ci_dirty.code == 8
        && ci_dirty
            .stderr
            .contains("FFOREST-REF-240 GateRecordRejected: dirty tree")
        && ci::read_note(&work, ci::NOTES_REF, &c1)
            .expect("read original note")
            .as_deref()
            == Some(note_bytes.as_slice())
        && refused(&p_dirty, &c_dirty, "malformed receipt note");
    log.emit(
        "pre_receive_dirty_receipt_refused_240",
        dirty_note.as_bytes(),
        "dirty working tree refuses 240 and push with dirty-claimed receipt is refused 240",
        &p_dirty,
        ok_dirty,
    );

    // 6c. pre_receive_wrong_tree_refused_240
    let c_wrong = candidate("wrong-tree");
    let wrong_tree = "0".repeat(c1_tree.len());
    let wrong_note = good_note_str
        .replace(&c1, &c_wrong)
        .replace(&c1_tree, &wrong_tree);
    send_note(&c_wrong, &wrong_note);
    let p_wrong = push_ref(&work, &bare, &format!("{c_wrong}:refs/heads/main"));
    let ok_wrong = refused(
        &p_wrong,
        &c_wrong,
        &format!("receipt 1 binds tree {wrong_tree}"),
    );
    log.emit(
        "pre_receive_wrong_tree_refused_240",
        wrong_note.as_bytes(),
        "push whose receipt binds a different tree is refused by pre-receive hook with FFOREST-REF-240",
        &p_wrong,
        ok_wrong,
    );

    // 6d. pre_receive_unregistered_host_refused_240
    let c_unreg = candidate("unregistered-host");
    let unreg_note = good_note_str
        .replace(&c1, &c_unreg)
        .replace("\"wp00-local\"", "\"ghost-unregistered-host\"");
    send_note(&c_unreg, &unreg_note);
    let p_unreg = push_ref(&work, &bare, &format!("{c_unreg}:refs/heads/main"));
    let ok_unreg = refused(
        &p_unreg,
        &c_unreg,
        "host ghost-unregistered-host exit 0: not registered",
    );
    log.emit(
        "pre_receive_unregistered_host_refused_240",
        unreg_note.as_bytes(),
        "push whose receipt is from an unregistered host is refused by pre-receive hook with FFOREST-REF-240",
        &p_unreg,
        ok_unreg,
    );

    // 6e. pre_receive_passing_receipt_lands
    // The original note travelled with the probe notes.
    assert_eq!(
        ci::read_note(&bare, ci::NOTES_REF, &c1)
            .expect("read clean note")
            .as_deref(),
        Some(note_bytes.as_slice())
    );
    let p_pass = push_ref(&work, &bare, &format!("{c1}:refs/heads/main"));
    let bare_head = git_ok(&bare, &["rev-parse", "refs/heads/main"]);
    let ok_pass = p_pass.code == 0 && bare_head == c1;
    log.emit(
        "pre_receive_passing_receipt_lands",
        &note_bytes,
        "push of commit c1 with passing FMT-CIRECEIPT-1 receipt lands (exit 0, bare main == c1)",
        &p_pass,
        ok_pass,
    );

    // 7. close_reasons_pass_over_wp00
    let cr_real = run_xtask(
        &work,
        &[
            "check-close-reasons",
            "--root",
            work.to_str().expect("utf8"),
            "--issues",
            tracker_path.to_str().expect("utf8"),
        ],
        None,
        None,
    );
    log.emit(
        "close_reasons_pass_over_wp00",
        &tracker_bytes,
        "xtask check-close-reasons over real .beads/issues.jsonl exits 0",
        &cr_real,
        cr_real.code == 0,
    );

    // 8a. close_reason_uppercase_hex_fails_8
    let bad_upper = run.join("bad_upper.jsonl");
    let upper_row = "{\"id\":\"ff-bd-991-aaa\",\"external_ref\":\"BD-991\",\"status\":\"closed\",\
                     \"close_reason\":\"output=ABCDEF0123456789 command=[\\\"echo\\\",\\\"ok\\\"]\"}\n";
    fs::write(&bad_upper, upper_row).expect("write upper jsonl");
    let cr_upper = run_xtask(
        &work,
        &[
            "check-close-reasons",
            "--root",
            work.to_str().expect("utf8"),
            "--issues",
            bad_upper.to_str().expect("utf8"),
        ],
        None,
        None,
    );
    let ok_upper = cr_upper.code == 8
        && cr_upper.stderr.contains("has uppercase hex")
        && !cr_upper.stderr.contains("FFOREST-REF-240");
    log.emit(
        "close_reason_uppercase_hex_fails_8",
        upper_row.as_bytes(),
        "uppercase hex output= close reason exits 8 with no FFOREST-REF-240",
        &cr_upper,
        ok_upper,
    );

    // 8b. close_reason_wrong_bead_gate_refuses_240
    let bad_gate = run.join("bad_gate.jsonl");
    let wrong_bead_row = format!(
        "{{\"id\":\"ff-bd-024-mhi\",\"external_ref\":\"BD-024\",\"status\":\"closed\",\
         \"close_reason\":\"gate={scope01_id}\"}}\n"
    );
    fs::write(&bad_gate, &wrong_bead_row).expect("write wrong gate jsonl");
    let cr_wrong = run_xtask(
        &work,
        &[
            "check-close-reasons",
            "--root",
            work.to_str().expect("utf8"),
            "--issues",
            bad_gate.to_str().expect("utf8"),
        ],
        None,
        None,
    );
    let ok_wrong_gate = cr_wrong.code == 8
        && cr_wrong.stderr.contains("FFOREST-REF-240")
        && cr_wrong.stderr.contains("record is bead BD-023's evidence")
        && cr_wrong.stderr.contains("BD-024");
    log.emit(
        "close_reason_wrong_bead_gate_refuses_240",
        wrong_bead_row.as_bytes(),
        "gate= record belonging to BD-023 cited on BD-024 refuses FFOREST-REF-240 exit 8",
        &cr_wrong,
        ok_wrong_gate,
    );

    // 9. no_github_workflows
    let wf_dir = repo.join(".github/workflows");
    let wf_files: Vec<String> = if wf_dir.is_dir() {
        planted::files_under(&wf_dir)
    } else {
        Vec::new()
    };
    let ok_no_wf = wf_files.is_empty();
    let wf_digest_input = format!("workflows={}", wf_files.join(","));
    log.emit(
        "no_github_workflows",
        wf_digest_input.as_bytes(),
        "no .github/workflows file exists (ADR-SCOPE-05)",
        &observed(format!("count={} files={wf_files:?}", wf_files.len())),
        ok_no_wf,
    );

    log.finish();
    let _ = fs::remove_dir_all(&run);
}
