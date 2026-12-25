//! `BD-886` E2E probe forwarding to Layer-T `gates::kill_grow_cost::run_kill_grow_cost_probe_cli`
//! so the example file itself carries zero `std::{fs, env, net, time}` or S1 imports (`INV-CX-1`).

fn main() {
    std::process::exit(fforest_verify::gates::kill_grow_cost::run_kill_grow_cost_probe_cli());
}
