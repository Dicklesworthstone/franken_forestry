//! `xtask ci` (§31.10, ADR-SCOPE-05; BD-021, layer T): the single entry point that runs every registered check in
//! the B3D-WP-00-22 order on a clean checkout of one full commit and writes the FMT-CIRECEIPT-1 run receipt as a git
//! note under `refs/notes/fforest-ci`.
//!
//! The check table: one row per registered check, with its subcommand, the bead that registers it (the column that
//! orders `xtask ci`), its argv, and the artifacts it produces and consumes in the B3D-WP-00-26 forms (an FMT id,
//! `reg:<stem>` or `bin:<name>`). `xtask check-artifacts` (BD-626) counts a check's declarations as its registering
//! bead's; each later check adds its row in the bead that registers it. A row's argv is `xtask` arguments, or a whole
//! `cargo …` command line when it starts with `cargo` (B3D-WP-08-03's `wp08-*` steps).
//!
//! `xtask ci` refuses FFOREST-REF-240 (exit 8, no receipt) unless `git status --porcelain` is empty, the files equal
//! HEAD's tree, and `$FFOREST_HOST` names a `registries/hosts.toml` row whose os and arch are the running machine's.
//! It then runs every step, even after a failure: the three §31.10 gate checks, the other registered checks by
//! registering bead ([`order`]), `cargo test --locked` in each configured workspace (§30.5 order; one closure each),
//! and `xtask planted` last. The run exits with the first failing step's exit (1, a signal or a spawn failure exits
//! 8; never 1) and 0 when every step passes. Each step's stdout and stderr are kept under `target/ci/<commit>/run-<n>-<host>/`.
//! The receipt (a header binding commit, tree, argv, toolchain, Cargo.lock SHA-256, xtask SHA-256 and host; one line
//! per step; a closing line with the exit, the failing steps and each closure's UTC start and end) is appended to the
//! commit's note, so the receipts of several hosts for one commit sit in one note and never enter the tree.
//! `xtask ci compare <commit>` requires both registered roles at that commit and agreement on every bound
//! field except host and the closure timings;
//! `xtask ci verify-receipt <old> <new>` is the default branch's pre-receive gate.
//!
//! Before any step, `xtask ci` builds the checkout's canonical xtask ([`build_xtask`]: no debug info, stripped, no
//! incremental state, fixed rustflags, so the bytes do not depend on the checkout or target path) and runs every xtask
//! step with it; the header binds that binary's SHA-256. `verify-receipt` rebuilds it at each commit ([`rebuild_at`],
//! from a `git archive` export) and requires the digest of a same-platform, same-toolchain receipt to match.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use crate::gates::{self, GateError, GitObjectId};
use crate::runtime_ids::WORKSPACES;
use crate::{p8, planted, sha256};

/// One registered check.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CiStep {
    /// The `xtask` subcommand.
    pub name: &'static str,
    /// The plan id of the registering bead (`BD-005`).
    pub bead: &'static str,
    pub argv: &'static [&'static str],
    pub produces: &'static [&'static str],
    pub consumes: &'static [&'static str],
}

/// The registered checks, in ascending order of registering bead.
pub const CHECKS: &[CiStep] = &[
    CiStep {
        name: "check-names",
        bead: "BD-002",
        argv: &["check-names"],
        produces: &[],
        consumes: &["FMT-ALLOW-1"],
    },
    CiStep {
        name: "check-contracts",
        bead: "BD-003",
        argv: &["check-contracts"],
        produces: &[],
        consumes: &["FMT-ALLOW-1", "reg:refusals"],
    },
    CiStep {
        name: "check-allowlist",
        bead: "BD-004",
        argv: &["check-allowlist"],
        produces: &[],
        consumes: &["FMT-ALLOW-1"],
    },
    CiStep {
        name: "check-layers",
        bead: "BD-005",
        argv: &["check-layers"],
        produces: &["FMT-LAYERGRAPH-1"],
        consumes: &["FMT-LAYER-1"],
    },
    CiStep {
        name: "check-refusals",
        bead: "BD-006",
        argv: &["check-refusals"],
        produces: &[],
        consumes: &["reg:refusals"],
    },
    CiStep {
        name: "check-registries",
        bead: "BD-008",
        argv: &["check-registries"],
        produces: &[],
        consumes: &["FMT-ALLOW-1", "FMT-GATE-1", "reg:refusals"],
    },
    CiStep {
        name: "check-close-reasons",
        bead: "BD-009",
        argv: &["check-close-reasons"],
        produces: &[],
        consumes: &["FMT-GATE-1", "FMT-GATEREC-1"],
    },
    CiStep {
        name: "check-stack",
        bead: "BD-010",
        argv: &["check-stack"],
        produces: &[],
        consumes: &["FMT-STACK-1"],
    },
    CiStep {
        name: "check-runtime-ids",
        bead: "BD-011",
        argv: &["check-runtime-ids"],
        produces: &[],
        consumes: &["FMT-STACK-1"],
    },
    CiStep {
        name: "check-pins",
        bead: "BD-012",
        argv: &["check-pins"],
        produces: &[],
        consumes: &["FMT-STACK-1"],
    },
    CiStep {
        name: "check-features",
        bead: "BD-012",
        argv: &["check-features"],
        produces: &[],
        consumes: &[],
    },
    CiStep {
        name: "check-caps",
        bead: "BD-013",
        argv: &["check-caps"],
        produces: &[],
        consumes: &["FMT-LAYER-1", "FMT-STACK-1"],
    },
    CiStep {
        name: "check-deny",
        bead: "BD-014",
        argv: &["check-deny"],
        produces: &[],
        consumes: &["FMT-STACK-1"],
    },
    CiStep {
        name: "check-licences",
        bead: "BD-015",
        argv: &["check-licences"],
        produces: &[],
        consumes: &["FMT-STACK-1"],
    },
    CiStep {
        name: "check-crossings",
        bead: "BD-016",
        argv: &["check-crossings"],
        produces: &[],
        consumes: &["FMT-CROSS-1", "FMT-STACK-1"],
    },
    CiStep {
        name: "check-formats",
        bead: "BD-016",
        argv: &["check-formats"],
        produces: &[],
        consumes: &[],
    },
    CiStep {
        name: "check-lifts",
        bead: "BD-017",
        argv: &["check-lifts"],
        produces: &[],
        consumes: &["FMT-LIFT-1", "FMT-STACK-1"],
    },
    CiStep {
        name: "check-verbs",
        bead: "BD-018",
        argv: &["check-verbs", "--static"],
        produces: &[],
        consumes: &["FMT-VERBS-1", "FMT-ALLOW-1", "reg:refusals"],
    },
    CiStep {
        name: "check-claims",
        bead: "BD-032",
        argv: &["check-claims"],
        produces: &[],
        consumes: &["FMT-LAYER-1"],
    },
    CiStep {
        name: "check-dry-run",
        bead: "BD-306",
        argv: &["check-dry-run"],
        produces: &[],
        consumes: &["FMT-VERBS-1"],
    },
    CiStep {
        name: "check-mcp-clusters",
        bead: "BD-312",
        argv: &["check-mcp-clusters"],
        produces: &[],
        consumes: &["FMT-VERBS-1", "FMT-ALLOW-1"],
    },
    CiStep {
        name: "check-parity",
        bead: "BD-320",
        argv: &["check-parity", "--allowlist", "M0", "--allowlist", "M1"],
        produces: &[],
        consumes: &["FMT-VERBS-1", "FMT-ALLOW-1", "reg:refusals"],
    },
    CiStep {
        name: "check-partners",
        bead: "BD-620",
        argv: &["check-partners"],
        produces: &["reg:partners"],
        consumes: &[],
    },
    CiStep {
        name: "check-artifacts",
        bead: "BD-626",
        argv: &["check-artifacts"],
        produces: &[],
        consumes: &[],
    },
    CiStep {
        name: "check-programs",
        bead: "BD-635",
        argv: &["check-programs"],
        produces: &["reg:programs"],
        consumes: &[],
    },
];

/// The three §31.10 gate checks, which `xtask ci` runs first (B3D-WP-00-22).
pub const GATE_CHECKS: [&str; 3] = ["check-allowlist", "check-layers", "check-contracts"];

/// `xtask ci` steps 1–2 in run order: the gate checks, then every other registered check by registering bead
/// (B3D-WP-00-22). `xtask planted` (BD-020) runs this order too.
pub fn order() -> Vec<&'static CiStep> {
    order_of(CHECKS)
}

/// [`order`] over any table: a later bead's row takes its bead's place (ties keep table order).
pub fn order_of(table: &[CiStep]) -> Vec<&CiStep> {
    let mut out: Vec<&CiStep> = GATE_CHECKS
        .iter()
        .filter_map(|g| table.iter().find(|c| c.name == *g))
        .collect();
    let mut rest: Vec<&CiStep> = table
        .iter()
        .filter(|c| !GATE_CHECKS.contains(&c.name))
        .collect();
    rest.sort_by_key(|c| bead_number(c.bead).unwrap_or(u32::MAX));
    out.extend(rest);
    out
}

/// The numeric part of a `BD-NNN` plan id (the table's sort key); None for any other id.
pub fn bead_number(plan_id: &str) -> Option<u32> {
    plan_id.strip_prefix("BD-")?.parse().ok()
}

// ------------------------------------------------------------------------------------------------ steps

/// The git notes ref that holds FMT-CIRECEIPT-1 receipts.
pub const NOTES_REF: &str = "refs/notes/fforest-ci";
/// Where a run keeps each step's stdout and stderr and the receipt (under `target/`, so git ignores it).
pub const RUN_DIR: &str = "target/ci";
/// Spine §S10 verification failure: every refusal here, and a failing step whose own exit is 1 or none.
pub const EXIT: u8 = 8;
/// The receipt or note could not be written or read.
pub const IO_EXIT: u8 = 5;

/// One step of a run as recorded: its name, its argv (`xtask …`, `cargo …`, or any program in a fixture) and the
/// closure whose timing it is (the `cargo test --locked` steps).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Step {
    pub name: String,
    pub argv: Vec<String>,
    pub closure: Option<String>,
}

impl Step {
    /// A check-table row as a step: `xtask <argv>`, or the row's own `cargo …` command line.
    pub fn of(c: &CiStep) -> Step {
        let argv: Vec<String> = if c.argv.first() == Some(&"cargo") {
            c.argv.iter().map(|a| (*a).to_owned()).collect()
        } else {
            std::iter::once("xtask")
                .chain(c.argv.iter().copied())
                .map(str::to_owned)
                .collect()
        };
        Step {
            name: c.name.to_owned(),
            argv,
            closure: None,
        }
    }
}

/// `xtask ci`'s steps for the tree at `root` (B3D-WP-00-22): the gate checks and the registered checks ([`order`]),
/// `cargo test --locked` in each configured workspace (a [`WORKSPACES`] row whose `Cargo.toml` exists, in §30.5
/// order; the step is that closure's timing), then `xtask planted`. `xtask schedule` (BD-627) is not a step.
pub fn steps(root: &Path) -> Vec<Step> {
    let mut out: Vec<Step> = order().into_iter().map(Step::of).collect();
    for ws in &WORKSPACES {
        if !root.join(ws.dir).join("Cargo.toml").is_file() {
            continue;
        }
        let mut argv: Vec<String> = ["cargo", "test", "--locked"].map(str::to_owned).to_vec();
        if ws.dir != "." {
            argv.push("--manifest-path".to_owned());
            argv.push(format!("{}/Cargo.toml", ws.dir));
        }
        out.push(Step {
            name: format!("cargo-test-{}", ws.name),
            argv,
            closure: Some(ws.name.to_owned()),
        });
    }
    out.push(Step {
        name: "planted".to_owned(),
        argv: vec!["xtask".to_owned(), "planted".to_owned()],
        closure: None,
    });
    out
}

/// The programs a run calls. A step whose argv starts with `xtask` runs `xtask` (the running binary in a real run;
/// the header binds its SHA-256), one starting with `cargo` runs `cargo` (`$CARGO`, else `cargo` on PATH), any other
/// its own program; `toolchain` prints the header's toolchain (`rustc --version`, run in the checkout so its
/// rust-toolchain.toml applies).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tools {
    pub xtask: PathBuf,
    pub cargo: String,
    pub toolchain: Vec<String>,
}

impl Tools {
    pub fn current() -> Result<Tools, String> {
        Ok(Tools {
            xtask: std::env::current_exe()
                .map_err(|e| format!("cannot locate the running xtask: {e}"))?,
            cargo: std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_owned()),
            toolchain: vec!["rustc".to_owned(), "--version".to_owned()],
        })
    }

    fn command(&self, argv: &[String]) -> Option<Command> {
        let (program, rest) = argv.split_first()?;
        let mut c = match program.as_str() {
            "xtask" => Command::new(&self.xtask),
            "cargo" => Command::new(&self.cargo),
            p => Command::new(p),
        };
        c.args(rest);
        Some(c)
    }

    fn step_command(&self, step: &Step, repo: &Path) -> Option<Command> {
        let mut cmd = self.command(&step.argv)?;
        if step.closure.as_deref() == Some("main")
            && step.argv.first().is_some_and(|s| s == "cargo")
        {
            // Cargo puts CARGO_TARGET_TMPDIR under build.build-dir, which on a worker
            // can be a separate volume from target-dir. Keep the disposable ledger
            // stores on the checkout filesystem, subject to normal storage admission.
            // Nested Cargo invocations build different fixtures with identical package
            // names. Resolve build-dir per workspace so they cannot reuse each other's code.
            let target = Path::new(RUN_DIR).join("tests-main");
            cmd.env("CARGO_TARGET_DIR", repo.join(&target)).env(
                "CARGO_BUILD_BUILD_DIR",
                Path::new("{workspace-root}").join(target),
            );
        }
        Some(cmd)
    }
}

// ------------------------------------------------------------------------------------------------ FMT-CIRECEIPT-1

/// FMT-CIRECEIPT-1 header line: what the receipt binds (ADR-SCOPE-05). Ids and digests are lowercase hex.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Header {
    pub commit: String,
    pub tree: String,
    pub argv: Vec<String>,
    pub toolchain: String,
    pub cargo_lock_sha256: String,
    pub xtask_sha256: String,
    pub host: String,
}

/// FMT-CIRECEIPT-1 step line: `refusal` is the first FFOREST-REF code in a failing step's stderr then stdout (null
/// on success); `exit` is -1 for a step killed by a signal or one that could not start.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StepLine {
    pub step: String,
    pub argv: Vec<String>,
    pub exit: i32,
    pub refusal: Option<u16>,
    pub stdout_sha256: String,
    pub stderr_sha256: String,
}

/// FMT-CIRECEIPT-1 closure timing: RFC 3339 UTC to the second with `Z` (timing, not identity).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Timing {
    pub closure: String,
    pub start: String,
    pub end: String,
}

/// FMT-CIRECEIPT-1 closing line: the run's exit, the failing steps in order, the closures' timings.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Close {
    pub exit: i32,
    pub failing: Vec<String>,
    pub closures: Vec<Timing>,
}

/// One FMT-CIRECEIPT-1 receipt: the header, the step lines in run order, the closing line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Receipt {
    pub header: Header,
    pub steps: Vec<StepLine>,
    pub close: Close,
}

const HEADER_KEYS: [&str; 7] = [
    "argv",
    "cargo_lock_sha256",
    "commit",
    "host",
    "toolchain",
    "tree",
    "xtask_sha256",
];
const STEP_KEYS: [&str; 6] = [
    "argv",
    "exit",
    "refusal",
    "stderr_sha256",
    "stdout_sha256",
    "step",
];
const CLOSE_KEYS: [&str; 3] = ["closures", "exit", "failing"];
const TIMING_KEYS: [&str; 3] = ["closure", "end", "start"];

/// The run's exit from its step exits: the first failing step's, except that 1 (never the run's exit), a negative
/// exit (signal, spawn failure) or one above 255 exits [`EXIT`]; 0 when every step passed.
pub fn run_exit(exits: &[i32]) -> i32 {
    match exits.iter().find(|e| **e != 0) {
        None => 0,
        Some(e) if (2..=255).contains(e) => *e,
        Some(_) => i32::from(EXIT),
    }
}

fn strs(v: &[String]) -> p8::Value {
    p8::Value::Array(v.iter().map(|s| p8::Value::str(s.as_str())).collect())
}

fn put_line(out: &mut Vec<u8>, v: &p8::Value) -> Result<(), String> {
    out.extend(p8::encode(v).map_err(|e| format!("receipt line: {e}"))?);
    out.push(b'\n');
    Ok(())
}

/// The receipt as P-8 NDJSON (keys sorted, one line each, every line ending in a newline).
pub fn encode(r: &Receipt) -> Result<Vec<u8>, String> {
    use p8::Value as V;
    let h = &r.header;
    let mut out = Vec::new();
    put_line(
        &mut out,
        &V::object([
            ("argv", strs(&h.argv)),
            ("cargo_lock_sha256", V::str(h.cargo_lock_sha256.as_str())),
            ("commit", V::str(h.commit.as_str())),
            ("host", V::str(h.host.as_str())),
            ("toolchain", V::str(h.toolchain.as_str())),
            ("tree", V::str(h.tree.as_str())),
            ("xtask_sha256", V::str(h.xtask_sha256.as_str())),
        ]),
    )?;
    for s in &r.steps {
        put_line(
            &mut out,
            &V::object([
                ("argv", strs(&s.argv)),
                ("exit", V::Int(i128::from(s.exit))),
                (
                    "refusal",
                    s.refusal.map_or(V::Null, |c| V::Int(i128::from(c))),
                ),
                ("stderr_sha256", V::str(s.stderr_sha256.as_str())),
                ("step", V::str(s.step.as_str())),
                ("stdout_sha256", V::str(s.stdout_sha256.as_str())),
            ]),
        )?;
    }
    let closures = r
        .close
        .closures
        .iter()
        .map(|t| {
            V::object([
                ("closure", V::str(t.closure.as_str())),
                ("end", V::str(t.end.as_str())),
                ("start", V::str(t.start.as_str())),
            ])
        })
        .collect();
    put_line(
        &mut out,
        &V::object([
            ("closures", V::Array(closures)),
            ("exit", V::Int(i128::from(r.close.exit))),
            ("failing", strs(&r.close.failing)),
        ]),
    )?;
    Ok(out)
}

fn keys(v: &p8::Value) -> Vec<&str> {
    v.as_object()
        .map(|o| o.keys().map(String::as_str).collect())
        .unwrap_or_default()
}

fn field_str(v: &p8::Value, k: &str) -> Result<String, String> {
    v.get(k)
        .and_then(p8::Value::as_str)
        .map(str::to_owned)
        .ok_or_else(|| format!("`{k}` is not a string"))
}

fn field_strs(v: &p8::Value, k: &str) -> Result<Vec<String>, String> {
    v.get(k)
        .and_then(p8::Value::as_array)
        .ok_or_else(|| format!("`{k}` is not an array"))?
        .iter()
        .map(|x| {
            x.as_str()
                .map(str::to_owned)
                .ok_or_else(|| format!("`{k}` holds a non-string"))
        })
        .collect()
}

fn field_i32(v: &p8::Value, k: &str) -> Result<i32, String> {
    v.get(k)
        .and_then(p8::Value::as_int)
        .and_then(|i| i32::try_from(i).ok())
        .ok_or_else(|| format!("`{k}` is not a 32-bit integer"))
}

fn is_hex(s: &str, len: usize) -> bool {
    s.len() == len
        && s.bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

fn object_id(v: &p8::Value, k: &str) -> Result<String, String> {
    let s = field_str(v, k)?;
    if (is_hex(&s, 40) || is_hex(&s, 64)) && GitObjectId::parse(&s).is_some() {
        Ok(s)
    } else {
        Err(format!("`{k}` `{s}` is not a full lowercase git object id"))
    }
}

fn digest(v: &p8::Value, k: &str) -> Result<String, String> {
    let s = field_str(v, k)?;
    if is_hex(&s, 64) {
        Ok(s)
    } else {
        Err(format!("`{k}` `{s}` is not a lowercase SHA-256"))
    }
}

/// `YYYY-MM-DDTHH:MM:SSZ` (RFC 3339 UTC to the second with `Z`).
pub fn is_utc_second(s: &str) -> bool {
    let b = s.as_bytes();
    let digits = [0, 1, 2, 3, 5, 6, 8, 9, 11, 12, 14, 15, 17, 18];
    b.len() == 20
        && digits.iter().all(|i| b[*i].is_ascii_digit())
        && [
            (4, b'-'),
            (7, b'-'),
            (10, b'T'),
            (13, b':'),
            (16, b':'),
            (19, b'Z'),
        ]
        .iter()
        .all(|(i, c)| b[*i] == *c)
}

fn header_of(v: &p8::Value) -> Result<Header, String> {
    let argv = field_strs(v, "argv")?;
    if argv.is_empty() {
        return Err("`argv` is empty".to_owned());
    }
    Ok(Header {
        commit: object_id(v, "commit")?,
        tree: object_id(v, "tree")?,
        argv,
        toolchain: field_str(v, "toolchain")?,
        cargo_lock_sha256: digest(v, "cargo_lock_sha256")?,
        xtask_sha256: digest(v, "xtask_sha256")?,
        host: field_str(v, "host")?,
    })
}

fn step_of(v: &p8::Value) -> Result<StepLine, String> {
    let refusal = match v.get("refusal") {
        Some(p8::Value::Null) => None,
        Some(x) => Some(
            x.as_int()
                .and_then(|i| u16::try_from(i).ok())
                .filter(|c| (100..=999).contains(c))
                .ok_or("`refusal` is neither null nor a three-digit code")?,
        ),
        None => return Err("`refusal` is missing".to_owned()),
    };
    Ok(StepLine {
        step: field_str(v, "step")?,
        argv: field_strs(v, "argv")?,
        exit: field_i32(v, "exit")?,
        refusal,
        stdout_sha256: digest(v, "stdout_sha256")?,
        stderr_sha256: digest(v, "stderr_sha256")?,
    })
}

fn close_of(v: &p8::Value) -> Result<Close, String> {
    let mut closures = Vec::new();
    for t in v
        .get("closures")
        .and_then(p8::Value::as_array)
        .ok_or("`closures` is not an array")?
    {
        if keys(t) != TIMING_KEYS {
            return Err(format!("a closure timing has keys {:?}", keys(t)));
        }
        let timing = Timing {
            closure: field_str(t, "closure")?,
            start: field_str(t, "start")?,
            end: field_str(t, "end")?,
        };
        if !is_utc_second(&timing.start) || !is_utc_second(&timing.end) {
            return Err(format!(
                "closure {} timing is not RFC 3339 UTC to the second with Z",
                timing.closure
            ));
        }
        closures.push(timing);
    }
    Ok(Close {
        exit: field_i32(v, "exit")?,
        failing: field_strs(v, "failing")?,
        closures,
    })
}

/// Decode a note: one or more receipts, each a header line, its step lines and a closing line, every line canonical
/// P-8 ending in a newline. Blank lines may separate receipts (`git notes merge -s union` and `git notes append`
/// join notes with one), never fall inside one.
pub fn decode(bytes: &[u8]) -> Result<Vec<Receipt>, String> {
    if bytes.is_empty() || !bytes.ends_with(b"\n") {
        return Err("a receipt note is non-empty NDJSON ending in a newline".to_owned());
    }
    let mut out = Vec::new();
    let mut open: Option<(Header, Vec<StepLine>)> = None;
    for (i, raw) in bytes[..bytes.len() - 1].split(|b| *b == b'\n').enumerate() {
        let n = i + 1;
        if raw.is_empty() && open.is_none() {
            continue;
        }
        let v = p8::decode(raw).map_err(|e| format!("line {n}: {e}"))?;
        let k = keys(&v);
        let err = |e: String| format!("line {n}: {e}");
        if k == HEADER_KEYS {
            if open.is_some() {
                return Err(format!("line {n}: a header before the closing line"));
            }
            open = Some((header_of(&v).map_err(err)?, Vec::new()));
        } else if k == STEP_KEYS {
            let (_, steps) = open
                .as_mut()
                .ok_or_else(|| format!("line {n}: a step line outside a receipt"))?;
            steps.push(step_of(&v).map_err(err)?);
        } else if k == CLOSE_KEYS {
            let (header, steps) = open
                .take()
                .ok_or_else(|| format!("line {n}: a closing line outside a receipt"))?;
            out.push(Receipt {
                header,
                steps,
                close: close_of(&v).map_err(err)?,
            });
        } else {
            return Err(format!("line {n}: keys {k:?} are no FMT-CIRECEIPT-1 line"));
        }
    }
    if open.is_some() {
        return Err("the last receipt has no closing line".to_owned());
    }
    Ok(out)
}

/// A receipt's closing line must follow from its step lines: `failing` names the steps whose exit is not 0, in
/// order, and `exit` is [`run_exit`] of the step exits; a passing step has no refusal code.
pub fn consistent(r: &Receipt) -> Result<(), String> {
    if r.header.argv != ["xtask", "ci"] {
        return Err("receipt argv must be xtask ci".to_owned());
    }
    if r.steps.is_empty() {
        return Err("receipt has no steps".to_owned());
    }
    // A historical run can have a different check table. Validate the
    // relationship between its own recorded steps and closure timings.
    let mut names = std::collections::BTreeSet::new();
    for step in &r.steps {
        if step.step.is_empty() || step.argv.first().is_none_or(String::is_empty) {
            return Err("missing step name or command".to_owned());
        }
        if !names.insert(&step.step) {
            return Err(format!("duplicate step {}", step.step));
        }
    }
    let tests = r
        .steps
        .iter()
        .filter_map(|s| s.step.strip_prefix("cargo-test-"));
    if !tests.eq(r.close.closures.iter().map(|t| t.closure.as_str())) {
        return Err("closure timings do not match the workspace test steps".to_owned());
    }
    let failing: Vec<String> = r
        .steps
        .iter()
        .filter(|s| s.exit != 0)
        .map(|s| s.step.clone())
        .collect();
    if failing != r.close.failing {
        return Err(format!(
            "closing line lists failing {:?}, the step lines {failing:?}",
            r.close.failing
        ));
    }
    let exits: Vec<i32> = r.steps.iter().map(|s| s.exit).collect();
    if run_exit(&exits) != r.close.exit {
        return Err(format!(
            "closing exit {} is not the first failing step's ({})",
            r.close.exit,
            run_exit(&exits)
        ));
    }
    if let Some(s) = r.steps.iter().find(|s| s.exit == 0 && s.refusal.is_some()) {
        return Err(format!("passing step {} carries a refusal code", s.step));
    }
    Ok(())
}

/// Where two receipts of one commit disagree on a bound field (ADR-SCOPE-05): the header less `host`, and each step's
/// name, argv, exit and refusal, and the closing exit, failing steps and closure ids. Host and the closure start/end
/// are timing and placement, not identity; output digests are compared by [`output_differences`].
pub fn compare(a: &Receipt, b: &Receipt) -> Vec<String> {
    let mut d = Vec::new();
    let (x, y) = (&a.header, &b.header);
    for (k, p, q) in [
        ("commit", &x.commit, &y.commit),
        ("tree", &x.tree, &y.tree),
        ("toolchain", &x.toolchain, &y.toolchain),
        (
            "cargo_lock_sha256",
            &x.cargo_lock_sha256,
            &y.cargo_lock_sha256,
        ),
        ("xtask_sha256", &x.xtask_sha256, &y.xtask_sha256),
    ] {
        if p != q {
            d.push(format!("header {k}: `{p}` vs `{q}`"));
        }
    }
    if x.argv != y.argv {
        d.push(format!("header argv: {:?} vs {:?}", x.argv, y.argv));
    }
    if a.steps.len() != b.steps.len() {
        d.push(format!("{} step lines vs {}", a.steps.len(), b.steps.len()));
    }
    for (i, (s, t)) in a.steps.iter().zip(&b.steps).enumerate() {
        if (&s.step, &s.argv, s.exit, s.refusal) != (&t.step, &t.argv, t.exit, t.refusal) {
            d.push(format!(
                "step {}: {} {:?} exit {} refusal {:?} vs {} {:?} exit {} refusal {:?}",
                i + 1,
                s.step,
                s.argv,
                s.exit,
                s.refusal,
                t.step,
                t.argv,
                t.exit,
                t.refusal
            ));
        }
    }
    if a.close.exit != b.close.exit || a.close.failing != b.close.failing {
        d.push(format!(
            "closing exit {} failing {:?} vs exit {} failing {:?}",
            a.close.exit, a.close.failing, b.close.exit, b.close.failing
        ));
    }
    let ids = |r: &Receipt| -> Vec<String> {
        r.close.closures.iter().map(|t| t.closure.clone()).collect()
    };
    if ids(a) != ids(b) {
        d.push(format!("closures {:?} vs {:?}", ids(a), ids(b)));
    }
    d
}

/// The steps whose stdout or stderr digest differs between two receipts (a cargo test step's output carries its
/// timings, so this is reported, not required).
pub fn output_differences(a: &Receipt, b: &Receipt) -> Vec<String> {
    a.steps
        .iter()
        .zip(&b.steps)
        .filter(|(s, t)| s.stdout_sha256 != t.stdout_sha256 || s.stderr_sha256 != t.stderr_sha256)
        .map(|(s, _)| s.step.clone())
        .collect()
}

// ------------------------------------------------------------------------------------------------ git

/// A refusal: the line printed to stderr and the exit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refusal {
    pub exit: u8,
    pub line: String,
}

/// FFOREST-REF-240 GateRecordRejected (exit 8).
pub fn rejected(message: impl std::fmt::Display) -> Refusal {
    Refusal {
        exit: EXIT,
        line: format!("FFOREST-REF-240 GateRecordRejected: {message}"),
    }
}

fn gate(e: GateError) -> Refusal {
    Refusal {
        exit: EXIT,
        line: format!("FFOREST-REF-{} {}: {}", e.code, e.name(), e.message),
    }
}

fn unwritable(message: impl std::fmt::Display) -> Refusal {
    Refusal {
        exit: IO_EXIT,
        line: format!("ci: {message}"),
    }
}

fn git(repo: &Path, args: &[&str]) -> Result<Vec<u8>, String> {
    let out = Command::new("git")
        .arg("-C")
        .arg(repo)
        .args(args)
        .stdin(Stdio::null())
        .output()
        .map_err(|e| format!("cannot run git: {e}"))?;
    if out.status.success() {
        Ok(out.stdout)
    } else {
        Err(format!(
            "git {}: {}",
            args.join(" "),
            String::from_utf8_lossy(&out.stderr).trim()
        ))
    }
}

fn git_line(repo: &Path, args: &[&str]) -> Result<String, String> {
    Ok(String::from_utf8_lossy(&git(repo, args)?).trim().to_owned())
}

/// The full commit id `rev` names, if it names a commit.
fn commit_id(repo: &Path, rev: &str) -> Option<String> {
    git_line(
        repo,
        &["rev-parse", "--verify", "-q", &format!("{rev}^{{commit}}")],
    )
    .ok()
}

/// `git status --porcelain` must be empty (untracked files included).
fn require_clean(repo: &Path) -> Result<(), Refusal> {
    let status = git(
        repo,
        &["status", "--porcelain=v1", "-z", "--untracked-files=all"],
    )
    .map_err(rejected)?;
    match status.split(|b| *b == 0).find(|e| !e.is_empty()) {
        None => Ok(()),
        Some(entry) => Err(rejected(format!(
            "dirty tree: `{}`; xtask ci runs only on a clean checkout of a full commit (ADR-SCOPE-05)",
            String::from_utf8_lossy(entry)
        ))),
    }
}

/// The note blobs under `notes` (a ref or commit), keyed by the annotated commit's full id; none when the ref does
/// not exist yet.
pub fn note_blobs(
    repo: &Path,
    notes: &str,
) -> Result<std::collections::BTreeMap<String, String>, String> {
    let mut out = std::collections::BTreeMap::new();
    let Some(tip) = commit_id(repo, notes) else {
        return Ok(out);
    };
    let listing = git(repo, &["ls-tree", "-r", "-z", &tip])?;
    for entry in listing.split(|b| *b == 0).filter(|e| !e.is_empty()) {
        let text = String::from_utf8_lossy(entry);
        let Some((meta, path)) = text.split_once('\t') else {
            continue;
        };
        let mut parts = meta.split(' ');
        let (kind, oid) = (parts.nth(1), parts.next());
        if let (Some("blob"), Some(oid)) = (kind, oid) {
            out.insert(path.replace('/', ""), oid.to_owned());
        }
    }
    Ok(out)
}

/// The note on `commit` under `notes`, if any.
pub fn read_note(repo: &Path, notes: &str, commit: &str) -> Result<Option<Vec<u8>>, String> {
    match note_blobs(repo, notes)?.get(commit) {
        None => Ok(None),
        Some(oid) => git(repo, &["cat-file", "blob", oid]).map(Some),
    }
}

/// Append `receipt` to `commit`'s note under [`NOTES_REF`] (the note blob is written byte for byte: `-C`, no
/// cleanup). `scratch` is a file path for the combined note.
fn append_note(repo: &Path, commit: &str, receipt: &[u8], scratch: &Path) -> Result<(), Refusal> {
    let mut note = read_note(repo, NOTES_REF, commit)
        .map_err(unwritable)?
        .unwrap_or_default();
    if !note.is_empty() {
        decode(&note).map_err(|e| {
            rejected(format!(
                "the {NOTES_REF} note on {commit} is malformed ({e}); not appending to it"
            ))
        })?;
    }
    note.extend_from_slice(receipt);
    fs::write(scratch, &note).map_err(|e| unwritable(format!("{}: {e}", scratch.display())))?;
    let path = scratch.to_string_lossy().into_owned();
    let blob = git_line(repo, &["hash-object", "-w", "--", &path]).map_err(unwritable)?;
    git(
        repo,
        &[
            "notes", "--ref", NOTES_REF, "add", "-f", "-C", &blob, commit,
        ],
    )
    .map_err(unwritable)?;
    Ok(())
}

// ------------------------------------------------------------------------------------------------ the canonical xtask

/// The canonical xtask build's target directory, under the source root it builds.
pub const XTASK_BUILD_DIR: &str = "target/ci/xtask";

/// The `cargo` arguments of the canonical xtask build: the dev profile with no debug info, symbols stripped and no
/// incremental state. Debug info is what carries the checkout and target paths into a plain dev binary (DWARF
/// `comp_dir`; on macOS the object-file stabs), so without it the bytes depend only on the tree, the toolchain
/// and, off macOS, the platform's linker and C runtime.
pub const XTASK_BUILD_ARGS: &[&str] = &[
    "build",
    "-q",
    "-p",
    "xtask",
    "--locked",
    "--config",
    "profile.dev.debug=0",
    "--config",
    "profile.dev.strip=true",
    "--config",
    "profile.dev.incremental=false",
];

/// The canonical build's rustflags on every host. Without this one, std's panic locations read `/rustc/<commit>/…` or
/// a path under the home directory, depending on whether the host has the optional `rust-src` component.
const XTASK_RUSTFLAGS: &[&str] = &["-Ztranslate-remapped-path-to-local-path=no"];

/// Added on Apple silicon macOS: link with the toolchain's own `rust-lld` instead of Xcode's `ld`, whose version and
/// SDK are written into the binary. `-S` leaves out the debug map, whose object paths feed the linker's `LC_UUID`.
const XTASK_MACOS_RUSTFLAGS: &[&str] = &[
    "-Clinker=rust-lld",
    "-Clinker-flavor=ld64.lld",
    "-Clink-arg=-S",
];

/// What the macOS link uses in place of an Apple SDK: the libSystem symbols that xtask and std import.
const LIBSYSTEM_TBD: &str = include_str!("ci/libSystem.tbd");

/// Write the stub SDK (`usr/lib/lib{System,c,m}.tbd`) under `target` and return its root, for `SDKROOT`.
fn write_stub_sdk(target: &Path) -> Result<PathBuf, String> {
    let sdk = target.join("sdk");
    let lib = sdk.join("usr/lib");
    fs::create_dir_all(&lib).map_err(|e| format!("{}: {e}", lib.display()))?;
    for name in ["libSystem.tbd", "libc.tbd", "libm.tbd"] {
        let path = lib.join(name);
        fs::write(&path, LIBSYSTEM_TBD).map_err(|e| format!("{}: {e}", path.display()))?;
    }
    fs::canonicalize(&sdk).map_err(|e| format!("{}: {e}", sdk.display()))
}

/// The `lib` directory of the toolchain that `rustc` resolves to in `src`: `rust-lld` loads `libLLVM.dylib` from it.
fn toolchain_lib(src: &Path) -> Result<PathBuf, String> {
    let out = Command::new("rustc")
        .args(["--print", "sysroot"])
        .current_dir(src)
        .stdin(Stdio::null())
        .output()
        .map_err(|e| format!("cannot run `rustc --print sysroot`: {e}"))?;
    if !out.status.success() {
        return Err(format!("`rustc --print sysroot` exited {}", out.status));
    }
    Ok(Path::new(String::from_utf8_lossy(&out.stdout).trim()).join("lib"))
}

/// Build the canonical xtask of the source tree at `src` into `src/`[`XTASK_BUILD_DIR`] and return the binary's
/// path. `CARGO_ENCODED_RUSTFLAGS` is set to the fixed flags above, which outranks `RUSTFLAGS` and every
/// `build`/`target` rustflags config, so no flag from the environment or a cargo config reaches rustc;
/// `CARGO_INCREMENTAL` and `CARGO_BUILD_TARGET` are removed. On Apple silicon macOS the link uses only the toolchain
/// and the stub SDK, so Macs with different Xcodes build the same bytes. `xtask ci` runs and binds this binary;
/// `verify-receipt` rebuilds it at a commit to re-derive a receipt's `xtask_sha256` (BD-021).
pub fn build_xtask(cargo: &str, src: &Path) -> Result<PathBuf, String> {
    let target = src.join(XTASK_BUILD_DIR);
    let shown = format!("{cargo} {}", XTASK_BUILD_ARGS.join(" "));
    let mut build = Command::new(cargo);
    let mut flags = XTASK_RUSTFLAGS.to_vec();
    if cfg!(all(target_os = "macos", target_arch = "aarch64")) {
        flags.extend(XTASK_MACOS_RUSTFLAGS);
        // Both tools must run before the stub SDK is written: a refused build leaves no run directory behind.
        Command::new(cargo)
            .arg("--version")
            .current_dir(src)
            .stdin(Stdio::null())
            .output()
            .map_err(|e| format!("cannot run `{shown}`: {e}"))?;
        build
            .env("DYLD_FALLBACK_LIBRARY_PATH", toolchain_lib(src)?)
            .env("SDKROOT", write_stub_sdk(&target)?);
    }
    let out = build
        .args(XTASK_BUILD_ARGS)
        .current_dir(src)
        .env("CARGO_TARGET_DIR", &target)
        .env("CARGO_ENCODED_RUSTFLAGS", flags.join("\x1f"))
        .env_remove("RUSTFLAGS")
        .env_remove("CARGO_INCREMENTAL")
        .env_remove("CARGO_BUILD_TARGET")
        .stdin(Stdio::null())
        .output()
        .map_err(|e| format!("cannot run `{shown}`: {e}"))?;
    if !out.status.success() {
        let stderr = String::from_utf8_lossy(&out.stderr);
        // An undefined symbol is the cause to report (on macOS, one to add to `ci/libSystem.tbd`), not cargo's last line.
        let last = stderr
            .lines()
            .find(|l| l.contains("undefined symbol"))
            .or_else(|| stderr.lines().rev().find(|l| !l.trim().is_empty()))
            .unwrap_or("");
        return Err(format!(
            "`{shown}` in {} exited {}: {}",
            src.display(),
            out.status
                .code()
                .map_or_else(|| "on a signal".to_owned(), |c| c.to_string()),
            last.trim()
        ));
    }
    let bin = target
        .join("debug")
        .join(format!("xtask{}", std::env::consts::EXE_SUFFIX));
    if bin.is_file() {
        Ok(bin)
    } else {
        Err(format!("`{shown}` left no {}", bin.display()))
    }
}

/// The canonical xtask rebuilt at a commit on this machine: the toolchain it was built with (the checkout's
/// `rustc --version`) and the binary's SHA-256.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rebuilt {
    pub toolchain: String,
    pub xtask_sha256: String,
}

/// Write `commit`'s tree into the empty directory `to` (`git archive` piped to `tar -x`). `--ignore-zeros` makes tar
/// read its input to EOF: without it, macOS bsdtar can stop at the end-of-archive blocks, leaving git's record
/// padding unread, and git then dies of SIGPIPE (exit 141) after a complete extraction, which would fail the export.
fn export_tree(repo: &Path, commit: &str, to: &Path) -> Result<(), String> {
    let mut archive = Command::new("git")
        .arg("-C")
        .arg(repo)
        .args(["archive", "--format=tar", commit])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("cannot run git archive: {e}"))?;
    let tar_in = archive
        .stdout
        .take()
        .ok_or_else(|| "git archive has no stdout".to_owned())?;
    let tar = Command::new("tar")
        .args(["-x", "--ignore-zeros", "-f", "-", "-C"])
        .arg(to)
        .stdin(tar_in)
        .output()
        .map_err(|e| format!("cannot run tar: {e}"))?;
    let archived = archive
        .wait_with_output()
        .map_err(|e| format!("git archive: {e}"))?;
    if !archived.status.success() {
        return Err(format!(
            "git archive {commit}: {}",
            String::from_utf8_lossy(&archived.stderr).trim()
        ));
    }
    if !tar.status.success() {
        return Err(format!(
            "tar -x into {}: {}",
            to.display(),
            String::from_utf8_lossy(&tar.stderr).trim()
        ));
    }
    Ok(())
}

/// Rebuild the canonical xtask of `commit`: its tree is exported once to `<git dir>/fforest-ci/verify/<tree>/` (kept,
/// with a `<tree>.exported` marker beside it, so later runs reuse the export and its target directory; an export
/// without its marker was interrupted and is never reused), then built with [`build_xtask`].
pub fn rebuild_at(repo: &Path, commit: &str, tools: &Tools) -> Result<Rebuilt, String> {
    let tree = git_line(repo, &["rev-parse", &format!("{commit}^{{tree}}")])?;
    let git_dir = git_line(repo, &["rev-parse", "--absolute-git-dir"])?;
    let base = Path::new(&git_dir).join("fforest-ci").join("verify");
    let src = base.join(&tree);
    let marker = base.join(format!("{tree}.exported"));
    if !marker.is_file() {
        if src.exists() {
            return Err(format!(
                "{} exists without {}: an interrupted export, never reused",
                src.display(),
                marker.display()
            ));
        }
        fs::create_dir_all(&src).map_err(|e| format!("{}: {e}", src.display()))?;
        export_tree(repo, commit, &src)?;
        fs::write(&marker, format!("{commit}\n"))
            .map_err(|e| format!("{}: {e}", marker.display()))?;
    }
    let toolchain = tools
        .command(&tools.toolchain)
        .ok_or_else(|| "no toolchain command".to_owned())?
        .current_dir(&src)
        .stdin(Stdio::null())
        .output()
        .ok()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_owned())
        .filter(|t| !t.is_empty())
        .ok_or_else(|| format!("cannot read the toolchain in {}", src.display()))?;
    let bin = build_xtask(&tools.cargo, &src)?;
    let bytes = fs::read(&bin).map_err(|e| format!("{}: {e}", bin.display()))?;
    Ok(Rebuilt {
        toolchain,
        xtask_sha256: sha256::hex(&bytes),
    })
}

// ------------------------------------------------------------------------------------------------ the run

/// Where and as whom a run happens.
#[derive(Debug, Clone)]
pub struct Ctx {
    /// The checkout's top level.
    pub repo: PathBuf,
    /// `$FFOREST_HOST`.
    pub host: Option<String>,
    /// The running machine's `std::env::consts::OS` and `ARCH`.
    pub os: String,
    pub arch: String,
    /// The argv the header records (`xtask ci`).
    pub argv: Vec<String>,
    pub tools: Tools,
}

/// A finished run: its receipt, the receipt's bytes (as appended to the note), the exit, and the step-output
/// directory.
#[derive(Debug, Clone)]
pub struct Ran {
    pub receipt: Receipt,
    pub bytes: Vec<u8>,
    pub exit: u8,
    pub dir: PathBuf,
}

fn file_name(step: &str) -> String {
    step.chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' {
                c
            } else {
                '_'
            }
        })
        .collect()
}

fn candidate(repo: &Path) -> Result<gates::Checkout, Refusal> {
    // CI also rejects new gate exports and drift records, which clean_checkout permits for gate recording.
    require_clean(repo)?;
    gates::clean_checkout(repo).map_err(gate)
}

fn admit(ctx: &Ctx) -> Result<(gates::Checkout, gates::Host), Refusal> {
    let checkout = candidate(&ctx.repo)?;
    let hosts = fs::read(ctx.repo.join(gates::HOSTS_TOML))
        .map_err(|e| rejected(format!("cannot read {}: {e}", gates::HOSTS_TOML)))?;
    let hosts = gates::parse_hosts(gates::HOSTS_TOML, &hosts).map_err(gate)?;
    let host =
        gates::resolve_host(&hosts, ctx.host.as_deref(), &ctx.os, &ctx.arch).map_err(gate)?;
    Ok((checkout, host))
}

fn require_same_candidate(
    repo: &Path,
    expected: &gates::Checkout,
    phase: &str,
) -> Result<(), Refusal> {
    let current = candidate(repo).map_err(|r| {
        rejected(format!(
            "{phase} changed the checkout, so no receipt is written ({})",
            r.line
        ))
    })?;
    if &current != expected {
        return Err(rejected(format!(
            "{phase} changed the checkout from {} to {}, so no receipt is written",
            expected.commit.hex(),
            current.commit.hex()
        )));
    }
    Ok(())
}

fn xtask_digest(path: &Path) -> Result<String, Refusal> {
    let exe = fs::read(path).map_err(|e| {
        rejected(format!(
            "cannot read the xtask binary {}: {e}",
            path.display()
        ))
    })?;
    Ok(sha256::hex(&exe))
}

/// Run `steps` with the supplied binary on a clean checkout and registered host. Refuse 240 without
/// writing a receipt if the checkout or binary no longer matches the candidate.
pub fn run(ctx: &Ctx, steps: &[Step]) -> Result<Ran, Refusal> {
    let (checkout, host) = admit(ctx)?;
    run_admitted(ctx, steps, checkout, host)
}

fn run_admitted(
    ctx: &Ctx,
    steps: &[Step],
    checkout: gates::Checkout,
    host: gates::Host,
) -> Result<Ran, Refusal> {
    let repo = &ctx.repo;
    let toolchain = ctx
        .tools
        .command(&ctx.tools.toolchain)
        .ok_or_else(|| rejected("no toolchain command"))?
        .current_dir(repo)
        .stdin(Stdio::null())
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_owned())
        .filter(|t| !t.is_empty())
        .ok_or_else(|| {
            rejected(format!(
                "cannot read the toolchain (`{}` in the checkout)",
                ctx.tools.toolchain.join(" ")
            ))
        })?;
    let lock = fs::read(repo.join("Cargo.lock"))
        .map_err(|e| rejected(format!("cannot read Cargo.lock: {e}")))?;
    let header = Header {
        commit: checkout.commit.hex(),
        tree: checkout.tree.hex(),
        argv: ctx.argv.clone(),
        toolchain,
        cargo_lock_sha256: sha256::hex(&lock),
        xtask_sha256: xtask_digest(&ctx.tools.xtask)?,
        host: host.id,
    };
    // This run's outputs: target/ci/<commit>/run-<n>-<host>/, n counting the receipts already in the note, so a
    // second run of the commit keeps the first run's outputs beside its digests.
    let prior = read_note(repo, NOTES_REF, &header.commit)
        .ok()
        .flatten()
        .and_then(|n| decode(&n).ok())
        .map_or(0, |r| r.len());
    let dir = repo.join(RUN_DIR).join(&header.commit).join(format!(
        "run-{}-{}",
        prior + 1,
        file_name(&header.host)
    ));
    fs::create_dir_all(&dir).map_err(|e| unwritable(format!("{}: {e}", dir.display())))?;

    let mut lines = Vec::new();
    let mut closures: Vec<Timing> = Vec::new();
    for (i, s) in steps.iter().enumerate() {
        // Do not run a later step on another commit, even if it would restore HEAD before the final check.
        if commit_id(repo, "HEAD").as_ref() != Some(&header.commit) {
            return Err(rejected(format!(
                "HEAD changed before {}, expected {}, so no receipt is written",
                s.name, header.commit
            )));
        }
        let start = crate::drift::probe::now_utc();
        let stem = dir.join(format!("{:02}-{}", i + 1, file_name(&s.name)));
        let stream_stderr = s.name == "planted" || s.name.starts_with("cargo-test-");
        let (exit, stdout, stderr) = match ctx.tools.step_command(s, repo) {
            None => (-1, Vec::new(), b"ci: a step with an empty argv\n".to_vec()),
            Some(mut cmd) if stream_stderr => {
                let out_path = stem.with_extension("stdout");
                match fs::File::create(&out_path) {
                    Err(e) => (
                        -1,
                        Vec::new(),
                        format!("ci: cannot create {}: {e}\n", out_path.display()).into_bytes(),
                    ),
                    Ok(out_file) => match cmd
                        .current_dir(repo)
                        .stdin(Stdio::null())
                        .stdout(Stdio::from(out_file))
                        .stderr(Stdio::piped())
                        .spawn()
                    {
                        Err(e) => (
                            -1,
                            Vec::new(),
                            format!("ci: cannot run `{}`: {e}\n", s.argv.join(" ")).into_bytes(),
                        ),
                        Ok(mut child) => {
                            let mut err_buf = Vec::new();
                            if let Some(pipe) = child.stderr.take() {
                                use std::io::BufRead;
                                let mut reader = std::io::BufReader::new(pipe);
                                let mut line = Vec::new();
                                loop {
                                    line.clear();
                                    match reader.read_until(b'\n', &mut line) {
                                        Ok(0) | Err(_) => break,
                                        Ok(_) => {
                                            let text = String::from_utf8_lossy(&line);
                                            let t = text.trim();
                                            if t.starts_with("planted: pass ")
                                                || t.starts_with("planted: FAIL ")
                                                || t.starts_with("planted: timing ")
                                                || t.starts_with("Running ")
                                                || t.starts_with("Finished ")
                                                || t.starts_with("test ")
                                            {
                                                eprintln!("ci-live: {t}");
                                            }
                                            err_buf.extend_from_slice(&line);
                                        }
                                    }
                                }
                            }
                            let code = child.wait().ok().and_then(|st| st.code()).unwrap_or(-1);
                            let out_buf = fs::read(&out_path).unwrap_or_default();
                            (code, out_buf, err_buf)
                        }
                    },
                }
            }
            Some(mut cmd) => match cmd.current_dir(repo).stdin(Stdio::null()).output() {
                Ok(o) => (o.status.code().unwrap_or(-1), o.stdout, o.stderr),
                Err(e) => (
                    -1,
                    Vec::new(),
                    format!("ci: cannot run `{}`: {e}\n", s.argv.join(" ")).into_bytes(),
                ),
            },
        };
        let end = crate::drift::probe::now_utc();
        if let Some(c) = &s.closure {
            match closures.iter_mut().find(|t| &t.closure == c) {
                Some(t) => t.end = end,
                None => closures.push(Timing {
                    closure: c.clone(),
                    start,
                    end,
                }),
            }
        }
        for (ext, bytes) in [("stdout", &stdout), ("stderr", &stderr)] {
            let p = stem.with_extension(ext);
            fs::write(&p, bytes).map_err(|e| unwritable(format!("{}: {e}", p.display())))?;
        }
        let refusal = if exit == 0 {
            None
        } else {
            let text = format!(
                "{}{}",
                String::from_utf8_lossy(&stderr),
                String::from_utf8_lossy(&stdout)
            );
            planted::codes(&text).first().copied()
        };
        eprintln!(
            "ci: [{}/{}] {}: exit {exit}{}",
            i + 1,
            steps.len(),
            s.name,
            refusal.map_or(String::new(), |c| format!(" (FFOREST-REF-{c})"))
        );
        lines.push(StepLine {
            step: s.name.clone(),
            argv: s.argv.clone(),
            exit,
            refusal,
            stdout_sha256: sha256::hex(&stdout),
            stderr_sha256: sha256::hex(&stderr),
        });
    }
    require_same_candidate(repo, &checkout, "a step")?;
    if xtask_digest(&ctx.tools.xtask)? != header.xtask_sha256 {
        return Err(rejected(
            "a step changed the xtask binary, so no receipt is written",
        ));
    }
    let exits: Vec<i32> = lines.iter().map(|l| l.exit).collect();
    let close = Close {
        exit: run_exit(&exits),
        failing: lines
            .iter()
            .filter(|l| l.exit != 0)
            .map(|l| l.step.clone())
            .collect(),
        closures,
    };
    let receipt = Receipt {
        header,
        steps: lines,
        close,
    };
    let bytes = encode(&receipt).map_err(unwritable)?;
    let own = dir.join("receipt.ndjson");
    fs::write(&own, &bytes).map_err(|e| unwritable(format!("{}: {e}", own.display())))?;
    append_note(
        repo,
        &receipt.header.commit,
        &bytes,
        &dir.join("note.ndjson"),
    )?;
    let exit = u8::try_from(receipt.close.exit).unwrap_or(EXIT);
    Ok(Ran {
        receipt,
        bytes,
        exit,
        dir,
    })
}

// ------------------------------------------------------------------------------------------------ verify-receipt

/// `true` for an all-zero object id (a branch creation's `<old>`).
fn is_zero_id(s: &str) -> bool {
    (s.len() == 40 || s.len() == 64) && s.bytes().all(|b| b == b'0')
}

fn hosts_at(repo: &Path, commit: &str) -> Result<Vec<gates::Host>, Refusal> {
    let path = format!("{commit}:{}", gates::HOSTS_TOML);
    let bytes = git(repo, &["cat-file", "blob", &path])
        .map_err(|_| rejected(format!("{} is absent at {commit}", gates::HOSTS_TOML)))?;
    gates::parse_hosts(gates::HOSTS_TOML, &bytes).map_err(gate)
}

/// Two agreeing receipts can still refer to the wrong revision. Check each
/// against the named Git objects before either comparison or admission.
fn bound_receipts(repo: &Path, c: &str, note: &[u8]) -> Result<Vec<Receipt>, Refusal> {
    let receipts =
        decode(note).map_err(|e| rejected(format!("commit {c}: malformed receipt note: {e}")))?;
    let tree = git_line(repo, &["rev-parse", &format!("{c}^{{tree}}")]).map_err(rejected)?;
    let lock = git(repo, &["cat-file", "blob", &format!("{c}:Cargo.lock")])
        .map_err(|_| rejected(format!("commit {c}: Cargo.lock is absent")))?;
    let lock = sha256::hex(&lock);
    for (i, r) in receipts.iter().enumerate() {
        let h = &r.header;
        let n = i + 1;
        if h.commit != c {
            return Err(rejected(format!(
                "commit {c}: receipt {n} binds commit {}",
                h.commit
            )));
        }
        if h.tree != tree {
            return Err(rejected(format!(
                "commit {c}: receipt {n} binds tree {}, the commit's tree is {tree} (a dirty or other tree)",
                h.tree
            )));
        }
        if h.cargo_lock_sha256 != lock {
            return Err(rejected(format!(
                "commit {c}: receipt {n} binds Cargo.lock {}, the commit's is {lock}",
                h.cargo_lock_sha256
            )));
        }
        consistent(r).map_err(|e| rejected(format!("commit {c}: receipt {n}: {e}")))?;
    }
    Ok(receipts)
}

/// The default branch's pre-receive gate (B3D-WP-00-22) on this machine: [`verify_with`] re-deriving xtask digests
/// with [`rebuild_at`] and the current tools.
pub fn verify(repo: &Path, old: &str, new: &str, notes: &str) -> Result<Vec<String>, Refusal> {
    let tools = Tools::current().map_err(unwritable)?;
    verify_with(
        repo,
        old,
        new,
        notes,
        (std::env::consts::OS, std::env::consts::ARCH),
        &|c: &str| rebuild_at(repo, c, &tools),
    )
}

/// Every commit the update `<old>..<new>` adds to the first-parent chain needs, in its note under `notes`, a passing
/// receipt from a host registered in hosts.toml (read at `<old>`, or at `<new>` when `<old>` is all zeros) whose
/// xtask SHA-256 re-derives here; every receipt in the note must bind that commit, its tree and its Cargo.lock
/// SHA-256 and be internally consistent; otherwise 240 naming the commit. Re-derivation (`rederive`, at most once per
/// commit) applies to every receipt from a registered host of this machine's `platform` (os, arch): when the rebuild
/// used the receipt's toolchain, a different digest refuses 240; a receipt of another platform or toolchain, or one
/// the rebuild failed for, is not re-derivable here and does not count as passing. Returns the commits checked,
/// oldest first.
pub fn verify_with(
    repo: &Path,
    old: &str,
    new: &str,
    notes: &str,
    platform: (&str, &str),
    rederive: &dyn Fn(&str) -> Result<Rebuilt, String>,
) -> Result<Vec<String>, Refusal> {
    let new_id =
        commit_id(repo, new).ok_or_else(|| rejected(format!("<new> `{new}` is not a commit")))?;
    let old_id = if is_zero_id(old) {
        None
    } else {
        Some(
            commit_id(repo, old)
                .ok_or_else(|| rejected(format!("<old> `{old}` is not a commit")))?,
        )
    };
    let hosts = hosts_at(repo, old_id.as_ref().unwrap_or(&new_id))?;
    let mut args = vec!["rev-list", "--first-parent", new_id.as_str()];
    let not_old = old_id.as_ref().map(|o| format!("^{o}"));
    if let Some(n) = &not_old {
        args.push(n.as_str());
    }
    let listed = git_line(repo, &args).map_err(rejected)?;
    let mut commits: Vec<String> = listed.lines().map(str::to_owned).collect();
    commits.reverse();
    let blobs = note_blobs(repo, notes).map_err(rejected)?;
    for c in &commits {
        let oid = blobs.get(c).ok_or_else(|| {
            rejected(format!(
                "commit {c} has no FMT-CIRECEIPT-1 receipt under {notes}"
            ))
        })?;
        let note = git(repo, &["cat-file", "blob", oid]).map_err(rejected)?;
        let receipts = bound_receipts(repo, c, &note)?;
        let mut rebuilt: Option<Result<Rebuilt, String>> = None;
        let mut passing = false;
        let mut seen = Vec::new();
        for (i, r) in receipts.iter().enumerate() {
            let (h, n) = (&r.header, i + 1);
            let at = format!("host {} exit {}", h.host, r.close.exit);
            let Some(row) = hosts.iter().find(|x| x.id == h.host) else {
                seen.push(format!("{at}: not registered"));
                continue;
            };
            if (row.os.as_str(), row.arch.as_str()) != platform {
                seen.push(format!(
                    "{at}: built on {}/{}, not re-derivable on {}/{}",
                    row.os, row.arch, platform.0, platform.1
                ));
                continue;
            }
            match rebuilt.get_or_insert_with(|| rederive(c)) {
                Err(e) => seen.push(format!(
                    "{at}: the canonical xtask cannot be rebuilt here ({e})"
                )),
                Ok(b) if b.toolchain != h.toolchain => seen.push(format!(
                    "{at}: toolchain `{}`, this machine builds with `{}`",
                    h.toolchain, b.toolchain
                )),
                Ok(b) if b.xtask_sha256 != h.xtask_sha256 => {
                    return Err(rejected(format!(
                        "commit {c}: receipt {n} (host {}) binds xtask {}, the canonical build of {c} here is {}",
                        h.host, h.xtask_sha256, b.xtask_sha256
                    )));
                }
                Ok(_) if r.close.exit == 0 => passing = true,
                Ok(_) => seen.push(at),
            }
        }
        if !passing {
            return Err(rejected(format!(
                "commit {c} has no passing receipt from a host registered in {} whose xtask SHA-256 re-derives \
                 here ({})",
                gates::HOSTS_TOML,
                seen.join("; ")
            )));
        }
    }
    Ok(commits)
}

// ------------------------------------------------------------------------------------------------ the command

const USAGE: &str =
    "usage: xtask ci                                    (every step; $FFOREST_HOST names this host)
       xtask ci verify-receipt [--notes <rev>] <old> <new>
       xtask ci compare <commit>";

fn refuse(r: &Refusal) -> u8 {
    eprintln!("{}", r.line);
    r.exit
}

/// `xtask ci [verify-receipt [--notes REV] OLD NEW | compare COMMIT]`, in the repository containing the current
/// directory.
pub fn command(args: &[String]) -> u8 {
    match args.first().map(String::as_str) {
        None => run_command(),
        Some("verify-receipt") => verify_command(&args[1..]),
        Some("compare") if args.len() == 2 => compare_command(&args[1]),
        _ => {
            eprintln!("{USAGE}");
            2
        }
    }
}

fn run_command() -> u8 {
    let repo = match gates::repo_root(Path::new(".")) {
        Ok(r) => r,
        Err(e) => return refuse(&gate(e)),
    };
    let tools = match Tools::current() {
        Ok(t) => t,
        Err(e) => return refuse(&unwritable(e)),
    };
    let mut ctx = Ctx {
        repo,
        host: std::env::var(gates::HOST_ENV).ok(),
        os: std::env::consts::OS.to_owned(),
        arch: std::env::consts::ARCH.to_owned(),
        argv: vec!["xtask".to_owned(), "ci".to_owned()],
        tools,
    };
    let (checkout, host) = match admit(&ctx) {
        Ok(candidate) => candidate,
        Err(r) => return refuse(&r),
    };
    // The steps run, and the receipt binds, the canonical xtask of this checkout, which `verify-receipt` re-derives.
    ctx.tools.xtask = match build_xtask(&ctx.tools.cargo, &ctx.repo) {
        Ok(b) => b,
        Err(e) => {
            return refuse(&rejected(format!(
                "cannot build the canonical xtask, so no step runs: {e}"
            )));
        }
    };
    if let Err(r) = require_same_candidate(&ctx.repo, &checkout, "the canonical build") {
        return refuse(&r);
    }
    match run_admitted(&ctx, &steps(&ctx.repo), checkout, host) {
        Ok(ran) => {
            let c = &ran.receipt.close;
            println!(
                "ci: exit {}; {} steps, {} failing{}; receipt {}; note {NOTES_REF} on {}",
                c.exit,
                ran.receipt.steps.len(),
                c.failing.len(),
                if c.failing.is_empty() {
                    String::new()
                } else {
                    format!(" ({})", c.failing.join(", "))
                },
                ran.dir.display(),
                ran.receipt.header.commit
            );
            ran.exit
        }
        Err(r) => refuse(&r),
    }
}

fn verify_command(args: &[String]) -> u8 {
    let (notes, rest) = match args {
        [flag, n, rest @ ..] if flag == "--notes" => (n.as_str(), rest),
        rest => (NOTES_REF, rest),
    };
    let [old, new] = rest else {
        eprintln!("{USAGE}");
        return 2;
    };
    match verify(Path::new("."), old, new, notes) {
        Ok(commits) => {
            println!(
                "ci verify-receipt: ok: {} commits on {new}'s first-parent chain since {old}, each with a passing receipt from a registered host whose xtask SHA-256 re-derives here",
                commits.len()
            );
            0
        }
        Err(r) => refuse(&r),
    }
}

fn compare_command(rev: &str) -> u8 {
    let repo = Path::new(".");
    let Some(c) = commit_id(repo, rev) else {
        return refuse(&rejected(format!("`{rev}` is not a commit")));
    };
    let note = match read_note(repo, NOTES_REF, &c) {
        Ok(Some(n)) => n,
        Ok(None) => {
            return refuse(&rejected(format!(
                "commit {c} has no note under {NOTES_REF}"
            )));
        }
        Err(e) => return refuse(&unwritable(e)),
    };
    let receipts = match bound_receipts(repo, &c, &note) {
        Ok(r) if r.len() >= 2 => r,
        Ok(r) => {
            return refuse(&rejected(format!(
                "commit {c}: {} receipt(s); a comparison needs the local and the remote receipt",
                r.len()
            )));
        }
        Err(e) => return refuse(&e),
    };
    let hosts = match hosts_at(repo, &c) {
        Ok(hosts) => hosts,
        Err(e) => return refuse(&e),
    };
    let (mut local, mut build) = (false, false);
    for receipt in &receipts {
        let id = &receipt.header.host;
        match hosts.iter().find(|h| h.id == *id).map(|h| h.kind) {
            Some(gates::HostKind::Local) => local = true,
            Some(gates::HostKind::Build) => build = true,
            None => return refuse(&rejected(format!("commit {c}: unregistered host {id}"))),
        }
    }
    if !local || !build {
        return refuse(&rejected(format!(
            "commit {c}: comparison requires both a registered local host and a registered build host"
        )));
    }
    let first = &receipts[0];
    let mut bad = false;
    for (i, r) in receipts.iter().enumerate().skip(1) {
        let d = compare(first, r);
        let out = output_differences(first, r);
        println!(
            "ci compare: receipt 1 (host {}) vs {} (host {}): {} bound-field differences; output digests differ in {} steps{}",
            first.header.host,
            i + 1,
            r.header.host,
            d.len(),
            out.len(),
            if out.is_empty() {
                String::new()
            } else {
                format!(" ({})", out.join(", "))
            }
        );
        for line in &d {
            eprintln!("FFOREST-REF-240 GateRecordRejected: commit {c}: receipts disagree: {line}");
        }
        bad |= !d.is_empty();
    }
    if bad { EXIT } else { 0 }
}

#[cfg(test)]
mod tests;
