//! `BD-295` E2E probe forwarding to Layer-T `gates::kill_cal1::run_kill_cal1_drill_cli`
//! so the example file itself carries zero `std::{fs, env, net, time}` or S1 imports (`INV-CX-1`).

fn main() {
    std::process::exit(fforest_verify::gates::kill_cal1::run_kill_cal1_drill_cli());
}
