//! `BD-293` E2E probe forwarding to Layer-T `gates::cal01::run_cal01_probe_cli`
//! so the example file itself carries zero `std::{fs, env, net, time}` or S1 imports (`INV-CX-1`).

fn main() {
    std::process::exit(fforest_verify::gates::cal01::run_cal01_probe_cli());
}
