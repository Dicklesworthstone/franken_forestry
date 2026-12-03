//! Shared scaffolding of the gate-run e2e tests (BD-025 gate_contract_01_e2e, BD-026 gate_reg_01_e2e): the real xtask
//! binary, a fixture checkout of this repository committed into a fresh repository with a fixture hosts.toml row, the
//! recorder's export and measurement blob decoded, the step log, and check-close-reasons on a fixture JSONL. Each test
//! uses a subset, hence `dead_code` is allowed here.
#![allow(dead_code)]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use xtask::gates;
use xtask::{drift, p8, planted, sha256};

pub const BIN: &str = env!("CARGO_BIN_EXE_xtask");
pub const HOST: &str = "e2e-build";

pub fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// A fresh directory under the system temp dir, named for `tag`; left in place (tests never delete).
pub fn run_dir(tag: &str) -> PathBuf {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("clock")
        .as_nanos();
    std::env::temp_dir().join(format!("{tag}-{}-{nanos}", std::process::id()))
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

/// A process run (or a step's computed observation, with code 0).
pub struct Run {
    pub code: i32,
    pub stdout: String,
    pub stderr: String,
}

pub fn none() -> Run {
    observed(String::new())
}

/// A step's observation that is not a process run.
pub fn observed(stdout: String) -> Run {
    Run {
        code: 0,
        stdout,
        stderr: String::new(),
    }
}

/// PATH with the built xtask's directory first, so a recorded argv `xtask check-…` runs this build.
fn path_with_xtask() -> std::ffi::OsString {
    let dir = Path::new(BIN).parent().expect("bin dir").to_path_buf();
    let rest = std::env::var_os("PATH").unwrap_or_default();
    std::env::join_paths(std::iter::once(dir).chain(std::env::split_paths(&rest))).expect("PATH")
}

fn run(cmd: &mut Command) -> Run {
    let out = cmd.output().expect("xtask");
    Run {
        code: out.status.code().unwrap_or(-1),
        stdout: String::from_utf8_lossy(&out.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&out.stderr).into_owned(),
    }
}

/// `xtask <args>` with the fixture host and no measurement variable.
pub fn xtask(args: &[String]) -> Run {
    run(Command::new(BIN)
        .args(args)
        .env(gates::HOST_ENV, HOST)
        .env("PATH", path_with_xtask())
        .env_remove(gates::MEASURE_ENV))
}

/// `xtask <check>` in `dir` with `FFOREST_GATE_MEASURE` set to `doc`: the check as the recorder runs it, without the
/// recorder (for a tree it would refuse as dirty).
pub fn measure_in(dir: &Path, check: &str, doc: &Path) -> Run {
    run(Command::new(BIN)
        .arg(check)
        .current_dir(dir)
        .env("PATH", path_with_xtask())
        .env(gates::MEASURE_ENV, doc))
}

/// `xtask gate record <gate> --milestone M0 --scope repo --bead <bead> --repo <root> -- <check…>`.
pub fn gate_record(root: &Path, gate: &str, bead: &str, check: &[&str]) -> Run {
    let mut args: Vec<String> = [
        "gate",
        "record",
        gate,
        "--milestone",
        "M0",
        "--scope",
        "repo",
        "--bead",
        bead,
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
pub fn record_id(stdout: &str) -> Option<String> {
    stdout
        .split_whitespace()
        .find(|w| w.len() == 64 && w.bytes().all(|b| b.is_ascii_hexdigit()))
        .map(str::to_owned)
}

fn entries(dir: &Path, want_dir: bool) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| if want_dir { p.is_dir() } else { p.is_file() })
        .collect();
    out.sort();
    out
}

pub fn files(dir: &Path) -> Vec<PathBuf> {
    entries(dir, false)
}

pub fn dirs(dir: &Path) -> Vec<PathBuf> {
    entries(dir, true)
}

/// The step log: one `<marker> <json>` line per step on stdout, which the e2e script collects into its ndjson.
pub struct Log {
    marker: &'static str,
    bead: &'static str,
    pub failed: Vec<String>,
}

impl Log {
    pub fn new(marker: &'static str, bead: &'static str) -> Self {
        Self {
            marker,
            bead,
            failed: Vec::new(),
        }
    }

    pub fn emit(&mut self, step: &str, input: &[u8], expected: &str, r: &Run, pass: bool) {
        println!(
            "{} {{\"ts\":{},\"bead\":{},\"step\":{},\"input_sha256\":\"{}\",\"expected\":{},\"observed\":{},\
             \"verdict\":\"{}\",\"exit_code\":{}}}",
            self.marker,
            json_str(&timestamp()),
            json_str(self.bead),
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

    /// Fail the test when any step failed, listing them.
    pub fn finish(&self) {
        assert!(
            self.failed.is_empty(),
            "failed steps:\n{}",
            self.failed.join("\n")
        );
    }
}

/// The working tree's files: `git ls-files` (tracked plus untracked-unignored) where there is a repository, else every
/// file; less `target` directories, hidden top-level directories other than `.github` (tool state, a build runner's
/// scratch) and `e2e/logs/`. Unlike a planted scratch tree it keeps `tests/planted/`, which the controls read.
pub fn tree_files(root: &Path) -> Vec<String> {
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
    out.dedup();
    out
}

/// The fixture checkout: this repository's tree as it is (large files hard-linked as `planted::copy_tree` does) with a
/// fixture hosts.toml row for the running machine (`# e2e fixture hosts (<bead>)`), committed into a fresh repository
/// on `main`. Prior committed exports under `docs/delivery/gates/` are omitted so a gate-recording e2e tests run 1
/// cleanly even after the real M0 records land. Returns the file count.
pub fn checkout(at: &Path, bead: &str) -> usize {
    checkout_inner(at, bead, false)
}

/// Like [`checkout`], keeping `docs/delivery/gates/` (for `wp00_exit_e2e` whose `xtask ci` verifies closed gate beads).
pub fn checkout_with_gates(at: &Path, bead: &str) -> usize {
    checkout_inner(at, bead, true)
}

fn checkout_inner(at: &Path, bead: &str, keep_gates: bool) -> usize {
    let src = repo();
    let mut n = 0;
    for rel in tree_files(&src) {
        if !keep_gates && rel.starts_with("docs/delivery/gates/") {
            continue;
        }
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
            "# e2e fixture hosts ({bead}): one build row for the running machine\n\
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

/// A string field of an export's P-8 header.
pub fn header_field(header: Option<&p8::Value>, key: &str) -> String {
    header
        .and_then(|h| h.get(key))
        .and_then(p8::Value::as_str)
        .map(str::to_owned)
        .unwrap_or_default()
}

/// The decoded measurement blob `["measurements", inputs, thresholds, controls, results]` an export names.
pub fn measurement(gate_dir: &Path, export: &Path) -> Option<(Vec<u8>, Vec<p8::Value>)> {
    let hash = p8::decode(&fs::read(export).ok()?)
        .ok()?
        .get("measurements")?
        .as_str()?
        .to_owned();
    let bytes = fs::read(gate_dir.join("blobs").join(hash)).ok()?;
    let parts = p8::decode(&bytes).ok()?.as_array()?.to_vec();
    Some((bytes, parts))
}

/// Each element of a P-8 array as its canonical text.
pub fn strings(v: &p8::Value) -> Vec<String> {
    v.as_array()
        .map(|items| {
            items
                .iter()
                .map(|x| String::from_utf8(p8::encode(x).expect("encode")).expect("utf8"))
                .collect()
        })
        .unwrap_or_default()
}

/// A control row of the measurement blob: (fixture, expected, observed, exit, digest hex).
pub type ControlRow = (String, i128, Option<i128>, i128, String);

pub fn control_rows(parts: &[p8::Value]) -> Vec<ControlRow> {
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

/// The (path, plain BLAKE3 hex) input rows of the measurement blob.
pub fn input_rows(parts: &[p8::Value]) -> Vec<(String, String)> {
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
pub fn result_row(parts: &[p8::Value], name: &str) -> Option<(String, bool)> {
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

/// The control rows' digests each equal the BLAKE3 of the retained `<fixture>.log` in the one control run directory
/// under `<root>/target/gate-controls/`.
pub fn control_logs_match(root: &Path, controls: &[ControlRow]) -> (usize, bool) {
    let runs = dirs(&root.join(gates::controls::SCRATCH));
    let ok = runs.len() == 1
        && controls.iter().all(|(f, _, _, _, d)| {
            fs::read(runs[0].join(format!("{f}.log")))
                .is_ok_and(|b| gates::hex(&xtask::blake3::hash_bytes(&b).0) == *d)
        });
    (runs.len(), ok)
}

/// One tracker line closing br row `br` (external_ref `bead`) with `gate=<id>`.
pub fn close_line(id: &str, gate: &str, br: &str, bead: &str) -> String {
    let doc = p8::Value::object([
        (
            "close_reason",
            p8::Value::str(format!("gate={id} {gate} M0 record")),
        ),
        ("external_ref", p8::Value::str(bead)),
        ("id", p8::Value::str(br)),
        ("status", p8::Value::str("closed")),
    ]);
    String::from_utf8(p8::encode(&doc).expect("encode")).expect("utf8") + "\n"
}

/// `xtask check-close-reasons --root <root> --issues <run>/<name>` over `text`.
pub fn close(root: &Path, run: &Path, text: &str, name: &str) -> Run {
    let jsonl = run.join(name);
    fs::write(&jsonl, text).expect("jsonl");
    xtask(&[
        "check-close-reasons".into(),
        "--root".into(),
        root.display().to_string(),
        "--issues".into(),
        jsonl.display().to_string(),
    ])
}
