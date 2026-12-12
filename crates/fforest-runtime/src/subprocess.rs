//! Safe, shell-free subprocess invocation boundary (`BD-108`, B3D-WP-03-40, INV-CX-1).
//!
//! `std::process::Command` is permitted inside `main` strictly by `fforest-runtime` (plus the
//! boundary crates listed in `xtask check-caps`). Exposes no `asupersync` types.

use std::path::Path;
use std::process::Command;

use fforest_core::refusal::{REF_553, Refusal};

/// Captured result of running an isolated helper binary (e.g. `fforest-ingest`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SubprocessOutput {
    pub exit_code: Option<i32>,
    pub stdout: Vec<u8>,
    pub stderr: Vec<u8>,
}

/// Spawn `program` directly (never through a shell) with `args` and optional working directory,
/// returning its exit status and captured stdout/stderr streams.
///
/// Refuses `FFOREST-REF-553` (exit 5, retryable) if the binary cannot be launched.
pub fn run_subprocess(
    program: &Path,
    args: &[String],
    cwd: Option<&Path>,
) -> Result<SubprocessOutput, Refusal> {
    run_subprocess_with_env(program, args, cwd, &[])
}

/// Apply child-only overrides before a shell-free launch. A missing value
/// removes the inherited key. The caller's process environment is unchanged.
pub fn run_subprocess_with_env(
    program: &Path,
    args: &[String],
    cwd: Option<&Path>,
    overrides: &[(&str, Option<&str>)],
) -> Result<SubprocessOutput, Refusal> {
    let mut cmd = Command::new(program);
    for &(key, value) in overrides {
        if let Some(value) = value {
            cmd.env(key, value);
        } else {
            cmd.env_remove(key);
        }
    }
    cmd.args(args);
    if let Some(dir) = cwd {
        cmd.current_dir(dir);
    }
    let output = cmd.output().map_err(|_| {
        Refusal::at(REF_553, "runtime.subprocess.spawn").expect("owned refusal 553")
    })?;
    Ok(SubprocessOutput {
        exit_code: output.status.code(),
        stdout: output.stdout,
        stderr: output.stderr,
    })
}
