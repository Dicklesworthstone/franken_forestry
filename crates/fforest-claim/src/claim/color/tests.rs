use super::*;
use fforest_core::ids::{CodeClassId, CodeId, MethodEditionId};
use fforest_core::units::{AxisKey, BasisSet, DistSpec, MeasUnit, MeasurandId, QuantityKind};

fn enclosure(lo: i128, hi: i128) -> Interval<ExactQty> {
    Interval::new_exact(
        ExactQty::new(lo, 0, MeasUnit(1)),
        ExactQty::new(hi, 0, MeasUnit(1)),
    )
    .unwrap()
}
fn transform() -> TransformColor {
    TransformColor {
        estimator: None,
        certified_enclosure: Some(enclosure(-100, 100)),
    }
}
fn axis() -> AxisKey {
    AxisKey::Measurand(
        MeasurandId::new(
            QuantityKind::Length,
            MethodEditionId::new("dbh.v1").unwrap(),
            BasisSet::new(),
        )
        .unwrap(),
    )
}
fn domain(lo: i128, hi: i128) -> ValidityBox {
    ValidityBox::new(vec![(
        axis(),
        AxisBound::Range {
            lo: ExactQty::new(lo, 0, MeasUnit(6)),
            hi: ExactQty::new(hi, 0, MeasUnit(6)),
        },
    )])
    .unwrap()
}
fn validated(lo: i128, hi: i128, dataset: u8) -> Color {
    Color::Validated {
        regime: domain(lo, hi),
        dataset: Digest32([dataset; 32]),
    }
}
fn estimated() -> Color {
    Color::Estimated {
        estimator: EstimatorId::new("leaf").unwrap(),
        dispersion: Some(DistSpec::Normal { mu: 0.0, sd: 1.0 }),
    }
}

#[test]
fn verified_composition_uses_the_output_enclosure_not_an_input_hull() {
    let a = Color::Verified {
        enclosure: enclosure(2, 3),
    };
    let b = Color::Verified {
        enclosure: enclosure(5, 7),
    };
    let product = TransformColor {
        estimator: None,
        certified_enclosure: Some(enclosure(10, 21)),
    };
    let output = compose_all(&[&a, &b], &product).unwrap();
    assert_eq!(
        output.color(),
        &Color::Verified {
            enclosure: enclosure(10, 21)
        }
    );
    assert!(output.datasets().is_empty());
    assert_eq!(
        compose_all(
            &[&a, &b],
            &TransformColor {
                certified_enclosure: None,
                ..product
            }
        ),
        Err(ColorError::MissingTransformEnclosure)
    );
}

#[test]
fn validation_domains_intersect_and_retain_all_axes() {
    let a = validated(10, 30, 1);
    let code_axis = AxisKey::Code(CodeClassId::new("species").unwrap());
    let codes = AxisBound::Codes(
        [CodeId::new("pine").unwrap(), CodeId::new("oak").unwrap()]
            .into_iter()
            .collect(),
    );
    let mut axes = domain(20, 40).axes().to_vec();
    axes.push((code_axis.clone(), codes.clone()));
    let b = Color::Validated {
        regime: ValidityBox::new(axes).unwrap(),
        dataset: Digest32([2; 32]),
    };
    let composed = compose_all(&[&a, &b], &transform()).unwrap();
    let Color::Validated { regime, .. } = composed.color() else {
        panic!("expected Validated")
    };
    let mut expected = domain(20, 30).axes().to_vec();
    expected.push((code_axis, codes));
    assert_eq!(*regime, ValidityBox::new(expected).unwrap());
}

#[test]
fn disjoint_regimes_are_estimated_unbounded_with_composed_estimator() {
    let a = validated(1, 2, 1);
    let b = validated(3, 4, 2);
    let transform = TransformColor {
        estimator: Some(EstimatorId::new("my.transform").unwrap()),
        ..transform()
    };
    assert_eq!(
        compose_all(&[&a, &b], &transform).unwrap().color(),
        &Color::Estimated {
            estimator: EstimatorId::new("composed").unwrap(),
            dispersion: None
        }
    );
    let code_domain = |code| Color::Validated {
        regime: ValidityBox::new(vec![(
            AxisKey::Code(CodeClassId::new("species").unwrap()),
            AxisBound::Codes([CodeId::new(code).unwrap()].into_iter().collect()),
        )])
        .unwrap(),
        dataset: Digest32([4; 32]),
    };
    assert_eq!(
        compose_all(&[&code_domain("pine"), &code_domain("oak")], &transform)
            .unwrap()
            .color()
            .rank(),
        1
    );
}

#[test]
fn estimated_absorbs_without_inventing_output_dispersion() {
    let a = Color::Verified {
        enclosure: enclosure(1, 1),
    };
    let b = validated(1, 9, 1);
    let c = estimated();
    let transform = TransformColor {
        estimator: Some(EstimatorId::new("transform.v2").unwrap()),
        certified_enclosure: None,
    };
    let result = compose_all(&[&a, &b, &c], &transform).unwrap();
    assert_eq!(
        result.color(),
        &Color::Estimated {
            estimator: EstimatorId::new("transform.v2").unwrap(),
            dispersion: None
        }
    );
    assert_eq!(result.datasets(), &[Digest32([1; 32])]);
    assert_eq!(
        compose_all(
            &[&c],
            &TransformColor {
                estimator: None,
                ..transform
            }
        )
        .unwrap()
        .color(),
        &Color::Estimated {
            estimator: EstimatorId::new("composed").unwrap(),
            dispersion: None
        }
    );
}

#[test]
fn dataset_hash_is_of_sorted_unique_original_digests() {
    let a = validated(1, 10, 9);
    let b = validated(2, 11, 2);
    let c = validated(3, 12, 7);
    let expected_roster = [Digest32([2; 32]), Digest32([7; 32]), Digest32([9; 32])];
    let bytes: Vec<_> = expected_roster.iter().flat_map(|d| d.0).collect();
    let expected_digest = Digest32::derive("FMT-ASSESS-1/color-dataset", &bytes);
    let expected = compose_all(&[&a, &b, &c], &transform()).unwrap();
    assert_eq!(expected.datasets(), &expected_roster);
    let Color::Validated { dataset, .. } = expected.color() else {
        panic!("expected Validated")
    };
    assert_eq!(*dataset, expected_digest);
    for permutation in [
        vec![&a, &c, &b],
        vec![&c, &b, &a],
        vec![&b, &a, &c],
        vec![&b, &c, &a],
        vec![&c, &a, &b],
        vec![&a, &b, &c, &a],
    ] {
        assert_eq!(compose_all(&permutation, &transform()).unwrap(), expected);
    }
}

#[test]
fn touching_regimes_preserve_a_singleton_and_unconstrained_means_everywhere() {
    let a = validated(1, 2, 1);
    let b = validated(2, 3, 2);
    let empty_axes = Color::Validated {
        regime: ValidityBox::new(vec![]).unwrap(),
        dataset: Digest32([3; 32]),
    };
    let result = compose_all(&[&a, &b, &empty_axes], &transform()).unwrap();
    let Color::Validated { regime, .. } = result.color() else {
        panic!("expected Validated")
    };
    assert_eq!(*regime, domain(2, 2));
}

#[test]
fn cross_input_unit_conflicts_cannot_be_hidden_by_an_empty_intersection() {
    let a = validated(1, 2, 1);
    let b = validated(3, 4, 2);
    let c = Color::Validated {
        regime: ValidityBox::new(vec![(
            axis(),
            AxisBound::Range {
                lo: ExactQty::new(0, 0, MeasUnit(7)),
                hi: ExactQty::new(10, 0, MeasUnit(7)),
            },
        )])
        .unwrap(),
        dataset: Digest32([3; 32]),
    };
    for inputs in [vec![&a, &b, &c], vec![&c, &b, &a], vec![&b, &c, &a]] {
        assert_eq!(
            compose_all(&inputs, &transform()),
            Err(ColorError::InvalidRegimes(BoxError::UnitMismatch {
                axis: axis()
            }))
        );
    }
}

#[test]
fn malformed_absorbed_operand_and_transform_are_still_rejected() {
    let good = estimated();
    let bad = Color::Estimated {
        estimator: EstimatorId::new("bad").unwrap(),
        dispersion: Some(DistSpec::Normal {
            mu: f64::NAN,
            sd: 1.0,
        }),
    };
    assert!(matches!(
        compose_all(&[&good, &bad], &transform()),
        Err(ColorError::InvalidData(_))
    ));
    assert!(matches!(
        compose_all(
            &[&good],
            &TransformColor {
                estimator: Some(EstimatorId(" ".into())),
                ..transform()
            }
        ),
        Err(ColorError::InvalidData(_))
    ));
    assert_eq!(compose_all(&[], &transform()), Err(ColorError::NoInputs));
}

#[test]
fn exhaustive_small_rosters_never_improve_the_weakest_colour() {
    let colors = [
        Color::Verified {
            enclosure: enclosure(0, 0),
        },
        validated(0, 1, 1),
        validated(1, 2, 2),
        validated(3, 4, 3),
        estimated(),
    ];
    for a in &colors {
        for b in &colors {
            for c in &colors {
                let result = compose_all(&[a, b, c], &transform()).unwrap();
                assert!(result.color().rank() <= a.rank().min(b.rank()).min(c.rank()));
                assert_eq!(result, compose_all(&[c, a, b], &transform()).unwrap());
            }
        }
    }
}

#[test]
fn decimal_endpoint_scale_does_not_make_composition_order_dependent() {
    let a = validated(1, 2, 1);
    let b = Color::Validated {
        regime: ValidityBox::new(vec![(
            axis(),
            AxisBound::Range {
                lo: ExactQty::new(10, 1, MeasUnit(6)),
                hi: ExactQty::new(200, 2, MeasUnit(6)),
            },
        )])
        .unwrap(),
        dataset: Digest32([2; 32]),
    };
    assert_eq!(
        compose_all(&[&a, &b], &transform()).unwrap(),
        compose_all(&[&b, &a], &transform()).unwrap()
    );
}
