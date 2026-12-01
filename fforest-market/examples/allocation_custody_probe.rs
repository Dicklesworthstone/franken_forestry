//! Allocation, source-preserving custody and quality projection in one scenario.
#[allow(dead_code)]
#[path = "allocation_probe.rs"]
mod fixture;

use fforest_core::{
    ids::{Digest32, FamilyDigest, HostId, TruthCommitment, WorldId, WorldKind},
    money::wide::{DEFAULT_WORK_LIMIT, WideFrac, WideInt, WorkBudget},
    units::RuleEditionId,
};
use fforest_market::woodflow::*;
use fixture::{Scenario, midnight, source};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let s = Scenario::new();
    let allocation = s.allocate()?;
    let routes: Vec<_> = s
        .pairs
        .iter()
        .map(|(economics, assessment)| AllocationRoute {
            economics,
            assessment,
        })
        .collect();
    let world = WorldKind::Sim {
        world: WorldId(Digest32::derive("allocation-custody-probe", b"world")),
        truth: TruthCommitment::new(
            FamilyDigest(Digest32::derive("allocation-custody-probe", b"family")),
            Digest32::derive("allocation-custody-probe", b"truth"),
            vec![],
            HostId::new("allocation-custody-probe")?,
        )?,
    };
    let custody = build_allocation_custody(
        &allocation,
        &AllocationRequest {
            scope: &s.scope,
            stocks: &s.stocks,
            outlets: &s.outlets,
            routes: &routes,
        },
        world,
        AllocationCohortPolicy::OldestCutFirst,
        &s.registry,
        DEFAULT_WORK_LIMIT,
    )?;
    assert_eq!(
        custody.transition().closing_quantity().fraction(),
        &WideFrac::integer(1000)
    );
    assert!(custody.state().exits().is_empty());
    let remainder = custody
        .lots()
        .iter()
        .find(|row| matches!(row.purpose, AllocationLotPurpose::Stranded { .. }))
        .expect("fixture leaves stranded stock");
    let lot = custody.state().lot(remainder.lot).expect("retained lot");
    assert_eq!(lot.quantity().fraction(), &WideFrac::integer(400));
    assert_eq!(lot.cohorts()[0].cut_at(), midnight(5, 31));
    let edition = RuleEditionId("allocation-custody-probe-salvage-v1".into());
    let rules = supplied_southern_pine_salvage_rules(
        edition.clone(),
        s.scope.product,
        CustodyStage::Landing,
        s.scope.per.clone(),
        Some(Digest32::derive(
            "allocation-custody-probe",
            b"salvage-product",
        )),
        source("supplied-assumed-sim-rule").source,
        &s.registry,
    )?;
    let day21 = project_degradation_utc(
        lot,
        &rules,
        &edition,
        midnight(6, 21),
        &s.registry,
        DEFAULT_WORK_LIMIT,
    )?;
    let expected = WideFrac::new(
        WideInt::from_i128(179),
        WideInt::from_i128(200),
        &mut WorkBudget::default(),
    )?;
    assert_eq!(
        day21.cohorts()[0].valuation(),
        &DegradeValuation::OriginalProduct { factor: expected }
    );
    let expired = project_degradation_utc(
        lot,
        &rules,
        &edition,
        midnight(9, 1),
        &s.registry,
        DEFAULT_WORK_LIMIT,
    )?;
    assert_eq!(expired.cohorts()[0].valuation(), &DegradeValuation::Expired);
    assert_eq!(expired.quantity().fraction(), &WideFrac::integer(400));
    println!("Synthetic Sim allocation: A=500, B=100, stranded=400 green short tons.");
    println!("All 1,000 tons remain at the landing; assignment has created no delivery.");
    println!("The stranded lot retains its May 31 cut clock after the June 1 allocation.");
    println!("On June 21 its supplied warm-season factor is exactly 179/200.");
    println!("On September 1 its product is expired; all 400 physical tons remain in custody.");
    println!("Allocation-to-custody scenario: {}", custody.digest());
    println!("Explicit oldest-cut-first attribution; Assumed inputs; no dispatch authority.");
    Ok(())
}
