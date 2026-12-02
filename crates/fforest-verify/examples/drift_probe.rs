//! Synthetic demonstration: no proof admission, live entropy, or calibration claim.
//! cargo run -p fforest-verify --example drift_probe
use fforest_core::cas;
use fforest_core::ids::{Digest32, StudyId};
use fforest_core::units::Ratio;
use fforest_verify::monitors::drift::{
    DriftLimits, DriftMonitor, DriftObservation, DriftRegistration, DriftStep,
    RandomnessKind, RankProofAdmission, draw_rank, fixture_key, replay,
};
use fforest_verify::monitors::{MonitorKind, NullBasis, NullContract};

fn configuration() -> (DriftRegistration, NullContract) {
    let id = |n| Digest32([n; 32]);
    let registration = DriftRegistration {
        study: StudyId(id(10)),
        segment: id(11),
        monitor: id(12),
        epoch: 0,
        first_ordinal: 0,
        alpha: Ratio::new(1, 100).unwrap(),
        allocation: id(13),
        randomness: RandomnessKind::PhiloxFixture,
    };
    let contract = NullContract {
        monitor: MonitorKind::Drift,
        basis: NullBasis::Diagnostic,
        order_and_scope: id(1),
        filtration: id(2),
        predictable_bets: id(3),
        moment_or_exchangeability: id(4),
        missingness: id(5),
        randomization: id(6),
        dependence: id(7),
        validity_review: None,
        alpha: None,
    };
    (registration, contract)
}

fn run(values: impl Iterator<Item = f64>) -> Result<(DriftMonitor, Vec<DriftStep>), Box<dyn std::error::Error>> {
    let (registration, contract) = configuration();
    let mut monitor = DriftMonitor::new(
        registration, contract, RankProofAdmission::DiagnosticOnly, DriftLimits::default(),
    )?;
    let mut steps = Vec::new();
    for value in values {
        let ordinal = monitor.next_ordinal().unwrap();
        let (_, lo, hi) = monitor.tie_range(value)?;
        let key = fixture_key(registration.study, registration.segment, registration.epoch, ordinal)?;
        let draw = draw_rank(lo, hi, &mut (0..).map(|i| key.word(i)), 64)?;
        let settlement = Digest32::derive("FFOREST-DRIFT-EXAMPLE-SETTLEMENT", &ordinal.to_le_bytes());
        steps.push(monitor.advance(
            ordinal, settlement, DriftObservation::Residual(value), &draw.consumed,
        )?);
    }
    Ok((monitor, steps))
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let (constant, steps) = run((0..64).map(|_| 0.0))?;
    println!(
        "Constant residuals: draws={}, wealth=[{}, {}], crossing={:?}, validity={:?}",
        constant.residuals().len(), constant.mean().lo(), constant.mean().hi(),
        constant.first_crossing(), constant.validity(),
    );
    let (registration, contract) = configuration();
    let records: Vec<_> = steps.iter().map(|s| s.record.clone()).collect();
    let replayed = replay(
        registration, contract.clone(), RankProofAdmission::DiagnosticOnly,
        DriftLimits::default(), &records,
    )?;
    assert_eq!(replayed.steps, steps);
    println!("Replayed {} audits with identical ranks, enclosures and digests.", records.len());

    let (rising, _) = run((0..32).map(f64::from))?;
    println!(
        "Increasing residuals: numerical crossing at ordinal {:?}; proof-backed crossing {:?}.",
        rising.first_crossing(), rising.first_proof_backed_crossing(),
    );

    let mut forged = records[0].clone();
    forged.material.as_mut().unwrap()[0] ^= 1;
    // Even rehashing the replacement cannot turn it into the registered Philox stream.
    forged.audit.as_mut().unwrap().random_material = cas::root(forged.material.as_ref().unwrap())?;
    let error = replay(
        registration, contract, RankProofAdmission::DiagnosticOnly,
        DriftLimits::default(), &[forged],
    ).unwrap_err();
    assert_eq!(error.code(), Some(219));
    println!("Altered fixture material correctly refused: {error}");
    Ok(())
}
