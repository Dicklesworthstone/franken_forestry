#![forbid(unsafe_code)]
//! Layer-T adversarial counterexample search CLI probe (`BD-735`, `e2e/wp08_adversarial.sh`).
//! Delegates all CLI I/O to layer-T `fforest_verify::gates::adv_witness::run_probe_cli`.

fn main() -> std::process::ExitCode {
    fforest_verify::gates::adv_witness::run_probe_cli()
}
