use fforest_core::canonical::{Canonical, Value};
use fforest_core::data_contract::LicenceTier;
use fforest_core::ids::{Digest32, ForecastId, Url};
use fforest_core::snapshot::DocRef;
use fforest_core::units::Ratio;
use fforest_verify::monitors::{
    BlockObservation, BlockPair, BlockRoster, MonitorError, MonitorKind, NullBasis,
    NullContract, PairwiseRace, PathValidity, ProofAdmission,
};
use fforest_verify::scores::{
    ForecastPair, ForecastRaceUnit, RaceEstimand, RaceObservation, RaceResult,
    RaceRoster, RaceScaling,
};

fn r(n: i64, d: i64) -> Ratio {
    Ratio::new(n, d).unwrap()
}
fn id(n: u8) -> ForecastId {
    ForecastId(Digest32([n; 32]))
}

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
        alpha: Some(r(1, 100)),
    }
}

fn reviewed(kind: MonitorKind) -> (NullContract, ProofAdmission) {
    let mut c = contract(kind);
    c.validity_review = Some(DocRef::Stored {
        cas: Digest32([8; 32]),
        locator: Url::parse("https://example.invalid/review").unwrap(),
        licence: LicenceTier::T1PublicDomain,
    });
    let admission = ProofAdmission::ReviewedConditionalMoments {
        contract: c.digest().unwrap(),
    };
    (c, admission)
}

fn race() -> PairwiseRace {
    PairwiseRace::new(
        contract(MonitorKind::Race),
        RaceEstimand::WeightedRawScore,
        ProofAdmission::DiagnosticOnly,
    )
    .unwrap()
}

// Low-level supplied arithmetic input; raw forecasting integration is exercised
// separately through advance_forecasts, including mismatch and missing cases.
fn scalar_input(value: Ratio) -> fforest_verify::scores::RaceInput {
    let mut input = RaceRoster::with_common_span(Ratio::ONE, vec![(id(0), Ratio::ONE)])
        .unwrap()
        .evaluate(vec![(id(0), RaceObservation::Missing)])
        .unwrap();
    input.x = value;
    input.resolved = 1;
    input.missing = 0;
    input
}

#[test]
fn coverage_known_answer_and_sticky_crossing() {
    let c = contract(MonitorKind::Coverage);
    let mut monitor = BlockPair::new(r(4, 5), c, ProofAdmission::DiagnosticOnly).unwrap();
    let roster = BlockRoster::freeze(vec![(id(0), Ratio::ONE)]).unwrap();
    let input = roster
        .evaluate(vec![(id(0), BlockObservation::Resolved(r(1, 2)))])
        .unwrap();
    for ordinal in 0..32 {
        let step = monitor.advance(ordinal, input).unwrap();
        if ordinal == 0 {
            assert_eq!(step.monitor.log_e, 0.0);
        }
        if ordinal == 23 {
            assert!((step.monitor.e_value() - 26.534139352797673).abs() < 1e-9);
        }
        if ordinal < 31 {
            assert_eq!(step.monitor.first_crossing, None);
        }
        assert_eq!(step.monitor.validity, PathValidity::Diagnostic);
        assert!(!step.monitor.proof_backed_crossing());
    }
    assert!((monitor.log_e_value().exp() - 103.44663880868332).abs() < 1e-8);
    assert_eq!(monitor.first_crossing(), Some(31));
    let missing = roster
        .evaluate(vec![(id(0), BlockObservation::Missing)])
        .unwrap();
    for ordinal in 32..50 {
        let step = monitor.advance(ordinal, missing).unwrap();
        assert_eq!(step.monitor.first_crossing, Some(31));
    }
    assert!(monitor.log_e_value().exp() < 100.0);
}

#[test]
fn missingness_contributes_zero_to_both_complemented_arms() {
    let roster = BlockRoster::freeze((0..4).map(|n| (id(n), Ratio::ONE)).collect()).unwrap();
    for absent in [
        BlockObservation::Missing,
        BlockObservation::Void,
        BlockObservation::Redacted,
    ] {
        let input = roster
            .evaluate(vec![
                (id(3), BlockObservation::Resolved(Ratio::ZERO)),
                (id(1), BlockObservation::Resolved(Ratio::ONE)),
                (id(2), absent),
                (id(0), BlockObservation::Resolved(Ratio::ONE)),
            ])
            .unwrap();
        assert_eq!((input.x_up(), input.x_down()), (r(1, 2), r(1, 4)));
        assert_eq!((input.slots(), input.resolved()), (4, 3));
        assert_eq!(input.missing() + input.void() + input.redacted(), 1);
    }
    let input = roster
        .evaluate((0..4).map(|n| (id(n), BlockObservation::Missing)).collect())
        .unwrap();
    assert_eq!((input.x_up(), input.x_down()), (Ratio::ZERO, Ratio::ZERO));
}

#[test]
fn block_roster_checks_ids_weights_bounds_and_exact_weighting() {
    assert!(BlockRoster::freeze(vec![]).is_err());
    assert!(BlockRoster::freeze(vec![(id(1), Ratio::ZERO)]).is_err());
    assert!(BlockRoster::freeze(vec![(id(1), Ratio::ONE); 2]).is_err());
    let roster = BlockRoster::freeze(vec![(id(1), r(3, 1)), (id(0), Ratio::ONE)]).unwrap();
    let good = vec![
        (id(0), BlockObservation::Resolved(r(1, 4))),
        (id(1), BlockObservation::Missing),
    ];
    let input = roster.evaluate(good.clone()).unwrap();
    assert_eq!((input.x_up(), input.x_down()), (r(1, 16), r(3, 16)));
    let mut reordered = good.clone();
    reordered.reverse();
    assert_eq!(input, roster.evaluate(reordered).unwrap());
    assert!(roster.evaluate(vec![good[0]]).is_err());
    assert!(roster.evaluate(vec![good[0], good[0]]).is_err());
    assert!(
        roster
            .evaluate(vec![(id(0), BlockObservation::Resolved(r(5, 4))), good[1]])
            .is_err()
    );
    assert!(
        BlockRoster::freeze(vec![(id(0), r(i64::MAX, 1)), (id(1), Ratio::ONE)]).is_err()
    );
}

#[test]
fn race_missing_known_answer_and_first_bet_zero() {
    let roster = RaceRoster::with_common_span(
        Ratio::ONE,
        (0..4).map(|n| (id(n), Ratio::ONE)).collect(),
    )
    .unwrap();
    let input = roster
        .evaluate(vec![
            (
                id(0),
                RaceObservation::Resolved {
                    baseline_loss: r(1, 5),
                    candidate_loss: Ratio::ZERO,
                },
            ),
            (
                id(1),
                RaceObservation::Resolved {
                    baseline_loss: r(1, 10),
                    candidate_loss: Ratio::ZERO,
                },
            ),
            (
                id(2),
                RaceObservation::Resolved {
                    baseline_loss: Ratio::ZERO,
                    candidate_loss: r(1, 10),
                },
            ),
            (id(3), RaceObservation::Missing),
        ])
        .unwrap();
    let step = race().advance(0, input).unwrap();
    assert_eq!((step.input.d_mean, step.input.x), (r(-1, 5), r(2, 5)));
    assert_eq!(step.input.missing, 1);
    assert!(step.scalar_x < 0.4, "nearest 0.4 is above exact 2/5");
    assert_eq!(step.monitor.log_e, 0.0);
}

#[test]
fn actual_forecasts_feed_same_outcome_to_both_scores() {
    let unit = ForecastRaceUnit::binary(
        vec![ForecastPair {
            id: id(0),
            weight: Ratio::ONE,
            baseline: r(1, 4),
            candidate: r(3, 4),
        }],
        RaceScaling::PerSlot,
    )
    .unwrap();
    let mut monitor = PairwiseRace::new(
        contract(MonitorKind::Race),
        RaceEstimand::WeightedSlotNormalized,
        ProofAdmission::DiagnosticOnly,
    )
    .unwrap();
    let first = monitor
        .advance_forecasts(0, &unit, vec![(id(0), RaceResult::Binary(true))])
        .unwrap();
    assert_eq!(first.input.d_mean, r(1, 2));
    assert_eq!(first.input.x, Ratio::ONE);
    assert_eq!(first.monitor.log_e, 0.0);
    let next = monitor
        .advance_forecasts(1, &unit, vec![(id(0), RaceResult::Binary(true))])
        .unwrap();
    assert!((next.monitor.e_value() - 1.5).abs() < 1e-14);
    let missing = monitor
        .advance_forecasts(2, &unit, vec![(id(0), RaceResult::Missing)])
        .unwrap();
    assert_eq!(missing.input.x, Ratio::ZERO);
    assert!(missing.monitor.log_e < next.monitor.log_e);
}

#[test]
fn ordinal_and_input_failures_leave_race_unchanged() {
    let mut monitor = race();
    let input = scalar_input(Ratio::ONE);
    let first = monitor.advance(0, input).unwrap();
    for bad in [0, 2] {
        assert!(
            matches!(monitor.advance(bad, input), Err(MonitorError::Ordinal { expected: 1, found }) if found == bad)
        );
        assert_eq!(monitor.next_ordinal(), 1);
        assert_eq!(monitor.log_e_value(), first.monitor.log_e);
    }
    let mut wrong = input;
    wrong.estimand = RaceEstimand::WeightedSlotNormalized;
    assert_eq!(monitor.advance(1, wrong), Err(MonitorError::EstimandMismatch));
    wrong = input;
    wrong.x = r(2, 1);
    assert!(matches!(monitor.advance(1, wrong), Err(MonitorError::InvalidInput(_))));
    wrong = input;
    wrong.missing = usize::MAX;
    assert!(matches!(monitor.advance(1, wrong), Err(MonitorError::InvalidInput(_))));
    wrong = input;
    wrong.resolved = 0;
    wrong.missing = 1;
    assert!(matches!(monitor.advance(1, wrong), Err(MonitorError::InvalidInput(_))));
    assert_eq!(monitor.next_ordinal(), 1);
    assert_eq!(monitor.log_e_value(), first.monitor.log_e);
    assert!(monitor.advance(1, input).unwrap().monitor.log_e > 0.0);
}

#[test]
fn forecast_scoring_failure_is_atomic() {
    let unit = ForecastRaceUnit::binary(
        vec![ForecastPair {
            id: id(0),
            weight: Ratio::ONE,
            baseline: r(1, 4),
            candidate: r(3, 4),
        }],
        RaceScaling::Unit,
    )
    .unwrap();
    let mut monitor = race();
    for bad in [
        vec![],
        vec![(id(0), RaceResult::Scalar(Ratio::ONE))],
        vec![(id(1), RaceResult::Binary(true))],
    ] {
        assert!(matches!(monitor.advance_forecasts(0, &unit, bad), Err(MonitorError::Score(_))));
        assert_eq!((monitor.next_ordinal(), monitor.log_e_value()), (0, 0.0));
    }
}

#[test]
fn block_duplicate_and_skipped_ordinals_are_atomic() {
    let mut monitor = BlockPair::new(
        r(4, 5),
        contract(MonitorKind::Coverage),
        ProofAdmission::DiagnosticOnly,
    )
    .unwrap();
    let roster = BlockRoster::freeze(vec![(id(0), Ratio::ONE)]).unwrap();
    let input = roster
        .evaluate(vec![(id(0), BlockObservation::Resolved(r(1, 2)))])
        .unwrap();
    monitor.advance(0, input).unwrap();
    assert!(matches!(monitor.advance(0, input), Err(MonitorError::Ordinal { .. })));
    assert!(matches!(monitor.advance(2, input), Err(MonitorError::Ordinal { .. })));
    assert_eq!(monitor.next_ordinal(), 1);
    assert_eq!(monitor.log_e_value(), 0.0);
    monitor.advance(1, input).unwrap();
}

#[test]
fn full_refold_is_bit_identical() {
    let input = (0..150)
        .map(|n| scalar_input(r((n * 17 % 13) as i64, 12)))
        .collect::<Vec<_>>();
    let mut incremental = race();
    let mut original = Vec::new();
    for (n, value) in input.iter().enumerate() {
        original.push(incremental.advance(n as u32, *value).unwrap());
    }
    let mut rebuilt = race();
    for (n, value) in input.iter().enumerate() {
        let step = rebuilt.advance(n as u32, *value).unwrap();
        assert_eq!(step, original[n]);
        assert_eq!(step.monitor.log_e.to_bits(), original[n].monitor.log_e.to_bits());
    }
}

#[test]
fn proof_admission_binds_contract_and_does_not_follow_document_presence() {
    let (c, admission) = reviewed(MonitorKind::Race);
    let mut diagnostic = PairwiseRace::new(
        c.clone(),
        RaceEstimand::WeightedRawScore,
        ProofAdmission::DiagnosticOnly,
    )
    .unwrap();
    let mut backed = PairwiseRace::new(c.clone(), RaceEstimand::WeightedRawScore, admission).unwrap();
    for n in 0..20 {
        let d = diagnostic.advance(n, scalar_input(Ratio::ONE)).unwrap();
        let p = backed.advance(n, scalar_input(Ratio::ONE)).unwrap();
        assert_eq!(d.monitor.log_e.to_bits(), p.monitor.log_e.to_bits());
        assert_eq!(d.monitor.validity, PathValidity::Diagnostic);
        assert_eq!(p.monitor.validity, PathValidity::ProofBacked);
        if n == 19 {
            assert!(p.monitor.proof_backed_crossing());
            assert!(!d.monitor.proof_backed_crossing());
        }
    }
    let mut changed = c.clone();
    changed.dependence = Digest32([20; 32]);
    assert!(
        matches!(PairwiseRace::new(changed, RaceEstimand::WeightedRawScore, admission), Err(MonitorError::AdmissionMismatch))
    );
    let missing = contract(MonitorKind::Race);
    let admission = ProofAdmission::ReviewedConditionalMoments {
        contract: missing.digest().unwrap(),
    };
    assert!(
        matches!(PairwiseRace::new(missing, RaceEstimand::WeightedRawScore, admission), Err(MonitorError::MissingReview))
    );
    let mut rank = c;
    rank.basis = NullBasis::RankExchangeability;
    let admission = ProofAdmission::ReviewedConditionalMoments {
        contract: rank.digest().unwrap(),
    };
    assert!(
        matches!(PairwiseRace::new(rank, RaceEstimand::WeightedRawScore, admission), Err(MonitorError::UnsupportedBasis))
    );
}

#[test]
fn invalid_null_contracts_and_means_refuse() {
    let c = contract(MonitorKind::Race);
    let mut bad = c.clone();
    bad.basis = NullBasis::Diagnostic;
    assert!(bad.validate().is_err());
    bad = c.clone();
    bad.alpha = None;
    assert!(bad.validate().is_err());
    for alpha in [Ratio::ZERO, Ratio::ONE, r(-1, 100)] {
        bad = c.clone();
        bad.alpha = Some(alpha);
        assert!(bad.validate().is_err());
    }
    assert!(
        matches!(BlockPair::new(r(1, 2), c, ProofAdmission::DiagnosticOnly), Err(MonitorError::WrongMonitor))
    );
    for mean in [Ratio::ZERO, Ratio::ONE, r(-1, 10)] {
        assert!(
            matches!(BlockPair::new(mean, contract(MonitorKind::Coverage), ProofAdmission::DiagnosticOnly), Err(MonitorError::InvalidMean))
        );
    }
    // Exact interior rationals can round to binary64 endpoints. Never let the
    // lifted constructor panic or silently replace them with another null.
    let almost_one = Ratio::from_parts(i64::MAX - 1, i64::MAX as u64).unwrap();
    assert!(
        matches!(BlockPair::new(almost_one, contract(MonitorKind::Coverage), ProofAdmission::DiagnosticOnly), Err(MonitorError::UnrepresentableProbability))
    );
}

#[test]
fn diagnostic_contract_has_no_inferential_threshold() {
    let mut c = contract(MonitorKind::Race);
    c.basis = NullBasis::Diagnostic;
    c.alpha = None;
    let mut monitor = PairwiseRace::new(
        c,
        RaceEstimand::WeightedRawScore,
        ProofAdmission::DiagnosticOnly,
    )
    .unwrap();
    for n in 0..100 {
        let step = monitor.advance(n, scalar_input(Ratio::ONE)).unwrap();
        assert_eq!(step.monitor.first_crossing, None);
    }
    assert!(monitor.log_e_value() > 10.0);
}

#[test]
fn null_contract_canonical_roundtrip_and_field_binding() {
    let c = contract(MonitorKind::Race);
    let bytes = c.p8_bytes().unwrap();
    assert_eq!(NullContract::from_p8(&bytes).unwrap(), c);
    assert_eq!(c.digest().unwrap(), Digest32::derive("FMT-NULL-1", &bytes));
    let text = String::from_utf8(bytes.clone()).unwrap();
    assert!(text.starts_with("{\"alpha\":\"1/100\",\"basis\":\"ConditionalMoments\",\"dependence\":"));
    assert!(text.ends_with(",\"validity_review\":null}"));
    assert!(NullContract::from_p8(text.replace("1/100", "2/200").as_bytes()).is_err());
    assert!(NullContract::from_p8(text.replacen('{', "{\"extra\":0,", 1).as_bytes()).is_err());
    assert!(
        NullContract::from_p8(text.replacen('{', "{\"alpha\":\"1/100\",", 1).as_bytes()).is_err()
    );
    assert!(NullContract::from_p8([bytes.as_slice(), b"\n"].concat().as_slice()).is_err());
    let mut changed = c.clone();
    changed.filtration = Digest32([9; 32]);
    assert_ne!(changed.digest().unwrap(), c.digest().unwrap());
    // Codec validates the semantic field set even when called on a Value.
    let Value::Object(mut fields) = c.to_value() else { unreachable!() };
    fields.push(("alpha".into(), Value::str("1/100")));
    assert!(NullContract::from_value(&Value::Object(fields)).is_err());
    let (reviewed, _) = reviewed(MonitorKind::Coverage);
    assert_eq!(
        NullContract::from_p8(&reviewed.p8_bytes().unwrap()).unwrap(),
        reviewed
    );
}

// Exact integer comparison to a binary64 number in (0,1]. This independent
// assertion checks directed projection using the exported consumed value.
fn scalar_le_ratio(x: f64, value: Ratio) -> bool {
    if x == 0.0 {
        return value >= Ratio::ZERO;
    }
    let bits = x.to_bits();
    let sig = u128::from((bits & ((1_u64 << 52) - 1)) + (1_u64 << 52));
    let power = 1075 - ((bits >> 52) & 2047);
    sig * value.den() as u128 <= (value.num() as u128) << power
}

#[test]
fn consumed_probabilities_round_down_even_near_binary64_boundaries() {
    let cases = [
        r(2, 5),
        r(1, 3),
        r(4, 5),
        Ratio::from_parts(1, u64::MAX).unwrap(),
        Ratio::from_parts(i64::MAX - 1, i64::MAX as u64).unwrap(),
        Ratio::from_parts((1_i64 << 53) + 3, (1_u64 << 54) + 7).unwrap(),
        Ratio::from_parts(i64::MAX, u64::MAX).unwrap(),
    ];
    for value in cases {
        let step = race().advance(0, scalar_input(value)).unwrap();
        assert!(scalar_le_ratio(step.scalar_x, value), "{value}: {}", step.scalar_x);
        assert!(step.scalar_x >= 0.0 && step.scalar_x <= 1.0);
    }
    let roster = BlockRoster::freeze(vec![(id(0), Ratio::ONE)]).unwrap();
    let input = roster
        .evaluate(vec![(id(0), BlockObservation::Resolved(r(1, 3)))])
        .unwrap();
    let mut monitor = BlockPair::new(
        r(1, 2),
        contract(MonitorKind::Coverage),
        ProofAdmission::DiagnosticOnly,
    )
    .unwrap();
    let step = monitor.advance(0, input).unwrap();
    assert!(scalar_le_ratio(step.scalar_up, r(1, 3)));
    assert!(scalar_le_ratio(step.scalar_down, r(2, 3)));
    assert!(step.scalar_down < 1.0 - step.scalar_up);
}

#[test]
fn long_two_arm_paths_use_log_mixture_without_overflow() {
    let roster = BlockRoster::freeze(vec![(id(0), Ratio::ONE)]).unwrap();
    let input = roster
        .evaluate(vec![(id(0), BlockObservation::Resolved(Ratio::ZERO))])
        .unwrap();
    let mut monitor = BlockPair::new(
        r(4, 5),
        contract(MonitorKind::Coverage),
        ProofAdmission::DiagnosticOnly,
    )
    .unwrap();
    for n in 0..3000 {
        assert!(monitor.advance(n, input).unwrap().monitor.log_e.is_finite());
    }
    assert!(monitor.log_e_value() > 710.0);
    assert!(monitor.first_crossing().is_some());
}

#[test]
fn invalid_manual_contract_never_encodes_or_hashes() {
    let mut c = contract(MonitorKind::Race);
    c.basis = NullBasis::Diagnostic;
    assert!(c.p8_bytes().is_err());
    assert!(c.digest().is_err());
    c.basis = NullBasis::ConditionalMoments;
    c.alpha = None;
    assert!(c.p8_bytes().is_err());
    assert!(c.digest().is_err());
}
