//! `BD-296` E2E probe forwarding to Layer-T `gates::fcst02::run_fcst02_probe_cli`
//! so the example file itself carries zero `std::{fs, env, net, time}` or S1 imports (`INV-CX-1`).

fn main() {
    std::process::exit(fforest_verify::gates::fcst02::run_fcst02_probe_cli());
}
