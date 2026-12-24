//! `BD-294` E2E probe forwarding to Layer-T `gates::cal02::run_cal02_probe_cli`
//! so the example file itself carries zero `std::{fs, env, net, time}` or S1 imports (`INV-CX-1`).

fn main() {
    std::process::exit(fforest_verify::gates::cal02::run_cal02_probe_cli());
}
