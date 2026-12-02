//! Run: cargo run -p fforest-gym --example annual_policy
//! Supplied actor observations and explicit assumed guard results; no calibrated
//! biology, legal approval, financial value or sealed evaluation is asserted.
#[path = "annual_policy/fixture.rs"]
mod fixture;

use fforest_gym::{
    env::{EnvMode, PlantByStatus},
    wire::Scalar,
};

fn main() {
    let policy = fixture::policy();
    let survival = fixture::survival();
    let mut env = fixture::environment(&policy, EnvMode::Discovery, 2031, false);
    let initial = env.checkpoint().unwrap();
    let first = fixture::advance(&mut env, &policy, 2029, &survival);
    let north = &first.growth().stands()[0];
    let cut = north.harvest().unwrap();
    println!("The checked policy observes age 30, retains 20%, cuts and plants 500 trees/ac once.");
    println!(
        "2029 removal: {:.1} trees/ac; retained: {:.1}.",
        cut.report().summary.removed_tpa,
        cut.report().summary.residual_tpa
    );
    println!(
        "2030 north: {:.1} surviving retained + {:.1} age-one = {:.1} trees/ac.",
        north.growth().storage.closing_tpa,
        north.establishment().unwrap().summary.stored_surviving_tpa,
        env.slab()
            .stand(&fixture::key("north"))
            .unwrap()
            .density()
            .trees_per_acre
    );
    assert_eq!(env.controller_state().slots(), &[Scalar::Bool(true)]);
    assert!(matches!(
        env.obligations()[0].status,
        PlantByStatus::Satisfied { .. }
    ));
    let second = fixture::advance(&mut env, &policy, 2030, &survival);
    assert!(second.actions().is_empty());
    println!(
        "2031 north: {:.3} trees/ac. The policy remembered its intervention; no repeat cut or first-year survival.",
        env.slab()
            .stand(&fixture::key("north"))
            .unwrap()
            .density()
            .trees_per_acre
    );
    println!(
        "Horizon: {:?}; continuation remains required. Final actor observation is retained.",
        env.end()
    );
    let trace = env.trace_root();
    env.restore(&policy, &initial).unwrap();
    fixture::advance(&mut env, &policy, 2029, &survival);
    fixture::advance(&mut env, &policy, 2030, &survival);
    assert_eq!(env.trace_root(), trace);
    println!(
        "Complete discovery restore/replay reproduces trace {}.",
        trace.to_hex()
    );
}
