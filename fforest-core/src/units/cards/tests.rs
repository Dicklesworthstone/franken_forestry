use super::*;
use crate::data_contract::LicenceTier;
use crate::ids::{MethodEditionId, Sha256, Url};
use crate::units::{
    AxisBound, AxisKey, BasisSet, BasisTag, EditionMix, MeasUnit, QuantityKind, check_edition_mix,
};
use std::collections::BTreeSet;

fn quantity(value: i128, scale: u8) -> ExactQty {
    ExactQty::new(value, scale, MeasUnit(21))
}
fn measurand(method: &str) -> MeasurandId {
    MeasurandId::new(
        QuantityKind::Dimensionless,
        MethodEditionId(method.into()),
        BasisSet::new(),
    )
    .unwrap()
}
fn support() -> CardSupport {
    CardSupport {
        species_group: CodeId("fixture-pine".into()),
        product: Some(ProductClass::Pulpwood),
        region: RegionId("fixture-region".into()),
        diameter_class: Some(
            Interval::new_exact(
                ExactQty::new(9, 0, MeasUnit(7)),
                ExactQty::new(11, 0, MeasUnit(7)),
            )
            .unwrap(),
        ),
        season: SeasonMask::ALL_YEAR,
        mill: None,
    }
}
fn validity() -> ValidityBox {
    ValidityBox::new(vec![(
        AxisKey::Code(crate::ids::CodeClassId("species".into())),
        AxisBound::Codes([CodeId("fixture-pine".into())].into_iter().collect()),
    )])
    .unwrap()
}
fn source() -> DocRef {
    DocRef::ReferenceOnly {
        sha256: Sha256([0x5a; 32]),
        locator: Url::parse("urn:fixture:conversion-card").unwrap(),
        licence: LicenceTier::T1PublicDomain,
    }
}
fn card(form: CardForm) -> ConversionCard {
    ConversionCard::new(
        CardId("fixture-conversion".into()),
        measurand("fixture-v1"),
        measurand("fixture-v2"),
        support(),
        form,
        None,
        EvidenceClass::Assumed,
        validity(),
        source(),
    )
    .unwrap()
}

#[test]
fn exact_intervals_preserve_scale_without_adding_partial_order_to_quantities() {
    let interval = Interval::new_exact(quantity(1, 0), quantity(20, 1)).unwrap();
    assert_eq!(*interval.lo(), quantity(1, 0));
    assert_eq!(*interval.hi(), quantity(20, 1));
    assert_eq!(
        canonical::from_bytes::<Interval<ExactQty>>(&canonical::to_bytes(&interval).unwrap())
            .unwrap(),
        interval
    );
    assert!(Interval::new_exact(quantity(2, 0), quantity(10, 1)).is_err());
    assert!(Interval::new_exact(quantity(1, 0), ExactQty::new(2, 0, MeasUnit(1))).is_err());
}

#[test]
fn card_requires_an_explicit_validity_axis() {
    let err = ConversionCard::new(
        CardId("fixture".into()),
        measurand("a"),
        measurand("b"),
        support(),
        CardForm::Constant(quantity(1, 0)),
        None,
        EvidenceClass::Assumed,
        ValidityBox::new(vec![]).unwrap(),
        source(),
    )
    .unwrap_err();
    assert_eq!(err, CardError::EmptyBox);
}

#[test]
fn tables_and_curves_require_strictly_ascending_finite_inputs() {
    // A one-row table or curve states one supported coordinate. It does not
    // authorize interpolation or extrapolation around that coordinate.
    assert!(
        CardForm::Table(vec![(quantity(9, 0), quantity(81, 0))])
            .check()
            .is_ok()
    );
    assert!(
        CardForm::Curve {
            knots: vec![(9.0, 81.0)]
        }
        .check()
        .is_ok()
    );
    for (form, expected) in [
        (CardForm::Table(vec![]), CardError::EmptyForm),
        (CardForm::Curve { knots: vec![] }, CardError::EmptyForm),
        (
            CardForm::Table(vec![
                (quantity(10, 0), quantity(100, 0)),
                (quantity(9, 0), quantity(81, 0)),
            ]),
            CardError::NotAscending { at: 1 },
        ),
        (
            CardForm::Table(vec![
                (quantity(9, 0), quantity(81, 0)),
                (quantity(90, 1), quantity(82, 0)),
            ]),
            CardError::DuplicateInput { at: 1 },
        ),
        (
            CardForm::Curve {
                knots: vec![(1.0, 2.0), (1.0, 3.0)],
            },
            CardError::DuplicateInput { at: 1 },
        ),
        (
            CardForm::Curve {
                knots: vec![(2.0, 2.0), (1.0, 3.0)],
            },
            CardError::NotAscending { at: 1 },
        ),
        (
            CardForm::Table(vec![
                (quantity(1, 0), quantity(2, 0)),
                (ExactQty::new(2, 0, MeasUnit(1)), quantity(3, 0)),
            ]),
            CardError::MixedUnits { at: 1 },
        ),
        (
            CardForm::Table(vec![
                (quantity(1, 0), quantity(2, 0)),
                (quantity(2, 0), ExactQty::new(3, 0, MeasUnit(1))),
            ]),
            CardError::MixedUnits { at: 1 },
        ),
    ] {
        assert_eq!(form.check(), Err(expected));
        assert_eq!(canonical::to_bytes(&form).unwrap_err().code(), 218);
    }
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        for knots in [vec![(bad, 2.0)], vec![(1.0, bad)]] {
            assert_eq!(
                CardForm::Curve { knots }.check(),
                Err(CardError::NonFinite { at: 0 })
            );
        }
    }
    let form = CardForm::Table(vec![
        (quantity(9, 0), quantity(81, 0)),
        (quantity(100, 1), quantity(100, 0)),
        (quantity(11, 0), quantity(121, 0)),
    ]);
    assert!(form.check().is_ok());
}

#[test]
fn card_support_rejects_month_bits_outside_the_calendar() {
    let mut bad = support();
    bad.season = SeasonMask(0x1000);
    let error = ConversionCard::new(
        CardId("fixture".into()),
        measurand("a"),
        measurand("b"),
        bad,
        CardForm::Constant(quantity(1, 0)),
        None,
        EvidenceClass::Assumed,
        validity(),
        source(),
    )
    .unwrap_err();
    assert_eq!(error.code(), 218);
    assert_eq!(
        canonical::from_bytes::<SeasonMask>(b"4095").unwrap(),
        SeasonMask::ALL_YEAR
    );
    assert_eq!(
        canonical::from_bytes::<SeasonMask>(b"0").unwrap(),
        SeasonMask(0)
    );
    assert_eq!(
        canonical::from_bytes::<SeasonMask>(b"4096")
            .unwrap_err()
            .code(),
        218
    );
}

#[test]
fn exact_table_order_does_not_round_wide_mantissas_or_tiny_decimals() {
    assert!(
        CardForm::Table(vec![
            (quantity(i128::MAX - 1, 0), quantity(0, 0)),
            (quantity(i128::MAX, 0), quantity(1, 0))
        ])
        .check()
        .is_ok()
    );
    assert!(
        CardForm::Table(vec![
            (quantity(1, u8::MAX), quantity(0, 0)),
            (quantity(2, u8::MAX), quantity(1, 0))
        ])
        .check()
        .is_ok()
    );
}

#[test]
fn malformed_card_bytes_refuse_218_instead_of_repairing_data() {
    let valid = card(CardForm::Constant(quantity(1, 0)));
    let mutations = [
        ("validity", obj([("axes", Value::Array(vec![]))])),
        (
            "form",
            variant(
                "Curve",
                obj([(
                    "knots",
                    Value::Array(vec![Value::Array(vec![Value::str("NaN"), 1.0.to_value()])]),
                )]),
            ),
        ),
        (
            "form",
            CardForm::Table(vec![
                (quantity(2, 0), quantity(4, 0)),
                (quantity(1, 0), quantity(1, 0)),
            ])
            .to_value(),
        ),
        (
            "dispersion",
            DistSpec::Normal { mu: 0.0, sd: -1.0 }.to_value(),
        ),
        ("id", Value::str(" invalid ")),
    ];
    for (field, replacement) in mutations {
        let mut value = valid.to_value();
        let Value::Object(fields) = &mut value else {
            unreachable!()
        };
        fields.iter_mut().find(|(key, _)| key == field).unwrap().1 = replacement;
        let error = ConversionCard::from_p8(&canonical::encode(&value).unwrap()).unwrap_err();
        assert_eq!((error.code(), error.exit_code()), (218, 8));
    }
    let mut fields = valid.to_value();
    let Value::Object(object) = &mut fields else {
        unreachable!()
    };
    object.push(("unrecognized".into(), Value::Null));
    assert_eq!(
        ConversionCard::from_p8(&canonical::encode(&fields).unwrap())
            .unwrap_err()
            .code(),
        218
    );
}

#[test]
fn each_card_field_is_bound_into_its_content_address() {
    let original = card(CardForm::Constant(quantity(1, 0)));
    let mut variants = vec![];
    let mut value = original.clone();
    value.id = CardId("other-card".into());
    variants.push(value);
    let mut value = original.clone();
    value.from = measurand("another-from");
    variants.push(value);
    let mut value = original.clone();
    value.to = measurand("another-to");
    variants.push(value);
    let mut value = original.clone();
    value.support.region = RegionId("another-region".into());
    variants.push(value);
    let mut value = original.clone();
    value.form = CardForm::Constant(quantity(2, 0));
    variants.push(value);
    let mut value = original.clone();
    value.dispersion = Some(DistSpec::Normal { mu: 0.0, sd: 1.0 });
    variants.push(value);
    let mut value = original.clone();
    value.evidence = EvidenceClass::Assertion;
    variants.push(value);
    let mut value = original.clone();
    value.validity = ValidityBox::new(vec![(
        AxisKey::Code(crate::ids::CodeClassId("species".into())),
        AxisBound::Codes([CodeId("other-pine".into())].into_iter().collect()),
    )])
    .unwrap();
    variants.push(value);
    let mut value = original.clone();
    value.source = DocRef::ReferenceOnly {
        sha256: Sha256([0x6b; 32]),
        locator: Url::parse("urn:fixture:conversion-card").unwrap(),
        licence: LicenceTier::T1PublicDomain,
    };
    variants.push(value);
    let addresses: BTreeSet<_> = variants.iter().map(ConversionCard::card_ref).collect();
    assert_eq!(addresses.len(), 9);
    assert!(!addresses.contains(&original.card_ref()));
    assert_eq!(
        original.card_ref(),
        CardRef(Digest32::derive("FMT-CONVCARD-1", &original.p8_bytes()))
    );
    assert_ne!(
        original.card_ref().0,
        Digest32::derive("other-format", &original.p8_bytes())
    );
}

#[test]
fn mappings_register_only_the_declared_edition_direction() {
    let card = card(CardForm::Constant(quantity(1, 0)));
    let mapping = MeasurandMapping::new(card.clone()).unwrap();
    let mut index = MappingIndex::new();
    mapping.register(&mut index).unwrap();
    assert_eq!(
        check_edition_mix(card.from(), card.to(), &index).unwrap(),
        EditionMix::Mapped(card.card_ref())
    );
    assert_eq!(mapping.register(&mut index).unwrap_err().code().0, 113);
    assert_eq!(
        check_edition_mix(card.to(), card.from(), &index)
            .unwrap_err()
            .code()
            .0,
        113
    );
    for mutate in [0, 1, 2] {
        let mut invalid = card.clone();
        match mutate {
            0 => invalid.to.kind = QuantityKind::Mass,
            1 => {
                invalid.to.bases.insert(BasisTag::Green);
            }
            _ => invalid.to = invalid.from.clone(),
        }
        assert_eq!(MeasurandMapping::new(invalid).unwrap_err().code().0, 113);
    }
}

#[test]
fn three_independently_written_card_goldens_round_trip() {
    // Synthetic codec fixtures, not admitted empirical conversion constants.
    for (bytes, form) in [
        (
            include_bytes!("../../../tests/golden/units/card_constant_fixture.json").as_slice(),
            CardForm::Constant(quantity(25, 1)),
        ),
        (
            include_bytes!("../../../tests/golden/units/card_table_squared_9_10_11.json")
                .as_slice(),
            CardForm::Table(vec![
                (quantity(9, 0), quantity(81, 0)),
                (quantity(10, 0), quantity(100, 0)),
                (quantity(11, 0), quantity(121, 0)),
            ]),
        ),
        (
            include_bytes!("../../../tests/golden/units/card_curve_fixture_unstated.json")
                .as_slice(),
            CardForm::Curve {
                knots: vec![(0.0, 0.0), (1.0, 0.123)],
            },
        ),
    ] {
        let expected = card(form);
        assert_eq!(expected.p8_bytes(), bytes);
        let decoded = ConversionCard::from_p8(bytes).unwrap();
        assert_eq!(decoded, expected);
        assert_eq!(decoded.p8_bytes(), bytes);
        assert_eq!(decoded.card_ref(), expected.card_ref());
    }
}
