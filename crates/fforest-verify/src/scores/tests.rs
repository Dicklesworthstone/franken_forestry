use super::*;
use fforest_core::canonical;

fn r(n: i64, d: i64) -> Ratio {
    Ratio::new(n, d).unwrap()
}
fn atom(at: f64, n: i64, d: i64) -> Atom {
    Atom {
        at,
        probability: r(n, d),
    }
}
fn near(a: f64, b: f64) {
    assert!(
        (a - b).abs() <= 2e-13 * (1.0 + a.abs().max(b.abs())),
        "{a} != {b}"
    );
}

#[test]
fn dirac_wrong_forecast_is_retained_and_penalized() {
    let law = FiniteLaw::dirac(12.0).unwrap();
    assert_eq!(law.crps(12.0), Ok(0.0));
    assert_eq!(law.crps(9.0), Ok(3.0));
    assert_eq!(law.crps(16.0), Ok(4.0));
    assert_eq!(law.pit(12.0, r(1, 3)), Ok(r(1, 3)));
    assert_eq!(law.pit(9.0, r(1, 3)), Ok(Ratio::ZERO));
    assert_eq!(law.pit(16.0, r(1, 3)), Ok(Ratio::ONE));
}

#[test]
fn normalization_is_exact_no_tolerance_or_renormalization() {
    for atoms in [
        vec![],
        vec![atom(1.0, 999_999, 1_000_000)],
        vec![atom(1.0, 1, 1), atom(2.0, 1, 1)],
        vec![atom(1.0, -1, 4), atom(2.0, 5, 4)],
    ] {
        assert!(matches!(
            FiniteLaw::discrete(atoms),
            Err(ScoreError::InvalidLaw(_))
        ));
    }
    assert_eq!(FiniteLaw::dirac(f64::NAN), Err(ScoreError::NonFinite));
    assert_eq!(
        FiniteLaw::discrete(vec![atom(1.0, 1, 1), atom(f64::INFINITY, 0, 1)]),
        Err(ScoreError::NonFinite)
    );
    assert!(FiniteLaw::ensemble(&[]).is_err());
}

#[test]
fn canonical_roster_is_order_invariant_and_merges_duplicates() {
    let a = FiniteLaw::discrete(vec![atom(0.0, 1, 4), atom(4.0, 1, 4), atom(-0.0, 1, 2)]).unwrap();
    let b = FiniteLaw::discrete(vec![atom(4.0, 1, 4), atom(0.0, 3, 4), atom(8.0, 0, 1)]).unwrap();
    assert_eq!(a, b);
    assert_eq!(a.atoms().len(), 2);
    assert_eq!(a.atoms()[0].at.to_bits(), 0);
    for y in [-5.0, 0.0, 1.0, 4.0, 8.0] {
        assert_eq!(a.crps(y), b.crps(y));
    }
    let c = FiniteLaw::ensemble(&[4.0, 0.0, 0.0, 0.0]).unwrap();
    assert_eq!(a, c);
}

// Independent quadratic expectation identity, used only as an oracle. The
// production implementation integrates the CDF in linear time.
fn quadratic_oracle(atoms: &[(Ratio, Ratio)], y: Ratio) -> Ratio {
    fn abs(a: Ratio) -> Ratio {
        if a < Ratio::ZERO {
            a.checked_neg().unwrap()
        } else {
            a
        }
    }
    let mut first = Ratio::ZERO;
    let mut second = Ratio::ZERO;
    for &(x, p) in atoms {
        first = add(first, mul(p, abs(sub(x, y).unwrap())).unwrap()).unwrap();
        for &(z, q) in atoms {
            second = add(
                second,
                mul(mul(p, q).unwrap(), abs(sub(x, z).unwrap())).unwrap(),
            )
            .unwrap();
        }
    }
    sub(first, div(second, r(2, 1)).unwrap()).unwrap()
}

#[test]
fn rational_and_float_crps_match_independent_quadratic_oracle() {
    for a in 0..=6 {
        for b in 0..=(6 - a) {
            let atoms = [
                (r(-2, 1), r(a, 6)),
                (r(0, 1), r(b, 6)),
                (r(4, 1), r(6 - a - b, 6)),
            ];
            let law = FiniteLaw::discrete(
                atoms
                    .iter()
                    .map(|&(at, probability)| Atom {
                        at: at.as_f64(),
                        probability,
                    })
                    .collect(),
            )
            .unwrap();
            for y in -10..=12 {
                let y = r(y, 2);
                let expected = quadratic_oracle(&atoms, y);
                assert_eq!(crps_exact(&atoms, y), Ok(expected));
                near(law.crps(y.as_f64()).unwrap(), expected.as_f64());
            }
        }
    }
}

#[test]
fn committed_known_answers_are_shared_scalar_fixtures() {
    let bytes = include_bytes!("../../tests/golden/scores/crps_kat.json");
    let value = canonical::decode(bytes.strip_suffix(b"\n").unwrap_or(bytes)).unwrap();
    let cases = value.get("cases").unwrap().as_array().unwrap();
    assert!(cases.len() >= 5);
    for case in cases {
        let atoms: Vec<(Ratio, Ratio)> = case
            .get("atoms")
            .unwrap()
            .as_array()
            .unwrap()
            .iter()
            .map(|atom| {
                let pair = atom.as_array().unwrap();
                (
                    pair[0].as_str().unwrap().parse().unwrap(),
                    pair[1].as_str().unwrap().parse().unwrap(),
                )
            })
            .collect();
        let y: Ratio = case.get("y").unwrap().as_str().unwrap().parse().unwrap();
        let expected: Ratio = case.get("crps").unwrap().as_str().unwrap().parse().unwrap();
        assert_eq!(crps_exact(&atoms, y), Ok(expected));
        let law = FiniteLaw::discrete(
            atoms
                .iter()
                .map(|&(at, probability)| Atom {
                    at: at.as_f64(),
                    probability,
                })
                .collect(),
        )
        .unwrap();
        near(law.crps(y.as_f64()).unwrap(), expected.as_f64());
    }
}

#[test]
fn proper_scores_are_minimized_by_truth_on_probability_grid() {
    let truth = r(1, 4);
    let expected = |report| {
        add(
            mul(
                sub(Ratio::ONE, truth).unwrap(),
                brier(report, false).unwrap(),
            )
            .unwrap(),
            mul(truth, brier(report, true).unwrap()).unwrap(),
        )
        .unwrap()
    };
    let optimum = expected(truth);
    for n in 0..=20 {
        let p = r(n, 20);
        assert!(expected(p) >= optimum);
        if p != truth {
            assert!(expected(p) > optimum);
        }
        let law = FiniteLaw::bernoulli(p).unwrap();
        near(law.crps(0.0).unwrap(), brier(p, false).unwrap().as_f64());
        near(law.crps(1.0).unwrap(), brier(p, true).unwrap().as_f64());
    }
    for (p, outcome, expected) in [(0, false, 0), (1, true, 0), (0, true, 1), (1, false, 1)] {
        assert_eq!(brier(r(p, 1), outcome), Ok(r(expected, 1)));
    }
    assert!(brier(r(3, 2), true).is_err());
}

#[test]
fn cdf_integral_preserves_small_scores_without_cancellation() {
    let law = FiniteLaw::discrete(vec![
        atom(0.0, 1, 1_000_000_000),
        atom(1e12, 999_999_999, 1_000_000_000),
    ])
    .unwrap();
    near(law.crps(1e12).unwrap(), 1e-6);
    let near_one = Ratio::from_parts(i64::MAX - 1, i64::MAX as u64).unwrap();
    let law = FiniteLaw::bernoulli(near_one).unwrap();
    assert!(law.crps(1.0).unwrap() > 0.0);
}

#[test]
fn full_shifted_support_is_required_for_range_normalization() {
    let law = FiniteLaw::ensemble(&[100.0, 200.0]).unwrap();
    let domain = ScoreDomain::new(100.0, 200.0).unwrap();
    assert_eq!(law.crps_normalized(150.0, domain), Ok(0.25));
    assert_eq!(
        law.crps_normalized(0.0, domain),
        Err(ScoreError::OutsideSupport)
    );
    assert_eq!(
        law.crps_normalized(150.0, ScoreDomain::new(50.0, 150.0).unwrap()),
        Err(ScoreError::OutsideSupport)
    );
    assert_eq!(ScoreDomain::new(2.0, 2.0), Err(ScoreError::ZeroWidth));
    assert_eq!(
        ScoreDomain::new(-f64::MAX, f64::MAX),
        Err(ScoreError::ZeroWidth)
    );
    assert_eq!(ScoreDomain::new(f64::NAN, 1.0), Err(ScoreError::NonFinite));
    let a = FiniteLaw::dirac(100.0).unwrap();
    let b = FiniteLaw::dirac(200.0).unwrap();
    for n in 0..=100 {
        let y = 100.0 + n as f64;
        let difference =
            a.crps_normalized(y, domain).unwrap() - b.crps_normalized(y, domain).unwrap();
        assert!(difference.abs() <= 1.0);
    }
}

#[test]
fn missing_slot_crps_bounds_are_attained_not_sampled() {
    let law = FiniteLaw::discrete(vec![atom(0.0, 1, 4), atom(4.0, 3, 4)]).unwrap();
    let domain = ScoreDomain::new(0.0, 4.0).unwrap();
    assert_eq!(
        law.crps_bounds(domain),
        Ok(ScoreBounds {
            min: 0.25,
            max: 2.25
        })
    );
    assert_eq!(
        law.normalized_bounds(domain),
        Ok(ScoreBounds {
            min: 0.0625,
            max: 0.5625
        })
    );
    // The median lies outside this allowed outcome region; clamp it to its edge.
    assert_eq!(
        law.crps_bounds(ScoreDomain::new(8.0, 9.0).unwrap()),
        Ok(ScoreBounds {
            min: 4.25,
            max: 5.25
        })
    );
    for n in 0..=100 {
        let score = law.crps(n as f64 / 25.0).unwrap();
        assert!((0.25..=2.25).contains(&score));
    }
}

#[test]
fn exact_pit_uses_left_cdf_and_a_supplied_independent_tie_draw() {
    let law = FiniteLaw::discrete(vec![atom(1.0, 1, 4), atom(2.0, 1, 2), atom(3.0, 1, 4)]).unwrap();
    assert_eq!(law.pit(2.0, Ratio::ZERO), Ok(r(1, 4)));
    assert_eq!(law.pit(2.0, r(1, 2)), Ok(r(1, 2)));
    assert_eq!(law.pit(2.0, Ratio::ONE), Ok(r(3, 4)));
    assert_eq!(law.pit(1.5, r(1, 2)), Ok(r(1, 4)));
    assert!(law.pit(2.0, r(3, 2)).is_err());
    assert_eq!(
        law.pit(f64::INFINITY, Ratio::ZERO),
        Err(ScoreError::NonFinite)
    );
}

#[test]
fn central_coverage_uses_exact_cdf_comparisons_including_ties() {
    let law = FiniteLaw::ensemble(&(0..40).map(|x| x as f64).collect::<Vec<_>>()).unwrap();
    assert_eq!(
        law.coverage(14.0).unwrap(),
        Coverage {
            at_50: true,
            at_80: true,
            at_95: true
        }
    );
    assert_eq!(
        law.coverage(5.0).unwrap(),
        Coverage {
            at_50: false,
            at_80: true,
            at_95: true
        }
    );
    assert_eq!(
        law.coverage(0.0).unwrap(),
        Coverage {
            at_50: false,
            at_80: false,
            at_95: true
        }
    );
    assert_eq!(
        law.coverage(39.0).unwrap(),
        Coverage {
            at_50: false,
            at_80: false,
            at_95: false
        }
    );
    assert_eq!(law.covers(14.0, Ratio::ONE), Err(ScoreError::InvalidLevel));
}

#[test]
fn interval_known_answers_and_extreme_levels() {
    let forecast = IntervalForecast::new(2.0, 6.0, r(4, 5)).unwrap();
    for (y, expected) in [(4, 4), (1, 14), (7, 14), (-2, 44)] {
        assert_eq!(forecast.score(y as f64), Ok(expected as f64));
        assert_eq!(
            interval_score_exact(r(2, 1), r(6, 1), r(4, 5), r(y, 1)),
            Ok(r(expected, 1))
        );
    }
    assert_eq!(
        forecast.score_bounds(ScoreDomain::new(0.0, 10.0).unwrap()),
        Ok(ScoreBounds {
            min: 4.0,
            max: 44.0
        })
    );
    assert!(IntervalForecast::new(6.0, 2.0, r(4, 5)).is_err());
    assert_eq!(
        IntervalForecast::new(2.0, 6.0, Ratio::ONE),
        Err(ScoreError::InvalidLevel)
    );
    let extreme = Ratio::from_parts(i64::MAX - 1, i64::MAX as u64).unwrap();
    assert!(
        IntervalForecast::new(0.0, 1.0, extreme)
            .unwrap()
            .score(2.0)
            .unwrap()
            .is_finite()
    );
    assert_eq!(
        interval_score_exact(Ratio::ZERO, Ratio::ONE, extreme, Ratio::ZERO),
        Ok(Ratio::ONE)
    );
    let miss = Ratio::from_parts(1, i64::MAX as u64).unwrap();
    assert_eq!(
        interval_score_exact(Ratio::ZERO, Ratio::ZERO, extreme, miss),
        Ok(r(2, 1))
    );
    // An exact zero-width interval is legal as two equal reported quantiles.
    assert_eq!(
        IntervalForecast::new(3.0, 3.0, r(1, 2)).unwrap().score(4.0),
        Ok(4.0)
    );
}

fn status_law() -> StatusLaw {
    use AuctionStatus::*;
    StatusLaw::new(
        StatusSet::new([AwardPriced, AwardUnpriced, NoAward]).unwrap(),
        vec![
            (AwardPriced, r(3, 4)),
            (AwardUnpriced, r(1, 8)),
            (NoAward, r(1, 8)),
        ],
    )
    .unwrap()
}

fn auction() -> AuctionForecast {
    AuctionForecast::new(
        status_law(),
        FiniteLaw::dirac(1.0).unwrap(),
        PriceNorm::UpsetRate,
        Ratio::ONE,
    )
    .unwrap()
}

#[test]
fn multicategory_laws_require_the_entire_frozen_roster() {
    use AuctionStatus::*;
    let statuses = StatusSet::new([AwardPriced, NoAward]).unwrap();
    for probabilities in [
        vec![(AwardPriced, Ratio::ONE)],
        vec![(AwardPriced, r(1, 2)), (AwardPriced, r(1, 2))],
        vec![(NoAward, r(1, 2)), (AwardPriced, r(1, 2))],
        vec![(AwardPriced, r(1, 4)), (NoAward, r(1, 4))],
    ] {
        assert!(StatusLaw::new(statuses.clone(), probabilities).is_err());
    }
    assert!(StatusSet::new([AwardPriced, AwardPriced]).is_err());
    assert!(StatusSet::new([]).is_err());
    let law = status_law();
    assert_eq!(law.brier(AwardPriced), Ok(ScoreOutcome::Scored(r(3, 32))));
    assert_eq!(law.brier(NoAward), Ok(ScoreOutcome::Scored(r(43, 32))));
    assert_eq!(law.brier(Withdrawn), Ok(ScoreOutcome::Void));
    assert_eq!(law.score_bounds(), Ok((r(3, 32), r(43, 32))));
}

#[test]
fn auctions_distinguish_award_at_upset_unpriced_no_award_void_and_missing() {
    use AuctionStatus::*;
    let forecast = auction();
    let priced = |price| AuctionObservation::Published {
        status: AwardPriced,
        price: Some(PriceObservation::new(price, 100.0, PriceNorm::UpsetRate).unwrap()),
    };
    let ScoreOutcome::Scored(at_upset) = forecast.score(priced(100.0)).unwrap() else {
        panic!()
    };
    assert_eq!(at_upset.status, r(3, 32));
    assert_eq!(at_upset.price, Some(0.0));
    assert_eq!(at_upset.total, 3.0 / 32.0);
    let ScoreOutcome::Scored(over_upset) = forecast.score(priced(150.0)).unwrap() else {
        panic!()
    };
    assert_eq!(over_upset.total, 19.0 / 32.0);
    for status in [NoAward, AwardUnpriced] {
        let ScoreOutcome::Scored(score) = forecast
            .score(AuctionObservation::Published {
                status,
                price: None,
            })
            .unwrap()
        else {
            panic!()
        };
        assert_eq!(score.status, r(43, 32));
        assert_eq!(score.price, None);
    }
    assert_eq!(
        forecast.score(AuctionObservation::Published {
            status: Withdrawn,
            price: None
        }),
        Ok(ScoreOutcome::Void)
    );
    assert_eq!(
        forecast.score(AuctionObservation::NotObservable),
        Ok(ScoreOutcome::Void)
    );
    assert_eq!(
        forecast.score(AuctionObservation::Unpublished),
        Ok(ScoreOutcome::Missing)
    );
}

#[test]
fn price_normalizer_and_status_contracts_cannot_be_swapped() {
    use AuctionStatus::*;
    let forecast = auction();
    assert_eq!(
        forecast.score(AuctionObservation::Published {
            status: AwardPriced,
            price: Some(
                PriceObservation::new(100.0, 100.0, PriceNorm::PublishedAppraisal).unwrap()
            )
        }),
        Err(ScoreError::NormalizerMismatch)
    );
    assert!(
        forecast
            .score(AuctionObservation::Published {
                status: AwardPriced,
                price: None
            })
            .is_err()
    );
    assert!(
        forecast
            .score(AuctionObservation::Published {
                status: NoAward,
                price: Some(PriceObservation::new(100.0, 100.0, PriceNorm::UpsetRate).unwrap())
            })
            .is_err()
    );
    assert!(PriceObservation::new(1.0, 0.0, PriceNorm::UpsetRate).is_err());
    assert!(PriceObservation::new(1.0, -1.0, PriceNorm::UpsetRate).is_err());
    assert!(
        AuctionForecast::new(
            status_law(),
            FiniteLaw::dirac(1.0).unwrap(),
            PriceNorm::UpsetRate,
            r(-1, 1)
        )
        .is_err()
    );
}

#[test]
fn auction_missing_bounds_include_every_status_and_conditional_price() {
    let forecast = auction();
    assert_eq!(
        forecast.score_bounds(None),
        Err(ScoreError::UnsupportedForm)
    );
    assert_eq!(
        forecast.score_bounds(Some(ScoreDomain::new(0.0, 4.0).unwrap())),
        Ok(ScoreBounds {
            min: 3.0 / 32.0,
            max: 99.0 / 32.0
        })
    );
    let zero_weight = AuctionForecast::new(
        status_law(),
        FiniteLaw::dirac(1.0).unwrap(),
        PriceNorm::UpsetRate,
        Ratio::ZERO,
    )
    .unwrap();
    assert_eq!(
        zero_weight.score_bounds(None),
        Ok(ScoreBounds {
            min: 3.0 / 32.0,
            max: 43.0 / 32.0
        })
    );
}

#[test]
fn invalid_or_unrepresentable_scores_never_become_zero_or_nan() {
    let law = FiniteLaw::dirac(f64::MAX).unwrap();
    assert_eq!(law.crps(-f64::MAX), Err(ScoreError::ArithmeticOverflow));
    assert_eq!(law.crps(f64::NAN), Err(ScoreError::NonFinite));
    assert_eq!(
        IntervalForecast::new(0.0, 1.0, r(4, 5))
            .unwrap()
            .score(f64::INFINITY),
        Err(ScoreError::NonFinite)
    );
    assert_eq!(
        brier(Ratio::from_parts(1, u64::MAX).unwrap(), false),
        Err(ScoreError::ArithmeticOverflow)
    );
    assert_eq!(skill(0.0, 0.0), Ok(None));
    assert_eq!(skill(1.0, 2.0), Ok(Some(0.5)));
    assert_eq!(skill(2.0, 1.0), Ok(Some(-1.0)));
    assert!(skill(-1.0, 1.0).is_err());
    assert_eq!(skill(f64::NAN, 1.0), Err(ScoreError::NonFinite));
}

#[test]
fn paired_crps_bounds_match_same_outcome_quadratic_oracle() {
    // Unsorted, duplicated and zero-mass atoms, and an outcome domain
    // that can cut through either law. All possible extrema occur at knots.
    for i in 0..=4 {
        for j in 0..=4 {
            let baseline = [(r(4, 1), r(i, 4)), (r(-1, 1), r(4 - i, 4))];
            let candidate = [
                (r(2, 1), r(j, 8)),
                (Ratio::ZERO, r(4 - j, 4)),
                (r(2, 1), r(j, 8)),
            ];
            for (a, b) in [(-3, 5), (0, 3), (-4, -2), (2, 3), (5, 7)] {
                let (lo, hi) = (r(a, 1), r(b, 1));
                let bounds = crps_pair_bounds_exact(&baseline, &candidate, lo, hi).unwrap();
                let values = [lo, hi, r(-1, 1), Ratio::ZERO, r(2, 1), r(4, 1)].map(|knot| {
                    let y = knot.clamp(lo, hi);
                    sub(
                        quadratic_oracle(&baseline, y),
                        quadratic_oracle(&candidate, y),
                    )
                    .unwrap()
                });
                assert_eq!(bounds.min, *values.iter().min().unwrap());
                assert_eq!(bounds.max, *values.iter().max().unwrap());
                assert_eq!(
                    bounds.span().unwrap(),
                    values
                        .into_iter()
                        .map(|v| v.max(v.checked_neg().unwrap()))
                        .max()
                        .unwrap()
                );
            }
        }
    }
}

#[test]
fn paired_spans_preserve_zero_and_enforce_admission() {
    let law = [(r(-1, 1), r(1, 2)), (r(1, 1), r(1, 2))];
    let bounds = crps_pair_bounds_exact(&law, &law, r(-5, 1), r(5, 1)).unwrap();
    assert_eq!(bounds.span(), Ok(Ratio::ZERO));
    assert_eq!(
        crps_pair_bounds_exact(&law, &law, Ratio::ONE, Ratio::ONE),
        Err(ScoreError::ZeroWidth)
    );
    assert!(crps_pair_bounds_exact(&law, &[], Ratio::ZERO, Ratio::ONE).is_err());
    assert_eq!(
        brier_pair_bounds(r(1, 4), r(3, 4)),
        Ok(PairedLossBounds {
            min: r(-1, 2),
            max: r(1, 2)
        })
    );
    assert!(brier_pair_bounds(Ratio::ONE, r(5, 4)).is_err());
}

#[test]
fn equal_admitted_laws_cancel_before_unrepresentable_absolute_scores() {
    let extreme = Ratio::from_parts(1, u64::MAX).unwrap();
    assert_eq!(
        brier_pair_bounds(extreme, extreme).unwrap().span(),
        Ok(Ratio::ZERO)
    );
    let x = r(i64::MAX, 1);
    let equivalent = [(x, r(1, 2)), (x, r(1, 2))];
    assert_eq!(
        crps_pair_bounds_exact(&equivalent, &[(x, Ratio::ONE)], r(-1, 1), Ratio::ZERO)
            .unwrap()
            .span(),
        Ok(Ratio::ZERO)
    );
}

#[test]
fn raw_scalar_outcomes_are_scored_against_both_frozen_laws() {
    use fforest_core::ids::{Digest32, ForecastId};
    let id = ForecastId(Digest32([11; 32]));
    let row = ForecastPair {
        id,
        weight: Ratio::ONE,
        baseline: vec![(r(12, 1), Ratio::ONE)],
        candidate: vec![(r(13, 1), Ratio::ONE)],
    };
    for (scale, expected_x) in [
        (RaceScaling::Unit, r(5, 8)),
        (RaceScaling::PerSlot, Ratio::ONE),
    ] {
        let unit = ForecastRaceUnit::normalized_crps(vec![row.clone()], r(10, 1), r(14, 1), scale)
            .unwrap();
        let input = unit
            .evaluate(vec![(id, RaceResult::Scalar(r(13, 1)))])
            .unwrap();
        assert_eq!((input.d_mean, input.x), (r(1, 4), expected_x));
        assert_eq!(
            unit.evaluate(vec![(id, RaceResult::Scalar(r(9, 1)))]),
            Err(ScoreError::OutsideSupport)
        );
        assert!(unit.evaluate(vec![(id, RaceResult::Binary(true))]).is_err());
        assert_eq!(unit.evaluate(vec![]), Err(ScoreError::RosterMismatch));
    }
    assert!(matches!(
        ForecastRaceUnit::normalized_crps(vec![row], r(10, 1), r(12, 1), RaceScaling::Unit),
        Err(ScoreError::OutsideSupport)
    ));
}

#[test]
fn binary_race_preserves_forecast_identity_and_unpublished_slots() {
    use fforest_core::ids::{Digest32, ForecastId};
    let a = ForecastId(Digest32([1; 32]));
    let b = ForecastId(Digest32([2; 32]));
    let row = ForecastPair {
        id: a,
        weight: r(2, 1),
        baseline: r(1, 4),
        candidate: r(3, 4),
    };
    let other = ForecastPair {
        id: b,
        weight: Ratio::ONE,
        ..row.clone()
    };
    let unit = ForecastRaceUnit::binary(vec![other, row], RaceScaling::PerSlot).unwrap();
    let input = unit
        .evaluate(vec![
            (b, RaceResult::Missing),
            (a, RaceResult::Binary(true)),
        ])
        .unwrap();
    assert_eq!(
        (input.x, input.d_mean, input.missing),
        (r(2, 3), r(1, 6), 1)
    );
    let tiny = Ratio::from_parts(1, u64::MAX).unwrap();
    let tied = ForecastPair {
        id: a,
        weight: Ratio::ONE,
        baseline: tiny,
        candidate: tiny,
    };
    let unit = ForecastRaceUnit::binary(vec![tied], RaceScaling::PerSlot).unwrap();
    assert_eq!(
        unit.evaluate(vec![(a, RaceResult::Binary(false))])
            .unwrap()
            .x,
        r(1, 2)
    );
}
