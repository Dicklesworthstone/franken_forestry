#[allow(dead_code)]
#[path = "../examples/bounded_comparison_probe.rs"]
mod probe;

use fforest_core::{
    canonical,
    kernelctl::{CancelProbe, KernelStop},
    money::wide::{DEFAULT_WORK_LIMIT, WideFrac, WideInt, WorkBudget},
    time::ForestTime,
    units::Ratio,
};
use fforest_gym::score::*;
use probe::{Fixture, control, id};
use std::{cell::Cell, cmp::Ordering};

fn frac(n: i128, d: i128) -> WideFrac {
    WideFrac::new(
        WideInt::from_i128(n),
        WideInt::from_i128(d),
        &mut WorkBudget::default(),
    )
    .unwrap()
}
fn cmp(a: &WideFrac, b: &WideFrac) -> Ordering {
    a.cmp(b, &mut WorkBudget::default()).unwrap()
}

#[test]
fn exact_spending_schedule_telescopes_and_maximum_index_does_not_wrap() {
    let f = Fixture::new();
    let mut work = WorkBudget::default();
    assert_eq!(f.allocation(1).allowance(&mut work).unwrap(), frac(1, 40));
    assert_eq!(f.allocation(2).allowance(&mut work).unwrap(), frac(1, 120));
    let mut sum = WideFrac::integer(0);
    for index in 1..=100 {
        sum = sum
            .add(
                &f.allocation(index).allowance(&mut work).unwrap(),
                &mut work,
            )
            .unwrap();
    }
    assert_eq!(sum, frac(5, 101));
    let last = f.allocation(u64::MAX).allowance(&mut work).unwrap();
    assert!(!last.is_zero());
    assert_eq!(
        cmp(
            &last,
            &f.allocation(u64::MAX - 1).allowance(&mut work).unwrap()
        ),
        Ordering::Less
    );
}

#[test]
fn hoeffding_radius_encloses_an_independent_high_precision_known_answer() {
    let f = Fixture::new();
    let design = f.checked(&f.spec(400, -2000, 2000, 0), 1);
    // Independently computed with Python Decimal at 90 places:
    // 4000 * sqrt(log(40)/800) = 271.620303148123899698154052000717974...
    let lower = frac(
        2_716_203_031_481_238_996_981_540,
        10_000_000_000_000_000_000_000,
    );
    let upper = frac(
        2_716_203_031_481_238_996_981_541,
        10_000_000_000_000_000_000_000,
    );
    assert_ne!(cmp(design.radius(), &lower), Ordering::Less);
    assert_ne!(cmp(design.radius(), &upper), Ordering::Greater);
    assert_eq!(design.allowance(), &frac(1, 40));
    assert!(matches!(design.radius_proof(), RadiusProof::Outward { .. }));
}

#[test]
fn bounds_retain_raw_paired_means_and_distinguish_three_decisions() {
    let f = Fixture::new();
    let design = f.checked(&f.spec(400, -2000, 2000, 0), 1);
    for (value, expected) in [
        (500, BoundedDecision::ClearsThreshold),
        (-500, BoundedDecision::BelowThreshold),
        (0, BoundedDecision::Inconclusive),
    ] {
        let report = design
            .evaluate(
                &control(400),
                &f.rows(&design, value, value),
                DEFAULT_WORK_LIMIT,
            )
            .unwrap();
        assert_eq!(report.decision(), &expected);
        let b = report.bounds().unwrap();
        assert_eq!(b.mean_lower, WideFrac::integer(value));
        assert_eq!(b.mean_upper, WideFrac::integer(value));
        assert_eq!(
            b.lower
                .add(design.radius(), &mut WorkBudget::default())
                .unwrap(),
            WideFrac::integer(value)
        );
        assert_eq!(
            b.upper
                .sub(design.radius(), &mut WorkBudget::default())
                .unwrap(),
            WideFrac::integer(value)
        );
    }
}

#[test]
fn proved_singletons_use_exact_values_and_threshold_comparison_is_strict() {
    let f = Fixture::new();
    for (value, threshold, expected) in [
        (i128::MAX, i128::MAX - 1, BoundedDecision::ClearsThreshold),
        (i128::MIN, i128::MIN + 1, BoundedDecision::BelowThreshold),
        (5, 5, BoundedDecision::Inconclusive),
    ] {
        let design = f.checked(&f.spec(3, value, value, threshold), u64::MAX);
        assert_eq!(design.radius(), &WideFrac::integer(0));
        assert_eq!(design.radius_proof(), &RadiusProof::ProvedSingleton);
        let result = design
            .evaluate(
                &control(3),
                &f.rows(&design, value, value),
                DEFAULT_WORK_LIMIT,
            )
            .unwrap();
        assert_eq!(result.decision(), &expected);
        assert_eq!(result.bounds().unwrap().lower, WideFrac::integer(value));
        assert_eq!(result.bounds().unwrap().upper, WideFrac::integer(value));
    }
}

#[test]
fn both_arms_approximation_error_prevents_a_five_dollar_false_gain() {
    let f = Fixture::new();
    let score = pair_enclosures(
        &f.enclosure(10100, 10900),
        &f.enclosure(9600, 10400),
        &f.book,
        &f.scales,
    )
    .unwrap();
    assert_eq!(score, f.enclosure(-300, 1300));
    let design = f.checked(&f.spec(1000, -2000, 2000, 0), 1);
    let result = design
        .evaluate(
            &control(1000),
            &f.rows(&design, score.lower.mantissa, score.upper.mantissa),
            DEFAULT_WORK_LIMIT,
        )
        .unwrap();
    assert_eq!(result.decision(), &BoundedDecision::Inconclusive);
    assert_eq!(result.bounds().unwrap().mean_lower, WideFrac::integer(-300));
    assert_eq!(result.bounds().unwrap().mean_upper, WideFrac::integer(1300));
    assert_eq!(
        cmp(&result.bounds().unwrap().lower, &WideFrac::integer(-300)),
        Ordering::Less
    );
}

#[test]
fn missing_review_or_changed_frozen_premise_refuses_before_evaluation() {
    let f = Fixture::new();
    let spec = f.spec(8, -1, 1, 0);
    let absent = check_bounded_mean(
        &spec,
        &f.allocation(1),
        None,
        &f.book,
        &f.scales,
        96,
        DEFAULT_WORK_LIMIT,
    )
    .unwrap_err();
    assert_eq!(absent.code().0, 628);
    let review = ReviewedSupport {
        statement: spec.statement_digest().unwrap(),
        artifact: id(10),
    };
    for change in 0..10 {
        let mut changed = spec.clone();
        match change {
            0 => changed.generator = id(20),
            1 => changed.scorer = id(20),
            2 => changed.pre_admission_history = id(20),
            3 => changed.clusters += 1,
            4 => changed.support.upper.mantissa += 1,
            5 => changed.threshold.mantissa += 1,
            6 => changed.coordinate.support = id(20),
            7 => changed.coordinate.normalization = ScoreNormalization::PortfolioTotal,
            8 => changed.coordinate.valuation_rule = id(20),
            _ => changed.candidate = id(20),
        }
        let err = check_bounded_mean(
            &changed,
            &f.allocation(1),
            Some(&review),
            &f.book,
            &f.scales,
            96,
            DEFAULT_WORK_LIMIT,
        )
        .unwrap_err();
        assert_eq!(err.code().0, 628);
    }
}

#[test]
fn public_statement_hash_bounds_every_unadmitted_unit_code_before_encoding() {
    let f = Fixture::new();
    for field in 0..4 {
        let mut spec = f.spec(8, -1, 1, 0);
        let code = match field {
            0 => &mut spec.coordinate.unit.code,
            1 => &mut spec.support.lower.unit.code,
            2 => &mut spec.support.upper.unit.code,
            _ => &mut spec.threshold.unit.code,
        };
        *code = "x".repeat(33);
        assert_eq!(spec.statement_digest().unwrap_err().code().0, 628);
    }
    for field in 0..4 {
        let mut candidate = f.enclosure(10, 20);
        let mut comparator = f.enclosure(0, 10);
        let code = match field {
            0 => &mut candidate.lower.unit.code,
            1 => &mut candidate.upper.unit.code,
            2 => &mut comparator.lower.unit.code,
            _ => &mut comparator.upper.unit.code,
        };
        *code = "x".repeat(33);
        assert_eq!(
            pair_enclosures(&candidate, &comparator, &f.book, &f.scales)
                .unwrap_err()
                .code()
                .0,
            628
        );
    }
}

#[test]
fn invalid_alpha_precision_count_range_and_money_never_create_a_design() {
    let f = Fixture::new();
    let spec = f.spec(8, -1, 1, 0);
    let review = ReviewedSupport {
        statement: spec.statement_digest().unwrap(),
        artifact: id(10),
    };
    for (alpha, index) in [
        (Ratio::ZERO, 1),
        (Ratio::ONE, 1),
        (Ratio::new(-1, 20).unwrap(), 1),
        (Ratio::new(1, 20).unwrap(), 0),
    ] {
        let mut spending = f.allocation(index);
        spending.total = alpha;
        assert_eq!(
            check_bounded_mean(
                &spec,
                &spending,
                Some(&review),
                &f.book,
                &f.scales,
                96,
                DEFAULT_WORK_LIMIT
            )
            .unwrap_err()
            .code()
            .0,
            628
        );
    }
    for change in 0..5 {
        let mut changed = spec.clone();
        match change {
            0 => changed.clusters = 0,
            1 => changed.clusters = MAX_COMPARISON_CLUSTERS as u32 + 1,
            2 => changed.support.lower.mantissa = 2,
            3 => changed.threshold.unit.code = "EUR".into(),
            _ => changed.coordinate.scale = 3,
        }
        assert!(
            check_bounded_mean(
                &changed,
                &f.allocation(1),
                Some(&review),
                &f.book,
                &f.scales,
                96,
                DEFAULT_WORK_LIMIT
            )
            .is_err()
        );
    }
    for precision in [0, 15, 257, u16::MAX] {
        assert_eq!(
            check_bounded_mean(
                &spec,
                &f.allocation(1),
                Some(&review),
                &f.book,
                &f.scales,
                precision,
                DEFAULT_WORK_LIMIT
            )
            .unwrap_err()
            .code()
            .0,
            628
        );
    }
}

#[test]
fn observed_premise_breaches_are_inconclusive_and_retain_the_opened_index() {
    let f = Fixture::new();
    let design = f.checked(&f.spec(8, -10, 10, 0), 7);
    let cases = [
        PremiseBreach::WrongSampleCount,
        PremiseBreach::NonDenseOrdinals,
        PremiseBreach::DuplicateCluster,
        PremiseBreach::WrongDesign,
        PremiseBreach::UnavailableObservation,
        PremiseBreach::WrongMoneyCoordinate,
        PremiseBreach::ReversedEnclosure,
        PremiseBreach::OutsideProvedSupport,
    ];
    for expected in cases {
        let mut rows = f.rows(&design, 5, 5);
        match expected {
            PremiseBreach::WrongSampleCount => {
                rows.pop();
            }
            PremiseBreach::NonDenseOrdinals => rows[3].ordinal = 100,
            PremiseBreach::DuplicateCluster => rows[3].cluster = rows[0].cluster,
            PremiseBreach::WrongDesign => rows[3].design = id(99),
            PremiseBreach::UnavailableObservation => {
                rows[3].available_at = rows[3].available_at.checked_add_days(1).unwrap()
            }
            PremiseBreach::WrongMoneyCoordinate => rows[3].score.upper.unit.code = "EUR".into(),
            PremiseBreach::ReversedEnclosure => rows[3].score.lower.mantissa = 6,
            PremiseBreach::OutsideProvedSupport => rows[3].score.lower.mantissa = -11,
        }
        let result = design
            .evaluate(&control(8), &rows, DEFAULT_WORK_LIMIT)
            .unwrap();
        assert!(
            matches!(result.decision(), BoundedDecision::PremiseBreach { kind, .. } if *kind == expected)
        );
        assert!(result.bounds().is_none());
        assert_eq!(result.allocation().index, 7);
        assert_eq!(result.allowance(), design.allowance());
    }
}

#[test]
fn neither_support_endpoint_is_clipped_and_sample_extrema_do_not_shrink_radius() {
    let f = Fixture::new();
    let design = f.checked(&f.spec(8, -100, 100, 0), 1);
    for value in [-101, 101] {
        let report = design
            .evaluate(
                &control(8),
                &f.rows(&design, value, value),
                DEFAULT_WORK_LIMIT,
            )
            .unwrap();
        assert!(matches!(
            report.decision(),
            BoundedDecision::PremiseBreach {
                kind: PremiseBreach::OutsideProvedSupport,
                ..
            }
        ));
    }
    let report = design
        .evaluate(&control(8), &f.rows(&design, 1, 1), DEFAULT_WORK_LIMIT)
        .unwrap();
    assert_eq!(report.decision(), &BoundedDecision::Inconclusive);
    assert_eq!(report.design().radius(), design.radius());
}

#[test]
fn canonical_replay_ignores_input_order_and_binds_frozen_sources() {
    let f = Fixture::new();
    let mut spec = f.spec(8, -10, 10, 0);
    let design = f.checked(&spec, 1);
    let mut rows = f.rows(&design, -2, 4);
    let a = design
        .evaluate(&control(8), &rows, DEFAULT_WORK_LIMIT)
        .unwrap();
    rows.reverse();
    let b = design
        .evaluate(&control(8), &rows, DEFAULT_WORK_LIMIT)
        .unwrap();
    assert_eq!(a, b);
    assert_eq!(
        canonical::encode(&canonical::decode(a.p8_bytes()).unwrap()).unwrap(),
        a.p8_bytes()
    );
    spec.scorer = id(88);
    let altered = f.checked(&spec, 1);
    assert_ne!(altered.digest(), design.digest());
    assert_eq!(design.spec().scorer, id(4));
}

struct AtPoll {
    polls: Cell<u32>,
    stop: u32,
}
impl CancelProbe for AtPoll {
    fn requested(&self) -> bool {
        let n = self.polls.get() + 1;
        self.polls.set(n);
        n == self.stop
    }
}

#[test]
fn budgets_and_each_cancellation_boundary_return_no_partial_report() {
    let f = Fixture::new();
    let design = f.checked(&f.spec(4, -10, 10, 0), 1);
    let rows = f.rows(&design, 5, 5);
    assert!(matches!(
        design.evaluate(&control(3), &rows, DEFAULT_WORK_LIMIT),
        Err(BoundedError::Stopped(KernelStop::BudgetExhausted { .. }))
    ));
    assert!(matches!(
        design.evaluate(&control(4), &rows, 0),
        Err(BoundedError::Arithmetic(_))
    ));
    // Initial poll, whole-batch reservation, four row polls, final publication.
    for stop in 1..=7 {
        let probe = AtPoll {
            polls: Cell::new(0),
            stop,
        };
        let mut ctl = control(4);
        ctl.cancel = &probe;
        assert!(matches!(
            design.evaluate(&ctl, &rows, DEFAULT_WORK_LIMIT),
            Err(BoundedError::Stopped(KernelStop::Cancelled { .. }))
        ));
    }
    assert!(
        design
            .evaluate(&control(4), &rows, DEFAULT_WORK_LIMIT)
            .is_ok()
    );
}

#[test]
fn later_submission_has_a_smaller_allowance_and_a_wider_radius() {
    let f = Fixture::new();
    let spec = f.spec(100, -20, 20, 0);
    let first = f.checked(&spec, 1);
    let later = f.checked(&spec, 1000);
    assert_eq!(cmp(later.allowance(), first.allowance()), Ordering::Less);
    assert_eq!(cmp(later.radius(), first.radius()), Ordering::Greater);
    assert_ne!(first.digest(), later.digest());
}

#[test]
fn required_conditions_cannot_be_averaged_omitted_or_relabelled() {
    let f = Fixture::new();
    let good = f.checked(&f.spec(400, -2000, 2000, 0), 1);
    let mut bad_spec = good.spec().clone();
    bad_spec.condition = id(21);
    bad_spec.threshold = f.money(-100);
    let bad = f.checked(&bad_spec, 1);
    let a = good
        .evaluate(
            &control(400),
            &f.rows(&good, 1500, 1500),
            DEFAULT_WORK_LIMIT,
        )
        .unwrap();
    let b = bad
        .evaluate(&control(400), &f.rows(&bad, -500, -500), DEFAULT_WORK_LIMIT)
        .unwrap();
    let required = [good.digest(), bad.digest()];
    assert_eq!(
        assess_required_comparisons(&required, &[&a, &b]).unwrap(),
        RequiredComparisons::NotCleared {
            designs: vec![bad.digest()]
        }
    );
    assert!(assess_required_comparisons(&required, &[&a]).is_err());
    assert!(assess_required_comparisons(&required, &[&a, &a]).is_err());
    let c = bad
        .evaluate(&control(400), &f.rows(&bad, 500, 500), DEFAULT_WORK_LIMIT)
        .unwrap();
    assert_eq!(
        assess_required_comparisons(&required, &[&a, &c]).unwrap(),
        RequiredComparisons::AllCleared
    );
    let different_index = f.checked(&bad_spec, 2);
    let d = different_index
        .evaluate(
            &control(400),
            &f.rows(&different_index, 500, 500),
            DEFAULT_WORK_LIMIT,
        )
        .unwrap();
    assert!(
        assess_required_comparisons(&[good.digest(), different_index.digest()], &[&a, &d]).is_err()
    );
    for change in 0..3 {
        let mut mixed_spec = bad_spec.clone();
        match change {
            0 => mixed_spec.candidate = id(22),
            1 => mixed_spec.pre_admission_history = id(22),
            _ => mixed_spec.frozen_at = ForestTime::from_micros(-1),
        }
        let mixed = f.checked(&mixed_spec, 1);
        let report = mixed
            .evaluate(
                &control(400),
                &f.rows(&mixed, 1500, 1500),
                DEFAULT_WORK_LIMIT,
            )
            .unwrap();
        assert_eq!(report.decision(), &BoundedDecision::ClearsThreshold);
        assert_eq!(
            assess_required_comparisons(&[good.digest(), mixed.digest()], &[&a, &report])
                .unwrap_err()
                .code()
                .0,
            628
        );
    }
}

#[test]
fn very_wide_money_support_and_signed_sums_do_not_overflow_i128() {
    let f = Fixture::new();
    let design = f.checked(&f.spec(4, i128::MIN, i128::MAX, 0), 1);
    let mut rows = f.rows(&design, i128::MAX, i128::MAX);
    rows[2].score = f.enclosure(i128::MIN, i128::MIN);
    rows[3].score = f.enclosure(i128::MIN, i128::MIN);
    let result = design
        .evaluate(&control(4), &rows, DEFAULT_WORK_LIMIT)
        .unwrap();
    assert_eq!(result.bounds().unwrap().mean_lower, frac(-1, 2));
    assert_eq!(result.bounds().unwrap().mean_upper, frac(-1, 2));
    assert_eq!(result.decision(), &BoundedDecision::Inconclusive);
}

#[test]
fn exact_enumeration_checks_finite_null_families_without_fitted_normality() {
    let f = Fixture::new();
    // Each distribution has exact mean zero. This is implementation evidence,
    // not a replacement for the whole-domain and conditional-law witness.
    let families: Vec<(u32, Vec<(i128, Ratio)>)> = vec![
        (
            8,
            vec![
                (-1, Ratio::new(1, 2).unwrap()),
                (1, Ratio::new(1, 2).unwrap()),
            ],
        ),
        (
            8,
            vec![
                (-1, Ratio::new(3, 4).unwrap()),
                (3, Ratio::new(1, 4).unwrap()),
            ],
        ),
        (
            6,
            vec![
                (-1, Ratio::new(15, 16).unwrap()),
                (15, Ratio::new(1, 16).unwrap()),
            ],
        ),
        (
            5,
            vec![
                (-1, Ratio::new(9, 16).unwrap()),
                (0, Ratio::new(6, 16).unwrap()),
                (9, Ratio::new(1, 16).unwrap()),
            ],
        ),
        (
            4,
            vec![
                (-5, Ratio::new(1, 4).unwrap()),
                (-1, Ratio::new(1, 4).unwrap()),
                (1, Ratio::new(1, 4).unwrap()),
                (5, Ratio::new(1, 4).unwrap()),
            ],
        ),
        (
            4,
            vec![
                (-1, Ratio::new(1, 1000).unwrap()),
                (0, Ratio::new(998, 1000).unwrap()),
                (1, Ratio::new(1, 1000).unwrap()),
            ],
        ),
    ];
    for (n, law) in families {
        let design = f.checked(&f.spec(n, law[0].0, law.last().unwrap().0, 0), 1);
        let mut false_clears = WideFrac::integer(0);
        let mut total = WideFrac::integer(0);
        let mut work = WorkBudget::default();
        for mut encoded in 0..law.len().pow(n) {
            let mut rows = f.rows(&design, 0, 0);
            let mut probability = WideFrac::integer(1);
            for row in &mut rows {
                let (value, mass) = law[encoded % law.len()];
                encoded /= law.len();
                row.score = f.enclosure(value, value);
                probability = probability
                    .mul(&WideFrac::from_ratio(mass), &mut work)
                    .unwrap();
            }
            let report = design
                .evaluate(&control(n.into()), &rows, DEFAULT_WORK_LIMIT)
                .unwrap();
            total = total.add(&probability, &mut work).unwrap();
            if report.decision() == &BoundedDecision::ClearsThreshold {
                false_clears = false_clears.add(&probability, &mut work).unwrap();
            }
        }
        assert_eq!(total, WideFrac::integer(1));
        assert_ne!(cmp(&false_clears, design.allowance()), Ordering::Greater);
    }
}

#[test]
fn ka8_invalid_loss_keeps_the_full_mean_and_cannot_clear_a_threshold() {
    let f = Fixture::new();
    let design = f.checked(&f.spec(2, -100, 1, 0), 1);
    let drawn = [id(41), id(42)];
    let mut outcomes = vec![
        ClusterResult {
            ordinal: 1,
            cluster: drawn[1],
            design: design.digest(),
            available_at: control(0).now,
            end: ClusterEnd::Completed,
            score: Some(f.enclosure(1, 1)),
        },
        ClusterResult {
            ordinal: 0,
            cluster: drawn[0],
            design: design.digest(),
            available_at: control(0).now,
            end: ClusterEnd::CandidateUnsupported {
                refusal: fforest_core::refusal::RefusalCode(605),
            },
            score: Some(f.enclosure(-100, -100)),
        },
    ];
    let evaluate = |rows: &[ClusterResult]| {
        design.evaluate_outcomes(&control(4), &drawn, rows, DEFAULT_WORK_LIMIT)
    };
    let invalid = evaluate(&outcomes).unwrap();
    assert_eq!(
        invalid.digest(),
        fforest_core::cas::root(invalid.p8_bytes()).unwrap()
    );
    let payload = canonical::decode(invalid.p8_bytes()).unwrap();
    assert_eq!(
        payload.get("kind").and_then(|v| v.as_str()),
        Some("FixedRosterReport")
    );
    assert_eq!(payload.get("version").and_then(|v| v.as_int()), Some(1));
    assert_eq!(
        invalid.decision(),
        &RosterDecision::Ineligible(fforest_core::refusal::RefusalCode(612))
    );
    assert_eq!(invalid.drawn_clusters(), 2);
    assert_eq!(
        invalid.diagnostic_mean(),
        Some((&frac(-99, 2), &frac(-99, 2)))
    );
    assert!(invalid.numerical().is_none());
    outcomes.reverse();
    assert_eq!(evaluate(&outcomes).unwrap().p8_bytes(), invalid.p8_bytes());
    outcomes[0].score = None;
    let unknown = evaluate(&outcomes).unwrap();
    assert!(unknown.diagnostic_mean().is_none());
    assert_eq!(unknown.decision(), invalid.decision());
    assert_ne!(unknown.digest(), invalid.digest());
    outcomes[0].end = ClusterEnd::StudyFault { evidence: id(43) };
    assert_eq!(
        evaluate(&outcomes).unwrap().decision(),
        &RosterDecision::InconclusiveStudyFault
    );
    assert!(evaluate(&outcomes[1..]).is_err());
    outcomes[0].cluster = id(44);
    assert!(evaluate(&outcomes).is_err());
}

#[test]
fn executed_fallback_uses_both_clusters_and_flows_through_the_existing_iut() {
    use fforest_core::refusal::RefusalCode;
    let f = Fixture::new();
    let design = f.checked(&f.spec(2, 50, 50, 0), 1);
    let raw = f.rows(&design, 50, 50);
    let drawn: Vec<_> = raw.iter().map(|r| r.cluster).collect();
    let mut outcomes: Vec<_> = raw
        .iter()
        .map(|r| ClusterResult {
            ordinal: r.ordinal,
            cluster: r.cluster,
            design: r.design,
            available_at: r.available_at,
            score: Some(r.score.clone()),
            end: ClusterEnd::Completed,
        })
        .collect();
    outcomes[0].end = ClusterEnd::ScoredFallback {
        trigger: RefusalCode(605),
        receipt: id(55),
    };
    let report = design
        .evaluate_outcomes(&control(4), &drawn, &outcomes, DEFAULT_WORK_LIMIT)
        .unwrap();
    let numeric = report.numerical().unwrap();
    let previous = design
        .evaluate(&control(2), &raw, DEFAULT_WORK_LIMIT)
        .unwrap();
    assert_eq!(numeric.digest(), previous.digest());
    assert_eq!(report.diagnostic_mean(), Some((&frac(50, 1), &frac(50, 1))));
    assert_eq!(
        assess_required_comparisons(&[design.digest()], &[numeric]).unwrap(),
        RequiredComparisons::AllCleared
    );
    assert!(matches!(
        design.evaluate_outcomes(&control(3), &drawn, &outcomes, DEFAULT_WORK_LIMIT),
        Err(BoundedError::Stopped(KernelStop::BudgetExhausted { .. }))
    ));
    outcomes[0].score = None;
    assert!(
        design
            .evaluate_outcomes(&control(4), &drawn, &outcomes, DEFAULT_WORK_LIMIT)
            .is_err()
    );
    outcomes[0].end = ClusterEnd::CandidateUnsupported {
        refusal: RefusalCode(605),
    };
    outcomes[1].end = ClusterEnd::StudyFault { evidence: id(57) };
    let both = design
        .evaluate_outcomes(&control(2), &drawn, &outcomes, DEFAULT_WORK_LIMIT)
        .unwrap();
    assert_eq!(both.decision(), &RosterDecision::InconclusiveStudyFault);
    assert!(both.numerical().is_none());
    outcomes[1].available_at = control(0).now.checked_add_days(1).unwrap();
    assert!(
        design
            .evaluate_outcomes(&control(2), &drawn, &outcomes, DEFAULT_WORK_LIMIT)
            .is_err()
    );
}
