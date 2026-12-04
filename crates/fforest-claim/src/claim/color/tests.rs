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

#[test]
fn verified_verified_stays_verified() {
    let a = Color::Verified {
        enclosure: enclosure(1, 4),
    };
    let b = Color::Verified {
        enclosure: enclosure(2, 5),
    };
    let t = TransformColor {
        estimator: None,
        certified_enclosure: Some(enclosure(3, 9)),
    };
    assert_eq!(
        compose(&a, &b, &t),
        Color::Verified {
            enclosure: enclosure(3, 9)
        }
    );
    assert_eq!(rank(&compose(&a, &b, &t)), 3);
}

#[test]
fn validated_regime_intersection() {
    let a = validated(10, 30, 1);
    let b = validated(20, 40, 2);
    let out = compose(&a, &b, &transform());
    let Color::Validated { regime, .. } = out else {
        panic!("expected Validated")
    };
    assert_eq!(regime, domain(20, 30));
    assert_eq!(rank(&Color::Validated { regime, dataset: Digest32([0; 32]) }), 2);
}

#[test]
fn disjoint_regimes_give_estimated_unbounded() {
    let a = validated(10, 20, 1);
    let b = validated(30, 40, 2);
    assert_eq!(
        compose(&a, &b, &transform()),
        Color::Estimated {
            estimator: EstimatorId::new("composed").unwrap(),
            dispersion: None,
        }
    );
    assert_eq!(rank(&compose(&a, &b, &transform())), 1);
}

#[test]
fn estimated_absorbs() {
    let v = Color::Verified {
        enclosure: enclosure(1, 2),
    };
    let val = validated(1, 10, 1);
    let est = estimated();
    let t = TransformColor {
        estimator: Some(EstimatorId::new("est.op").unwrap()),
        certified_enclosure: Some(enclosure(1, 2)),
    };
    assert_eq!(
        compose(&v, &est, &t),
        Color::Estimated {
            estimator: EstimatorId::new("est.op").unwrap(),
            dispersion: None,
        }
    );
    assert_eq!(
        compose(&val, &est, &t),
        Color::Estimated {
            estimator: EstimatorId::new("est.op").unwrap(),
            dispersion: None,
        }
    );
}

#[test]
fn validated_only_from_scoped_within_tolerance() {
    use crate::claim::assess::*;
    use crate::claim::{Claim, TransformCap, tests::sample_draft};
    use fforest_core::data_contract::RowState;
    use fforest_core::ids::{Anchor, CalibRecordId, PolicyDigest};
    use fforest_core::time::ForestTime;
    use fforest_core::units::EvidenceClass;

    let draft = sample_draft(MeasUnit(11));
    let cap = TransformCap::derived(
        draft.provenance.transform(),
        EvidenceClass::ModelledUncalibrated,
        false,
    );
    let claim = Claim::new(draft, &[], cap).unwrap();
    let at = AssessAt {
        as_of: ForestTime::from_micros(1_700_000_000_000_000),
        anchor: Anchor::new(vec![]).unwrap(),
        policy: PolicyDigest(Digest32([1; 32])),
    };
    let facts = StateFacts {
        rows: RowState::Emitted,
        applicable: true,
        expires: None,
        landbase: None,
        source_revised: false,
        conflicted: false,
        straddles: false,
    };
    let wrong_scope_cert = CalibrationEvidence::for_test(
        CalibRecordId(Digest32([9; 32])),
        CalibEvidenceKind::WithinToleranceCert,
        Digest32([0xEE; 32]),
        Digest32([1; 32]),
        None,
        None,
        Some(Digest32([0xCA; 32])),
    );
    let out = assess(
        &claim,
        at,
        &[],
        &AssessEvidence {
            calibration: &[wrong_scope_cert],
            acts: &[],
            facts: &facts,
        },
    )
    .unwrap();
    assert!(matches!(out.color(), Color::Estimated { .. }));
}

#[test]
fn leaf_colour_order() {
    use crate::claim::assess::*;
    use crate::claim::{Claim, Representation, TransformCap, tests::sample_draft};
    use fforest_core::data_contract::RowState;
    use fforest_core::ids::{Anchor, CalibRecordId, PolicyDigest};
    use fforest_core::time::ForestTime;
    use fforest_core::units::EvidenceClass;

    let at = AssessAt {
        as_of: ForestTime::from_micros(1_700_000_000_000_000),
        anchor: Anchor::new(vec![]).unwrap(),
        policy: PolicyDigest(Digest32([1; 32])),
    };
    let facts = StateFacts {
        rows: RowState::Emitted,
        applicable: true,
        expires: None,
        landbase: None,
        source_revised: false,
        conflicted: false,
        straddles: false,
    };

    // 1. Scope-matched WithinToleranceCert -> Validated (even on certified exact leaf).
    let d1 = sample_draft(MeasUnit(11));
    let c1 = Claim::new(
        d1.clone(),
        &[],
        TransformCap::derived(d1.provenance.transform(), EvidenceClass::Measured, true),
    )
    .unwrap();
    let cert = CalibrationEvidence::for_test(
        CalibRecordId(Digest32([7; 32])),
        CalibEvidenceKind::WithinToleranceCert,
        claim_scope(&c1),
        Digest32([1; 32]),
        None,
        None,
        Some(Digest32([0xAB; 32])),
    );
    let a1 = assess(
        &c1,
        at.clone(),
        &[],
        &AssessEvidence {
            calibration: &[cert],
            acts: &[],
            facts: &facts,
        },
    )
    .unwrap();
    assert_eq!(
        a1.color(),
        &Color::Validated {
            regime: c1.validity.clone(),
            dataset: Digest32([0xAB; 32]),
        }
    );

    // 2. Closed(Dirac) under exact leaf cap (enclosure_certified = true) -> Verified.
    let mut d2 = sample_draft(MeasUnit(11));
    let exact_val = ExactQty::new(1200, 0, MeasUnit(11));
    d2.repr = Representation::Closed(DistSpec::Dirac {
        at: exact_val,
        basis: Digest32([0x33; 32]),
    });
    let c2 = Claim::new(
        d2.clone(),
        &[],
        TransformCap::derived(d2.provenance.transform(), EvidenceClass::Measured, true),
    )
    .unwrap();
    let a2 = assess(
        &c2,
        at.clone(),
        &[],
        &AssessEvidence {
            calibration: &[],
            acts: &[],
            facts: &facts,
        },
    )
    .unwrap();
    assert_eq!(
        a2.color(),
        &Color::Verified {
            enclosure: Interval::new_exact(exact_val, exact_val).unwrap(),
        }
    );

    // 3. Enclosure interval WITHOUT certified-enclosure mark -> Estimated with dispersion: None.
    let d3 = sample_draft(MeasUnit(11));
    let c3 = Claim::new(
        d3.clone(),
        &[],
        TransformCap::derived(d3.provenance.transform(), EvidenceClass::Measured, false),
    )
    .unwrap();
    let a3 = assess(
        &c3,
        at.clone(),
        &[],
        &AssessEvidence {
            calibration: &[],
            acts: &[],
            facts: &facts,
        },
    )
    .unwrap();
    assert_eq!(
        a3.color(),
        &Color::Estimated {
            estimator: EstimatorId::new("fia.v1").unwrap(),
            dispersion: None,
        }
    );

    // 4. Closed(Normal { mu: 10, sd: 2 }) -> Estimated with that DistSpec and MethodEditionId.
    let mut d4 = sample_draft(MeasUnit(11));
    let norm = DistSpec::Normal { mu: 10.0, sd: 2.0 };
    d4.repr = Representation::Closed(norm.clone());
    let c4 = Claim::new(
        d4.clone(),
        &[],
        TransformCap::derived(
            d4.provenance.transform(),
            EvidenceClass::ModelledUncalibrated,
            false,
        ),
    )
    .unwrap();
    let a4 = assess(
        &c4,
        at,
        &[],
        &AssessEvidence {
            calibration: &[],
            acts: &[],
            facts: &facts,
        },
    )
    .unwrap();
    assert_eq!(
        a4.color(),
        &Color::Estimated {
            estimator: EstimatorId::new("fia.v1").unwrap(),
            dispersion: Some(norm),
        }
    );
}

#[test]
fn composed_fields() {
    let est = estimated();
    let ver = Color::Verified {
        enclosure: enclosure(10, 20),
    };
    let no_name = TransformColor {
        estimator: None,
        certified_enclosure: None,
    };
    assert_eq!(
        compose(&est, &ver, &no_name),
        Color::Estimated {
            estimator: EstimatorId::new("composed").unwrap(),
            dispersion: None,
        }
    );

    let v1 = validated(10, 30, 5);
    let v2 = validated(20, 40, 2);
    let c12 = compose_all(&[&v1, &v2], &no_name).unwrap();
    let c21 = compose_all(&[&v2, &v1], &no_name).unwrap();
    let cdup = compose_all(&[&v1, &v2, &v1], &no_name).unwrap();
    assert_eq!(c12.color(), c21.color());
    assert_eq!(c12.color(), cdup.color());

    let d1 = validated(1, 5, 1);
    let d2 = validated(10, 20, 2);
    assert_eq!(
        compose(&d1, &d2, &no_name),
        Color::Estimated {
            estimator: EstimatorId::new("composed").unwrap(),
            dispersion: None,
        }
    );
}

#[test]
fn box_intersection_union_axes() {
    let b1 = domain(10, 30);
    let sp = AxisKey::Code(CodeClassId::new("species").unwrap());
    let codes_ab = AxisBound::Codes(
        [CodeId::new("a").unwrap(), CodeId::new("b").unwrap()]
            .into_iter()
            .collect(),
    );
    let mut b2_axes = domain(20, 40).axes().to_vec();
    b2_axes.push((sp.clone(), codes_ab.clone()));
    let b2 = ValidityBox::new(b2_axes).unwrap();
    let inter = b1.intersection(&b2).unwrap().expect("non-empty intersection");
    let mut expected = domain(20, 30).axes().to_vec();
    expected.push((sp.clone(), codes_ab));
    assert_eq!(inter, ValidityBox::new(expected).unwrap());

    // Shared Codes axis with no common code -> empty box (None).
    let ca = ValidityBox::new(vec![(
        sp.clone(),
        AxisBound::Codes([CodeId::new("a").unwrap()].into_iter().collect()),
    )])
    .unwrap();
    let cb = ValidityBox::new(vec![(
        sp,
        AxisBound::Codes([CodeId::new("c").unwrap()].into_iter().collect()),
    )])
    .unwrap();
    assert_eq!(ca.intersection(&cb).unwrap(), None);
}
