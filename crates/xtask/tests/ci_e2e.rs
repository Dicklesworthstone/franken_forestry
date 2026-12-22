//! BD-021 e2e: the real `xtask ci` on a fresh repository holding the working tree (a build runner has no `.git`, so
//! the "clone" is the tree's files committed into a new repository), with a fixture `registries/hosts.toml` holding a
//! `local` and a `build` row for the running os/arch and the tracker export as `.beads/issues.jsonl`.
//!
//! Commit c0 is that tree, c1 an empty commit on it. (1) `xtask ci` as the local host: exit 0, one receipt in c1's note
//! binding c1, its tree, `xtask ci`, the toolchain, Cargo.lock's SHA-256, the SHA-256 of the canonical xtask that
//! `xtask ci` built from the clone (target/ci/xtask) and the host, with every step of the B3D-WP-00-22 order and a
//! timing per closure. (1b) The canonical xtask built from a second copy of the tree at another path has the same
//! SHA-256; (1c, planted) a plain `cargo build -p xtask` of the two copies does not. (2) Again as the build host: exit
//! 0, a second receipt. (3) `xtask ci compare c1`: the two agree on every bound field (host and timings aside). (4) An
//! unregistered host: 240, no receipt. (5) A dirtied tree: 240, no receipt. (6) `verify-receipt c0 c1`: 0, the digest
//! re-derived by rebuilding c1's `git archive` export; (6b, planted) the receipts rewritten to bind another xtask
//! digest: 240 naming both digests, then the note is restored. (7) c2, an empty commit without a note: `verify-receipt
//! c1 c2` refuses 240 naming c2. (8) c3 on c2 plants one fixture per check family whose refusal a ci step raises
//! (tests/planted: `github-workflows`, `retired-crate-prefix`, `unreachable-pin`, `runtime-import-in-growth`,
//! `env-var-in-growth-families`, `two-asupersync-ids-in-closure`, `feature-in-growth`) all at once; `xtask ci` exits
//! nonzero with the first failing step's exit, and each owning step's line carries its owning code. (9) `verify-receipt
//! c2 c3`: 240, no passing receipt. (10) The repository holds no `.github/workflows`.
//!
//! Ignored by a plain `cargo test`: `xtask ci` runs `cargo test --locked` in the main workspace, which would run this
//! test again. `bash e2e/xtask_ci.sh` runs it with `--ignored` and collects the `XTASK-CI-E2E <json>` lines into
//! `${E2E_LOG_DIR:-target/e2e}/xtask_ci.ndjson`. Inner cargo builds use their own target directory, so the binary
//! under test never changes while the e2e runs. Scratch directories are left in place.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use xtask::{artifacts, ci, planted, sha256};

const BIN: &str = env!("CARGO_BIN_EXE_xtask");
const OS: &str = std::env::consts::OS;
const ARCH: &str = std::env::consts::ARCH;
const DATE: &str = "2026-11-30T00:00:00Z";

/// One fixture per check family whose owning refusal a ci step raises: (fixture, owning step, owning code).
const FAMILIES: [(&str, &str, u16); 7] = [
    ("github-workflows", "check-allowlist", 523),
    ("retired-crate-prefix", "check-names", 523),
    // A well-formed pin its remote's main does not reach: abbreviated-pin would leave franken-stack.lock unloadable
    // for check-caps and check-runtime-ids (exit 5) before they see their own fixtures.
    ("unreachable-pin", "check-pins", 529),
    ("runtime-import-in-growth", "check-layers", 524),
    ("env-var-in-growth-families", "check-caps", 516),
    ("two-asupersync-ids-in-closure", "check-runtime-ids", 515),
    // Last: its `#![feature]` line then follows `#![forbid(unsafe_code)]` directly.
    ("feature-in-growth", "check-features", 517),
];

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn temp(tag: &str) -> PathBuf {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    let d = std::env::temp_dir().join(format!("ffci-e2e-{tag}-{}-{nanos}", std::process::id()));
    fs::create_dir_all(&d).expect("scratch");
    d
}

fn json_str(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn timestamp() -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs()) as i64;
    xtask::drift::probe::utc_second(secs)
}

struct Log {
    failed: Vec<String>,
}

impl Log {
    fn step(
        &mut self,
        step: &str,
        input: &str,
        expected: &str,
        observed: &str,
        pass: bool,
        exit: Option<i32>,
    ) {
        let exit = exit.map_or_else(|| "null".to_owned(), |x| x.to_string());
        println!(
            "XTASK-CI-E2E {{\"ts\":{},\"bead\":\"BD-021\",\"step\":{},\"input_sha256\":{},\"expected\":{},\"observed\":{},\"verdict\":{},\"exit_code\":{exit}}}",
            json_str(&timestamp()),
            json_str(step),
            json_str(input),
            json_str(expected),
            json_str(observed),
            json_str(if pass { "pass" } else { "fail" }),
        );
        if !pass {
            self.failed.push(step.to_owned());
        }
    }
}

struct Out {
    exit: i32,
    stdout: String,
    stderr: String,
}

fn tail(s: &str, n: usize) -> String {
    let lines: Vec<&str> = s.lines().collect();
    lines[lines.len().saturating_sub(n)..].join("\n")
}

/// `xtask <args>` in `dir`, as `host` (FFOREST_HOST unset for None), inner cargo builds in `target`.
/// Streams `ci: [`, `ci-live: `, and `FFOREST-REF-` lines live to stderr (no threads) so long runs keep SSH alive.
fn xtask(dir: &Path, args: &[&str], host: Option<&str>, target: &Path) -> Out {
    use std::io::BufRead;
    use std::process::Stdio;
    fs::create_dir_all(target).expect("mkdir target");
    let inner_tmp = target.parent().unwrap_or(target).join("inner-tmp");
    let _ = fs::remove_dir_all(&inner_tmp);
    fs::create_dir_all(&inner_tmp).expect("mkdir inner-tmp");
    let out_tmp = target.join("ci-e2e-stdout.tmp");
    let out_file = fs::File::create(&out_tmp).expect("create stdout tmp");
    let mut c = Command::new(BIN);
    c.args(args)
        .current_dir(dir)
        .env("CARGO_TARGET_DIR", target)
        .env("TMPDIR", &inner_tmp)
        .env("CARGO_PROFILE_DEV_DEBUG", "0")
        .env("CARGO_INCREMENTAL", "0")
        // The outer test has two worker slots. Keep the nested suites in that budget.
        .env("CARGO_BUILD_JOBS", "2")
        .env("RUST_TEST_THREADS", "2")
        .env_remove("FFOREST_HOST")
        .stdin(Stdio::null())
        .stdout(Stdio::from(out_file))
        .stderr(Stdio::piped());
    if let Some(h) = host {
        c.env("FFOREST_HOST", h);
    }
    eprintln!("ci e2e: start xtask {args:?} as {host:?}");
    let mut child = c.spawn().expect("spawn xtask");
    let mut stderr = String::new();
    if let Some(pipe) = child.stderr.take() {
        let mut reader = std::io::BufReader::new(pipe);
        let mut line = String::new();
        while reader.read_line(&mut line).unwrap_or(0) > 0 {
            if line.starts_with("ci: [")
                || line.starts_with("ci-live: ")
                || line.starts_with("FFOREST-REF-")
            {
                eprint!("{line}");
            }
            stderr.push_str(&line);
            line.clear();
        }
    }
    let status = child.wait().expect("wait xtask");
    let stdout = fs::read_to_string(&out_tmp).unwrap_or_default();
    let _ = fs::remove_file(&out_tmp);
    let _ = fs::remove_dir_all(&inner_tmp);
    let _ = fs::remove_dir_all(dir.join("target/e2e"));
    eprintln!(
        "ci e2e: done xtask {args:?} as {host:?}: exit {:?}",
        status.code()
    );
    Out {
        exit: status.code().unwrap_or(-1),
        stdout,
        stderr,
    }
}

fn git(dir: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .env("GIT_AUTHOR_DATE", DATE)
        .env("GIT_COMMITTER_DATE", DATE)
        .output()
        .expect("git");
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).trim().to_owned()
}

fn commit(dir: &Path, message: &str) -> String {
    git(dir, &["add", "-A"]);
    git(
        dir,
        &[
            "commit",
            "-q",
            "--allow-empty",
            "--no-gpg-sign",
            "-m",
            message,
        ],
    );
    git(dir, &["rev-parse", "HEAD"])
}

/// The working tree's files: `git ls-files` where there is a repository, else every file outside `target`
/// directories, `.git`, `.beads` and other hidden top-level directories.
fn tree_files(root: &Path) -> Vec<String> {
    let listed = Command::new("git")
        .arg("-C")
        .arg(root)
        .args([
            "ls-files",
            "-z",
            "--cached",
            "--others",
            "--exclude-standard",
        ])
        .output()
        .ok()
        .filter(|o| o.status.success());
    let all: Vec<String> = match listed {
        Some(o) => String::from_utf8_lossy(&o.stdout)
            .split('\0')
            .filter(|p| !p.is_empty())
            .map(str::to_owned)
            .collect(),
        None => planted::files_under_pruned(root, |d| {
            let top = d.split('/').next().unwrap_or("");
            d.split('/').any(|c| c == "target")
                || (top.starts_with('.') && top != ".github")
                || d == "e2e/logs"
                || d.starts_with("e2e/logs/")
        }),
    };
    let mut out: Vec<String> = all
        .into_iter()
        .filter(|p| {
            let top = p.split('/').next().unwrap_or("");
            !p.split('/').any(|c| c == "target")
                && !(p.contains('/') && top.starts_with('.') && top != ".github")
                && !p.starts_with("e2e/logs/")
                && root.join(p).is_file()
        })
        .collect();
    out.sort();
    out
}

/// The scratch repository: the tree, the tracker export, fixture hosts; commits c0 (the tree) and c1 (empty).
fn clone(root: &Path, to: &Path) -> (usize, String, String) {
    let files = tree_files(root);
    for rel in &files {
        let dest = to.join(rel);
        fs::create_dir_all(dest.parent().expect("parent")).expect("mkdir");
        fs::copy(root.join(rel), &dest)
            .map_err(|e| format!("copy {rel}: {e}"))
            .expect("copy the tree");
    }
    let tracker = fs::read(artifacts::tracker_export(root)).expect("tracker export");
    fs::create_dir_all(to.join(".beads")).expect("mkdir .beads");
    fs::write(to.join(artifacts::ISSUES), tracker).expect("tracker");
    fs::write(
        to.join("registries/hosts.toml"),
        format!(
            "# e2e fixture hosts (BD-021): one local and one build row for the running machine\n\
             [[host]]\nid = \"e2e-local\"\nkind = \"local\"\nos = \"{OS}\"\narch = \"{ARCH}\"\n\n\
             [[host]]\nid = \"e2e-build\"\nkind = \"build\"\nos = \"{OS}\"\narch = \"{ARCH}\"\n"
        ),
    )
    .expect("hosts.toml");
    git(to, &["init", "-q", "-b", "main"]);
    git(to, &["config", "user.name", "ci-e2e"]);
    git(to, &["config", "user.email", "fixture@example.invalid"]);
    planted::attach_history(root, to).expect("attach history");
    let c0 = commit(to, "c0: the working tree, fixture hosts, tracker export");
    let c1 = commit(to, "c1");
    (files.len(), c0, c1)
}

fn note(dir: &Path, commit: &str) -> Vec<u8> {
    ci::read_note(dir, ci::NOTES_REF, commit)
        .expect("read note")
        .unwrap_or_default()
}

fn receipts(dir: &Path, commit: &str) -> Vec<ci::Receipt> {
    let n = note(dir, commit);
    if n.is_empty() {
        Vec::new()
    } else {
        ci::decode(&n).unwrap_or_default()
    }
}

#[test]
fn ci_preflight_rejects_bad_inputs_before_building() {
    let dir = temp("preflight");
    fs::create_dir(dir.join("registries")).unwrap();
    fs::write(
        dir.join("registries/hosts.toml"),
        format!("[[host]]\nid = \"here\"\nkind = \"local\"\nos = \"{OS}\"\narch = \"{ARCH}\"\n"),
    )
    .unwrap();
    git(&dir, &["init", "-q", "-b", "main"]);
    git(&dir, &["config", "user.name", "ci-preflight"]);
    git(&dir, &["config", "user.email", "fixture@example.invalid"]);
    let c = commit(&dir, "fixture");
    let check = |host: &str, reason: &str| {
        let out = Command::new(BIN)
            .arg("ci")
            .current_dir(&dir)
            .env("FFOREST_HOST", host)
            .env("CARGO", dir.join("missing-cargo"))
            .output()
            .expect("xtask ci");
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert_eq!(out.status.code(), Some(8), "{stderr}");
        assert!(stderr.starts_with("FFOREST-REF-240 "), "{stderr}");
        assert!(stderr.contains(reason), "{stderr}");
        assert!(note(&dir, &c).is_empty());
        assert!(!dir.join(ci::RUN_DIR).exists());
    };
    check("unknown", "has no registries/hosts.toml row");
    check("here", "cannot build the canonical xtask");
    fs::write(dir.join("stray"), "dirty").unwrap();
    check("here", "dirty tree");
}

/// Short command-level check with fixture notes. The full run below exercises
/// receipt production, including the separate canonical build.
#[test]
fn compare_requires_registered_local_and_build_receipts_for_the_named_commit() {
    let base = temp("compare");
    let dir = base.join("repo");
    fs::create_dir(&dir).unwrap();
    struct Scratch<'a>(&'a Path, &'a Path);
    impl Drop for Scratch<'_> {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(self.1);
            let _ = fs::remove_dir(self.0);
        }
    }
    let _scratch = Scratch(&base, &dir);
    fs::create_dir(dir.join("registries")).unwrap();
    let registry = dir.join("registries/hosts.toml");
    let hosts: String = [
        ("local-a", "local"),
        ("local-b", "local"),
        ("worker", "build"),
    ]
    .map(|(id, kind)| {
        format!("[[host]]\nid = \"{id}\"\nkind = \"{kind}\"\nos = \"{OS}\"\narch = \"{ARCH}\"\n")
    })
    .concat();
    fs::write(&registry, &hosts).unwrap();
    fs::write(dir.join("Cargo.lock"), "fixture lock").unwrap();
    fs::write(dir.join("Cargo.toml"), "[workspace]\n").unwrap();
    git(&dir, &["init", "-q", "-b", "main"]);
    git(&dir, &["config", "user.name", "ci-compare"]);
    git(&dir, &["config", "user.email", "fixture@example.invalid"]);
    let c = commit(&dir, "host roles");
    let other = commit(&dir, "same tree, different commit");
    let empty = sha256::hex(b"");
    let local = ci::Receipt {
        header: ci::Header {
            commit: c.clone(),
            tree: git(&dir, &["rev-parse", "HEAD^{tree}"]),
            argv: vec!["xtask".into(), "ci".into()],
            toolchain: "fixture".into(),
            cargo_lock_sha256: sha256::hex(b"fixture lock"),
            xtask_sha256: sha256::hex(b"fixture binary"),
            host: "local-a".into(),
        },
        steps: ci::steps(&dir)
            .into_iter()
            .map(|s| ci::StepLine {
                step: s.name,
                argv: s.argv,
                exit: 0,
                refusal: None,
                stdout_sha256: empty.clone(),
                stderr_sha256: empty.clone(),
            })
            .collect(),
        close: ci::Close {
            exit: 0,
            failing: vec![],
            closures: vec![ci::Timing {
                closure: "main".into(),
                start: DATE.into(),
                end: DATE.into(),
            }],
        },
    };
    let check = |target: &str, rows: &[&ci::Receipt], expected: i32| {
        let bytes: Vec<_> = rows.iter().flat_map(|r| ci::encode(r).unwrap()).collect();
        let path = dir.join(".git/note");
        fs::write(&path, bytes).unwrap();
        git(
            &dir,
            &[
                "notes",
                "--ref",
                ci::NOTES_REF,
                "add",
                "-f",
                "-F",
                path.to_str().unwrap(),
                target,
            ],
        );
        let out = Command::new(BIN)
            .current_dir(&dir)
            .args(["ci", "compare", target])
            .output()
            .unwrap();
        let err = String::from_utf8_lossy(&out.stderr);
        assert_eq!(out.status.code(), Some(expected), "{err}");
        if expected != 0 {
            assert!(err.contains("FFOREST-REF-240"), "{err}");
        }
    };
    let mut second = local.clone();
    for id in ["local-a", "local-b", "unknown"] {
        second.header.host = id.into();
        check(&c, &[&local, &second], 8);
    }
    second.header.host = "worker".into();
    second.steps[0].stdout_sha256 = sha256::hex(b"different timing");
    fs::write(&registry, "").unwrap();
    check(&c, &[&local, &second, &local], 0);
    check(&other, &[&local, &second], 8);
    check(&c, &[&second, &second], 8);
}

fn summary(r: &ci::Receipt) -> String {
    let failing: Vec<String> = r
        .steps
        .iter()
        .filter(|s| s.exit != 0)
        .map(|s| format!("{} exit {} ref {:?}", s.step, s.exit, s.refusal))
        .collect();
    format!(
        "host {}, {} steps, close exit {}, failing [{}], closures {:?}",
        r.header.host,
        r.steps.len(),
        r.close.exit,
        failing.join("; "),
        r.close
            .closures
            .iter()
            .map(|t| format!("{} {}..{}", t.closure, t.start, t.end))
            .collect::<Vec<_>>()
    )
}

#[test]
#[ignore = "runs xtask ci, whose `cargo test --locked` step would run this test again; run by e2e/xtask_ci.sh"]
fn xtask_ci_e2e() {
    let mut log = Log { failed: Vec::new() };
    let root = repo();
    let base = temp("run");
    let (dir, target) = (base.join("clone"), base.join("target"));
    let (files, c0, c1) = clone(&root, &dir);
    let tree = git(&dir, &["rev-parse", "HEAD^{tree}"]);
    let lock = sha256::hex(&fs::read(dir.join("Cargo.lock")).expect("Cargo.lock"));
    let want: Vec<String> = ci::steps(&dir).into_iter().map(|s| s.name).collect();
    eprintln!(
        "ci e2e: {files} files in {}; c0 {c0}, c1 {c1}; {} steps",
        dir.display(),
        want.len()
    );

    // (1) Local host.
    let a = xtask(&dir, &["ci"], Some("e2e-local"), &target);
    let ra = receipts(&dir, &c1);
    // `xtask ci` built the clone's canonical xtask first; the receipt binds that binary, not the one under test.
    let canonical = fs::read(
        dir.join(ci::XTASK_BUILD_DIR)
            .join("debug")
            .join(format!("xtask{}", std::env::consts::EXE_SUFFIX)),
    )
    .unwrap_or_default();
    let ok_a = a.exit == 0
        && ra.len() == 1
        && ra.first().is_some_and(|r| {
            let h = &r.header;
            let names: Vec<&str> = r.steps.iter().map(|s| s.step.as_str()).collect();
            h.commit == c1
                && h.tree == tree
                && h.argv == ["xtask", "ci"]
                && h.toolchain.starts_with("rustc ")
                && h.cargo_lock_sha256 == lock
                && !canonical.is_empty()
                && h.xtask_sha256 == sha256::hex(&canonical)
                && h.host == "e2e-local"
                && names == want
                && names[..3] == ["check-allowlist", "check-layers", "check-contracts"]
                && names.last() == Some(&"planted")
                && names.contains(&"check-artifacts")
                && !names.iter().any(|n| n.contains("schedule"))
                && r.close.exit == 0
                && r.close
                    .closures
                    .iter()
                    .map(|t| t.closure.as_str())
                    .collect::<Vec<_>>()
                    == ["main", "ingest"]
                && r.close
                    .closures
                    .iter()
                    .all(|t| ci::is_utc_second(&t.start) && ci::is_utc_second(&t.end))
        });
    let input_a = ra.first().map_or_else(String::new, |r| {
        sha256::hex(&ci::encode(r).unwrap_or_default())
    });
    log.step(
        "ci_local_host_exit_0_note_written",
        &input_a,
        "exit 0; one receipt in c1's refs/notes/fforest-ci note binding c1, its tree, [xtask, ci], rustc toolchain, \
         Cargo.lock and canonical-xtask SHA-256 (target/ci/xtask), host e2e-local; steps in B3D-WP-00-22 order \
         (gate checks first, check-artifacts included, no schedule, planted last); closures main and ingest, RFC 3339 UTC Z",
        &format!(
            "exit {}; {} receipt(s); {}; {}",
            a.exit,
            ra.len(),
            ra.first().map_or_else(String::new, summary),
            tail(&a.stdout, 1)
        ),
        ok_a,
        Some(a.exit),
    );

    // (1b) The canonical build does not depend on where the tree is: a second copy of the same tree, at a path of
    // another length, builds the byte-identical xtask the receipt binds.
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_owned());
    let dir2 = base.join("second-copy-of-the-tree-at-a-longer-path");
    clone(&root, &dir2);
    let second = ci::build_xtask(&cargo, &dir2).and_then(|p| {
        fs::read(&p)
            .map(|b| sha256::hex(&b))
            .map_err(|e| e.to_string())
    });
    let bound = ra
        .first()
        .map_or_else(String::new, |r| r.header.xtask_sha256.clone());
    log.step(
        "canonical_xtask_is_path_independent",
        &bound,
        "the canonical xtask built from a second copy of the tree at another path has the SHA-256 the c1 receipt binds",
        &format!("receipt {bound}; second copy {second:?}"),
        !bound.is_empty() && second.as_deref() == Ok(bound.as_str()),
        None,
    );

    // (1c) Planted: a plain dev build (debug info on) of the two copies differs, so (1b) detects a path in the bytes.
    let plain = |d: &Path| -> Option<String> {
        let t = d.join("target").join("plain-dev");
        let ok = Command::new(&cargo)
            .args(["build", "-q", "-j", "2", "-p", "xtask", "--locked"])
            .current_dir(d)
            .env("CARGO_TARGET_DIR", &t)
            .env_remove("CARGO_PROFILE_DEV_DEBUG")
            .status()
            .ok()?
            .success();
        let bin = t
            .join("debug")
            .join(format!("xtask{}", std::env::consts::EXE_SUFFIX));
        ok.then(|| fs::read(bin).ok().map(|b| sha256::hex(&b)))
            .flatten()
    };
    let (p1, p2) = (plain(&dir), plain(&dir2));
    let _ = fs::remove_dir_all(&dir2);
    let _ = fs::remove_dir_all(dir.join("target").join("plain-dev"));
    log.step(
        "plain_dev_build_embeds_its_path",
        &bound,
        "planted: a plain `cargo build -p xtask` (debug info on) of the two copies gives two different SHA-256s",
        &format!("first copy {p1:?}; second copy {p2:?}"),
        p1.is_some() && p2.is_some() && p1 != p2,
        None,
    );

    // (2) Build host, same commit.
    let b = xtask(&dir, &["ci"], Some("e2e-build"), &target);
    let rb = receipts(&dir, &c1);
    let input_b = rb.get(1).map_or_else(String::new, |r| {
        sha256::hex(&ci::encode(r).unwrap_or_default())
    });
    log.step(
        "ci_build_host_exit_0_second_receipt",
        &input_b,
        "exit 0; c1's note holds two receipts, the second from e2e-build",
        &format!(
            "exit {}; {} receipt(s); {}",
            b.exit,
            rb.len(),
            rb.get(1).map_or_else(String::new, summary)
        ),
        b.exit == 0 && rb.len() == 2 && rb[1].header.host == "e2e-build" && rb[1].close.exit == 0,
        Some(b.exit),
    );

    // (3) The two agree on every bound field except host and timings.
    let cmp = xtask(&dir, &["ci", "compare", &c1], None, &target);
    let (diffs, outputs) = match (rb.first(), rb.get(1)) {
        (Some(x), Some(y)) => (ci::compare(x, y), ci::output_differences(x, y)),
        _ => (vec!["fewer than two receipts".to_owned()], Vec::new()),
    };
    log.step(
        "receipts_agree_except_host_and_timings",
        &sha256::hex(&note(&dir, &c1)),
        "`xtask ci compare c1` exits 0; zero bound-field differences (header less host, step names/argv/exits/\
         refusals, closing line, closure ids); output-digest differences reported, not required (cargo test output \
         carries timings, planted's its scratch path)",
        &format!(
            "compare exit {}; {}; differences {diffs:?}; output digests differ in {outputs:?}",
            cmp.exit,
            tail(&cmp.stdout, 1)
        ),
        cmp.exit == 0 && diffs.is_empty(),
        Some(cmp.exit),
    );

    // (4) An unregistered host.
    let before = note(&dir, &c1);
    let u = xtask(&dir, &["ci"], Some("e2e-nowhere"), &target);
    log.step(
        "unregistered_host_refuses_240",
        &sha256::hex(&before),
        "exit 8; FFOREST-REF-240 naming the missing hosts.toml row; no receipt added",
        &format!("exit {}; {}", u.exit, tail(&u.stderr, 1)),
        u.exit == 8
            && u.stderr.contains("FFOREST-REF-240 GateRecordRejected")
            && u.stderr
                .contains("e2e-nowhere has no registries/hosts.toml row")
            && note(&dir, &c1) == before,
        Some(u.exit),
    );

    // (5) A dirty tree (README edited, then restored byte for byte).
    let readme = fs::read(dir.join("README.md")).expect("README.md");
    fs::write(
        dir.join("README.md"),
        [readme.as_slice(), b"\ndirty\n"].concat(),
    )
    .expect("dirty README");
    let d = xtask(&dir, &["ci"], Some("e2e-local"), &target);
    fs::write(dir.join("README.md"), &readme).expect("restore README");
    let clean_again = git(&dir, &["status", "--porcelain"]).is_empty();
    log.step(
        "dirty_tree_refuses_240",
        &sha256::hex(&before),
        "exit 8; FFOREST-REF-240 dirty tree (` M README.md`); no receipt added",
        &format!(
            "exit {}; {}; clean after restore {clean_again}",
            d.exit,
            tail(&d.stderr, 1)
        ),
        d.exit == 8
            && d.stderr
                .contains("FFOREST-REF-240 GateRecordRejected: dirty tree")
            && note(&dir, &c1) == before
            && clean_again,
        Some(d.exit),
    );

    // (6) verify-receipt over c0..c1.
    let v = xtask(&dir, &["ci", "verify-receipt", &c0, &c1], None, &target);
    log.step(
        "verify_receipt_passing_chain_0",
        &sha256::hex(&before),
        "`xtask ci verify-receipt c0 c1` exits 0: c1 has passing receipts from registered hosts, and the canonical \
         xtask rebuilt from c1's `git archive` export (under .git/fforest-ci/verify/) re-derives their xtask SHA-256",
        &format!(
            "exit {}; {}{}",
            v.exit,
            tail(&v.stdout, 1),
            tail(&v.stderr, 1)
        ),
        v.exit == 0
            && v.stdout.contains("ok: 1 commits")
            && v.stdout.contains("whose xtask SHA-256 re-derives here"),
        Some(v.exit),
    );

    // (6b) Planted: c1's receipts rewritten to bind another xtask digest; verify-receipt refuses, then the note is
    // restored byte for byte.
    let original = note(&dir, &c1);
    let forged = ci::decode(&original).map(|rs| {
        rs.into_iter()
            .map(|mut r| {
                r.header.xtask_sha256 = "e".repeat(64);
                ci::encode(&r).unwrap_or_default()
            })
            .collect::<Vec<_>>()
            .concat()
    });
    let set = |bytes: &[u8]| {
        let f = base.join(format!("note-{}.ndjson", sha256::hex(bytes)));
        fs::write(&f, bytes).expect("note file");
        let blob = git(
            &dir,
            &["hash-object", "-w", "--", f.to_str().expect("utf-8")],
        );
        git(
            &dir,
            &[
                "notes",
                "--ref",
                ci::NOTES_REF,
                "add",
                "-f",
                "-C",
                &blob,
                &c1,
            ],
        );
    };
    let (exit, err) = match &forged {
        Ok(bytes) => {
            set(bytes);
            let f = xtask(&dir, &["ci", "verify-receipt", &c0, &c1], None, &target);
            set(&original);
            (f.exit, f.stderr)
        }
        Err(e) => (-1, format!("decode: {e}")),
    };
    log.step(
        "forged_xtask_digest_refuses_240",
        &forged
            .as_ref()
            .map_or_else(|_| String::new(), |b| sha256::hex(b)),
        "planted: c1's receipts bind xtask eee…e; `verify-receipt c0 c1` exits 8 with FFOREST-REF-240 \"binds xtask \
         eee…e, the canonical build of c1 here is <the real digest>\"; the note is restored",
        &format!(
            "exit {exit}; {}; restored {}",
            tail(&err, 1),
            note(&dir, &c1) == original
        ),
        exit == 8
            && err.contains(&format!(
                "binds xtask {}, the canonical build of {c1} here is {bound}",
                "e".repeat(64)
            ))
            && note(&dir, &c1) == original,
        Some(exit),
    );

    // (7) c2 has no note.
    let c2 = commit(&dir, "c2");
    let v = xtask(&dir, &["ci", "verify-receipt", &c1, &c2], None, &target);
    log.step(
        "verify_receipt_missing_note_240",
        &sha256::hex(b""),
        "`xtask ci verify-receipt c1 c2` exits 8 with FFOREST-REF-240 naming c2 (no receipt)",
        &format!("exit {}; {}", v.exit, tail(&v.stderr, 1)),
        v.exit == 8
            && v.stderr.contains(&format!(
                "FFOREST-REF-240 GateRecordRejected: commit {c2} has no FMT-CIRECEIPT-1 receipt"
            )),
        Some(v.exit),
    );

    // (8) One planted fixture per check family, all in c3.
    let fixtures: Vec<planted::Fixture> = planted::load_fixtures(&root)
        .expect("tests/planted")
        .into_iter()
        .filter_map(Result::ok)
        .collect();
    let mut applied = Vec::new();
    for (id, check, code) in FAMILIES {
        let fx = fixtures.iter().find(|f| f.id == id).expect(id);
        assert_eq!(
            (fx.expect.check.as_str(), fx.expect.code),
            (check, Some(code)),
            "{id}"
        );
        let subst = planted::build_origin(fx, &base.join(format!("{id}.origin")));
        applied.push(
            subst
                .and_then(|subst| planted::apply(fx, &dir, &subst))
                .map_err(|e| format!("{id}: {e}")),
        );
    }
    // The cargo that built this test (a compile-time constant), as planted's relock uses.
    let relock = Command::new(env!("CARGO"))
        .args([
            "metadata",
            "--offline",
            "--format-version",
            "1",
            "--manifest-path",
        ])
        .arg(dir.join("Cargo.toml"))
        .current_dir(&dir)
        .env("CARGO_TARGET_DIR", &target)
        .output()
        .expect("cargo metadata");
    let c3 = commit(&dir, "c3: one planted fixture per check family");
    let p = xtask(&dir, &["ci"], Some("e2e-local"), &target);
    let rp = receipts(&dir, &c3);
    let r = rp.first();
    let input_p = r.map_or_else(String::new, |r| {
        sha256::hex(&ci::encode(r).unwrap_or_default())
    });
    let setup = format!(
        "applied {:?}; relock exit {:?}",
        applied.iter().filter(|a| a.is_err()).collect::<Vec<_>>(),
        relock.status.code()
    );
    // A step's codes are read from its kept stdout and stderr (target/ci/<c3>/run-1-e2e-local/NN-<step>.*), checked
    // against the digests its receipt line binds: the receipt keeps only a step's first code, and a combined tree can
    // make one check refuse for two fixtures (check-pins sees the vendored second asupersync before the pin).
    let run_dir = dir.join(ci::RUN_DIR).join(&c3).join("run-1-e2e-local");
    let kept = |check: &str| -> Option<(Vec<u16>, bool)> {
        let suffix = format!("-{check}.stdout");
        let stem = fs::read_dir(&run_dir)
            .ok()?
            .filter_map(Result::ok)
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .find(|n| n.ends_with(&suffix))?
            .strip_suffix(".stdout")?
            .to_owned();
        let out = fs::read(run_dir.join(format!("{stem}.stdout"))).ok()?;
        let err = fs::read(run_dir.join(format!("{stem}.stderr"))).ok()?;
        let line = r?.steps.iter().find(|s| s.step == check)?;
        let bound =
            sha256::hex(&out) == line.stdout_sha256 && sha256::hex(&err) == line.stderr_sha256;
        let text = format!(
            "{}{}",
            String::from_utf8_lossy(&err),
            String::from_utf8_lossy(&out)
        );
        Some((planted::codes(&text), bound))
    };
    for (id, check, code) in FAMILIES {
        let line = r.and_then(|r| r.steps.iter().find(|s| s.step == check));
        let codes = kept(check);
        let name = if id == "github-workflows" {
            "github_workflows_planted_fails_523".to_owned()
        } else {
            format!("planted_{id}")
        };
        log.step(
            &name,
            &input_p,
            &format!(
                "`xtask ci` nonzero; step {check} fails and its kept output (digests as its receipt line binds) \
                 carries FFOREST-REF-{code} ({id})"
            ),
            &format!(
                "run exit {}; {check}: {}; kept output codes {:?}; {setup}",
                p.exit,
                line.map_or_else(
                    || "no step line".to_owned(),
                    |s| format!("exit {} first refusal {:?}", s.exit, s.refusal)
                ),
                codes
            ),
            applied.iter().all(Result::is_ok)
                && relock.status.success()
                && p.exit != 0
                && line.is_some_and(|s| s.exit != 0)
                && codes.as_ref().is_some_and(|(c, bound)| *bound && c.contains(&code)),
            Some(p.exit),
        );
    }
    let first_failing = r.and_then(|r| r.steps.iter().find(|s| s.exit != 0));
    log.step(
        "planted_run_exits_first_failing_steps_exit",
        &input_p,
        "the planted run's exit is its first failing step's (check-allowlist, the first §31.10 gate check: 8); the \
         closing line names the failing steps in order",
        &format!(
            "run exit {}; first failing {:?}; {}",
            p.exit,
            first_failing.map(|s| (&s.step, s.exit)),
            r.map_or_else(String::new, summary)
        ),
        first_failing.is_some_and(|s| s.step == "check-allowlist" && s.exit == p.exit)
            && r.is_some_and(|r| r.close.exit == p.exit && ci::consistent(r).is_ok()),
        Some(p.exit),
    );

    // (9) c3's receipt fails.
    let v = xtask(&dir, &["ci", "verify-receipt", &c2, &c3], None, &target);
    log.step(
        "verify_receipt_failing_receipt_240",
        &input_p,
        "`xtask ci verify-receipt c2 c3` exits 8 with FFOREST-REF-240: c3 has no passing receipt",
        &format!("exit {}; {}", v.exit, tail(&v.stderr, 1)),
        v.exit == 8
            && v.stderr
                .contains(&format!("commit {c3} has no passing receipt")),
        Some(v.exit),
    );

    // (10) No CI workflow in the repository.
    let wf = root.join(".github/workflows");
    log.step(
        "repository_has_no_github_workflows",
        &sha256::hex(b""),
        "the repository contains no .github/workflows",
        &format!("{} exists: {}", wf.display(), wf.exists()),
        !wf.exists(),
        None,
    );

    assert!(log.failed.is_empty(), "failed steps: {:?}", log.failed);
    let _ = fs::remove_dir_all(&base);
}
