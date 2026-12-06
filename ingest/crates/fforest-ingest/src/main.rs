#![forbid(unsafe_code)]
//! `fforest-ingest` single-leaf helper binary (B3D-WP-03-40, B3D-WP-03-83, B3D-WP-03-85).
//!
//! Runs exactly one registered data leaf per invocation (the 8 ingest-backed §33.7 leaves plus
//! `scan`) and emits a single P-8 canonical JSON `IngestLeafResult` line terminated by `\n`.

use std::process::ExitCode;

use fforest_ingest::bin_dispatch::main_with;
use fforest_ingest::leaves::registered_leaves;

fn main() -> ExitCode {
    let leaves = registered_leaves();
    let args: Vec<String> = std::env::args().skip(1).collect();
    let code = main_with(&args, &leaves, &mut std::io::stdout());
    ExitCode::from(code)
}
