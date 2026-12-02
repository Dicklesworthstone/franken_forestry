//! cargo run -p fforest-market --example harvest_path_probe
//! Supplied finite scenarios only: solve, execute, and reconcile dated DCF.

#[path = "harvest_path_probe/fixture.rs"]
mod fixture;

use fforest_core::{
    canonical::{self, Canonical, Value, obj},
    ids::{ContinuationDigest, RightsBundleRef, ScenarioDrawId},
    money::wide::DEFAULT_WORK_LIMIT,
};
use fforest_market::value::{
    FiniteHarvestTimingRequest,
    timing::path::{
        DecisionTieBreak, FixedAgeTieBreak, HarvestDcfRequest, HarvestPathRequest,
        HarvestPolicyKind, evaluate_harvest_path,
    },
};
use fixture::{Fixture, at, fair_two_state_law, id, world};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let f = Fixture::new();
    let states = f.states(&[1000, 2000]);
    let transitions = fair_two_state_law();
    let years = f.years(&[1, 1, 1]);
    let timing = FiniteHarvestTimingRequest {
        basis: f.basis(),
        states: &states,
        transitions: &transitions,
        years: &years,
    };
    let rights = [RightsBundleRef(id(80))];
    // The best fixed age is 26 or 27 before the path is observed. Choosing the
    // later tied age is explicit. Low/high/low then favors adaptive cutting;
    // low/low/high and low/high/high exercise different realized outcomes.
    for (draw, states) in [[0, 1, 0], [0, 0, 1], [0, 1, 1]].iter().enumerate() {
        let path = f.path(states);
        let result = evaluate_harvest_path(
            &HarvestPathRequest {
                timing: &timing,
                path: &path,
                draw: ScenarioDrawId(id(100 + draw as u8)),
                policy_available_at: at(0),
                decision_tie: DecisionTieBreak::Cut,
                fixed_age_tie: FixedAgeTieBreak::Latest,
            },
            &f.context(),
            DEFAULT_WORK_LIMIT,
        )?;
        let export = result.to_dcf(
            HarvestPolicyKind::Adaptive,
            &HarvestDcfRequest {
                world: world(),
                rights: &rights,
                continuation: ContinuationDigest(id(83)),
                as_known_at: at(2),
            },
            &f.rounding(),
            &f.context(),
            DEFAULT_WORK_LIMIT,
        )?;
        let display = |value: &fforest_market::value::ExactCashValue| {
            value
                .round(&f.rounding(), &f.bases, &f.currencies, DEFAULT_WORK_LIMIT)
                .map(|x| x.0.mantissa)
        };
        let record = obj([
            ("case", Value::str("supplied-finite-harvest-path")),
            ("states", states.to_vec().to_value()),
            (
                "adaptive_cut_age",
                result.adaptive().harvest_age().to_value(),
            ),
            ("fixed_cut_age", result.fixed().harvest_age().to_value()),
            (
                "adaptive_pv_cents_per_acre",
                display(result.adaptive().total_pv())?.to_value(),
            ),
            (
                "fixed_pv_cents_per_acre",
                display(result.fixed().total_pv())?.to_value(),
            ),
            (
                "realized_gain_cents_per_acre",
                display(result.realized_gain())?.to_value(),
            ),
            (
                "expected_gain_cents_per_acre",
                display(result.expected_gain())?.to_value(),
            ),
            (
                "dcf_cents_per_acre",
                export.valuation().total().amount.mantissa.to_value(),
            ),
            (
                "dcf_export_exact",
                export.quantization_delta().fraction().is_zero().to_value(),
            ),
            ("calibration", Value::str("NotCalibrated")),
            ("path_record", result.digest()?.to_value()),
            ("dcf_record", export.digest().to_value()),
        ]);
        println!("{}", std::str::from_utf8(&canonical::encode(&record)?)?);
    }
    Ok(())
}
