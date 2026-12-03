//! BD-023 e2e: GATE-SCOPE-01 through the real recorder. On a fixture checkout of this repository (its clean tree
//! committed into a fresh repository, with a fixture `registries/hosts.toml` row for the running machine), the Goal's
//! command `xtask gate record GATE-SCOPE-01 --milestone M0 --scope repo --bead BD-023 -- xtask check-allowlist` (argv[0]
//! `xtask` found on PATH) exits 0 with a Pass export whose measurement binds 0 members, crate directories, bins and
//! verbs outside the M0 row, 11 main crates against the cap of 12 and xtask as Tooling, and five planted controls
//! (early-carbon, m3-verb-handler, unlisted-bin, github-workflows, early-authd) each observing FFOREST-REF-523 with exit
//! 8, their digests the BLAKE3 of the retained control logs; a check that writes no measurement document refuses 240;
//! the exact re-run is a duplicate; `xtask gate verify` passes; `xtask check-close-reasons` accepts `gate=<id>` closing
//! external_ref BD-023 and refuses it on another bead's row. Each step prints one `SCOPE01-E2E <json>` line; `bash
//! e2e/gate_scope_01.sh` collects them into `${E2E_LOG_DIR:-target/e2e}/gate_scope_01.ndjson`. `input_sha256` is the
//! SHA-256 of the bytes under test.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use xtask::gates::{self, ClaimType, GateRun, Milestone};
use xtask::{blake3, drift, p8, planted, sha256};

const BIN: &str = env!("CARGO_BIN_EXE_xtask");
const HOST: &str = "e2e-build";
const GATE: &str = "GATE-SCOPE-01";
const CONTROLS: [&str; 5] = [
    "early-carbon",
    "m3-verb-handler",
    "unlisted-bin",
    "github-workflows",
    "early-authd",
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

/// PATH with the built xtask's directory first, so the recorded argv is the Goal's `xtask check-allowlist`.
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
        "BD-023",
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
            "SCOPE01-E2E {{\"ts\":{},\"bead\":\"BD-023\",\"step\":{},\"input_sha256\":\"{}\",\"expected\":{},\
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
                && !p.starts_with("docs/delivery/gates/")
                && root.join(p).is_file()
        })
        .collect();
    out.sort();
    out.dedup();
    out
}

/// The fixture checkout: this repository's tree as it is (large files hard-linked as `planted::copy_tree` does) with a
/// fixture hosts.toml row for the running machine, committed into a fresh repository on `main`. Returns the file
/// count.
fn checkout(at: &Path) -> usize {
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
    planted::replace_file(
        &at.join(gates::HOSTS_TOML),
        format!(
            "# e2e fixture hosts (BD-023): one build row for the running machine\n\
             [[host]]\nid = \"{HOST}\"\nkind = \"build\"\nos = \"{}\"\narch = \"{}\"\n",
            std::env::consts::OS,
            std::env::consts::ARCH
        )
        .as_bytes(),
    )
    .expect("hosts.toml");
    planted::commit_all(at, true, "e2e: the working tree, fixture hosts")
        .expect("commit the checkout");
    n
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

#[test]
fn gate_scope_01_e2e() {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("clock")
        .as_nanos();
    // Left in place; tests never delete.
    let run = std::env::temp_dir().join(format!("ffscope01-e2e-{}-{nanos}", std::process::id()));
    let mut log = Log::default();

    // 1. The seeded row: Discipline, owner 31.10, threshold "allowlist check", one run (M0, repo), no argv field.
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
            && g.threshold == "allowlist check"
            && g.runs == vec![GateRun::new(Milestone::M0, "repo")]
            && g.arms.is_empty()
            && g.alpha.is_none()
            && g.operating_curve.is_empty()
    }) && !block.is_empty()
        && !block.contains("argv");
    log.emit(
        "gate_row_seeded_and_scope_frozen",
        &bytes,
        "GATE-SCOPE-01: Discipline, owner 31.10, threshold `allowlist check`, runs [(M0, repo)], no argv field",
        &none(),
        pass,
    );

    // The fixture checkout: the tree as it is.
    let root = run.join("forest");
    let copied = checkout(&root);
    assert!(copied > 100, "the checkout holds the tree ({copied} files)");
    let gate_dir = root.join(gates::EXPORT_DIR).join(GATE);
    let scratch = root.join(gates::controls::SCRATCH);
    let goal = ["xtask", "check-allowlist"];

    // 2. The Goal's command: exit 0, run 1 Pass, one export whose header names BD-023, M0 and scope repo.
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
    let pass = r.code == 0
        && r.stdout
            .contains(&format!("gate record: {GATE} run 1 Pass {id}"))
        && files(&gate_dir).len() == 1
        && field("verdict") == "Pass"
        && field("bead") == "BD-023"
        && field("milestone") == "M0"
        && field("scope") == "repo"
        && header.as_ref().and_then(|h| h.get("command")).map(strings)
            == Some(vec![
                "\"xtask\"".to_owned(),
                "\"check-allowlist\"".to_owned(),
            ]);
    log.emit(
        "clean_record_pass",
        &export_bytes,
        "on the fixture checkout (the tree as it is): exit 0; `gate record: GATE-SCOPE-01 run 1 Pass <id>`; one export: \
         verdict Pass, bead BD-023, M0, scope repo, command [xtask, check-allowlist]",
        &r,
        pass,
    );
    if !pass {
        // Diagnosis only (not a step): the recorder keeps the check's output in its outputs blob, so on a refusal run
        // the check directly in the checkout to show what it printed; without the measurement variable, so it plants
        // no controls and step 4 still sees the recorder's one run.
        let out = Command::new(BIN)
            .arg("check-allowlist")
            .current_dir(&root)
            .env_remove(gates::MEASURE_ENV)
            .output()
            .expect("xtask");
        eprintln!(
            "direct check-allowlist in the checkout: exit {:?}\nstdout:\n{}\nstderr:\n{}",
            out.status.code(),
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
    }

    // 3. The measurement: the four outside counts 0, main_crates 11 against max_main_crates 12, xtask Tooling; each
    //    input is stored under its plain BLAKE3.
    let measured = measurement(&gate_dir, &export);
    let (blob, parts) = measured.clone().unwrap_or_default();
    let results = parts.get(4).map(strings).unwrap_or_default();
    let thresholds = parts.get(2).map(strings).unwrap_or_default();
    let want_results: Vec<String> = [
        "[\"members_outside\",\"0\",true]",
        "[\"crate_dirs_outside\",\"0\",true]",
        "[\"bins_outside\",\"0\",true]",
        "[\"verbs_outside\",\"0\",true]",
        "[\"main_crates\",\"11\",true]",
        "[\"xtask_kind\",\"Tooling\",true]",
    ]
    .map(str::to_owned)
    .to_vec();
    let want_thresholds: Vec<String> = [
        "[\"outside_allowlist\",\"0\"]",
        "[\"max_main_crates\",\"12\"]",
    ]
    .map(str::to_owned)
    .to_vec();
    let inputs: Vec<(String, String)> = parts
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
        .unwrap_or_default();
    let inputs_hold = !inputs.is_empty()
        && inputs.iter().all(|(p, d)| {
            fs::read(root.join(p)).is_ok_and(|b| gates::hex(&blake3::hash_bytes(&b).0) == *d)
                && gate_dir.join("blobs").join(d).is_file()
        })
        && [
            "Cargo.toml",
            "ingest/Cargo.toml",
            "registries/allowlist.toml",
            "registries/verbs.toml",
        ]
        .iter()
        .all(|p| inputs.iter().any(|(q, _)| q == p));
    log.emit(
        "measure_results_m0",
        &blob,
        "results members/crate_dirs/bins/verbs outside 0, main_crates 11, xtask_kind Tooling (all met); thresholds \
         outside_allowlist 0, max_main_crates 12; inputs include the allowlist, verbs.toml and the workspace \
         manifests, each blob its plain BLAKE3",
        &Run {
            code: 0,
            stdout: format!("results {results:?}; thresholds {thresholds:?}; inputs {inputs:?}"),
            stderr: String::new(),
        },
        results == want_results && thresholds == want_thresholds && inputs_hold,
    );

    // 4. The five controls, in order, each expected and observed 523 with exit 8; each digest is the BLAKE3 of the
    //    control run's retained stdout ‖ stderr log.
    let controls: Vec<(String, i128, Option<i128>, i128, String)> = parts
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
        .unwrap_or_default();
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
        .map(|f| ((*f).to_owned(), 523, Some(523), 8))
        .collect();
    log.emit(
        "controls_observe_523",
        &blob,
        "controls [early-carbon, m3-verb-handler, unlisted-bin, github-workflows, early-authd], each expected 523, \
         observed 523, exit 8, digest = BLAKE3 of its retained log",
        &Run {
            code: 0,
            stdout: format!("controls {shape:?}; control runs {}", runs.len()),
            stderr: String::new(),
        },
        shape == want && logs_match,
    );

    // 5. A check that writes no measurement document refuses 240 and writes no export.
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

    // 6. Metamorphic: the exact re-run at the same commit reproduces outputs and measurements, so it is a duplicate:
    //    the existing id is printed and no file is added.
    let r = gate_record(&root, &goal);
    let pass = r.code == 0
        && !id.is_empty()
        && r.stdout
            .contains(&format!("{GATE} duplicate of exported record {id}"))
        && files(&gate_dir).len() == 1
        && files(&gate_dir.join("blobs")).len() == blobs_before
        && fs::read(&export).is_ok_and(|b| b == export_bytes)
        && measurement(&gate_dir, &export) == measured;
    log.emit(
        "rerun_same_commit_not_rewritten",
        &export_bytes,
        "exit 0, `duplicate of exported record <id>`, no new export or blob, export bytes unchanged",
        &r,
        pass,
    );

    // 7. `xtask gate verify` passes on the export.
    let r = xtask(&["gate".into(), "verify".into(), export.display().to_string()]);
    log.emit(
        "gate_verify_passes",
        &export_bytes,
        "exit 0",
        &r,
        r.code == 0,
    );

    // 8–9. `xtask check-close-reasons` accepts `gate=<id>` closing external_ref BD-023 on a fixture JSONL; the same
    //      reason on another bead's row refuses 240 (the record is BD-023's own evidence only).
    let line = |br: &str, bead: &str| {
        let doc = p8::Value::object([
            (
                "close_reason",
                p8::Value::str(format!("gate={id} GATE-SCOPE-01 M0 record")),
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
    let own = line("ff-bd-023-6o1", "BD-023");
    let r = close(&own, "own.jsonl");
    log.emit(
        "close_reason_accepted",
        own.as_bytes(),
        "exit 0: pass ff-bd-023-6o1 (BD-023): gate GATE-SCOPE-01 M0 repo run 1 Pass",
        &r,
        r.code == 0
            && r.stdout
                .contains("pass ff-bd-023-6o1 (BD-023): gate GATE-SCOPE-01 M0 repo run 1 Pass"),
    );
    let other = line("ff-bd-024-mhi", "BD-024");
    let r = close(&other, "other.jsonl");
    log.emit(
        "close_reason_wrong_bead_refuses_240",
        other.as_bytes(),
        "exit 8: FFOREST-REF-240 GateRecordRejected naming ff-bd-024-mhi (BD-024)",
        &r,
        r.code == 8
            && r.stderr
                .contains("FFOREST-REF-240 GateRecordRejected: ff-bd-024-mhi (BD-024): "),
    );

    assert!(
        log.failed.is_empty(),
        "failed steps:\n{}",
        log.failed.join("\n")
    );
    let _ = fs::remove_dir_all(&run);
}
