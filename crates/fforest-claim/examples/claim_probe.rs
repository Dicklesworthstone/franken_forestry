//! A runnable K0 example; labels shown here are arithmetic projections, not
//! persisted claims, admitted observations or calibration certificates.
use fforest_claim::absence::{
    ClearanceFacts, ClearancePolicy, Coverage, ObservationModel, SurveyObservation, clearance,
    posterior_after_negative, present_occupancy, propagate,
};
use fforest_claim::claim::{EvidenceClass, evidence};
use fforest_core::time::{ForestTime, TimeInterval};
use fforest_core::units::{DecayLaw, Ratio};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let prior = Ratio::new(3, 10)?;
    let model = ObservationModel::new(Ratio::new(4, 5)?, Ratio::ZERO, None)?;
    let historical = posterior_after_negative(prior, &model)?;
    let transitioned = propagate(historical, Ratio::ZERO, Ratio::new(1, 5)?)?;
    let unknown_transition = present_occupancy(historical, None)?;
    let policy = ClearancePolicy::with_default_q_min(Ratio::ONE, DecayLaw::StepAfterSeasons(1))?;
    let facts = ClearanceFacts {
        observed: TimeInterval::new(ForestTime::from_micros(0), ForestTime::from_micros(1))?,
        clearance_expires: ForestTime::from_micros(10),
        extent_and_season_match: true,
        observation: SurveyObservation::NoDetection,
        coverage: Coverage::new(100, 100)?,
    };
    let before_expiry = clearance(&facts, &model, &policy, ForestTime::from_micros(2))?;
    let expired = clearance(&facts, &model, &policy, ForestTime::from_micros(10)).unwrap_err();
    assert_eq!(historical, Ratio::new(3, 38)?);
    assert_eq!(transitioned, Ratio::new(5, 19)?);
    assert_eq!(before_expiry.coverage(), Ratio::ONE);
    println!("survey-time occupancy: {historical}");
    println!("one-step occupancy with the stated transition: {transitioned}");
    println!(
        "current occupancy without a transition model: [{}, {}]",
        unknown_transition.lo(),
        unknown_transition.hi()
    );
    println!(
        "expiry: {} ({expired}); historical occupancy remains {historical}",
        expired.code()
    );
    println!(
        "Measured combined with Assumed: {:?}",
        evidence::meet(&EvidenceClass::Measured, &EvidenceClass::Assumed)
    );
    Ok(())
}
