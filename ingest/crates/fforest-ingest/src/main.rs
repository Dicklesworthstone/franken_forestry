#![forbid(unsafe_code)]
//! `fforest-ingest` single-leaf helper binary (B3D-WP-03-40, B3D-WP-03-85).
//!
//! Runs exactly one data leaf per invocation and emits a single P-8 canonical JSON
//! `IngestLeafResult` line terminated by `\n` on stdout.

use std::collections::BTreeMap;
use std::process::ExitCode;

use fforest_ingest::bin_dispatch::{LeafFn, main_with};
use fforest_ingest::confidentiality::scan_leaf;

fn main() -> ExitCode {
    let mut leaves: BTreeMap<&'static str, LeafFn> = BTreeMap::new();
    leaves.insert("scan", scan_leaf);
    let args: Vec<String> = std::env::args().skip(1).collect();
    let code = main_with(&args, &leaves, &mut std::io::stdout());
    ExitCode::from(code)
}
