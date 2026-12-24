//! `BD-272` E2E probe forwarding to Layer-T `testpit::gates::run_oracle_gate_probe_cli`
//! so the example file itself carries zero `std::{fs, env, net, time}` or S1 imports (`INV-CX-1`).

fn main() {
    std::process::exit(fforest_verify::testpit::gates::run_oracle_gate_probe_cli());
}
