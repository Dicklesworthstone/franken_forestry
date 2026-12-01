//! Runnable scoped causal admission and exact matched-pair arithmetic.
//! The study design and interval are fixture inputs, not certified field data.

use fforest_claim::measurand::{
    FamilyTransform, MeasurandFamily,
    causal::{self, AssignUnit, Assignment, CausalEvidence, Identification},
    change_family,
};
use fforest_core::money::wide::WorkBudget;
use fforest_core::refusal::REF_104;
use fforest_core::units::{ExactQty, MeasUnit, Ratio, UnitRegistry};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let record = causal::decode(include_bytes!(
        "../src/measurand/causal/causal_matched_block.json"
    ))?;
    let admitted = causal::admit(&record, record.population(), None, None)?;
    let registry = UnitRegistry::embedded()?;
    let observation = |amount| {
        registry.bind_exact(
            ExactQty::new(amount, 0, MeasUnit(1)),
            record.outcome().bases.clone(),
        )
    };
    let pairs = [
        (observation(9)?, observation(7)?),
        (observation(12)?, observation(8)?),
    ];
    let effect = admitted.paired_mean(&pairs, &registry, &mut WorkBudget::new(1_000_000)?)?;
    let mean = effect.quantity().ratio()?;
    assert_eq!(mean, Ratio::new(3, 1)?);
    change_family(
        &MeasurandFamily::World,
        &MeasurandFamily::PopulationEffect {
            evidence: admitted.evidence_id(),
        },
        Some(FamilyTransform::Causal(&admitted)),
    )?;
    println!("study: {}", record.digest());
    println!("matched-pair effect: {mean} kg green mass");
    println!("design evidence ceiling: {:?}", admitted.ceiling());

    let mut unidentified = record.draft().clone();
    unidentified.assignment = Assignment::Observational {
        unit: AssignUnit::Individual,
    };
    unidentified.identification = Identification::Unidentified;
    let unidentified = CausalEvidence::new(unidentified)?;
    let refusal = causal::admit(&unidentified, record.population(), None, None)
        .expect_err("an unidentified observational design cannot establish a population effect");
    assert_eq!(refusal.code(), REF_104);
    println!(
        "unidentified observational study: {} ({refusal})",
        refusal.code()
    );
    Ok(())
}
