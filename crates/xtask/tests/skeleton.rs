//! BD-001 workspace-skeleton checks, run by `cargo test --locked` (std only; no external dependencies).
//!
//! `workspace_layout` asserts the facts of `e2e/workspace_skeleton.sh` steps 4–5 and 8–10 from inside the test
//! suite, so the layout is also guarded by the ordinary test run. It does not prove the builds (step 6) or the
//! metadata counts (steps 1–3); the e2e script runs cargo for those. BD-001 left each crate an exact placeholder;
//! content beads (BD-028 onward) replace those bodies, so what stays checked is the lasting invariant: each crate
//! root starts with `#![forbid(unsafe_code)]`, dependencies stay within its workspace, no member declares a
//! licence, and the binaries match the M0 tooling, CLI, sealer and ingest targets.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use xtask::crossings;
use xtask::p8::{self, Value};
use xtask::stack::{self, ClosureId, FoundationRow, Pin, Posture};
use xtask::toml;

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
        .ancestors()
        .nth(2)
        .expect("xtask sits two levels below the repository root (crates/xtask)")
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

/// Every workspace lists its crates as `crates/<name>`, in this order.
fn assert_workspace_root(dir: &Path, names: &[&str]) {
    let manifest = read(&dir.join("Cargo.toml"));
    let members: Vec<String> = names.iter().map(|n| format!("crates/{n}")).collect();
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

/// Does `pattern` (a `franken-stack.lock` crate entry such as `"asupersync"` or `"asupersync-*"`) match `dep`?
fn crate_pattern_matches(pattern: &str, dep: &str) -> bool {
    match pattern.strip_suffix('*') {
        Some(prefix) => dep.starts_with(prefix),
        None => dep == pattern,
    }
}

/// An external dependency is permitted in a workspace member only when `franken-stack.lock` carries a `Consume`
/// foundation row for this closure that names the crate, confines it to `member`, pins the exact `req`, disables
/// default features, and lists every enabled feature.
fn is_admitted_external(
    rows: &[FoundationRow],
    closure: ClosureId,
    member: &str,
    dependency: &Value,
) -> bool {
    let Some(dep_name) = dependency.get("name").and_then(Value::as_str) else {
        return false;
    };
    let Some(req) = dependency.get("req").and_then(Value::as_str) else {
        return false;
    };
    if dependency.get("uses_default_features") != Some(&Value::Bool(false)) {
        return false;
    }
    let Some(req_features) = dependency.get("features").and_then(Value::as_array) else {
        return false;
    };
    rows.iter().any(|row| {
        row.posture == Posture::Consume
            && row.closure == Some(closure)
            && row
                .crates
                .iter()
                .any(|pat| crate_pattern_matches(pat, dep_name))
            && row
                .confined_to
                .iter()
                .any(|c| c == member || c.starts_with(&format!("{member}::")))
            && matches!(&row.pin, Pin::CratesIo { exact } if exact == req)
            && req_features
                .iter()
                .all(|f| f.as_str().is_some_and(|s| row.features.iter().any(|rf| rf == s)))
    })
}

/// Use Cargo's complete manifest interpretation, including build/dev/target-specific dependencies.
fn assert_internal_dependencies_and_bins(
    root: &Path,
    closure: ClosureId,
    admitted: &[FoundationRow],
) {
    let output = Command::new(env!("CARGO"))
        .args([
            "metadata",
            "--format-version",
            "1",
            "--no-deps",
            "--offline",
            "--locked",
        ])
        .current_dir(root)
        .output()
        .expect("cargo metadata");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let metadata = p8::parse_lenient(&output.stdout).expect("Cargo metadata JSON");
    let packages = metadata
        .get("packages")
        .and_then(Value::as_array)
        .expect("packages");
    let member_dirs: Vec<_> = packages
        .iter()
        .map(|package| {
            Path::new(
                package
                    .get("manifest_path")
                    .and_then(Value::as_str)
                    .expect("manifest"),
            )
            .parent()
            .expect("package directory")
            .canonicalize()
            .expect("member path")
        })
        .collect();
    for package in packages {
        let name = package
            .get("name")
            .and_then(Value::as_str)
            .expect("package name");
        for dependency in package
            .get("dependencies")
            .and_then(Value::as_array)
            .expect("dependencies")
        {
            if dependency.get("source") != Some(&Value::Null) {
                assert!(
                    is_admitted_external(admitted, closure, name, dependency),
                    "{name}: unadmitted external dependency {dependency:?}"
                );
                continue;
            }
            let path = dependency
                .get("path")
                .and_then(Value::as_str)
                .expect("every internal dependency must have a local workspace path");
            let dir = Path::new(path).canonicalize().expect("dependency path");
            // §30.5: "Path deps from ingest, worker-fsim and mcp reach only asupersync-free S0/K0 (`fforest-core`,
            // `-claim`, `-landbase`, §31.5)": the one way out of a sealed workspace is one of those main crates, at its
            // own `crates/<name>` (check-crossings 522 holds the same line).
            let dep = dependency
                .get("name")
                .and_then(Value::as_str)
                .expect("dependency name");
            // crossings::SEALED holds allowlist::ClosureId; `closure` is the stack lock's: same variant names.
            let sealed = crossings::SEALED
                .iter()
                .any(|c| format!("{c:?}") == format!("{closure:?}"));
            let main_dir = repo_root().join("crates").join(dep).canonicalize().ok();
            let s0_k0 =
                sealed && crossings::S0_K0.contains(&dep) && main_dir.as_ref() == Some(&dir);
            assert!(
                member_dirs.contains(&dir) || s0_k0,
                "{name}: dependency outside this workspace: {path}"
            );
        }
        let member = Path::new(
            package
                .get("manifest_path")
                .and_then(Value::as_str)
                .expect("manifest"),
        )
        .parent()
        .expect("package directory");
        let mut binaries = Vec::new();
        for target in package
            .get("targets")
            .and_then(Value::as_array)
            .expect("targets")
        {
            if target
                .get("kind")
                .and_then(Value::as_array)
                .expect("target kind")
                .iter()
                .any(|kind| kind.as_str() == Some("bin"))
            {
                binaries.push(
                    target
                        .get("name")
                        .and_then(Value::as_str)
                        .expect("binary name"),
                );
                let path = target
                    .get("src_path")
                    .and_then(Value::as_str)
                    .expect("binary source");
                let expected_src = match name {
                    "fforest-gym" => member.join("src/bin/fforest-sealer.rs"),
                    _ => member.join("src/main.rs"),
                };
                assert_eq!(
                    Path::new(path).canonicalize().unwrap(),
                    expected_src.canonicalize().unwrap(),
                    "{name}: binary source"
                );
                let text = read(Path::new(path));
                assert!(
                    text.starts_with(FORBID),
                    "{name}: binary source {path} must start with the forbid line"
                );
            }
        }
        let expected: &[&str] = match name {
            "xtask" => &["xtask"],
            "fforest-cli" => &["fforest"],
            "fforest-gym" => &["fforest-sealer"],
            "fforest-ingest" => &["fforest-ingest"],
            _ => &[],
        };
        assert_eq!(binaries, expected, "{name}: permitted binaries");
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
    let lock_bytes = fs::read(root.join(stack::LOCK)).expect("franken-stack.lock");
    let admitted = stack::decode(&toml::parse(stack::LOCK, &lock_bytes).expect("subset"))
        .expect("franken-stack.lock decodes")
        .foundations;
    assert_workspace_root(&root, &MAIN);
    assert_workspace_root(&root.join("ingest"), &INGEST);
    assert_internal_dependencies_and_bins(&root, ClosureId::Main, &admitted);
    assert_internal_dependencies_and_bins(&root.join("ingest"), ClosureId::Ingest, &admitted);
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
        assert_member(&root.join("crates").join(name), name);
    }
    for name in INGEST {
        assert_member(&root.join("ingest/crates").join(name), name);
    }
}
