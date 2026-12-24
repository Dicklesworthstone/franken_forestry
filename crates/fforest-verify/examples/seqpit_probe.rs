//! `BD-275` (`SequentialPit`) CLI probe forwarding to Layer-T `testpit::run_seqpit_probe_cli`
//! so the example file itself carries zero `std::{fs, env, net, time}` imports (`INV-CX-1`).

fn main() {
    std::process::exit(fforest_verify::testpit::run_seqpit_probe_cli());
}
