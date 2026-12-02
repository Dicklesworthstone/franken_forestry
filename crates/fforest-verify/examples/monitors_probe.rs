//! Supplied synthetic forecast/coverage histories. No admission or certificate.
use fforest_core::canonical::{Canonical, Value, encode};
use fforest_core::ids::{Digest32, ForecastId};
use fforest_core::units::Ratio;
use fforest_verify::monitors::{
    BlockObservation, BlockPair, BlockRoster, MonitorKind, NullBasis, NullContract,
    PairwiseRace, ProofAdmission,
};
use fforest_verify::scores::{
    ForecastPair, ForecastRaceUnit, RaceEstimand, RaceResult, RaceScaling,
};

fn contract(kind: MonitorKind) -> NullContract {
    NullContract {
        monitor: kind,
        basis: NullBasis::ConditionalMoments,
        order_and_scope: Digest32([1; 32]),
        filtration: Digest32([2; 32]),
        predictable_bets: Digest32([3; 32]),
        moment_or_exchangeability: Digest32([4; 32]),
        missingness: Digest32([5; 32]),
        randomization: Digest32([6; 32]),
        dependence: Digest32([7; 32]),
        validity_review: None,
        alpha: Some(Ratio::new(1, 100).unwrap()),
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let slot = ForecastId(Digest32([1; 32]));
    let unit = ForecastRaceUnit::binary(
        vec![ForecastPair {
            id: slot,
            weight: Ratio::ONE,
            baseline: Ratio::new(1, 4)?,
            candidate: Ratio::new(3, 4)?,
        }],
        RaceScaling::PerSlot,
    )?;
    let mut race = PairwiseRace::new(
        contract(MonitorKind::Race),
        RaceEstimand::WeightedSlotNormalized,
        ProofAdmission::DiagnosticOnly,
    )?;
    let first = race.advance_forecasts(0, &unit, vec![(slot, RaceResult::Binary(true))])?;
    let second = race.advance_forecasts(1, &unit, vec![(slot, RaceResult::Binary(true))])?;
    let missing = race.advance_forecasts(2, &unit, vec![(slot, RaceResult::Missing)])?;
    let roster = BlockRoster::freeze(vec![(slot, Ratio::ONE)])?;
    let half_covered = roster.evaluate(vec![(
        slot,
        BlockObservation::Resolved(Ratio::new(1, 2)?),
    )])?;
    let mut coverage = BlockPair::new(
        Ratio::new(4, 5)?,
        contract(MonitorKind::Coverage),
        ProofAdmission::DiagnosticOnly,
    )?;
    let mut snapshots = Vec::new();
    for ordinal in 0..32 {
        let step = coverage.advance(ordinal, half_covered)?;
        if ordinal == 23 || ordinal == 31 {
            snapshots.push(Value::object([
                ("units", Value::Int(i128::from(ordinal + 1))),
                ("e", Value::Float(step.monitor.e_value())),
                ("crossed", Value::Bool(step.monitor.first_crossing.is_some())),
            ]));
        }
    }
    let output = Value::object([
        ("fixture", Value::str("synthetic-supplied-forecasts")),
        ("validity", Value::str("Diagnostic")),
        ("certification", Value::Bool(false)),
        ("race_first_log_e", Value::Float(first.monitor.log_e)),
        ("race_second_e", Value::Float(second.monitor.e_value())),
        ("missing_slot_x", missing.input.x.to_value()),
        ("missing_slot_e", Value::Float(missing.monitor.e_value())),
        ("coverage", Value::Array(snapshots)),
        (
            "note",
            Value::str("Supplied conditional nulls lack admitted reviews; numerical crossings confer no skill or calibration claim."),
        ),
    ]);
    println!("{}", String::from_utf8(encode(&output)?)?);
    Ok(())
}
