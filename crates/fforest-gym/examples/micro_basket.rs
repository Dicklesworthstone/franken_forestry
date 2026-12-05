//! Run: cargo run -p fforest-gym --example micro_basket
#[path = "annual_policy/fixture.rs"]
mod annual;
#[path = "micro_basket/fixture.rs"]
mod fixture;

use fforest_gym::{
    baselines::solve_micro_basket,
    env::{EnvMode, Transition},
    wire::DecisionTier,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut ctl = annual::control(2029, 0);
    ctl.budget.solver_iters = 9;
    let schedule = solve_micro_basket(&ctl, &fixture::problem())?;
    println!(
        "{} of {} schedules meet the supplied constraints.",
        schedule.feasible(),
        schedule.examined()
    );
    println!(
        "Best incremental opening PV over hold: {} assumed USD cents.",
        schedule.incremental_pv_cents()
    );
    let mut env = annual::environment(&schedule, EnvMode::Discovery, 2031, false);
    let survival = annual::survival();
    for year in 2029..=2030 {
        let mut request = annual::request(year, &survival);
        request.due = &[DecisionTier::Ownership];
        let Transition::Advanced(step) = env
            .step(
                &annual::control(year, 2),
                &schedule,
                request,
                annual::allow,
                annual::terms,
                annual::observe,
            )
            .map_err(|e| format!("annual step failed: {e:?}"))?
        else {
            unreachable!()
        };
        for stand in step.growth().stands() {
            if let Some(cut) = stand.harvest() {
                println!(
                    "{}: {} removed {:.1} trees/acre and replanted.",
                    year,
                    stand.opening().context.list.stand.as_str(),
                    cut.report().summary.removed_tpa
                );
            }
        }
    }
    println!(
        "Forecast volume by year (m³): {:?}",
        schedule.period_totals_m3()
    );
    println!("Completed forest trajectory: {}", env.trace_root());
    Ok(())
}
