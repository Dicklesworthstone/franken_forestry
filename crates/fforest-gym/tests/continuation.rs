#[allow(dead_code)]
#[path = "../examples/bounded_comparison_probe.rs"]
mod money_fixture;

use fforest_core::{
    canonical,
    ids::{Digest32, EvidenceRef},
    kernelctl::{CancelProbe, KernelStop},
    money::{Compounding, DayCount, RateClaim, RateSource, wide::DEFAULT_WORK_LIMIT},
    time::ForestTime,
    units::{EvidenceClass, Ratio},
};
use fforest_gym::score::continuation::*;
use fforest_market::value::dcf::{CarryTreatment, ValueSource};
use money_fixture::{Fixture, control, id};
use std::cell::Cell;

fn n(value: i64) -> Ratio {
    Ratio::new(value, 1).unwrap()
}
fn spec(f: &Fixture) -> ContinuationSpec {
    ContinuationSpec {
        header: ContinuationHeader {
            source: ValueSource {
                reference: EvidenceRef { digest: id(21) },
                class: EvidenceClass::Assumed,
            },
            context: id(22),
            known_at: ForestTime::EPOCH,
            rate: RateClaim {
                value: Ratio::new(1, 20).unwrap(),
                basis: f.basis,
                valuation_at: ForestTime::EPOCH,
                compounding: Compounding::Annual,
                day_count: DayCount::Act365Fixed,
                source: RateSource::OwnerHurdle,
            },
            unit: f.unit.clone(),
            scale: 2,
            basis: f.basis,
            carry: CarryTreatment::Excluded,
        },
        axes: vec![
            ContinuationAxis {
                kind: AxisKind::ManagementAgeYears,
                knots: vec![n(10), n(20)],
                direction: AxisDirection::Increasing,
            },
            ContinuationAxis {
                kind: AxisKind::TreesPerAcre,
                knots: vec![n(0), n(100), n(200)],
                direction: AxisDirection::Increasing,
            },
        ],
        // Independent fixture surface: cents = 50*age + 10*stock + 500.
        corners: [1000, 2000, 3000, 1500, 2500, 3500]
            .map(|c| f.money(c))
            .to_vec(),
        corner_kind: CornerKind::Exact,
        separable: true,
    }
}
fn witness(f: &Fixture, input: &ContinuationSpec, error: i128) -> ReviewedContinuationError {
    let max_abs_error = f.money(error);
    ReviewedContinuationError {
        statement: input.error_statement(&max_abs_error).unwrap(),
        artifact: id(23),
        max_abs_error,
    }
}
fn freeze(f: &Fixture, input: ContinuationSpec, margin: i128) -> FrozenContinuation {
    let review = witness(f, &input, margin);
    FrozenContinuation::new(
        &control(10_000),
        input,
        Some(review),
        &f.book,
        &f.scales,
        DEFAULT_WORK_LIMIT,
    )
    .unwrap()
}
fn query(age: Ratio, tpa: Ratio) -> ContinuationQuery {
    ContinuationQuery {
        context: id(22),
        handoff: id(24),
        at: ForestTime::EPOCH,
        values: vec![
            (AxisKind::ManagementAgeYears, age),
            (AxisKind::TreesPerAcre, tpa),
        ],
    }
}
fn evaluate(table: &FrozenContinuation, query: &ContinuationQuery) -> ContinuationReport {
    table
        .evaluate(&control(10_000), query, DEFAULT_WORK_LIMIT)
        .unwrap()
}

#[test]
fn all_cell_corners_bound_the_independent_affine_surface_with_outward_error() {
    let f = Fixture::new();
    let table = freeze(&f, spec(&f), 100);
    assert_eq!(table.checked_edges(), 7);
    let report = evaluate(&table, &query(n(15), n(50)));
    assert_eq!(
        report.corners().iter().map(|c| c.index).collect::<Vec<_>>(),
        vec![0, 1, 3, 4]
    );
    let bounds = report.bounds().unwrap();
    assert_eq!((bounds.lower.mantissa, bounds.upper.mantissa), (900, 2600));
    // Exact affine value is 1750 cents; its +/-100 error lies in the entire
    // cell enclosure. No interpolated point is substituted for that enclosure.
    assert!(bounds.lower.mantissa <= 1650 && bounds.upper.mantissa >= 1850);
    assert!(report.fallback().is_none());
    assert_eq!(report.table(), table.digest());
    assert_eq!(report.handoff(), id(24));
    assert!(report.remaining_budget().solver_iters < 10_000);
}

#[test]
fn exact_knots_do_not_add_neighbor_cell_uncertainty() {
    let f = Fixture::new();
    let table = freeze(&f, spec(&f), 25);
    for (age, stock, expected) in [
        (10, 0, 1000),
        (10, 200, 3000),
        (20, 100, 2500),
        (20, 200, 3500),
    ] {
        let report = evaluate(&table, &query(n(age), n(stock)));
        assert_eq!(report.corners().len(), 1);
        let bounds = report.bounds().unwrap();
        assert_eq!(
            (bounds.lower.mantissa, bounds.upper.mantissa),
            (expected - 25, expected + 25)
        );
    }
}

#[test]
fn depleted_and_healthy_stands_at_the_same_age_have_different_marks() {
    let f = Fixture::new();
    let table = freeze(&f, spec(&f), 0);
    let depleted = evaluate(&table, &query(n(20), n(0)));
    let healthy = evaluate(&table, &query(n(20), n(200)));
    assert_eq!(depleted.bounds().unwrap().lower.mantissa, 1500);
    assert_eq!(healthy.bounds().unwrap().lower.mantissa, 3500);
    // A 1000-cent final-period liquidation gain loses to the 2000-cent
    // physical continuation loss on this explicit fixture.
    assert!(
        1000 + depleted.bounds().unwrap().upper.mantissa < healthy.bounds().unwrap().lower.mantissa
    );
}

#[test]
fn non_diagonal_reversed_edge_is_not_hidden_by_favorable_opposite_corners() {
    let f = Fixture::new();
    let mut input = spec(&f);
    input.axes[1].knots = vec![n(0), n(100)];
    input.corners = [0, 1000, 100, 900].map(|c| f.money(c)).to_vec();
    let table = freeze(&f, input, 0);
    assert_eq!(table.checked_edges(), 4);
    let report = evaluate(&table, &query(n(15), n(50)));
    assert_eq!(
        report.fallback(),
        Some(&FallbackReason::NonMonotoneEdge {
            axis: AxisKind::ManagementAgeYears,
            lower_corner: 1,
            upper_corner: 3,
        })
    );
    assert!(report.bounds().is_none());
}

#[test]
fn every_varying_axis_is_checked_on_a_three_dimensional_grid() {
    let f = Fixture::new();
    let mut input = spec(&f);
    input.axes[1].knots = vec![n(0), n(100)];
    input.axes.push(ContinuationAxis {
        kind: AxisKind::BasalAreaFt2PerAcre,
        knots: vec![n(0), n(100)],
        direction: AxisDirection::Increasing,
    });
    input.corners = (0..8).map(|c| f.money(c * 100)).collect();
    let table = freeze(&f, input.clone(), 10);
    let mut q = query(n(15), n(50));
    q.values.push((AxisKind::BasalAreaFt2PerAcre, n(50)));
    let report = evaluate(&table, &q);
    assert_eq!(table.checked_edges(), 12);
    assert_eq!(report.corners().len(), 8);
    assert_eq!(
        (
            report.bounds().unwrap().lower.mantissa,
            report.bounds().unwrap().upper.mantissa
        ),
        (-10, 710)
    );
    input.corners[7] = f.money(550); // Final basal-area edge decreases 600 -> 550.
    let table = freeze(&f, input, 10);
    let report = evaluate(&table, &q);
    assert!(matches!(
        report.fallback(),
        Some(FallbackReason::NonMonotoneEdge {
            axis: AxisKind::BasalAreaFt2PerAcre,
            lower_corner: 6,
            upper_corner: 7
        })
    ));
    assert!(report.bounds().is_none());
}

#[test]
fn decreasing_axes_are_explicit_and_unknown_directions_require_fallback() {
    let f = Fixture::new();
    let mut input = spec(&f);
    input.axes[0].direction = AxisDirection::Decreasing;
    input.corners = [1500, 2500, 3500, 1000, 2000, 3000]
        .map(|c| f.money(c))
        .to_vec();
    assert!(
        evaluate(&freeze(&f, input.clone(), 0), &query(n(15), n(50)))
            .bounds()
            .is_some()
    );
    input.axes[1].direction = AxisDirection::None;
    let report = evaluate(&freeze(&f, input, 0), &query(n(10), n(0)));
    assert_eq!(
        report.fallback(),
        Some(&FallbackReason::UncertifiedDirection {
            axis: AxisKind::TreesPerAcre
        })
    );
    assert!(report.bounds().is_none());
}

#[test]
fn missing_true_value_error_proof_mc_corners_and_coupling_never_fabricate_bounds() {
    let f = Fixture::new();
    let input = spec(&f);
    let table = FrozenContinuation::new(
        &control(10_000),
        input,
        None,
        &f.book,
        &f.scales,
        DEFAULT_WORK_LIMIT,
    )
    .unwrap();
    let report = evaluate(&table, &query(n(10), n(0)));
    assert_eq!(
        report.fallback(),
        Some(&FallbackReason::MissingErrorWitness)
    );
    assert!(report.bounds().is_none());
    for (kind, separable, expected) in [
        (
            CornerKind::MonteCarlo,
            true,
            FallbackReason::MonteCarloCorners,
        ),
        (CornerKind::Exact, false, FallbackReason::CoupledState),
    ] {
        let mut input = spec(&f);
        input.corner_kind = kind;
        input.separable = separable;
        let report = evaluate(&freeze(&f, input, 0), &query(n(10), n(0)));
        assert_eq!(report.fallback(), Some(&expected));
        assert!(report.bounds().is_none());
    }
}

#[test]
fn out_of_support_is_not_clipped_extrapolated_or_valued_as_zero() {
    let f = Fixture::new();
    let table = freeze(&f, spec(&f), 0);
    for (age, stock, axis) in [
        (9, 50, AxisKind::ManagementAgeYears),
        (21, 50, AxisKind::ManagementAgeYears),
        (15, -1, AxisKind::TreesPerAcre),
        (15, 201, AxisKind::TreesPerAcre),
    ] {
        let q = query(n(age), n(stock));
        let report = evaluate(&table, &q);
        assert_eq!(
            report.fallback(),
            Some(&FallbackReason::OutsideSupport { axis })
        );
        assert!(report.bounds().is_none());
        assert_eq!(&report.query().values, &q.values);
    }
}

#[test]
fn table_and_error_magnitude_are_both_bound_to_the_review() {
    let f = Fixture::new();
    let input = spec(&f);
    let mut review = witness(&f, &input, 100);
    review.max_abs_error = f.money(0);
    assert_eq!(
        FrozenContinuation::new(
            &control(10_000),
            input.clone(),
            Some(review),
            &f.book,
            &f.scales,
            DEFAULT_WORK_LIMIT
        )
        .unwrap_err()
        .code()
        .0,
        218
    );
    let review = witness(&f, &input, 100);
    let mut changed = input.clone();
    changed.corners[0] = f.money(1001);
    assert_eq!(
        FrozenContinuation::new(
            &control(10_000),
            changed,
            Some(review),
            &f.book,
            &f.scales,
            DEFAULT_WORK_LIMIT
        )
        .unwrap_err()
        .code()
        .0,
        218
    );
    let mut review = witness(&f, &input, 0);
    review.artifact = Digest32::default();
    assert_eq!(
        FrozenContinuation::new(
            &control(10_000),
            input.clone(),
            Some(review),
            &f.book,
            &f.scales,
            DEFAULT_WORK_LIMIT
        )
        .unwrap_err()
        .code()
        .0,
        218
    );
    assert_eq!(
        input.error_statement(&f.money(-1)).unwrap_err().code().0,
        111
    );
}

#[test]
fn immutable_context_rate_carry_source_and_directions_change_the_table_identity() {
    let f = Fixture::new();
    let input = spec(&f);
    let original = input.statement_digest().unwrap();
    let mut variations = Vec::new();
    let mut changed = input.clone();
    changed.header.context = id(31);
    variations.push(changed);
    let mut changed = input.clone();
    changed.header.source.reference.digest = id(32);
    variations.push(changed);
    let mut changed = input.clone();
    changed.header.carry = CarryTreatment::Included;
    variations.push(changed);
    let mut changed = input.clone();
    changed.header.rate.value = Ratio::new(1, 10).unwrap();
    variations.push(changed);
    let mut changed = input.clone();
    changed.axes[1].direction = AxisDirection::None;
    variations.push(changed);
    let mut changed = input.clone();
    changed.header.known_at = ForestTime::from_micros(-1);
    variations.push(changed);
    for changed in variations {
        assert_ne!(changed.statement_digest().unwrap(), original);
    }
}

#[test]
fn query_provenance_is_canonical_and_foreign_or_future_context_refuses() {
    let f = Fixture::new();
    let table = freeze(&f, spec(&f), 0);
    let q = query(n(15), n(50));
    let original = evaluate(&table, &q);
    let mut reordered = q.clone();
    reordered.values.reverse();
    assert_eq!(original.digest(), evaluate(&table, &reordered).digest());
    let mut another = q.clone();
    another.handoff = id(99);
    assert_ne!(original.digest(), evaluate(&table, &another).digest());
    assert_eq!(original.bounds(), evaluate(&table, &another).bounds());
    let mut foreign = q.clone();
    foreign.context = id(99);
    assert_eq!(
        table
            .evaluate(&control(10_000), &foreign, DEFAULT_WORK_LIMIT)
            .unwrap_err()
            .code()
            .0,
        218
    );
    let mut future = q.clone();
    future.at = ForestTime::from_micros(1);
    assert_eq!(
        table
            .evaluate(&control(10_000), &future, DEFAULT_WORK_LIMIT)
            .unwrap_err()
            .code()
            .0,
        108
    );
    let mut incomplete = q.clone();
    incomplete.values.pop();
    assert_eq!(
        table
            .evaluate(&control(10_000), &incomplete, DEFAULT_WORK_LIMIT)
            .unwrap_err()
            .code()
            .0,
        218
    );
    let mut duplicate = q;
    duplicate.values[0] = duplicate.values[1];
    assert_eq!(
        table
            .evaluate(&control(10_000), &duplicate, DEFAULT_WORK_LIMIT)
            .unwrap_err()
            .code()
            .0,
        218
    );
}

#[test]
fn no_age_only_table_missing_corner_duplicate_knot_or_currency_change_is_admitted() {
    let f = Fixture::new();
    let mut bad = Vec::new();
    let mut input = spec(&f);
    input.axes.pop();
    input.corners.truncate(2);
    bad.push((input, 609));
    let mut input = spec(&f);
    input.corners.pop();
    bad.push((input, 218));
    let mut input = spec(&f);
    input.axes[1].knots[1] = n(0);
    bad.push((input, 218));
    let mut input = spec(&f);
    input.axes[1].knots[0] = n(-1);
    bad.push((input, 218));
    let mut input = spec(&f);
    input.corners[0].unit.version = 1;
    bad.push((input, 115));
    let mut input = spec(&f);
    input.header.scale = 3;
    bad.push((input, 115));
    let mut input = spec(&f);
    input.header.known_at = ForestTime::from_micros(1);
    bad.push((input, 108));
    for (input, code) in bad {
        assert_eq!(
            FrozenContinuation::new(
                &control(10_000),
                input,
                None,
                &f.book,
                &f.scales,
                DEFAULT_WORK_LIMIT
            )
            .unwrap_err()
            .code()
            .0,
            code
        );
    }
}

#[test]
fn outward_error_widening_fails_instead_of_saturating_on_money_overflow() {
    let f = Fixture::new();
    for value in [i128::MIN, i128::MAX] {
        let mut input = spec(&f);
        input.corners.fill(f.money(value));
        let table = freeze(&f, input, 1);
        assert_eq!(
            table
                .evaluate(&control(10_000), &query(n(15), n(50)), DEFAULT_WORK_LIMIT)
                .unwrap_err()
                .code()
                .0,
            111
        );
    }
}

struct PollCancel {
    polls: Cell<usize>,
    stop_at: usize,
}
impl CancelProbe for PollCancel {
    fn requested(&self) -> bool {
        let n = self.polls.get() + 1;
        self.polls.set(n);
        n >= self.stop_at
    }
}

#[test]
fn cancellation_and_resource_exhaustion_publish_no_partial_table_or_evaluation() {
    let f = Fixture::new();
    let input = spec(&f);
    let proof = witness(&f, &input, 0);
    let error = FrozenContinuation::new(
        &control(0),
        input.clone(),
        Some(proof.clone()),
        &f.book,
        &f.scales,
        DEFAULT_WORK_LIMIT,
    )
    .unwrap_err();
    assert!(matches!(
        error,
        ContinuationError::Stopped(KernelStop::BudgetExhausted { .. })
    ));
    assert!(matches!(
        FrozenContinuation::new(
            &control(10_000),
            input.clone(),
            Some(proof.clone()),
            &f.book,
            &f.scales,
            0
        ),
        Err(ContinuationError::Arithmetic(_))
    ));
    let meter = PollCancel {
        polls: Cell::new(0),
        stop_at: usize::MAX,
    };
    let ctl = fforest_core::kernelctl::KernelCtl {
        cancel: &meter,
        ..control(10_000)
    };
    FrozenContinuation::new(
        &ctl,
        input.clone(),
        Some(proof.clone()),
        &f.book,
        &f.scales,
        DEFAULT_WORK_LIMIT,
    )
    .unwrap();
    for at in 1..=meter.polls.get() {
        let meter = PollCancel {
            polls: Cell::new(0),
            stop_at: at,
        };
        let ctl = fforest_core::kernelctl::KernelCtl {
            cancel: &meter,
            ..control(10_000)
        };
        assert!(matches!(
            FrozenContinuation::new(
                &ctl,
                input.clone(),
                Some(proof.clone()),
                &f.book,
                &f.scales,
                DEFAULT_WORK_LIMIT
            ),
            Err(ContinuationError::Stopped(KernelStop::Cancelled { .. }))
        ));
    }
    let table = freeze(&f, input, 0);
    let q = query(n(15), n(50));
    assert!(matches!(
        table.evaluate(&control(0), &q, DEFAULT_WORK_LIMIT),
        Err(ContinuationError::Stopped(
            KernelStop::BudgetExhausted { .. }
        ))
    ));
    let meter = PollCancel {
        polls: Cell::new(0),
        stop_at: usize::MAX,
    };
    let ctl = fforest_core::kernelctl::KernelCtl {
        cancel: &meter,
        ..control(10_000)
    };
    let original = table.evaluate(&ctl, &q, DEFAULT_WORK_LIMIT).unwrap();
    for at in 1..=meter.polls.get() {
        let meter = PollCancel {
            polls: Cell::new(0),
            stop_at: at,
        };
        let ctl = fforest_core::kernelctl::KernelCtl {
            cancel: &meter,
            ..control(10_000)
        };
        assert!(matches!(
            table.evaluate(&ctl, &q, DEFAULT_WORK_LIMIT),
            Err(ContinuationError::Stopped(KernelStop::Cancelled { .. }))
        ));
    }
    assert_eq!(original.digest(), evaluate(&table, &q).digest());
}

#[test]
fn exact_rational_coordinates_and_retained_bytes_are_deterministic() {
    let f = Fixture::new();
    let table = freeze(&f, spec(&f), 0);
    let q = query(
        Ratio::new(3001, 200).unwrap(),
        Ratio::from_parts(1, u64::MAX).unwrap(),
    );
    let a = evaluate(&table, &q);
    let b = evaluate(&table, &q);
    assert_eq!(a.p8_bytes(), b.p8_bytes());
    assert_eq!(a.digest(), b.digest());
    assert_eq!(a.query().values, q.values);
    assert_eq!(a.bounds().unwrap().lower.mantissa, 1000);
    assert_eq!(a.bounds().unwrap().upper.mantissa, 2500);
    assert!(
        std::str::from_utf8(a.p8_bytes())
            .unwrap()
            .contains("handoff_obligation_costs")
    );
    assert!(
        std::str::from_utf8(a.p8_bytes())
            .unwrap()
            .contains("not authenticated")
    );
    // Encoding an already decoded P-8 record must preserve exact bytes.
    let parsed = canonical::decode(a.p8_bytes()).unwrap();
    assert_eq!(canonical::encode(&parsed).unwrap(), a.p8_bytes());
}

fn replace_record_field(
    value: &mut canonical::Value,
    path: &[&str],
    replacement: canonical::Value,
) {
    let (first, rest) = path.split_first().expect("nonempty test field path");
    let canonical::Value::Object(fields) = value else {
        panic!("test field path must address an object");
    };
    let target = &mut fields
        .iter_mut()
        .find(|(name, _)| name == first)
        .expect("test field must exist")
        .1;
    if rest.is_empty() {
        *target = replacement;
    } else {
        replace_record_field(target, rest, replacement);
    }
}

#[test]
fn registered_table_codec_roundtrips_and_restores_checked_frozen_inputs() {
    let f = Fixture::new();
    let input = spec(&f);
    let encoded = input.p8_bytes().unwrap();
    let parsed = canonical::decode(&encoded).unwrap();
    assert_eq!(parsed.get("format").unwrap().as_str(), Some(FORMAT_ID));
    assert_eq!(
        parsed.get("kind").unwrap().as_str(),
        Some("ContinuationTable")
    );
    assert_eq!(ContinuationSpec::from_p8(&encoded).unwrap(), input);
    assert_eq!(
        input.statement_digest().unwrap(),
        Digest32::derive(FORMAT_ID, &encoded)
    );
    let table = freeze(&f, input, 25);
    let restored = FrozenContinuation::from_p8(
        &control(10_000),
        table.p8_bytes(),
        &f.book,
        &f.scales,
        DEFAULT_WORK_LIMIT,
    )
    .unwrap();
    assert_eq!(restored.spec(), table.spec());
    assert_eq!(restored.review(), table.review());
    assert_eq!(restored.p8_bytes(), table.p8_bytes());
    assert_eq!(restored.digest(), table.digest());
    assert_eq!(
        restored.digest(),
        Digest32::derive(FORMAT_ID, restored.p8_bytes())
    );
    assert_eq!(restored.checked_edges(), 7);
    assert_eq!(restored.remaining_budget().solver_iters, 10_000 - 13);
    let q = query(n(15), n(50));
    assert_eq!(
        evaluate(&restored, &q).p8_bytes(),
        evaluate(&table, &q).p8_bytes()
    );
    let report = evaluate(&restored, &q);
    assert_eq!(
        report.digest(),
        Digest32::derive(FORMAT_ID, report.p8_bytes())
    );
}

#[test]
fn typed_codec_rejects_changed_meanings_unknown_fields_and_other_record_kinds() {
    use canonical::Value;
    let f = Fixture::new();
    let original = spec(&f).p8_bytes().unwrap();
    for (path, replacement) in [
        (vec!["format"], Value::str("FMT-RECEIPT-1")),
        (vec!["kind"], Value::str("ValueOpinion")),
        (vec!["version"], Value::Int(2)),
        (vec!["corner_order"], Value::str("first-axis-fastest")),
        (
            vec!["header", "normalization"],
            Value::str("money-per-acre"),
        ),
        (
            vec!["header", "handoff_obligation_costs"],
            Value::str("Included"),
        ),
    ] {
        let mut altered = canonical::decode(&original).unwrap();
        replace_record_field(&mut altered, &path, replacement);
        let bytes = canonical::encode(&altered).unwrap();
        assert_eq!(ContinuationSpec::from_p8(&bytes).unwrap_err().code().0, 218);
    }
    let mut altered = canonical::decode(&original).unwrap();
    let Value::Object(fields) = &mut altered else {
        unreachable!();
    };
    fields.push(("policy_admitted".into(), Value::Bool(true)));
    assert_eq!(
        ContinuationSpec::from_p8(&canonical::encode(&altered).unwrap())
            .unwrap_err()
            .code()
            .0,
        218
    );
    let table = freeze(&f, spec(&f), 0);
    assert!(ContinuationSpec::from_p8(table.p8_bytes()).is_err());
    let mut noncanonical = original;
    noncanonical.push(b'\n');
    assert!(ContinuationSpec::from_p8(&noncanonical).is_err());
}

#[test]
fn frozen_restore_recomputes_certification_and_keeps_uncertified_fallbacks() {
    use canonical::{Canonical, Value};
    let f = Fixture::new();
    let table = freeze(&f, spec(&f), 25);
    for (path, replacement) in [
        (vec!["checked_edges"], Value::Int(0)),
        (vec!["scope"], Value::str("biological truth certified")),
        (
            vec!["review", "max_abs_error"],
            // A well-formed amount still cannot narrow the reviewed error.
            f.money(0).to_value(),
        ),
    ] {
        let mut altered = canonical::decode(table.p8_bytes()).unwrap();
        replace_record_field(&mut altered, &path, replacement);
        let bytes = canonical::encode(&altered).unwrap();
        assert!(
            FrozenContinuation::from_p8(
                &control(10_000),
                &bytes,
                &f.book,
                &f.scales,
                DEFAULT_WORK_LIMIT,
            )
            .is_err()
        );
    }
    assert!(matches!(
        FrozenContinuation::from_p8(
            &control(0),
            table.p8_bytes(),
            &f.book,
            &f.scales,
            DEFAULT_WORK_LIMIT,
        ),
        Err(ContinuationError::Stopped(
            KernelStop::BudgetExhausted { .. }
        ))
    ));
    let past = fforest_core::kernelctl::KernelCtl {
        now: ForestTime::from_micros(-1),
        ..control(10_000)
    };
    assert_eq!(
        FrozenContinuation::from_p8(
            &past,
            table.p8_bytes(),
            &f.book,
            &f.scales,
            DEFAULT_WORK_LIMIT,
        )
        .unwrap_err()
        .code()
        .0,
        108
    );
    let fallback = FrozenContinuation::new(
        &control(10_000),
        spec(&f),
        None,
        &f.book,
        &f.scales,
        DEFAULT_WORK_LIMIT,
    )
    .unwrap();
    let restored = FrozenContinuation::from_p8(
        &control(10_000),
        fallback.p8_bytes(),
        &f.book,
        &f.scales,
        DEFAULT_WORK_LIMIT,
    )
    .unwrap();
    assert_eq!(
        restored.certification_failure(),
        Some(&FallbackReason::MissingErrorWitness)
    );
    assert!(evaluate(&restored, &query(n(15), n(50))).bounds().is_none());
}
