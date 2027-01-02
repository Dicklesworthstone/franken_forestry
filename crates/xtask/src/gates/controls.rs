//! Planted controls of a gate measurement document (B3D-WP-00-12 (2); BD-023..BD-026). Under `xtask gate record` a
//! check applies each of its `tests/planted/` fixtures (BD-020) to a scratch copy of the checked tree, with the same
//! apply rule as `xtask planted` (copy the clean tree, build the fixture's origin, apply its overlay, commit it in a
//! fresh repository), runs itself on the copy, and records one [`Control`]: `[fixture, expected code, observed code or
//! null, exit, BLAKE3 of stdout ‖ stderr]`. Planted negatives are controls of the one clean record, not records.
//!
//! The copies live under `<root>/target/gate-controls/<run>/<fixture>/`, ignored build output. Each is removed once its
//! run's stdout ‖ stderr is kept beside it as `<fixture>.log`, so repeated records stay small on disk. The run directory
//! is never printed, so a record that binds the controls' digests is reproduced exactly by a re-run at the same commit.
//!
//! The observed code is the planted item's: the first `FFOREST-REF-nnn` on an output line that names the fixture's
//! `needle` (any line when it has none), or null when the run exits 0 or no such line exists. A run that refuses
//! something other than the planted item, or refuses nothing, did not observe the planted negative.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use super::{Control, MEASURE_ENV, MeasureDoc, exit_code};
use crate::{blake3, planted};

/// Where control scratch trees go, under the checked root.
pub const SCRATCH: &str = "target/gate-controls";

/// What one check run printed and how it exited.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Output {
    pub exit: i32,
    pub stdout: Vec<u8>,
    pub stderr: Vec<u8>,
}

/// Runs the check in a scratch tree (its working directory, so the check's default `--root .` is the copy) with the
/// fixture's own `args` (`xtask planted`'s extra run; empty for most fixtures), relative to the scratch tree.
pub type Invoke<'a> = dyn Fn(&Path, &[String]) -> Result<Output, String> + 'a;

/// `exe <check> <args…>` as a child process in the scratch tree, with the measurement variable removed: a control is a
/// plain check run, not a nested record.
pub fn spawn<'a>(
    exe: &'a Path,
    check: &'a str,
) -> impl Fn(&Path, &[String]) -> Result<Output, String> + 'a {
    move |scratch: &Path, args: &[String]| {
        let out = Command::new(exe)
            .arg(check)
            .args(args)
            .current_dir(scratch)
            .env_remove(MEASURE_ENV)
            .stdin(Stdio::null())
            .output()
            .map_err(|e| format!("cannot run `{}`: {e}", exe.display()))?;
        Ok(Output {
            exit: exit_code(&out.status),
            stdout: out.stdout,
            stderr: out.stderr,
        })
    }
}

/// The code a control observed in `output` (see the module documentation).
pub fn observed(output: &str, needle: Option<&str>, exit: i32) -> Option<i64> {
    if exit == 0 {
        return None;
    }
    output
        .lines()
        .filter(|l| needle.is_none_or(|n| l.contains(n)))
        .find_map(|l| planted::codes(l).first().copied())
        .map(i64::from)
}

fn run_dir(root: &Path) -> Result<PathBuf, String> {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    let base = root.join(SCRATCH);
    fs::create_dir_all(&base).map_err(|e| format!("{SCRATCH}: {e}"))?;
    for n in 0..1000u32 {
        let dir = base.join(format!("{}-{nanos}-{n}", std::process::id()));
        match fs::create_dir(&dir) {
            Ok(()) => return Ok(dir),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(e) => return Err(format!("{}: {e}", dir.display())),
        }
    }
    Err(format!("{SCRATCH}: no free run directory"))
}

/// Run `specs` (`(fixture id, expected code)`, in record order) as controls of `check` over the clean tree at `root`.
/// Each fixture must exist under `tests/planted/`, be active (not `pending`), name `check` and expect the same code:
/// a disagreement is a stale fixture or gate, refused rather than recorded.
pub fn run(
    root: &Path,
    check: &str,
    specs: &[(&str, u16)],
    invoke: &Invoke<'_>,
) -> Result<Vec<Control>, String> {
    if specs.is_empty() {
        return Ok(Vec::new());
    }
    let root = &fs::canonicalize(root).map_err(|e| format!("{}: {e}", root.display()))?;
    let fixtures = planted::load_fixtures(root)?;
    let dir = run_dir(root)?;
    let mut out = Vec::with_capacity(specs.len());
    for (id, expected) in specs {
        let fx = fixtures
            .iter()
            .find_map(|f| match f {
                Ok(fx) if fx.id == *id => Some(Ok(fx)),
                Err((bad, why)) if bad == id => Some(Err(why.clone())),
                _ => None,
            })
            .ok_or_else(|| format!("{}/{id}: no such planted fixture", planted::DIR))?
            .map_err(|why| format!("planted fixture `{id}`: {why}"))?;
        let e = &fx.expect;
        if e.check != check || e.code != Some(*expected) || e.pending.is_some() {
            return Err(format!(
                "planted fixture `{id}` is a {} fixture expecting {:?}{}, not a {check} control expecting \
                 FFOREST-REF-{expected}",
                e.check,
                e.code,
                e.pending
                    .as_ref()
                    .map_or_else(String::new, |p| format!(" (pending {p})"))
            ));
        }
        let scratch = dir.join(id);
        planted::copy_tree(root, &scratch)?;
        let origin = dir.join(format!("{id}.origin"));
        let subst = planted::build_origin(fx, &origin)?;
        planted::apply(fx, &scratch, &subst)?;
        let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_owned());
        for ws in &e.relock {
            planted::relock_tree(&cargo, &scratch, ws, None)?;
        }
        planted::commit_all(&scratch, true, &format!("gate control {id}"))?;
        let args: Vec<String> = e
            .args
            .iter()
            .map(|a| planted::substitute(a, &subst))
            .collect();
        let ran = invoke(&scratch, &args)?;
        let mut both = ran.stdout;
        both.extend_from_slice(&ran.stderr);
        fs::write(dir.join(format!("{id}.log")), &both)
            .map_err(|e| format!("{}: {e}", dir.join(format!("{id}.log")).display()))?;
        for done in [&scratch, &origin] {
            let _ = fs::remove_dir_all(done);
        }
        out.push(Control {
            fixture: (*id).to_owned(),
            expected: i64::from(*expected),
            observed: observed(
                &String::from_utf8_lossy(&both),
                e.needle.as_deref(),
                ran.exit,
            ),
            exit: i64::from(ran.exit),
            digest: blake3::hash_bytes(&both).0,
        });
    }
    Ok(out)
}

/// One stderr line naming what a check measured: its results and each control's observed code and exit. It names no
/// path, so a re-run at the same commit prints the same line.
pub fn summary(check: &str, doc: &MeasureDoc) -> String {
    let results: Vec<String> = doc
        .results
        .iter()
        .map(|(name, value, met)| format!("{name} {value}{}", if *met { "" } else { " (not met)" }))
        .collect();
    let controls: Vec<String> = doc
        .controls
        .iter()
        .map(|c| {
            // The bare number: the clean run's own output carries no refusal code.
            format!(
                "{} observed {} (expected {}) exit {}",
                c.fixture,
                c.observed
                    .map_or_else(|| "null".to_owned(), |o| o.to_string()),
                c.expected,
                c.exit
            )
        })
        .collect();
    format!(
        "{check}: gate measure: {}; controls: {}",
        results.join(", "),
        if controls.is_empty() {
            "none".to_owned()
        } else {
            controls.join(", ")
        }
    )
}

/// Write `doc` to the path in `$FFOREST_GATE_MEASURE`.
pub fn write(path: &Path, doc: &MeasureDoc) -> Result<(), String> {
    fs::write(path, super::encode_measure_doc(doc))
        .map_err(|e| format!("{MEASURE_ENV} `{}`: {e}", path.display()))
}
