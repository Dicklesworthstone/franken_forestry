//! `BD-292` E2E probe forwarding to Layer-T `gates::cal_plan::run_cal_plan_probe_cli`
//! so the example file itself carries zero `std::{fs, env, net, time}` or S1 imports (`INV-CX-1`).

fn main() {
    std::process::exit(fforest_verify::gates::cal_plan::run_cal_plan_probe_cli());
}
