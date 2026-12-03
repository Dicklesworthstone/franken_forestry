//! BD-004 e2e: the real `xtask check-allowlist` over a copy of the clean tree, then over the same copy with each
//! planted fixture from `crates/xtask/tests/fixtures/allowlist/e2e/<step>/` applied. Each step prints one
//! `ALLOW-E2E <json>` line (`bash e2e/check_allowlist.sh` collects them into
//! `${E2E_LOG_DIR:-target/e2e}/check_allowlist.ndjson`); the test fails when any step fails.
//!
//! A fixture `<path>.plant` is copied to `<path>`. A fixture `<path>.edit` lists exact replacements applied to
//! `<path>` in order: `@@ after` (optional; one whole line that occurs once, the search starts there), `@@ old`,
//! `@@ new`, `@@ end`. Without an anchor the old text must occur exactly once. No fixture file is named `Cargo.toml`,
//! so the committed tree's own crate-directory scan never sees one.
//!
//! The steps run wherever cargo runs the test (under rch, a remote worker); the binary, cargo and git are that host's.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use xtask::sha256;

const BIN: &str = env!("CARGO_BIN_EXE_xtask");
/// The WIP steps' head commit time: 2001-09-09, far from any wall clock the test runs under.
const T: i64 = 1_000_000_000;
const DAY: i64 = 86_400;
/// The crate directories the WIP steps touch one day before the head commit.
const NINE: [&str; 9] = [
    "crates/fforest-claim",
    "crates/fforest-cli",
    "crates/fforest-core",
    "crates/fforest-growth",
    "crates/fforest-gym",
    "crates/fforest-landbase",
    "crates/fforest-ledger",
    "crates/fforest-market",
    "ingest/crates/fforest-geo",
];

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/allowlist/e2e")
}

/// UTC `YYYY-MM-DDTHH:MM:SSZ` from the system clock (civil-from-days, std only).
fn timestamp() -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs() as i64;
    let (days, rem) = (secs.div_euclid(86_400), secs.rem_euclid(86_400));
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!(
        "{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z",
        rem / 3600,
        rem % 3600 / 60,
        rem % 60
    )
}

fn temp_dir(tag: &str) -> PathBuf {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir =
        std::env::temp_dir().join(format!("ffallow-e2e-{tag}-{}-{nanos}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    dir
}

/// Copy `src` into `dst`, skipping hidden entries and `target` directories.
fn copy_tree(src: &Path, dst: &Path) {
    fs::create_dir_all(dst).unwrap();
    for e in fs::read_dir(src).unwrap().map(Result::unwrap) {
        let name = e.file_name().to_string_lossy().into_owned();
        if name.starts_with('.') || name == "target" {
            continue;
        }
        if e.file_type().unwrap().is_dir() {
            copy_tree(&e.path(), &dst.join(&name));
        } else {
            fs::copy(e.path(), dst.join(&name)).unwrap();
        }
    }
}

/// The clean tree as the check sees it: root manifests, both workspaces' crate directories, the allowlist.
fn clean_copy(tag: &str) -> PathBuf {
    let src = repo();
    let dst = temp_dir(tag);
    for f in [
        "Cargo.toml",
        "Cargo.lock",
        "rust-toolchain.toml",
        "registries/allowlist.toml",
        "registries/verbs.toml",
    ] {
        let to = dst.join(f);
        fs::create_dir_all(to.parent().unwrap()).unwrap();
        fs::copy(src.join(f), to).unwrap();
    }
    for e in fs::read_dir(&src).unwrap().map(Result::unwrap) {
        let name = e.file_name().to_string_lossy().into_owned();
        if e.file_type().unwrap().is_dir() && (name == "crates" || name == "ingest") {
            copy_tree(&e.path(), &dst.join(&name));
        }
    }
    if tag != "clean_tree" {
        // Isolate synthetic crate, approval and WIP cases from today's CLI.
        // Placement-specific plants replace both members of this empty pair.
        fs::write(dst.join("registries/verbs.toml"), "").unwrap();
        fs::write(dst.join("crates/fforest-cli/src/verbs/placement.toml"), "").unwrap();
    }
    dst
}

fn walk(dir: &Path, rel: &str, out: &mut Vec<String>) {
    for e in fs::read_dir(dir).unwrap().map(Result::unwrap) {
        let name = e.file_name().to_string_lossy().into_owned();
        let child = if rel.is_empty() {
            name
        } else {
            format!("{rel}/{name}")
        };
        if e.file_type().unwrap().is_dir() {
            walk(&e.path(), &child, out);
        } else {
            out.push(child);
        }
    }
}

fn apply_edits(path: &Path, spec: &str) {
    let mut blocks: Vec<(Option<String>, String, String)> = Vec::new();
    let (mut anchor, mut old, mut new) = (None, None, None);
    let mut mode = "";
    let mut buf: Vec<&str> = Vec::new();
    for line in spec.lines() {
        if let Some(tag) = line.strip_prefix("@@ ") {
            let body = buf.join("\n");
            buf.clear();
            match mode {
                "after" => anchor = Some(body),
                "old" => old = Some(body),
                "new" => new = Some(body),
                _ => {}
            }
            if tag == "end" {
                blocks.push((
                    anchor.take(),
                    old.take().expect("@@ old"),
                    new.take().expect("@@ new"),
                ));
                mode = "";
            } else {
                mode = tag;
            }
        } else {
            buf.push(line);
        }
    }
    let mut text = fs::read_to_string(path).unwrap();
    for (anchor, old, new) in blocks {
        let start = match &anchor {
            Some(a) => {
                let needle = format!("\n{a}\n");
                assert_eq!(
                    text.matches(&needle).count(),
                    1,
                    "anchor {a:?} once in {}",
                    path.display()
                );
                text.find(&needle).unwrap() + 1
            }
            None => {
                assert_eq!(
                    text.matches(&old).count(),
                    1,
                    "{old:?} once in {}",
                    path.display()
                );
                0
            }
        };
        let at = start
            + text[start..]
                .find(&old)
                .unwrap_or_else(|| panic!("{old:?} in {}", path.display()));
        text.replace_range(at..at + old.len(), &new);
    }
    fs::write(path, text).unwrap();
}

/// Apply the step's plants to `tree`; returns the fixture bytes (each file's path, NUL, bytes, in path order).
fn plant(step: &str, tree: &Path) -> Vec<u8> {
    let dir = fixtures().join(step);
    let mut files = Vec::new();
    walk(&dir, "", &mut files);
    files.sort();
    let mut bytes = Vec::new();
    for rel in files {
        let content = fs::read(dir.join(&rel)).unwrap();
        bytes.extend(rel.as_bytes());
        bytes.push(0);
        bytes.extend(&content);
        if let Some(target) = rel.strip_suffix(".plant") {
            let to = tree.join(target);
            fs::create_dir_all(to.parent().unwrap()).unwrap();
            fs::write(to, &content).unwrap();
        } else if let Some(target) = rel.strip_suffix(".edit") {
            apply_edits(&tree.join(target), &String::from_utf8(content).unwrap());
        } else {
            panic!("fixture {step}/{rel} is neither .plant nor .edit");
        }
    }
    bytes
}

fn git(tree: &Path, args: &[&str], when: i64) {
    let date = format!("@{when} +0000");
    let out = Command::new("git")
        .arg("-C")
        .arg(tree)
        .args([
            "-c",
            "user.name=fixture",
            "-c",
            "user.email=fixture@example.invalid",
            "-c",
            "commit.gpgsign=false",
            "-c",
            "init.defaultBranch=main",
        ])
        .args(args)
        .env("GIT_COMMITTER_DATE", &date)
        .env("GIT_AUTHOR_DATE", &date)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

/// History for the WIP steps: everything 30 days before the head, the nine crates touched 1 day before, the head.
fn wip_history(tree: &Path) {
    git(tree, &["init", "-q"], T - 30 * DAY);
    git(tree, &["add", "-A"], T - 30 * DAY);
    git(tree, &["commit", "-q", "-m", "base"], T - 30 * DAY);
    for dir in NINE {
        let lib = tree.join(dir).join("src/lib.rs");
        let mut text = fs::read_to_string(&lib).unwrap();
        text.push_str("// touched one day before the head commit\n");
        fs::write(lib, text).unwrap();
    }
    git(tree, &["add", "-A"], T - DAY);
    git(tree, &["commit", "-q", "-m", "nine crates"], T - DAY);
    fs::write(tree.join("README"), "head\n").unwrap();
    git(tree, &["add", "-A"], T);
    git(tree, &["commit", "-q", "-m", "head"], T);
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

#[derive(Clone, Copy)]
enum Expect {
    /// Exit 8, and a `FFOREST-REF-523 NotOnAllowlist:` stderr line containing the text.
    Refused(&'static str),
    /// Exit 0, the text on stdout or stderr, and no `WIP alarm` warning.
    Clean(&'static str),
    /// Exit 0 and a stderr warning line containing the text.
    Warns(&'static str),
}

const STEPS: [(&str, Expect); 17] = [
    (
        "clean_tree",
        Expect::Clean(
            "check-allowlist: ok: active M0, 11 main crates (cap 12), 2 ingest crates, 0 experimental",
        ),
    ),
    (
        "carbon_crate",
        Expect::Refused("crate directory `crates/fforest-carbon` package `fforest-carbon`"),
    ),
    (
        "authd_bin",
        Expect::Refused("bin target `fforest-authd` of `fforest-core`"),
    ),
    (
        "m3_verb_in_dispatch",
        Expect::Refused("verb `carbon render` (M3, ceiling M0)"),
    ),
    (
        "m3_placement_dispatch_only",
        Expect::Refused("verb `carbon render` (M3, ceiling M0) built [\"dispatch\"]"),
    ),
    (
        "stale_placement_row",
        Expect::Refused("placement row `carbon render` says M0 but verbs.toml says M1 (stale)"),
    ),
    (
        "unsigned_slot12",
        Expect::Refused("main slot 12 on the M1 row is used without an owner-ratified"),
    ),
    (
        "slot13",
        Expect::Refused("13 main crates on the M1 row exceed max_main_crates = 12"),
    ),
    (
        "workflow_file",
        Expect::Refused("`.github/workflows/ci.yml`: a .github/workflows file"),
    ),
    (
        "wrong_kind",
        Expect::Refused("`xtask` is Product: Tooling is exactly the package `xtask`"),
    ),
    (
        "active_without_row",
        Expect::Refused("active = \"M1\" has no [[allow]] row"),
    ),
    (
        "approval_file_missing",
        Expect::Refused("approval `docs/adr/ADR-CLOSE-M1.md`: the approval file is missing"),
    ),
    (
        "implemented_off_row",
        Expect::Refused("`implemented` names `fforest-carbon`"),
    ),
    (
        "m3_verb_names_only",
        Expect::Clean("check-allowlist: ok: active M0"),
    ),
    (
        "approval_matches",
        Expect::Clean("check-allowlist: ok: active M1, 11 main crates (cap 12)"),
    ),
    (
        "wip_ninth_active",
        Expect::Warns("WIP alarm: 9 active crates > 8 in the 14 days before the checked commit"),
    ),
    (
        "wip_implemented_not_counted",
        Expect::Clean("check-allowlist: ok: active M2"),
    ),
];

#[test]
fn check_allowlist_e2e() {
    let mut failed = Vec::new();
    for (step, expect) in STEPS {
        let tree = clean_copy(step);
        let fixture = if step == "clean_tree" {
            Vec::new()
        } else {
            plant(step, &tree)
        };
        if step.starts_with("wip_") {
            wip_history(&tree);
        }
        let allow = fs::read(tree.join("registries/allowlist.toml")).unwrap();
        let input_sha256 = sha256::hex(&[allow, fixture].concat());
        let out = Command::new(BIN)
            .arg("check-allowlist")
            .current_dir(&tree)
            .output()
            .unwrap();
        let code = out.status.code().unwrap_or(-1);
        let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
        let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
        let line_with =
            |hay: &str, needle: &str| hay.lines().find(|l| l.contains(needle)).map(str::to_owned);
        let (expected, observed, pass) = match expect {
            Expect::Refused(needle) => {
                let hit = line_with(&stderr, needle);
                let ok = code == 8
                    && hit
                        .as_deref()
                        .is_some_and(|l| l.starts_with("FFOREST-REF-523 NotOnAllowlist: "))
                    && stderr
                        .lines()
                        .all(|l| l.starts_with("FFOREST-REF-523 NotOnAllowlist: "));
                (format!("exit 8; stderr 523 naming: {needle}"), hit, ok)
            }
            Expect::Clean(needle) => {
                let hit = line_with(&stdout, needle);
                let ok = code == 0 && hit.is_some() && !stderr.contains("WIP alarm");
                (format!("exit 0, no warning; stdout: {needle}"), hit, ok)
            }
            Expect::Warns(needle) => {
                let hit = line_with(&stderr, needle);
                let names = NINE.iter().all(|d| {
                    let name = d.rsplit('/').next().unwrap();
                    hit.as_deref().is_some_and(|l| l.contains(name))
                });
                let ok = code == 0 && names && line_with(&stdout, "check-allowlist: ok").is_some();
                (
                    format!("exit 0; stderr warning naming the nine: {needle}"),
                    hit,
                    ok,
                )
            }
        };
        let observed = observed.unwrap_or_else(|| {
            let all = format!("{stdout}{stderr}");
            all.lines().next().unwrap_or("").to_owned()
        });
        let verdict = if pass { "pass" } else { "fail" };
        println!(
            "ALLOW-E2E {{\"ts\":{},\"bead\":\"BD-004\",\"step\":{},\"input_sha256\":\"{input_sha256}\",\
             \"expected\":{},\"observed\":{},\"verdict\":\"{verdict}\",\"exit_code\":{code}}}",
            json_str(&timestamp()),
            json_str(step),
            json_str(&expected),
            json_str(&observed),
        );
        if pass {
            let _ = fs::remove_dir_all(&tree);
        } else {
            failed.push(format!(
                "{step}: exit {code}\nstdout:\n{stdout}\nstderr:\n{stderr}"
            ));
        }
    }
    assert!(failed.is_empty(), "failed steps:\n{}", failed.join("\n"));
}
