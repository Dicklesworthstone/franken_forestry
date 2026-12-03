//! BD-005 e2e: the real `xtask check-layers` over a copy of both configured workspaces (exit 0, graph written), then
//! over fresh copies with one planted fixture each from `crates/xtask/tests/fixtures/layers/` (files overlaid onto the copy,
//! `Cargo.toml.fixture` installed as `Cargo.toml`): a qualified back-edge, an alias and re-export back-edge, an S0
//! Cargo cycle, a contracts → woodflow import and a normal fforest-verify → fforest-ledger edge (each exit 8 with a
//! FFOREST-REF-524 line naming the edge), an unknown layer (an in-place edit of the copy's `registries/layers.toml`),
//! and the `crates/fforest-verify/tests/*.rs` dev-dependency fixture (exit 0: the target is layer T). A last step writes
//! `target/e2e/layergraph.json` from the clean copy and checks it decodes as canonical FMT-LAYERGRAPH-1 with both
//! workspaces' targets, zero 524 edges and the digest the run printed. Each step prints one `LAYERS-E2E <json>` line;
//! `bash e2e/check_layers.sh` collects them into `${E2E_LOG_DIR:-target/e2e}/check_layers.ndjson`.
//!
//! `input_sha256` is the SHA-256 over the copy's `registries/layers.toml` and the step's fixture files (sorted by
//! path, each as path, NUL, bytes, NUL).

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use xtask::layers::{GRAPH_DOMAIN, LAYERS_TOML};
use xtask::{blake3, p8, sha256};

const BIN: &str = env!("CARGO_BIN_EXE_xtask");
const FIXTURES: &str = "crates/xtask/tests/fixtures/layers";

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// UTC `YYYY-MM-DDTHH:MM:SSZ` from the system clock (civil-from-days, std only).
fn timestamp() -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("clock after 1970")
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

/// Every file under `root/rel`, repository-relative and sorted (hidden directories and `target` skipped).
fn files_under(root: &Path, rel: &str, out: &mut Vec<String>) {
    let mut entries: Vec<_> = fs::read_dir(root.join(rel))
        .expect("readable dir")
        .map(|e| e.expect("entry"))
        .collect();
    entries.sort_by_key(|e| e.file_name());
    for e in entries {
        let name = e.file_name().to_string_lossy().into_owned();
        let child = if rel.is_empty() {
            name.clone()
        } else {
            format!("{rel}/{name}")
        };
        if e.file_type().expect("file type").is_dir() {
            if !name.starts_with('.') && name != "target" {
                files_under(root, &child, out);
            }
        } else {
            out.push(child);
        }
    }
}

/// What check-layers reads: the workspace manifests, `crates/` and every top-level directory that holds a Cargo.toml
/// (`ingest/`), the toolchain pin and the layer registry.
fn clean_copy(tag: &str) -> PathBuf {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("clock after 1970")
        .as_nanos();
    let dst =
        std::env::temp_dir().join(format!("fflayers-e2e-{tag}-{}-{nanos}", std::process::id()));
    let repo = repo();
    let mut files: Vec<String> = [
        "Cargo.toml",
        "Cargo.lock",
        "rust-toolchain.toml",
        LAYERS_TOML,
    ]
    .iter()
    .map(|s| (*s).to_owned())
    .collect();
    let mut tops: Vec<_> = fs::read_dir(&repo)
        .expect("repo")
        .map(|e| e.expect("entry"))
        .collect();
    tops.sort_by_key(|e| e.file_name());
    for e in tops {
        let name = e.file_name().to_string_lossy().into_owned();
        if e.file_type().expect("file type").is_dir()
            && !name.starts_with('.')
            && (name == "crates" || repo.join(&name).join("Cargo.toml").is_file())
        {
            files_under(&repo, &name, &mut files);
        }
    }
    for f in files {
        let to = dst.join(&f);
        fs::create_dir_all(to.parent().expect("a parent")).expect("mkdir");
        fs::copy(repo.join(&f), to).expect("copy");
    }
    dst
}

/// Overlay fixture `case` onto `tree`; returns the overlaid files (fixture-relative, sorted).
fn overlay(tree: &Path, case: &str) -> Vec<String> {
    let src = repo().join(FIXTURES);
    let mut files = Vec::new();
    files_under(&src, case, &mut files);
    assert!(!files.is_empty(), "fixture {case} is empty");
    for f in &files {
        let rel = f.strip_prefix(&format!("{case}/")).expect("under the case");
        let rel = rel.strip_suffix(".fixture").unwrap_or(rel);
        let to = tree.join(rel);
        fs::create_dir_all(to.parent().expect("a parent")).expect("mkdir");
        fs::copy(src.join(f), to).expect("overlay");
    }
    files
}

fn digest(tree: &Path, fixture_files: &[String]) -> String {
    let mut parts: Vec<(String, Vec<u8>)> = vec![(
        LAYERS_TOML.to_owned(),
        fs::read(tree.join(LAYERS_TOML)).expect("layers.toml"),
    )];
    for f in fixture_files {
        parts.push((
            format!("{FIXTURES}/{f}"),
            fs::read(repo().join(FIXTURES).join(f)).expect("fixture"),
        ));
    }
    parts.sort();
    let mut bytes = Vec::new();
    for (path, body) in parts {
        bytes.extend(path.as_bytes());
        bytes.push(0);
        bytes.extend(body);
        bytes.push(0);
    }
    sha256::hex(&bytes)
}

/// The graph's checks: canonical P-8, both workspaces' library targets, no 524 edge, the printed digest.
fn graph_ok(path: &Path, stdout: &str) -> Result<String, String> {
    let bytes = fs::read(path).map_err(|e| format!("graph not written: {e}"))?;
    let v = p8::decode(&bytes).map_err(|e| format!("not canonical P-8: {e}"))?;
    let keys: Vec<&str> = v
        .as_object()
        .map(|o| o.keys().map(String::as_str).collect())
        .unwrap_or_default();
    if keys != ["edges", "targets"] {
        return Err(format!("top-level keys {keys:?}"));
    }
    let targets = v
        .get("targets")
        .and_then(p8::Value::as_array)
        .unwrap_or(&[]);
    let has = |krate: &str| {
        targets.iter().any(|t| {
            t.get("crate").and_then(p8::Value::as_str) == Some(krate)
                && t.get("kind").and_then(p8::Value::as_str) == Some("lib")
        })
    };
    for krate in ["xtask", "fforest-core", "fforest-geo", "fforest-ingest"] {
        if !has(krate) {
            return Err(format!("no `{krate}` lib target"));
        }
    }
    let edges = v.get("edges").and_then(p8::Value::as_array).unwrap_or(&[]);
    let refused = edges
        .iter()
        .filter(|e| e.get("verdict").and_then(p8::Value::as_str) != Some("allowed"))
        .count();
    if refused != 0 {
        return Err(format!("{refused} edges not allowed"));
    }
    let hex = blake3::hash_domain(GRAPH_DOMAIN, &bytes).to_hex();
    if !stdout.contains(&format!("derive_key({GRAPH_DOMAIN}) {hex}")) {
        return Err(format!("printed digest is not {hex}"));
    }
    Ok(format!(
        "{} targets, {} edges, 0 refused, digest {hex}",
        targets.len(),
        edges.len()
    ))
}

enum Expect {
    /// Exit 0 and the ok line containing the text.
    Clean(&'static str),
    /// Exit 8 and, for every needle, a FFOREST-REF-524 line containing it; an edge refusal still writes the graph,
    /// a registry refusal (no layer table to judge by) writes none.
    Refused(&'static [&'static str]),
    RegistryRefused(&'static str),
    /// Exit 0, and the graph written to `target/e2e/layergraph.json` passes [`graph_ok`].
    Graph,
}

#[test]
fn check_layers_e2e() {
    type Plant = fn(&Path) -> Vec<String>;
    let steps: [(&str, Plant, Expect); 9] = [
        ("clean_tree", |_| Vec::new(), Expect::Clean("13 packages")),
        (
            "qualified_back_edge",
            |t| overlay(t, "qualified"),
            Expect::Refused(&[
                "crates/fforest-growth/src/lib.rs:4: `fforest-growth` (K1) imports `fforest-ledger::Ledger` (S1) via path",
            ]),
        ),
        (
            "alias_reexport_back_edge",
            |t| overlay(t, "alias_reexport"),
            Expect::Refused(&[
                "crates/fforest-growth/src/lib.rs:4: `fforest-growth` (K1) imports `fforest-ledger` (S1) via alias",
                "crates/fforest-growth/src/lib.rs:7: `fforest-growth` (K1) imports `fforest-ledger::Ledger` (S1) via alias",
                "crates/fforest-growth/src/shim.rs:2: `fforest-growth::shim::GrowthLedger` (K1) imports `fforest-ledger::Ledger` (S1) via reexport",
            ]),
        ),
        (
            "unknown_layer",
            |t| {
                let p = t.join(LAYERS_TOML);
                let text = fs::read_to_string(&p).expect("layers.toml");
                let planted = text.replacen(
                    "path = \"fforest-claim\"\nlayer = \"K0\"",
                    "path = \"fforest-claim\"\nlayer = \"K5\"",
                    1,
                );
                assert_ne!(planted, text, "the plant changed nothing");
                fs::write(p, planted).expect("write");
                Vec::new()
            },
            Expect::RegistryRefused("module `fforest-claim` has unknown layer `K5`"),
        ),
        (
            "s0_cargo_cycle",
            |t| overlay(t, "s0_cargo_cycle"),
            Expect::Refused(&[
                "crates/fforest-core/Cargo.toml: dev dependency `fforest-core` (S0) → `fforest-claim` (K0)",
            ]),
        ),
        (
            "contracts_imports_woodflow",
            |t| overlay(t, "contracts_woodflow"),
            Expect::Refused(&[
                "crates/fforest-market/src/contracts.rs:3: `fforest-market::contracts` (K2) imports `fforest-market::woodflow::Lot` (K2) via use",
            ]),
        ),
        (
            "verify_normal_edge_to_ledger",
            |t| overlay(t, "verify_normal_ledger"),
            Expect::Refused(&[
                "crates/fforest-verify/Cargo.toml: normal dependency `fforest-verify` (K4) → `fforest-ledger` (S1)",
            ]),
        ),
        (
            "verify_tests_dev_dependency",
            |t| overlay(t, "verify_tests_dev_dep"),
            // The fixture's permitted dev edge stays valid as unrelated
            // production dependencies and modules are added to the workspace.
            Expect::Clean("0 violations"),
        ),
        ("graph_clean_tree", |_| Vec::new(), Expect::Graph),
    ];
    let graph_path = repo().join("target/e2e/layergraph.json");
    let mut failed = Vec::new();
    for (name, plant, expect) in steps {
        let tree = clean_copy(name);
        let fixture_files = plant(&tree);
        let graph = match expect {
            Expect::Graph => graph_path.clone(),
            _ => tree.join("out/layergraph.json"),
        };
        let out = Command::new(BIN)
            .args(["check-layers", "--root"])
            .arg(&tree)
            .arg("--graph")
            .arg(&graph)
            .output()
            .expect("run xtask");
        let code = out.status.code().unwrap_or(-1);
        let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
        let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
        let ok_line = stdout
            .lines()
            .find(|l| l.starts_with("check-layers: ok"))
            .unwrap_or("")
            .to_owned();
        let (expected, pass, observed) = match expect {
            Expect::Clean(text) => (
                format!("exit 0, `check-layers: ok` with `{text}`, graph written"),
                code == 0 && ok_line.contains(text) && graph.is_file(),
                ok_line.clone(),
            ),
            Expect::Refused(needles) => {
                let lines: Vec<&str> = stderr
                    .lines()
                    .filter(|l| l.starts_with("FFOREST-REF-524 LayerBackEdge: "))
                    .collect();
                let hits: Vec<&str> = needles
                    .iter()
                    .filter_map(|n| lines.iter().find(|l| l.contains(n)).copied())
                    .collect();
                (
                    format!("exit 8, FFOREST-REF-524 lines `{}`", needles.join("`, `")),
                    code == 8 && hits.len() == needles.len() && graph.is_file(),
                    if hits.is_empty() {
                        stderr.lines().next().unwrap_or("").to_owned()
                    } else {
                        hits.join(" | ")
                    },
                )
            }
            Expect::RegistryRefused(needle) => {
                let hit = stderr.lines().find(|l| {
                    l.starts_with("FFOREST-REF-524 LayerBackEdge: ") && l.contains(needle)
                });
                (
                    format!("exit 8, FFOREST-REF-524 `{needle}`, no graph"),
                    code == 8 && hit.is_some() && !graph.exists(),
                    hit.unwrap_or_else(|| stderr.lines().next().unwrap_or(""))
                        .to_owned(),
                )
            }
            Expect::Graph => {
                let checked = graph_ok(&graph, &stdout);
                (
                    "exit 0; target/e2e/layergraph.json is canonical FMT-LAYERGRAPH-1 with xtask, fforest-core, \
                     fforest-geo and fforest-ingest lib targets, zero 524 edges and the printed digest"
                        .to_owned(),
                    code == 0 && checked.is_ok(),
                    checked.unwrap_or_else(|e| e),
                )
            }
        };
        let verdict = if pass { "pass" } else { "fail" };
        println!(
            "LAYERS-E2E {{\"ts\":{},\"bead\":\"BD-005\",\"step\":{},\"input_sha256\":\"{}\",\"expected\":{},\
             \"observed\":{},\"verdict\":\"{verdict}\",\"exit_code\":{code}}}",
            json_str(&timestamp()),
            json_str(name),
            digest(&tree, &fixture_files),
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
