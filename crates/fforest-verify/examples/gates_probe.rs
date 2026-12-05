#![forbid(unsafe_code)]
//! Layer-T gate revalidator probe (`BD-270`, `e2e/wp08_gates.sh`).
//! Delegates CLI I/O to layer-T `fforest_verify::gates::run_probe_cli`.

fn main() -> std::process::ExitCode {
    fforest_verify::gates::run_probe_cli()
}
