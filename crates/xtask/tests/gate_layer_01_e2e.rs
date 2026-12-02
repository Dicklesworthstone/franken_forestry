//! BD-024 e2e: GATE-LAYER-01 through the real recorder. On a fixture checkout of this repository (its clean tree
//! committed into a fresh repository, with a fixture `registries/hosts.toml` row for the running machine), the Goal's
//! command `xtask gate record GATE-LAYER-01 --milestone M0 --scope repo --bead BD-024 -- xtask check-layers` (argv[0]
//! `xtask` found on PATH) exits 0 with a Pass export whose measurement binds 0 findings on the tree, 0 on the complete
//! §31.5 M0–M4 full-graph fixture, the tree's FMT-LAYERGRAPH-1 graph (an input, so a blob named by its plain BLAKE3,
//! and its derive_key digest the `layer_graph` result; every target kind at "default" and "all"), and seven planted
//! controls each observing FFOREST-REF-524 with exit 8, their digests the BLAKE3 of the retained control logs; a check
//! that writes no measurement document refuses 240; the exact re-run is a duplicate; `xtask gate verify` passes;
//! `xtask check-close-reasons` accepts `gate=<id>` closing external_ref BD-024 and refuses it on another bead's row.
//! Each step prints one `LAYER01-E2E <json>` line; `bash e2e/gate_layer_01.sh` collects them into
//! `${E2E_LOG_DIR:-target/e2e}/gate_layer_01.ndjson`. `input_sha256` is the SHA-256 of the bytes under test.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use xtask::gates::{self, ClaimType, GateRun, Milestone};
use xtask::{blake3, drift, layers, p8, planted, sha256};

const BIN: &str = env!("CARGO_BIN_EXE_xtask");
const HOST: &str = "e2e-build";
const GATE: &str = "GATE-LAYER-01";
/// The bead's controls, in its order (item 3), stated here rather than read from the module under test.
const CONTROLS: [&str; 7] = [
    "layer-qualified-back-edge",
    "layer-alias-reexport",
    "layer-cargo-cycle",
    "layer-reverse-regime-schedule",
    "layer-reverse-schedule-value",
    "layer-reverse-woodflow-capital",
    "runtime-import-in-growth",
];

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn timestamp() -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("clock")
        .as_secs();
    drift::probe::utc_second(i64::try_from(secs).expect("secs"))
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

struct Run {
    code: i32,
    stdout: String,
    stderr: String,
}

fn none() -> Run {
    Run {
        code: 0,
        stdout: String::new(),
        stderr: String::new(),
    }
}

/// PATH with the built xtask's directory first, so the recorded argv is the Goal's `xtask check-layers`.
fn path_with_xtask() -> std::ffi::OsString {
    let dir = Path::new(BIN).parent().expect("bin dir").to_path_buf();
    let rest = std::env::var_os("PATH").unwrap_or_default();
    std::env::join_paths(std::iter::once(dir).chain(std::env::split_paths(&rest))).expect("PATH")
}

fn xtask(args: &[String]) -> Run {
    let out = Command::new(BIN)
        .args(args)
        .env(gates::HOST_ENV, HOST)
        .env("PATH", path_with_xtask())
        .env_remove(gates::MEASURE_ENV)
        .output()
        .expect("xtask");
    Run {
        code: out.status.code().unwrap_or(-1),
        stdout: String::from_utf8_lossy(&out.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&out.stderr).into_owned(),
    }
}

fn gate_record(root: &Path, check: &[&str]) -> Run {
    let mut args: Vec<String> = [
        "gate",
        "record",
        GATE,
        "--milestone",
        "M0",
        "--scope",
        "repo",
        "--bead",
        "BD-024",
        "--repo",
    ]
    .iter()
    .map(|s| (*s).to_owned())
    .collect();
    args.push(root.display().to_string());
    args.push("--".into());
    args.extend(check.iter().map(|s| (*s).to_owned()));
    xtask(&args)
}

/// The GateRecordId a `gate record` stdout line names.
fn record_id(stdout: &str) -> Option<String> {
    stdout
        .split_whitespace()
        .find(|w| w.len() == 64 && w.bytes().all(|b| b.is_ascii_hexdigit()))
        .map(str::to_owned)
}

fn files(dir: &Path) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_file())
        .collect();
    out.sort();
    out
}

fn dirs(dir: &Path) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_dir())
        .collect();
    out.sort();
    out
}

#[derive(Default)]
struct Log {
    failed: Vec<String>,
}

impl Log {
    fn emit(&mut self, step: &str, input: &[u8], expected: &str, r: &Run, pass: bool) {
        println!(
            "LAYER01-E2E {{\"ts\":{},\"bead\":\"BD-024\",\"step\":{},\"input_sha256\":\"{}\",\"expected\":{},\
             \"observed\":{},\"verdict\":\"{}\",\"exit_code\":{}}}",
            json_str(&timestamp()),
            json_str(step),
            sha256::hex(input),
            json_str(expected),
            json_str(&format!(
                "exit {}; stdout: {}; stderr: {}",
                r.code,
                r.stdout.lines().take(3).collect::<Vec<_>>().join(" | "),
                r.stderr.trim()
            )),
            if pass { "pass" } else { "fail" },
            r.code
        );
        if !pass {
            self.failed.push(format!(
                "{step}: exit {}\nstdout:\n{}\nstderr:\n{}",
                r.code, r.stdout, r.stderr
            ));
        }
    }
}

/// Edits the fixture checkout makes so that its clean run is genuinely clean: (path, statement, replacement). The base
/// tree carries a same-layer import with no `[[edge]]` row in registries/layers.toml, which check-layers refuses 524:
/// `fforest-market::market::basket` -> `fforest-market::woodflow` (K2; layers.toml orders woodflow after market, as
/// §31.5's `market < contracts < woodflow` does; BD-199). The checkout drops that import statement (the check reads,
/// it does not compile) and reports the edit; neither the check nor layers.toml is told anything. When the tree no
/// longer carries the statement exactly once, the e2e fails and says so: once BD-199 is fixed, delete `REPAIRS` (and
/// its loop in `checkout`) so the clean run records the tree as it is.
const REPAIRS: [(&str, &str, &str); 1] = [(
    "crates/fforest-market/src/market/basket.rs",
    "use crate::woodflow::{EconomicReach, HaulEconomics, MonthlyHaul, RouteAssessment};\n",
    "// e2e fixture checkout: base-tree same-layer import of crate::woodflow removed (check-layers 524).\n",
)];

/// One [`REPAIRS`] edit of `text`; panics, telling the maintainer what to do, unless `statement` occurs exactly once.
fn repair(rel: &str, text: &str, statement: &str, replacement: &str) -> String {
    let found = text.matches(statement).count();
    assert_eq!(
        found, 1,
        "REPAIRS is stale: {rel} carries the statement {statement:?} {found} times, not once. If BD-199 is fixed \
         (fforest-market::market::basket no longer imports crate::woodflow), delete REPAIRS and its loop in `checkout` \
         in crates/xtask/tests/gate_layer_01_e2e.rs so the clean run records the tree as it is; otherwise bring the \
         statement in line with the file"
    );
    text.replace(statement, replacement)
}

/// The working tree's files: `git ls-files` (tracked plus untracked-unignored) where there is a repository, else every
/// file; less `target` directories, hidden top-level directories other than `.github` (tool state, a build runner's
/// scratch) and `e2e/logs/`. Unlike a planted scratch tree it keeps `tests/planted/`, which the controls read.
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
        None => planted::files_under(root),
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
    out.dedup();
    out
}

/// The fixture checkout: this repository's tree with the [`REPAIRS`] edits (large files hard-linked as
/// `planted::copy_tree` does) and a fixture hosts.toml row for the running machine, committed into a fresh repository
/// on `main`. Returns the file count and the repaired paths.
fn checkout(at: &Path) -> (usize, Vec<String>) {
    let src = repo();
    let mut n = 0;
    for rel in tree_files(&src) {
        let dest = at.join(&rel);
        fs::create_dir_all(dest.parent().expect("parent")).expect("mkdir");
        let name = rel.rsplit('/').next().unwrap_or(&rel);
        let big = fs::metadata(src.join(&rel)).is_ok_and(|m| m.len() >= planted::LINK_MIN);
        let linked = big
            && name != "Cargo.toml"
            && name != "Cargo.lock"
            && fs::hard_link(src.join(&rel), &dest).is_ok();
        if !linked {
            fs::copy(src.join(&rel), &dest)
                .map_err(|e| format!("copy {rel}: {e}"))
                .expect("copy the tree");
        }
        n += 1;
    }
    let mut repaired = Vec::new();
    for (rel, statement, replacement) in REPAIRS {
        let path = at.join(rel);
        let text = fs::read_to_string(&path).unwrap_or_default();
        // replace_file renames over the destination, so a hard link to the source tree is never written through.
        planted::replace_file(&path, repair(rel, &text, statement, replacement).as_bytes())
            .expect("repair the checkout");
        repaired.push(rel.to_owned());
    }
    planted::replace_file(
        &at.join(gates::HOSTS_TOML),
        format!(
            "# e2e fixture hosts (BD-024): one build row for the running machine\n\
             [[host]]\nid = \"{HOST}\"\nkind = \"build\"\nos = \"{}\"\narch = \"{}\"\n",
            std::env::consts::OS,
            std::env::consts::ARCH
        )
        .as_bytes(),
    )
    .expect("hosts.toml");
    planted::commit_all(at, true, "e2e: the working tree, fixture hosts")
        .expect("commit the checkout");
    (n, repaired)
}

/// The decoded measurement blob `["measurements", inputs, thresholds, controls, results]` an export names.
fn measurement(gate_dir: &Path, export: &Path) -> Option<(Vec<u8>, Vec<p8::Value>)> {
    let hash = p8::decode(&fs::read(export).ok()?)
        .ok()?
        .get("measurements")?
        .as_str()?
        .to_owned();
    let bytes = fs::read(gate_dir.join("blobs").join(hash)).ok()?;
    let parts = p8::decode(&bytes).ok()?.as_array()?.to_vec();
    Some((bytes, parts))
}

fn strings(v: &p8::Value) -> Vec<String> {
    v.as_array()
        .map(|items| {
            items
                .iter()
                .map(|x| String::from_utf8(p8::encode(x).expect("encode")).expect("utf8"))
                .collect()
        })
        .unwrap_or_default()
}

/// The controls' rows from the measurement blob: (fixture, expected, observed, exit, digest hex).
type ControlRow = (String, i128, Option<i128>, i128, String);

fn control_rows(parts: &[p8::Value]) -> Vec<ControlRow> {
    parts
        .get(3)
        .and_then(p8::Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(|c| match c.as_array() {
                    Some([f, e, o, x, d]) => Some((
                        f.as_str()?.to_owned(),
                        e.as_int()?,
                        o.as_int(),
                        x.as_int()?,
                        d.as_str()?.to_owned(),
                    )),
                    _ => None,
                })
                .collect()
        })
        .unwrap_or_default()
}

fn input_rows(parts: &[p8::Value]) -> Vec<(String, String)> {
    parts
        .get(1)
        .and_then(p8::Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(|i| match i.as_array() {
                    Some([p, d]) => Some((p.as_str()?.to_owned(), d.as_str()?.to_owned())),
                    _ => None,
                })
                .collect()
        })
        .unwrap_or_default()
}

/// The `[name, value, met]` result named `name` from the measurement blob.
fn result_row(parts: &[p8::Value], name: &str) -> Option<(String, bool)> {
    parts
        .get(4)?
        .as_array()?
        .iter()
        .find_map(|r| match r.as_array() {
            Some([n, v, m]) if n.as_str() == Some(name) => {
                Some((v.as_str()?.to_owned(), m.as_bool()?))
            }
            _ => None,
        })
}

#[test]
fn gate_layer_01_e2e() {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("clock")
        .as_nanos();
    // Left in place; tests never delete.
    let run = std::env::temp_dir().join(format!("fflayer01-e2e-{}-{nanos}", std::process::id()));
    let mut log = Log::default();

    // 1. The seeded row: Discipline, owner 31.10, threshold "no layer back-edges", one run (M0, repo), no argv field.
    let bytes = fs::read(repo().join(gates::GATES_TOML)).expect("gates.toml");
    let row = gates::parse_gates(gates::GATES_TOML, &bytes)
        .expect("gates.toml parses")
        .into_iter()
        .find(|g| g.id == GATE);
    let text = String::from_utf8_lossy(&bytes);
    let block = text
        .split("[[gate]]")
        .find(|b| b.contains(&format!("id = \"{GATE}\"")))
        .unwrap_or_default();
    let pass = row.as_ref().is_some_and(|g| {
        g.claim == ClaimType::Discipline
            && g.owner == "31.10"
            && g.threshold == "no layer back-edges"
            && g.runs == vec![GateRun::new(Milestone::M0, "repo")]
            && g.arms.is_empty()
            && g.alpha.is_none()
            && g.operating_curve.is_empty()
    }) && !block.is_empty()
        && !block.contains("argv");
    log.emit(
        "gate_row_seeded_and_scope_frozen",
        &bytes,
        "GATE-LAYER-01: Discipline, owner 31.10, threshold `no layer back-edges`, runs [(M0, repo)], no argv field",
        &none(),
        pass,
    );

    // The fixture checkout (see `REPAIRS`), so the clean run is clean.
    let root = run.join("forest");
    let (copied, repaired) = checkout(&root);
    assert!(copied > 100, "the checkout holds the tree ({copied} files)");
    let gate_dir = root.join(gates::EXPORT_DIR).join(GATE);
    let scratch = root.join(gates::controls::SCRATCH);
    let goal = ["xtask", "check-layers"];

    // 2. The Goal's command: exit 0, run 1 Pass, `findings` 0, one export whose header names BD-024, M0 and repo.
    let r = gate_record(&root, &goal);
    let id = record_id(&r.stdout).unwrap_or_default();
    let export = gate_dir.join(format!("{id}.json"));
    let export_bytes = fs::read(&export).unwrap_or_default();
    let header = p8::decode(&export_bytes).ok();
    let field = |k: &str| {
        header
            .as_ref()
            .and_then(|h| h.get(k))
            .and_then(p8::Value::as_str)
            .map(str::to_owned)
            .unwrap_or_default()
    };
    let measured = measurement(&gate_dir, &export);
    let (blob, parts) = measured.clone().unwrap_or_default();
    let pass = r.code == 0
        && r.stdout
            .contains(&format!("gate record: {GATE} run 1 Pass {id}"))
        && files(&gate_dir).len() == 1
        && field("verdict") == "Pass"
        && field("bead") == "BD-024"
        && field("milestone") == "M0"
        && field("scope") == "repo"
        && header.as_ref().and_then(|h| h.get("command")).map(strings)
            == Some(vec!["\"xtask\"".to_owned(), "\"check-layers\"".to_owned()])
        && result_row(&parts, "findings") == Some(("0".to_owned(), true));
    log.emit(
        "clean_record_pass",
        &export_bytes,
        &format!(
            "on the fixture checkout (the tree with the same-layer import statement of {repaired:?} removed, which \
             refuses 524 on the base tree with no [[edge]] row, BD-199): exit 0; `gate record: GATE-LAYER-01 run 1 \
             Pass <id>`; one export: verdict Pass, bead BD-024, M0, scope repo, command [xtask, check-layers]; \
             findings 0"
        ),
        &r,
        pass,
    );
    if !pass {
        // Diagnosis only (not a step): on a refusal run the check directly in the checkout to show what it printed;
        // without the measurement variable, so it plants no controls and step 4 still sees the recorder's one run.
        let out = Command::new(BIN)
            .arg("check-layers")
            .current_dir(&root)
            .env_remove(gates::MEASURE_ENV)
            .output()
            .expect("xtask");
        eprintln!(
            "direct check-layers in the checkout: exit {:?}\nstdout:\n{}\nstderr:\n{}",
            out.status.code(),
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
    }

    // 3. The complete §31.5 M0–M4 graph fixture checks with no finding.
    let full = result_row(&parts, "full_graph_findings");
    let thresholds = parts.get(2).map(strings).unwrap_or_default();
    log.emit(
        "full_graph_zero_findings",
        &blob,
        "results full_graph_findings 0 (met); thresholds [back_edges 0]",
        &Run {
            code: 0,
            stdout: format!("full_graph_findings {full:?}; thresholds {thresholds:?}"),
            stderr: String::new(),
        },
        full == Some(("0".to_owned(), true))
            && thresholds == vec!["[\"back_edges\",\"0\"]".to_owned()],
    );

    // 4. The seven controls, in order, each expected and observed 524 with exit 8; each digest is the BLAKE3 of the
    //    control run's retained stdout ‖ stderr log.
    let controls = control_rows(&parts);
    let runs = dirs(&scratch);
    let logs_match = runs.len() == 1
        && controls.iter().all(|(f, _, _, _, d)| {
            fs::read(runs[0].join(format!("{f}.log")))
                .is_ok_and(|b| gates::hex(&blake3::hash_bytes(&b).0) == *d)
        });
    let shape: Vec<(String, i128, Option<i128>, i128)> = controls
        .iter()
        .map(|(f, e, o, x, _)| (f.clone(), *e, *o, *x))
        .collect();
    let want: Vec<(String, i128, Option<i128>, i128)> = CONTROLS
        .iter()
        .map(|f| ((*f).to_owned(), 524, Some(524), 8))
        .collect();
    log.emit(
        "controls_observe_524",
        &blob,
        "controls [layer-qualified-back-edge, layer-alias-reexport, layer-cargo-cycle, layer-reverse-regime-schedule, \
         layer-reverse-schedule-value, layer-reverse-woodflow-capital, runtime-import-in-growth], each expected 524, \
         observed 524, exit 8, digest = BLAKE3 of its retained log",
        &Run {
            code: 0,
            stdout: format!("controls {shape:?}; control runs {}", runs.len()),
            stderr: String::new(),
        },
        shape == want && logs_match,
    );

    // 5. The graph is an evidence blob: an input named by its plain BLAKE3, whose derive_key("FMT-LAYERGRAPH-1") is
    //    the `layer_graph` result.
    let inputs = input_rows(&parts);
    let graph_digest = inputs
        .iter()
        .find(|(p, _)| p == layers::GATE_GRAPH)
        .map(|(_, d)| d.clone())
        .unwrap_or_default();
    let graph_bytes = fs::read(gate_dir.join("blobs").join(&graph_digest)).unwrap_or_default();
    let bound = result_row(&parts, "layer_graph");
    let pass = !graph_bytes.is_empty()
        && gates::hex(&blake3::hash_bytes(&graph_bytes).0) == graph_digest
        && bound == Some((layers::graph_digest(&graph_bytes).to_hex(), true))
        && fs::read(root.join(layers::GATE_GRAPH)).is_ok_and(|b| b == graph_bytes)
        && inputs.iter().all(|(p, d)| {
            fs::read(root.join(p)).is_ok_and(|b| gates::hex(&blake3::hash_bytes(&b).0) == *d)
                && gate_dir.join("blobs").join(d).is_file()
        });
    log.emit(
        "layer_graph_blob_bound",
        &graph_bytes,
        "the graph blob docs/delivery/gates/GATE-LAYER-01/blobs/<BLAKE3> exists, its plain BLAKE3 names it, and \
         derive_key(\"FMT-LAYERGRAPH-1\") of its bytes is the layer_graph result",
        &Run {
            code: 0,
            stdout: format!(
                "input {} -> {graph_digest}; layer_graph {bound:?}; inputs {inputs:?}",
                layers::GATE_GRAPH
            ),
            stderr: String::new(),
        },
        pass,
    );

    // 6. Every Cargo target of every member of each configured workspace appears with "default" and "all".
    let graph = p8::decode(&graph_bytes).ok();
    let targets: BTreeSet<(String, String, String, String)> = graph
        .as_ref()
        .and_then(|g| g.get("targets"))
        .and_then(p8::Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(|t| {
                    let s = |k: &str| t.get(k).and_then(p8::Value::as_str).map(str::to_owned);
                    Some((s("crate")?, s("features")?, s("kind")?, s("target")?))
                })
                .collect()
        })
        .unwrap_or_default();
    let members = layers::packages(&root).unwrap_or_default();
    let mut kinds = BTreeSet::new();
    let mut missing = Vec::new();
    for p in &members {
        for t in &p.targets {
            kinds.insert(t.kind.name().to_owned());
            for f in ["default", "all"] {
                let key = (
                    p.name.clone(),
                    f.to_owned(),
                    t.kind.name().to_owned(),
                    t.name.clone(),
                );
                if !targets.contains(&key) {
                    missing.push(key);
                }
            }
        }
    }
    let graph_kinds: BTreeSet<String> = targets.iter().map(|t| t.2.clone()).collect();
    log.emit(
        "layer_graph_has_all_target_kinds_and_feature_sets",
        &graph_bytes,
        "every target of every main and ingest member (lib, bin, test, bench, example, custom-build where present) at \
         both \"default\" and \"all\"; the graph's kinds are the workspaces' kinds",
        &Run {
            code: 0,
            stdout: format!(
                "{} members; kinds {kinds:?}; {} graph targets; missing {missing:?}",
                members.len(),
                targets.len()
            ),
            stderr: String::new(),
        },
        !members.is_empty()
            && missing.is_empty()
            && graph_kinds == kinds
            && ["lib", "bin", "test"].iter().all(|k| kinds.contains(*k))
            && targets.len() == 2 * members.iter().map(|p| p.targets.len()).sum::<usize>(),
    );

    // 7. A check that writes no measurement document refuses 240 and writes no export.
    let blobs_before = files(&gate_dir.join("blobs")).len();
    let r = gate_record(&root, &["true"]);
    log.emit(
        "missing_measure_doc_refuses_240",
        b"true",
        "nonzero exit, FFOREST-REF-240, still one export and no new blob",
        &r,
        r.code != 0
            && r.stderr.contains("FFOREST-REF-240")
            && files(&gate_dir).len() == 1
            && files(&gate_dir.join("blobs")).len() == blobs_before,
    );

    // 8. Metamorphic: the exact re-run at the same commit reproduces outputs and measurements (the same layer_graph
    //    digest), so it is a duplicate: the existing id is printed and no file is added.
    let r = gate_record(&root, &goal);
    let pass = r.code == 0
        && !id.is_empty()
        && r.stdout
            .contains(&format!("{GATE} duplicate of exported record {id}"))
        && files(&gate_dir).len() == 1
        && files(&gate_dir.join("blobs")).len() == blobs_before
        && fs::read(&export).is_ok_and(|b| b == export_bytes)
        && measurement(&gate_dir, &export) == measured
        && fs::read(root.join(layers::GATE_GRAPH)).is_ok_and(|b| b == graph_bytes);
    log.emit(
        "rerun_same_commit_not_rewritten",
        &export_bytes,
        "exit 0, `duplicate of exported record <id>`, no new export or blob, export bytes and graph unchanged",
        &r,
        pass,
    );

    // 9. `xtask gate verify` passes on the export.
    let r = xtask(&["gate".into(), "verify".into(), export.display().to_string()]);
    log.emit(
        "gate_verify_passes",
        &export_bytes,
        "exit 0",
        &r,
        r.code == 0,
    );

    // 10–11. `xtask check-close-reasons` accepts `gate=<id>` closing external_ref BD-024 on a fixture JSONL; the same
    //        reason on another bead's row refuses 240.
    let line = |br: &str, bead: &str| {
        let doc = p8::Value::object([
            (
                "close_reason",
                p8::Value::str(format!("gate={id} GATE-LAYER-01 M0 record")),
            ),
            ("external_ref", p8::Value::str(bead)),
            ("id", p8::Value::str(br)),
            ("status", p8::Value::str("closed")),
        ]);
        String::from_utf8(p8::encode(&doc).expect("encode")).expect("utf8") + "\n"
    };
    let close = |text: &str, name: &str| {
        let jsonl = run.join(name);
        fs::write(&jsonl, text).expect("jsonl");
        xtask(&[
            "check-close-reasons".into(),
            "--root".into(),
            root.display().to_string(),
            "--issues".into(),
            jsonl.display().to_string(),
        ])
    };
    let own = line("ff-bd-024-mhi", "BD-024");
    let r = close(&own, "own.jsonl");
    log.emit(
        "close_reason_accepted",
        own.as_bytes(),
        "exit 0: pass ff-bd-024-mhi (BD-024): gate GATE-LAYER-01 M0 repo run 1 Pass",
        &r,
        r.code == 0
            && r.stdout
                .contains("pass ff-bd-024-mhi (BD-024): gate GATE-LAYER-01 M0 repo run 1 Pass"),
    );
    let other = line("ff-bd-023-6o1", "BD-023");
    let r = close(&other, "other.jsonl");
    log.emit(
        "close_reason_wrong_bead_refuses_240",
        other.as_bytes(),
        "exit 8: FFOREST-REF-240 GateRecordRejected naming ff-bd-023-6o1 (BD-023)",
        &r,
        r.code == 8
            && r.stderr
                .contains("FFOREST-REF-240 GateRecordRejected: ff-bd-023-6o1 (BD-023): "),
    );

    assert!(
        log.failed.is_empty(),
        "failed steps:\n{}",
        log.failed.join("\n")
    );
}

/// The loud path of [`REPAIRS`]: a tree without the statement (BD-199 fixed) fails the e2e with the maintainer's
/// instruction instead of silently recording a checkout nobody needs to edit.
#[test]
#[should_panic(expected = "REPAIRS is stale")]
fn repairs_fail_loudly_once_the_statement_is_gone() {
    let (rel, statement, replacement) = REPAIRS[0];
    let fixed = fs::read_to_string(repo().join(rel))
        .expect("the repaired file")
        .replace(statement, "");
    repair(rel, &fixed, statement, replacement);
}
