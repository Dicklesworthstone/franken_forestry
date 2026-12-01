//! Reproducible finite forecasts, with a wrong point mass and distinct auction outcomes.
use fforest_core::canonical::{Canonical, Value, encode, obj};
use fforest_core::ids::{Digest32, ForecastId};
use fforest_core::units::Ratio;
use fforest_verify::scores::{
    AuctionForecast, AuctionObservation, AuctionStatus, FiniteLaw, ForecastPair, ForecastRaceUnit,
    PriceNorm, PriceObservation, RaceResult, RaceScaling, ScoreDomain, ScoreOutcome, StatusLaw,
    StatusSet,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    use AuctionStatus::*;
    let half = Ratio::new(1, 2)?;
    let law = FiniteLaw::ensemble(&[1.0, 3.0])?;
    let statuses = StatusSet::new([AwardPriced, NoAward])?;
    let status = StatusLaw::new(statuses, vec![(AwardPriced, half), (NoAward, half)])?;
    let auction = AuctionForecast::new(
        status,
        FiniteLaw::dirac(1.0)?,
        PriceNorm::UpsetRate,
        Ratio::ONE,
    )?;
    let award = auction.score(AuctionObservation::Published {
        status: AwardPriced,
        price: Some(PriceObservation::new(100.0, 100.0, PriceNorm::UpsetRate)?),
    })?;
    let ScoreOutcome::Scored(award) = award else {
        return Err("published award was not scored".into());
    };
    let withdrawal = auction.score(AuctionObservation::Published {
        status: Withdrawn,
        price: None,
    })?;
    let unpublished = auction.score(AuctionObservation::Unpublished)?;
    let slot = ForecastId(Digest32([1; 32]));
    let pair = ForecastPair {
        id: slot,
        weight: Ratio::ONE,
        baseline: Ratio::new(1, 4)?,
        candidate: Ratio::new(3, 4)?,
    };
    let race = ForecastRaceUnit::binary(vec![pair], RaceScaling::PerSlot)?;
    let update = race.evaluate(vec![(slot, RaceResult::Binary(true))])?;
    let output = obj([
        ("paired_brier_gain", update.d_mean.to_value()),
        ("race_input", update.x.to_value()),
        ("award_at_upset", award.total.to_value()),
        ("ensemble_crps", law.crps(2.0)?.to_value()),
        (
            "normalized_crps",
            law.crps_normalized(2.0, ScoreDomain::new(0.0, 4.0)?)?
                .to_value(),
        ),
        ("pit", law.pit(1.0, half)?.to_value()),
        (
            "unpublished",
            Value::str(if matches!(unpublished, ScoreOutcome::Missing) {
                "Missing"
            } else {
                "unexpected"
            }),
        ),
        (
            "withdrawal",
            Value::str(if matches!(withdrawal, ScoreOutcome::Void) {
                "Void"
            } else {
                "unexpected"
            }),
        ),
        (
            "wrong_dirac_crps",
            FiniteLaw::dirac(12.0)?.crps(9.0)?.to_value(),
        ),
    ]);
    println!("{}", String::from_utf8(encode(&output)?)?);
    Ok(())
}
