#![forbid(unsafe_code)]
//! Layer-T oracle testpit CLI probe (`BD-271`, `e2e/testpit.sh`, BD-153/BD-143/BD-145 interface).
//! Delegates CLI I/O to layer-T `fforest_verify::testpit::run_probe_cli`.

fn main() -> std::process::ExitCode {
    fforest_verify::testpit::run_probe_cli()
}
