//! Supplied uncertainty-aware growth prediction; no fitted/calibrated FIA claim.
#[path = "growth_posterior_probe/fixture.rs"]
mod fixture;
use fforest_growth::inventory::posterior::*;

fn main() -> Result<(), PosteriorError> {
    let mut input = fixture::request();
    let mut cut = fixture::condition(51, 1000.0, -1000.0);
    cut.has_removed_stem = true;
    let mut unsupported = fixture::condition(52, -1000.0, 1000.0);
    unsupported.scores[0].likelihood =
        ConditionLikelihood::Unsupported(UnsupportedReason::MissingCrosswalk);
    input.conditions.extend([cut, unsupported]);
    let ctl = fixture::control();
    let posterior = update_supplied_posterior(&ctl, &input)?;
    let prediction = posterior.predict(&ctl, &fixture::prediction())?;
    println!(
        "Synthetic supplied growth/mortality/ingrowth scores; Assumed evidence, no FIA fit or calibration."
    );
    println!(
        "Common conditions: {}; cutting exclusions: {}; common-support exclusions: {}.",
        posterior.used_conditions(),
        posterior.cut_excluded(),
        posterior.common_support_excluded()
    );
    for m in posterior.members() {
        println!("{} posterior weight: {:.12}", m.member.as_str(), m.weight);
    }
    println!(
        "County {} net merchantable growth: mean {:.12} ft³/ac/year; analytic 80% model interval [{:.12}, {:.12}] ft³/ac/year.",
        prediction.county().as_str(),
        prediction.mean_ft3_ac_y(),
        prediction.lower().point,
        prediction.upper().point
    );
    println!(
        "The interval is computed from the analytic mixture CDF, not from sampled world draws; empirical coverage remains unverified."
    );
    println!(
        "Posterior {}; predictive record {}.",
        posterior.digest(),
        prediction.digest()
    );
    Ok(())
}
