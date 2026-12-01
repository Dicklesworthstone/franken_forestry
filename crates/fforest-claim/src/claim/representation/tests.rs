use super::*;
use crate::claim::interval::{IntervalEnds, IntervalKind, IntervalMetadata, IntervalScope};
use fforest_core::time::{ForestTime, TimeInterval};
use fforest_core::units::Ratio;

fn table() -> CodeClassTable {
    CodeClassTable::new(vec![
        (
            CodeClassId("species".into()),
            BTreeSet::from([CodeId("fir".into()), CodeId("pine".into())]),
        ),
        (
            CodeClassId("site".into()),
            BTreeSet::from([CodeId("rich".into())]),
        ),
    ])
    .unwrap()
}

fn category() -> CodeClass {
    CodeClass::new(
        CodeClassId("species".into()),
        CodeId("pine".into()),
        &table(),
    )
    .unwrap()
}

fn interval(kind: IntervalKind, ends: IntervalEnds) -> ClaimInterval {
    let level = match kind {
        IntervalKind::Enclosure | IntervalKind::PartialIdentification => None,
        _ => Some(Ratio::new(95, 100).unwrap()),
    };
    ClaimInterval::new(
        ends,
        kind,
        level,
        IntervalMetadata {
            target: Digest32([1; 32]),
            population: Digest32([2; 32]),
            horizon: TimeInterval::new(ForestTime::from_micros(0), ForestTime::from_micros(1))
                .unwrap(),
            conditioning: Digest32([3; 32]),
            method: Digest32([4; 32]),
            scope: IntervalScope::Simultaneous {
                family: Digest32([5; 32]),
            },
        },
        MeasUnit(7),
    )
    .unwrap()
}

fn refusal218(bytes: &[u8]) {
    let refusal = Representation::from_p8(bytes, &table()).unwrap_err();
    assert_eq!(refusal.code().0, 218);
    assert_eq!(refusal.exit().0, 8);
}

#[test]
fn category_requires_membership_in_its_own_class() {
    let table = table();
    let pine = category();
    assert_eq!(pine.class(), &CodeClassId("species".into()));
    assert_eq!(pine.code(), &CodeId("pine".into()));
    assert!(table.contains(pine.class(), pine.code()));
    assert!(matches!(
        CodeClass::new(CodeClassId("absent".into()), CodeId("pine".into()), &table),
        Err(ClaimShapeError::UnknownCodeClass(_))
    ));
    assert!(matches!(
        CodeClass::new(CodeClassId("species".into()), CodeId("rich".into()), &table),
        Err(ClaimShapeError::CodeOutsideClass { .. })
    ));
}

#[test]
fn vocabulary_rejects_duplicates_and_invalid_identifiers() {
    let row = (
        CodeClassId("species".into()),
        BTreeSet::from([CodeId("pine".into())]),
    );
    assert!(matches!(
        CodeClassTable::new(vec![row.clone(), row]),
        Err(ClaimShapeError::DuplicateCodeClass(_))
    ));
    for row in [
        (CodeClassId("".into()), BTreeSet::new()),
        (
            CodeClassId("species".into()),
            BTreeSet::from([CodeId(" invalid-code".into())]),
        ),
    ] {
        assert!(matches!(
            CodeClassTable::new(vec![row]),
            Err(ClaimShapeError::Canonical(_))
        ));
    }
    assert!(CodeClass::new(CodeClassId("species".into()), CodeId("".into()), &table()).is_err());
    // Core key IDs permit internal spaces; do not silently narrow their grammar.
    assert!(
        CodeClassTable::new(vec![(
            CodeClassId("species group".into()),
            BTreeSet::from([CodeId("white pine".into())]),
        )])
        .is_ok()
    );
}

#[test]
fn category_golden_and_contextual_decode() {
    let code_bytes = br#"{"class":"species","code":"pine"}"#;
    assert_eq!(category().p8_bytes(), code_bytes);
    assert_eq!(
        CodeClass::from_p8(code_bytes, &table()).unwrap(),
        category()
    );
    let repr_bytes = br#"{"Category":{"class":"species","code":"pine"}}"#;
    assert_eq!(
        Representation::Category(category()).p8_bytes().unwrap(),
        repr_bytes
    );
    assert_eq!(
        Representation::from_p8(repr_bytes, &table()).unwrap(),
        Representation::Category(category())
    );
    let empty = CodeClassTable::default();
    assert_eq!(
        CodeClass::from_p8(code_bytes, &empty).unwrap_err().code().0,
        218
    );
    assert_eq!(
        Representation::from_p8(repr_bytes, &empty)
            .unwrap_err()
            .code()
            .0,
        218
    );
}

#[test]
fn every_representation_round_trips_without_changing_variant() {
    let variants = [
        Representation::Closed(DistSpec::Normal { mu: 4.0, sd: 2.0 }),
        Representation::Ensemble {
            space: RealizationSpaceId(Digest32([6; 32])),
            artifact: Digest32([7; 32]),
        },
        Representation::Quantiles(vec![(0.1, -2.0), (0.5, 4.0), (0.9, 8.0)]),
        Representation::Interval(interval(
            IntervalKind::Enclosure,
            IntervalEnds::Lower(ExactQty::new(1, 0, MeasUnit(7))),
        )),
        Representation::Category(category()),
        Representation::Projected {
            value: ExactQty::new(i128::MIN, 255, MeasUnit(7)),
            policy: ProjectionPolicyId(Digest32([8; 32])),
        },
        Representation::Refused(Refusal::at(REF_218, "claim.fixture").unwrap()),
    ];
    for value in variants {
        let bytes = value.p8_bytes().unwrap();
        let decoded = Representation::from_p8(&bytes, &table()).unwrap();
        assert_eq!(decoded, value);
        assert_eq!(decoded.p8_bytes().unwrap(), bytes);
    }
}

#[test]
fn interval_purpose_level_scope_and_one_sidedness_survive() {
    for kind in [
        IntervalKind::Enclosure,
        IntervalKind::PartialIdentification,
        IntervalKind::Confidence,
        IntervalKind::Prediction,
        IntervalKind::Credible,
        IntervalKind::JointRegion,
    ] {
        for ends in [
            IntervalEnds::Lower(ExactQty::new(-3, 1, MeasUnit(7))),
            IntervalEnds::Upper(ExactQty::new(4, 1, MeasUnit(7))),
            IntervalEnds::Closed {
                lo: ExactQty::new(-3, 1, MeasUnit(7)),
                hi: ExactQty::new(4, 1, MeasUnit(7)),
            },
        ] {
            let source = interval(kind, ends);
            let bytes = Representation::Interval(source.clone()).p8_bytes().unwrap();
            let Representation::Interval(decoded) =
                Representation::from_p8(&bytes, &table()).unwrap()
            else {
                panic!("interval changed representation variant")
            };
            assert_eq!(decoded, source);
            assert_eq!(decoded.kind(), kind);
            assert_eq!(decoded.ends(), ends);
            if kind != IntervalKind::Prediction {
                assert!(decoded.require(IntervalKind::Prediction).is_err());
            }
        }
    }
}

#[test]
fn quantiles_allow_ties_in_values_and_normalize_negative_zero() {
    let value = Representation::Quantiles(vec![(0.1, -2.0), (0.5, -0.0), (0.9, 0.0)]);
    let golden = br#"{"Quantiles":[[0.1,-2],[0.5,0],[0.9,0]]}"#;
    assert_eq!(value.p8_bytes().unwrap(), golden);
    let Representation::Quantiles(points) = Representation::from_p8(golden, &table()).unwrap()
    else {
        unreachable!()
    };
    assert_eq!(points[1].1.to_bits(), 0.0_f64.to_bits());
    // The DTO does not invent a forecast's minimum number of quantiles.
    assert!(Representation::Quantiles(Vec::new()).check().is_ok());
    assert!(Representation::Quantiles(vec![(0.5, 1.0)]).check().is_ok());
}

#[test]
fn quantile_probabilities_must_be_finite_inside_the_open_unit_interval() {
    for p in [
        f64::NAN,
        f64::INFINITY,
        f64::NEG_INFINITY,
        -0.1,
        -0.0,
        0.0,
        1.0,
        1.1,
    ] {
        let value = Representation::Quantiles(vec![(p, 5.0)]);
        assert!(matches!(
            value.check(),
            Err(ClaimShapeError::QuantileProbability { at: 0 })
        ));
        assert!(value.p8_bytes().is_err());
    }
}

#[test]
fn quantiles_reject_duplicate_or_descending_probabilities_and_values() {
    for points in [vec![(0.5, 1.0), (0.5, 2.0)], vec![(0.9, 1.0), (0.5, 2.0)]] {
        assert!(matches!(
            Representation::Quantiles(points).check(),
            Err(ClaimShapeError::QuantileOrder { at: 1 })
        ));
    }
    assert!(matches!(
        Representation::Quantiles(vec![(0.1, 2.0), (0.9, 1.0)]).check(),
        Err(ClaimShapeError::DecreasingQuantile { at: 1 })
    ));
    for x in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert!(matches!(
            Representation::Quantiles(vec![(0.5, x)]).check(),
            Err(ClaimShapeError::NonFiniteQuantile { at: 0 })
        ));
    }
}

#[test]
fn unit_bearing_representations_must_match_the_surrounding_claim() {
    let values = [
        Representation::Closed(DistSpec::Dirac {
            at: ExactQty::new(12, 2, MeasUnit(7)),
            basis: Digest32([1; 32]),
        }),
        Representation::Interval(interval(
            IntervalKind::Enclosure,
            IntervalEnds::Upper(ExactQty::new(8, 0, MeasUnit(7))),
        )),
        Representation::Projected {
            value: ExactQty::new(12, 2, MeasUnit(7)),
            policy: ProjectionPolicyId(Digest32([2; 32])),
        },
    ];
    for value in values {
        assert_eq!(value.check_unit(MeasUnit(7)), Ok(()));
        assert_eq!(
            value.check_unit(MeasUnit(8)),
            Err(ClaimShapeError::WrongUnit {
                expected: MeasUnit(8),
                actual: MeasUnit(7)
            })
        );
    }
    assert!(
        Representation::Closed(DistSpec::Normal { mu: 1.0, sd: 2.0 })
            .check_unit(MeasUnit(8))
            .is_ok()
    );
}

#[test]
fn distribution_shape_is_rechecked_without_inventing_forecast_admission() {
    let invalid = Representation::Closed(DistSpec::Normal { mu: 1.0, sd: -2.0 });
    assert!(matches!(
        invalid.check(),
        Err(ClaimShapeError::InvalidDistribution(_))
    ));
    assert!(invalid.p8_bytes().is_err());
    let degenerate = Representation::Closed(DistSpec::Normal { mu: 1.0, sd: 0.0 });
    assert!(degenerate.check().is_ok());
    assert_eq!(
        Representation::from_p8(&degenerate.p8_bytes().unwrap(), &table()).unwrap(),
        degenerate
    );
}

#[test]
fn byte_boundary_refuses_shape_errors_unknown_fields_and_lossy_numbers() {
    for bytes in [
        br#"{"Quantiles":[[0,1]]}"#.as_slice(),
        br#"{"Quantiles":[[0.5,1],[0.5,2]]}"#,
        br#"{"Quantiles":[[0.1,2],[0.9,1]]}"#,
        br#"{"Quantiles":[[0.5,9007199254740993]]}"#,
        br#"{"Category":{"class":"species","code":"rich"}}"#,
        br#"{"Category":{"class":"species","code":"pine","ordinal":1}}"#,
        br#"{"Quantiles":[],"Unknown":[]}"#,
        br#"{"Unknown":[]}"#,
        br#"{"Quantiles":[[0.5,1,2]]}"#,
        br#"{"Closed":{"Normal":{"mu":1,"sd":-1}}}"#,
        br#" {"Quantiles":[]}"#,
    ] {
        refusal218(bytes);
    }
}

#[test]
fn usage_and_persisted_data_errors_keep_their_distinct_codes() {
    let error = Representation::Quantiles(vec![(1.0, 0.0)])
        .check()
        .unwrap_err();
    assert_eq!(error.usage_refusal().code().0, 110);
    assert_eq!(error.usage_refusal().exit().0, 2);
    assert_eq!(error.data_refusal().code().0, 218);
    assert_eq!(error.data_refusal().exit().0, 8);
}

#[test]
fn malformed_bytes_never_panic_or_return_a_noncanonical_value() {
    let canonical = Representation::Category(category()).p8_bytes().unwrap();
    for at in 0..canonical.len() {
        for replacement in [0, b' ', b'"', b'}', b'0', 0xff] {
            let mut candidate = canonical.clone();
            candidate[at] = replacement;
            if let Ok(value) = Representation::from_p8(&candidate, &table()) {
                assert_eq!(value.p8_bytes().unwrap(), candidate);
            }
        }
        assert!(Representation::from_p8(&canonical[..at], &table()).is_err());
    }
}
