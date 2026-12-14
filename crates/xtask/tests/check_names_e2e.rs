//! BD-002 e2e: the real `xtask check-names` over a git-indexed copy of the clean tree (exit 0), then over fresh
//! copies with these controls: a retired-prefix crate, a retired refusal-code string, an unlisted bin, a
//! second Tooling package and an M2 bin under the M0 row (each exit 8 with a FFOREST-REF-523 line naming it); the
//! same string in `planning/` and `docs/` (exit 0); the `fforest-ingest` bin in the ingest closure at M0 (exit 0);
//! and the worker bin with the M2 row active (exit 0). Each step prints one `NAMES-E2E <json>` line;
//! `bash e2e/check_names.sh` collects them into `${E2E_LOG_DIR:-target/e2e}/check_names.ndjson`.
//!
//! The copies are indexed with `git add` (the scan set is `git ls-files`), since rch workers carry no `.git`.
//! `input_sha256` is the SHA-256 of the bytes the step planted or edited, concatenated in step order (for the clean
//! step, of `registries/allowlist.toml`, for ingest, of its manifest and actual binary source). This file builds
//! the retired prefixes from split literals, as the scan requires of every `*.rs` file.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use xtask::allowlist::{self, ArtifactKind, ClosureId};
use xtask::gates::Milestone;
use xtask::sha256;

const BIN: &str = env!("CARGO_BIN_EXE_xtask");
const OLD_CRATE: &str = concat!("ff", "or-growth");
const OLD_CODE: &str = concat!("FF", "OR-REF-601");

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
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

fn git(dir: &Path, args: &[&str]) {
    let out = Command::new("git")
        .args(args)
        .current_dir(dir)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_SYSTEM", "/dev/null")
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

/// The tree as check-names reads it (root manifests, registries, the contract template, both workspaces' crate
/// directories), indexed in a fresh git repository.
fn clean_copy(tag: &str) -> PathBuf {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dst =
        std::env::temp_dir().join(format!("ffnames-e2e-{tag}-{}-{nanos}", std::process::id()));
    fs::create_dir_all(&dst).unwrap();
    for f in [
        "Cargo.toml",
        "Cargo.lock",
        "rust-toolchain.toml",
        "docs/templates/CONTRACT.md",
    ] {
        let to = dst.join(f);
        fs::create_dir_all(to.parent().unwrap()).unwrap();
        fs::copy(repo().join(f), to).unwrap();
    }
    copy_tree(&repo().join("registries"), &dst.join("registries"));
    for e in fs::read_dir(repo()).unwrap().map(Result::unwrap) {
        let name = e.file_name().to_string_lossy().into_owned();
        if e.file_type().unwrap().is_dir() && (name == "crates" || name == "ingest") {
            copy_tree(&e.path(), &dst.join(&name));
        }
    }
    git(&dst, &["init", "-q"]);
    git(&dst, &["add", "-A"]);
    dst
}

/// Write `text` at `rel` (creating directories), index it, and return its bytes.
fn plant(tree: &Path, rel: &str, text: &str) -> Vec<u8> {
    let p = tree.join(rel);
    fs::create_dir_all(p.parent().unwrap()).unwrap();
    fs::write(&p, text).unwrap();
    git(tree, &["add", rel]);
    text.as_bytes().to_vec()
}

/// Replace the one occurrence of `old` in `rel` and return the new bytes.
fn edit(tree: &Path, rel: &str, old: &str, new: &str) -> Vec<u8> {
    let text = fs::read_to_string(tree.join(rel)).unwrap();
    assert_eq!(
        text.matches(old).count(),
        1,
        "`{old}` must occur once in {rel}"
    );
    plant(tree, rel, &text.replacen(old, new, 1))
}

/// Add a member to the root workspace.
fn add_member(tree: &Path, name: &str) -> Vec<u8> {
    edit(
        tree,
        "Cargo.toml",
        "    \"crates/fforest-cli\",\n]",
        &format!("    \"crates/fforest-cli\",\n    \"crates/{name}\",\n]"),
    )
}

fn member_crate(tree: &Path, name: &str) -> Vec<u8> {
    let mut b = add_member(tree, name);
    b.extend(plant(
        tree,
        &format!("crates/{name}/Cargo.toml"),
        &format!("[package]\nname = \"{name}\"\nedition.workspace = true\nversion.workspace = true\npublish.workspace = true\n"),
    ));
    b.extend(plant(
        tree,
        &format!("crates/{name}/src/lib.rs"),
        "//! planted\n",
    ));
    b
}

/// Rewrite the allowlist through its codec.
fn with_allowlist(tree: &Path, f: impl FnOnce(&mut allowlist::AllowFile)) -> Vec<u8> {
    let path = tree.join(allowlist::ALLOWLIST_TOML);
    let mut file = allowlist::parse_allowlist("t", &fs::read(&path).unwrap()).unwrap();
    f(&mut file);
    let bytes = allowlist::to_toml(&file);
    fs::write(&path, &bytes).unwrap();
    git(tree, &["add", allowlist::ALLOWLIST_TOML]);
    bytes
}

fn worker(tree: &Path) -> Vec<u8> {
    let mut b = plant(
        tree,
        "worker-fsim/Cargo.toml",
        "[workspace]\nresolver = \"3\"\nmembers = [\"crates/fforest-fsim-worker\"]\n",
    );
    b.extend(plant(
        tree,
        "worker-fsim/crates/fforest-fsim-worker/Cargo.toml",
        "[package]\nname = \"fforest-fsim-worker\"\nedition = \"2024\"\nversion = \"0.0.0\"\npublish = false\n",
    ));
    b.extend(plant(
        tree,
        "worker-fsim/crates/fforest-fsim-worker/src/main.rs",
        "fn main() {}\n",
    ));
    b
}

enum Expect {
    /// Exit 0 and `check-names: ok` on stdout.
    Clean,
    /// Exit 8 and a FFOREST-REF-523 line containing every needle.
    Refused(Vec<String>),
}

#[test]
fn check_names_e2e() {
    type Setup = fn(&Path) -> (Vec<u8>, Expect);
    let steps: [(&str, Setup); 9] = [
        ("clean_tree", |t| {
            (
                fs::read(t.join(allowlist::ALLOWLIST_TOML)).unwrap(),
                Expect::Clean,
            )
        }),
        ("retired_prefix_crate", |t| {
            let b = member_crate(t, OLD_CRATE);
            (
                b,
                Expect::Refused(vec![
                    format!("crates/{OLD_CRATE}/Cargo.toml:2: package `{OLD_CRATE}`"),
                    "lacks the `fforest-` prefix".into(),
                ]),
            )
        }),
        ("retired_refusal_code_string", |t| {
            let rel = "crates/fforest-core/src/lib.rs";
            let text = fs::read_to_string(t.join(rel)).unwrap();
            let line = text.lines().count() + 1;
            let b = plant(t, rel, &format!("{text}// {OLD_CODE}\n"));
            (
                b,
                Expect::Refused(vec![format!("{rel}:{line}: retired name `{OLD_CODE}`")]),
            )
        }),
        ("unlisted_bin", |t| {
            let mut b = edit(
                t,
                "crates/fforest-cli/Cargo.toml",
                "publish.workspace = true\n",
                "publish.workspace = true\n\n[[bin]]\nname = \"fforest-tool\"\npath = \"src/bin/tool.rs\"\n",
            );
            b.extend(plant(
                t,
                "crates/fforest-cli/src/bin/tool.rs",
                "fn main() {}\n",
            ));
            (
                b,
                Expect::Refused(vec![
                    "bin `fforest-tool` of `fforest-cli` (Main closure) is not allowlisted at M0"
                        .into(),
                ]),
            )
        }),
        ("second_tooling_package", |t| {
            let mut b = member_crate(t, "xtask2");
            b.extend(with_allowlist(t, |f| {
                let row = f
                    .rows
                    .iter_mut()
                    .find(|r| r.milestone == Milestone::M0)
                    .unwrap();
                let main = row.crates.get_mut(&ClosureId::Main).unwrap();
                main.push("xtask2".to_owned());
                main.sort();
                row.kinds.insert("xtask2".to_owned(), ArtifactKind::Tooling);
            }));
            (
                b,
                Expect::Refused(vec![
                    "Tooling package `xtask2`: the only Tooling package is `xtask`".into(),
                ]),
            )
        }),
        ("m2_bin_under_m0", |t| {
            (worker(t), Expect::Refused(vec!["bin `fforest-fsim-worker` of `fforest-fsim-worker` (WorkerFsim closure) is not allowlisted at M0".into()]))
        }),
        ("planning_and_docs_strings_ignored", |t| {
            let mut b = plant(t, "planning/x.md", &format!("{OLD_CRATE} {OLD_CODE}\n"));
            b.extend(plant(
                t,
                "docs/notes.md",
                &format!("{OLD_CRATE} {OLD_CODE}\n"),
            ));
            (b, Expect::Clean)
        }),
        ("ingest_bin_at_m0", |t| {
            let row = fs::read(t.join("registries/allowlist.toml")).unwrap();
            let file = allowlist::parse_allowlist("allowlist.toml", &row).unwrap();
            assert_eq!(file.active, Milestone::M0);
            let ingest = allowlist::packages(t)
                .unwrap()
                .into_iter()
                .find(|p| p.closure == ClosureId::Ingest && p.name == "fforest-ingest")
                .expect("M0 ingest package");
            assert_eq!(ingest.bins, ["fforest-ingest"]);
            let dir = t.join(ingest.dir);
            let mut b = fs::read(dir.join("Cargo.toml")).unwrap();
            b.extend(fs::read(dir.join("src/main.rs")).unwrap());
            (b, Expect::Clean)
        }),
        ("worker_bin_at_m2", |t| {
            let mut b = worker(t);
            b.extend(with_allowlist(t, |f| f.active = Milestone::M2));
            (b, Expect::Clean)
        }),
    ];
    let mut failed = Vec::new();
    for (name, setup) in steps {
        let tree = clean_copy(name);
        let (input, expect) = setup(&tree);
        let out = Command::new(BIN)
            .args(["check-names", "--root"])
            .arg(&tree)
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .output()
            .unwrap();
        let code = out.status.code().unwrap_or(-1);
        let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
        let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
        let (expected, pass, observed) = match &expect {
            Expect::Clean => (
                "exit 0, `check-names: ok`".to_owned(),
                code == 0 && stdout.starts_with("check-names: ok"),
                stdout.lines().next().unwrap_or("").to_owned(),
            ),
            Expect::Refused(needles) => {
                let hit = stderr.lines().find(|l| {
                    l.starts_with("FFOREST-REF-523 NotOnAllowlist: ")
                        && needles.iter().all(|n| l.contains(n.as_str()))
                });
                (
                    format!("exit 8, FFOREST-REF-523 `{}`", needles.join("`…`")),
                    code == 8 && hit.is_some(),
                    hit.map_or_else(
                        || stderr.lines().next().unwrap_or("").to_owned(),
                        str::to_owned,
                    ),
                )
            }
        };
        let verdict = if pass { "pass" } else { "fail" };
        println!(
            "NAMES-E2E {{\"ts\":{},\"bead\":\"BD-002\",\"step\":{},\"input_sha256\":\"{}\",\"expected\":{},\
             \"observed\":{},\"verdict\":\"{verdict}\",\"exit_code\":{code}}}",
            json_str(&timestamp()),
            json_str(name),
            sha256::hex(&input),
            json_str(&expected),
            json_str(&observed),
        );
        if pass {
            let _ = fs::remove_dir_all(&tree);
        } else {
            failed.push(format!(
                "{name}: exit {code}\nstdout:\n{stdout}\nstderr:\n{stderr}"
            ));
        }
    }
    assert!(failed.is_empty(), "failed steps:\n{}", failed.join("\n"));
}
