//! BD-001 workspace-skeleton checks, run by `cargo test --locked` (std only: the bead allows no dependencies).
//!
//! `workspace_layout` asserts the facts of `e2e/workspace_skeleton.sh` steps 4–5 and 8–10 from inside the test
//! suite, so the layout is also guarded by the ordinary test run. It does not prove the builds (step 6) or the
//! metadata counts (steps 1–3); the e2e script runs cargo for those. BD-001 left each crate an exact placeholder;
//! content beads (BD-028 onward) replace those bodies, so what stays checked is the lasting invariant: each crate
//! root starts with `#![forbid(unsafe_code)]`, and no member declares a dependency, licence or `[[bin]]` table.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const MAIN: [&str; 11] = [
    "xtask",
    "fforest-core",
    "fforest-claim",
    "fforest-ledger",
    "fforest-runtime",
    "fforest-landbase",
    "fforest-growth",
    "fforest-market",
    "fforest-gym",
    "fforest-verify",
    "fforest-cli",
];
const INGEST: [&str; 2] = ["fforest-geo", "fforest-ingest"];
const FORBID: &str = "#![forbid(unsafe_code)]\n";

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("xtask sits one level below the repository root")
        .to_path_buf()
}

fn read(p: &Path) -> String {
    fs::read_to_string(p).unwrap_or_else(|e| panic!("read {}: {e}", p.display()))
}

/// The quoted strings of a one-key TOML array such as `members = [ "a", "b" ]`, possibly spanning lines.
fn toml_array(text: &str, key: &str) -> Vec<String> {
    let start = text
        .lines()
        .position(|l| l.trim_start().starts_with(&format!("{key} = [")))
        .unwrap_or_else(|| panic!("no `{key} = [` line"));
    let mut body = String::new();
    for line in text.lines().skip(start) {
        body.push_str(line);
        body.push('\n');
        if line.contains(']') {
            break;
        }
    }
    body.split('"')
        .skip(1)
        .step_by(2)
        .map(str::to_owned)
        .collect()
}

fn assert_workspace_root(dir: &Path, members: &[&str]) {
    let manifest = read(&dir.join("Cargo.toml"));
    assert_eq!(
        toml_array(&manifest, "members"),
        members,
        "{}: members",
        dir.display()
    );
    for want in [
        "resolver = \"3\"",
        "[workspace.package]",
        "edition = \"2024\"",
        "version = \"0.0.0\"",
        "publish = false",
    ] {
        assert!(
            manifest.lines().any(|l| l.trim() == want),
            "{}: workspace manifest lacks `{want}`",
            dir.display()
        );
    }
    let toolchain = read(&dir.join("rust-toolchain.toml"));
    for want in [
        "channel = \"nightly-2026-08-31\"",
        "components = [\"rustfmt\", \"clippy\"]",
        "profile = \"minimal\"",
    ] {
        assert!(
            toolchain.lines().any(|l| l.trim() == want),
            "{}: rust-toolchain.toml lacks `{want}`",
            dir.display()
        );
    }
}

fn assert_member(dir: &Path, name: &str) {
    let manifest = read(&dir.join("Cargo.toml"));
    assert!(
        manifest
            .lines()
            .any(|l| l.trim() == format!("name = \"{name}\"")),
        "{name}: package name"
    );
    for inherited in [
        "edition.workspace = true",
        "version.workspace = true",
        "publish.workspace = true",
    ] {
        assert!(
            manifest.lines().any(|l| l.trim() == inherited),
            "{name}: does not inherit `{inherited}`"
        );
    }
    for line in manifest.lines().map(str::trim) {
        assert!(
            !line.starts_with("license"),
            "{name}: has a license field ({line})"
        );
        assert!(
            !line.starts_with("[[bin]]"),
            "{name}: declares a [[bin]] table"
        );
        assert!(
            !(line.starts_with('[') && line.contains("dependencies")),
            "{name}: declares a dependency table ({line})"
        );
    }
    let src: Vec<String> = fs::read_dir(dir.join("src"))
        .unwrap_or_else(|e| panic!("{name}: src/: {e}"))
        .map(|e| {
            e.expect("dir entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    let root_file = if name == "xtask" { "main.rs" } else { "lib.rs" };
    assert!(
        src.iter().any(|f| f == root_file),
        "{name}: src/ lacks {root_file}"
    );
    for file in ["main.rs", "lib.rs"] {
        if src.iter().any(|f| f == file) {
            let text = read(&dir.join("src").join(file));
            assert!(
                text.starts_with(FORBID),
                "{name}: {file} must start with the forbid line"
            );
        }
    }
}

#[test]
fn main_runs() {
    // Without a command xtask prints its usage and exits 2 (spine §S10 usage); `help` exits 0.
    let bare = Command::new(env!("CARGO_BIN_EXE_xtask"))
        .output()
        .expect("spawn xtask");
    assert_eq!(bare.status.code(), Some(2), "xtask exited {}", bare.status);
    assert!(String::from_utf8_lossy(&bare.stderr).starts_with("usage: xtask"));
    let help = Command::new(env!("CARGO_BIN_EXE_xtask"))
        .arg("help")
        .status()
        .expect("spawn xtask help");
    assert!(help.success(), "xtask help exited {help}");
}

#[test]
fn workspace_layout() {
    let root = repo_root();
    assert_workspace_root(&root, &MAIN);
    assert_workspace_root(&root.join("ingest"), &INGEST);
    let manifest = read(&root.join("Cargo.toml"));
    assert_eq!(
        toml_array(&manifest, "exclude"),
        ["ingest", "worker-fsim", "mcp", "experimental"],
        "root exclude list"
    );
    for absent in ["worker-fsim", "mcp", "experimental"] {
        assert!(
            !root.join(absent).exists(),
            "{absent}/ must not exist before its milestone (INV-SCOPE-1)"
        );
    }
    for name in MAIN {
        assert_member(&root.join(name), name);
    }
    for name in INGEST {
        assert_member(&root.join("ingest").join(name), name);
    }
}
