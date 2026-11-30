use super::*;
use crate::data_contract::LicenceTier;
use crate::ids::{
    CardId, CodeClassId, CodeId, DocRef, MethodEditionId, RegionId, RoundingSiteId, Sha256, Url,
};
use crate::money::wide::WideError;
use crate::time::SeasonMask;
use crate::units::{
    AxisBound, AxisKey, BasisSet, BasisTag, CardSupport, EvidenceClass, ExactQty, QuantityKind,
    Ratio, ValidityBox,
};
use std::collections::BTreeMap;

const U: MeasUnit = MeasUnit(21);

fn exact(n: i128) -> ExactQty {
    ExactQty::new(n, 0, U)
}
fn measure(method: &str) -> MeasurandId {
    MeasurandId::new(
        QuantityKind::Dimensionless,
        MethodEditionId(method.into()),
        BasisSet::new(),
    )
    .unwrap()
}
fn card(form: CardForm, input_range: Option<(i128, i128)>) -> ConversionCard {
    let from = measure("fixture-input-v1");
    let axis = if let Some((lo, hi)) = input_range {
        (
            AxisKey::Measurand(from.clone()),
            AxisBound::Range {
                lo: exact(lo),
                hi: exact(hi),
            },
        )
    } else {
        (
            AxisKey::Code(CodeClassId("fixture-species".into())),
            AxisBound::Codes([CodeId("fixture-pine".into())].into_iter().collect()),
        )
    };
    ConversionCard::new(
        CardId("fixture-interval-conversion".into()),
        from,
        measure("fixture-output-v1"),
        CardSupport {
            species_group: CodeId("fixture-pine".into()),
            product: None,
            region: RegionId("fixture-region".into()),
            diameter_class: None,
            season: SeasonMask::ALL_YEAR,
            mill: None,
        },
        form,
        None,
        EvidenceClass::Assumed,
        ValidityBox::new(vec![axis]).unwrap(),
        DocRef::ReferenceOnly {
            sha256: Sha256([0x5a; 32]),
            locator: Url::parse("urn:fixture:conversion-interval").unwrap(),
            licence: LicenceTier::T1PublicDomain,
        },
    )
    .unwrap()
}
fn table(points: &[(i128, i128)], range: Option<(i128, i128)>) -> ConversionCard {
    card(
        CardForm::Table(points.iter().map(|&(x, y)| (exact(x), exact(y))).collect()),
        range,
    )
}
fn ratio(n: i64, d: u64) -> Ratio {
    Ratio::from_parts(n, d).unwrap()
}
fn quantity(card: &ConversionCard, value: Ratio, registry: &UnitRegistry) -> MeasuredQty {
    MeasuredQty::from_ratio(value, U, card.from().clone(), registry).unwrap()
}
fn book(card: &ConversionCard) -> BTreeMap<CardId, ConversionCard> {
    [(card.id().clone(), card.clone())].into_iter().collect()
}
fn interval(
    card: &ConversionCard,
    lo: Ratio,
    hi: Ratio,
) -> Result<CardIntervalEvaluation, CardApplyError> {
    let registry = UnitRegistry::embedded().unwrap();
    let binding = CardBinding::new(card, U, U, &registry)?;
    apply_card_interval(
        card,
        &quantity(card, lo, &registry),
        &quantity(card, hi, &registry),
        &binding,
        &book(card),
        &registry,
        &mut WorkBudget::default(),
    )
}
fn pair(image: &CardIntervalEvaluation, lo: Ratio, hi: Ratio) {
    assert_eq!(image.lower(), &WideFrac::from_ratio(lo));
    assert_eq!(image.upper(), &WideFrac::from_ratio(hi));
}
fn refused(error: CardApplyError, code: u16, locator: &str) {
    let refusal = error.refusal().expect("catalogue refusal");
    assert_eq!(refusal.code().0, code);
    assert_eq!(refusal.where_().as_str(), locator);
}
fn policies(scale: u8) -> (Rounding, Rounding) {
    (
        Rounding {
            rule: RoundingRule::Floor,
            scale,
            site: RoundingSiteId("fixture-lower".into()),
        },
        Rounding {
            rule: RoundingRule::Ceiling,
            scale,
            site: RoundingSiteId("fixture-upper".into()),
        },
    )
}

#[test]
fn interior_extrema_are_included_for_both_piecewise_forms() {
    for card in [
        table(&[(0, 0), (10, 130), (20, 120)], None),
        card(
            CardForm::Curve {
                knots: vec![(0.0, 0.0), (10.0, 130.0), (20.0, 120.0)],
            },
            None,
        ),
    ] {
        let image = interval(&card, ratio(5, 1), ratio(15, 1)).unwrap();
        pair(&image, ratio(65, 1), ratio(130, 1));
        assert_eq!(image.card_ref(), card.card_ref());
        assert_eq!(image.measurand(), card.to());
        assert_eq!(image.unit(), U);
        assert_eq!(
            image.input(),
            (&WideFrac::integer(5), &WideFrac::integer(15))
        );
    }
    let minimum = table(&[(0, 10), (5, -20), (10, 5)], None);
    pair(
        &interval(&minimum, ratio(1, 1), ratio(9, 1)).unwrap(),
        ratio(-20, 1),
        ratio(4, 1),
    );
}

#[test]
fn constants_reverse_endpoints_when_negative_and_preserve_zero_images() {
    for (factor, expected) in [(-2, (-6, -2)), (0, (0, 0)), (2, (2, 6))] {
        let card = card(CardForm::Constant(exact(factor)), Some((-10, 10)));
        pair(
            &interval(&card, ratio(1, 1), ratio(3, 1)).unwrap(),
            ratio(expected.0, 1),
            ratio(expected.1, 1),
        );
    }
    let affine = table(&[(0, 5), (20, -35)], None);
    // -2x+5 maps [9,11] to [-17,-13]; its offset does not change width.
    pair(
        &interval(&affine, ratio(9, 1), ratio(11, 1)).unwrap(),
        ratio(-17, 1),
        ratio(-13, 1),
    );
}

#[test]
fn exact_rational_extrema_export_outward_once_with_both_records() {
    let card = table(&[(0, 0), (3, 1)], None);
    let image = interval(&card, ratio(1, 1), ratio(2, 1)).unwrap();
    pair(&image, ratio(1, 3), ratio(2, 3));
    let registry = UnitRegistry::embedded().unwrap();
    let (lo, hi) = policies(2);
    let output = image
        .to_exact(&lo, &hi, &registry, &mut WorkBudget::default())
        .unwrap();
    assert_eq!(output.lower().value(), ExactQty::new(33, 2, U));
    assert_eq!(output.upper().value(), ExactQty::new(67, 2, U));
    assert_eq!(output.unrounded(), &image);
    assert_eq!(output.binding(), image.binding());
    for (record, policy, value, expected) in [
        (&output.rounding()[0], &lo, output.lower(), image.lower()),
        (&output.rounding()[1], &hi, output.upper(), image.upper()),
    ] {
        assert_eq!(record.input, RoundingInput::Fraction(expected.to_bytes()));
        assert_eq!(record.output, value.value());
        assert_eq!(record.rule, policy.rule);
        assert_eq!(record.scale, policy.scale);
        assert_eq!(record.site, policy.site);
    }
    let (lo, hi) = policies(1);
    let coarse = image
        .to_exact(&lo, &hi, &registry, &mut WorkBudget::default())
        .unwrap();
    assert_eq!(coarse.lower().value(), ExactQty::new(3, 1, U));
    assert_eq!(coarse.upper().value(), ExactQty::new(7, 1, U));
    assert_eq!(coarse.unrounded(), &image);
    pair(&image, ratio(1, 3), ratio(2, 3));
}

#[test]
fn negative_fraction_exports_expand_in_the_correct_directions() {
    let card = table(&[(0, 0), (3, -1)], None);
    let image = interval(&card, ratio(1, 1), ratio(2, 1)).unwrap();
    pair(&image, ratio(-2, 3), ratio(-1, 3));
    let (lo, hi) = policies(2);
    let output = image
        .to_exact(
            &lo,
            &hi,
            &UnitRegistry::embedded().unwrap(),
            &mut WorkBudget::default(),
        )
        .unwrap();
    assert_eq!(output.lower().value(), ExactQty::new(-67, 2, U));
    assert_eq!(output.upper().value(), ExactQty::new(-33, 2, U));
}

#[test]
fn exact_selected_knots_still_require_explicit_interval_rounding_records() {
    let registry = UnitRegistry::embedded().unwrap();
    let card = table(&[(0, 10), (5, -20), (10, 10)], None);
    let binding = CardBinding::new(&card, U, U, &registry).unwrap();
    let from_float = |x| {
        MeasuredQty::from_f64(
            x,
            U,
            card.from().clone(),
            &registry,
            &mut WorkBudget::default(),
        )
        .unwrap()
    };
    let image = apply_card_interval(
        &card,
        &from_float(0.0),
        &from_float(10.0),
        &binding,
        &book(&card),
        &registry,
        &mut WorkBudget::default(),
    )
    .unwrap();
    pair(&image, ratio(-20, 1), ratio(10, 1));
    let (lo, hi) = policies(0);
    let output = image
        .to_exact(&lo, &hi, &registry, &mut WorkBudget::default())
        .unwrap();
    assert_eq!(
        output.rounding()[0].input,
        RoundingInput::Fraction(WideFrac::integer(-20).to_bytes())
    );
    assert_eq!(
        output.rounding()[1].input,
        RoundingInput::Fraction(WideFrac::integer(10).to_bytes())
    );
    assert_eq!(output.rounding()[0].output.mantissa, -20);
    assert_eq!(output.rounding()[1].output.mantissa, 10);
}

#[test]
fn export_refuses_inward_rules_or_missing_recording_sites() {
    let image = interval(&table(&[(0, 0), (3, 1)], None), ratio(1, 1), ratio(2, 1)).unwrap();
    let registry = UnitRegistry::embedded().unwrap();
    let (mut lo, mut hi) = policies(2);
    lo.rule = RoundingRule::HalfEven;
    refused(
        image
            .to_exact(&lo, &hi, &registry, &mut WorkBudget::default())
            .unwrap_err(),
        121,
        "interval.rounding.lower",
    );
    lo.rule = RoundingRule::Floor;
    hi.rule = RoundingRule::Floor;
    refused(
        image
            .to_exact(&lo, &hi, &registry, &mut WorkBudget::default())
            .unwrap_err(),
        121,
        "interval.rounding.upper",
    );
    hi.rule = RoundingRule::Ceiling;
    lo.site = RoundingSiteId("".into());
    refused(
        image
            .to_exact(&lo, &hi, &registry, &mut WorkBudget::default())
            .unwrap_err(),
        121,
        "quantity.rounding",
    );
}

#[test]
fn closed_domain_and_knot_span_must_contain_both_endpoints() {
    let narrow = table(&[(0, 0), (10, 20)], Some((2, 8)));
    pair(
        &interval(&narrow, ratio(2, 1), ratio(8, 1)).unwrap(),
        ratio(4, 1),
        ratio(16, 1),
    );
    for (lo, hi) in [(1, 8), (2, 9), (8, 2)] {
        refused(
            interval(&narrow, ratio(lo, 1), ratio(hi, 1)).unwrap_err(),
            210,
            "domain.input",
        );
    }
    let broad = table(&[(0, 0), (10, 20)], Some((-10, 20)));
    for (lo, hi) in [(-1, 5), (5, 11)] {
        refused(
            interval(&broad, ratio(lo, 1), ratio(hi, 1)).unwrap_err(),
            210,
            "domain.input",
        );
    }
    for singleton in [
        table(&[(9, 81)], None),
        card(
            CardForm::Curve {
                knots: vec![(9.0, 81.0)],
            },
            None,
        ),
    ] {
        pair(
            &interval(&singleton, ratio(9, 1), ratio(9, 1)).unwrap(),
            ratio(81, 1),
            ratio(81, 1),
        );
        refused(
            interval(&singleton, ratio(9, 1), ratio(10, 1)).unwrap_err(),
            210,
            "domain.input",
        );
    }
}

#[test]
fn registration_and_both_endpoint_identities_are_checked() {
    let registry = UnitRegistry::embedded().unwrap();
    let card = table(&[(0, 0), (10, 20)], None);
    let binding = CardBinding::new(&card, U, U, &registry).unwrap();
    let lo = quantity(&card, ratio(1, 1), &registry);
    let hi = quantity(&card, ratio(9, 1), &registry);
    refused(
        apply_card_interval(
            &card,
            &lo,
            &hi,
            &binding,
            &BTreeMap::new(),
            &registry,
            &mut WorkBudget::default(),
        )
        .unwrap_err(),
        109,
        "card.registration",
    );
    let changed = table(&[(0, 0), (10, 21)], None);
    refused(
        apply_card_interval(
            &card,
            &lo,
            &hi,
            &binding,
            &book(&changed),
            &registry,
            &mut WorkBudget::default(),
        )
        .unwrap_err(),
        109,
        "card.registration",
    );
    for (unit, identity, code, locator) in [
        (
            U,
            measure("another-method"),
            106,
            "quantity.measurand.method",
        ),
        (
            U,
            MeasurandId::new(
                QuantityKind::Dimensionless,
                card.from().method.clone(),
                [BasisTag::Green].into(),
            )
            .unwrap(),
            105,
            "quantity.measurand.bases",
        ),
        (
            MeasUnit(5),
            MeasurandId::new(
                QuantityKind::Length,
                card.from().method.clone(),
                BasisSet::new(),
            )
            .unwrap(),
            109,
            "quantity.measurand.kind",
        ),
    ] {
        let wrong = MeasuredQty::from_ratio(ratio(9, 1), unit, identity, &registry).unwrap();
        refused(
            apply_card_interval(
                &card,
                &lo,
                &wrong,
                &binding,
                &book(&card),
                &registry,
                &mut WorkBudget::default(),
            )
            .unwrap_err(),
            code,
            locator,
        );
    }
}

fn alternative_registry() -> UnitRegistry {
    UnitRegistry::parse(
        br#"version = 1
[[unit]]
id = 21
dimension = "Dimensionless"
si = "1/100"
bases = []
"#,
    )
    .unwrap()
}

#[test]
fn interior_knot_admission_cannot_use_a_different_registry_definition() {
    let registry = UnitRegistry::embedded().unwrap();
    let foreign = alternative_registry();
    let card = table(&[(0, 0), (5, 30), (10, 20)], None);
    let binding = CardBinding::new(&card, U, U, &registry).unwrap();
    let lo = quantity(&card, ratio(1, 1), &registry);
    let hi = quantity(&card, ratio(9, 1), &registry);
    refused(
        apply_card_interval(
            &card,
            &lo,
            &hi,
            &binding,
            &book(&card),
            &foreign,
            &mut WorkBudget::default(),
        )
        .unwrap_err(),
        109,
        "card.binding",
    );
    let foreign_endpoint = quantity(&card, ratio(9, 1), &foreign);
    refused(
        apply_card_interval(
            &card,
            &lo,
            &foreign_endpoint,
            &binding,
            &book(&card),
            &registry,
            &mut WorkBudget::default(),
        )
        .unwrap_err(),
        109,
        "quantity.unit.definition",
    );
    let image = apply_card_interval(
        &card,
        &lo,
        &hi,
        &binding,
        &book(&card),
        &registry,
        &mut WorkBudget::default(),
    )
    .unwrap();
    let (lo, hi) = policies(0);
    refused(
        image
            .to_exact(&lo, &hi, &foreign, &mut WorkBudget::default())
            .unwrap_err(),
        109,
        "quantity.unit.definition",
    );
}

#[test]
fn curve_extrema_preserve_exact_ieee_values_including_subnormals() {
    let card = card(
        CardForm::Curve {
            knots: vec![(0.0, 0.1), (0.5, -f64::from_bits(1)), (1.0, 0.0)],
        },
        None,
    );
    let image = interval(&card, Ratio::ZERO, Ratio::ONE).unwrap();
    let registry = UnitRegistry::embedded().unwrap();
    let min = MeasuredQty::from_f64(
        -f64::from_bits(1),
        U,
        card.to().clone(),
        &registry,
        &mut WorkBudget::default(),
    )
    .unwrap();
    let max = MeasuredQty::from_f64(
        0.1,
        U,
        card.to().clone(),
        &registry,
        &mut WorkBudget::default(),
    )
    .unwrap();
    assert_eq!(image.lower(), min.fraction());
    assert_eq!(image.upper(), max.fraction());
    let (lo, hi) = policies(1);
    let output = image
        .to_exact(&lo, &hi, &registry, &mut WorkBudget::default())
        .unwrap();
    // The smallest negative subnormal must round down to -0.1. The exact
    // binary64 0.1 exceeds decimal 0.1, so its outward ceiling is decimal 0.2.
    assert_eq!(output.lower().value(), ExactQty::new(-1, 1, U));
    assert_eq!(output.upper().value(), ExactQty::new(2, 1, U));
    assert_eq!(
        output.rounding()[0].input,
        RoundingInput::Fraction(image.lower().to_bytes())
    );
    assert_eq!(
        output.rounding()[1].input,
        RoundingInput::Fraction(image.upper().to_bytes())
    );
}

#[test]
fn exhausted_work_budget_returns_no_partial_image_or_approximation() {
    let registry = UnitRegistry::embedded().unwrap();
    let card = table(&[(0, 0), (10, 20)], None);
    let binding = CardBinding::new(&card, U, U, &registry).unwrap();
    let error = apply_card_interval(
        &card,
        &quantity(&card, ratio(1, 1), &registry),
        &quantity(&card, ratio(9, 1), &registry),
        &binding,
        &book(&card),
        &registry,
        &mut WorkBudget::new(0).unwrap(),
    )
    .unwrap_err();
    assert!(matches!(
        error,
        CardApplyError::Arithmetic(WideError::WorkLimit { .. })
    ));
    assert!(error.refusal().is_none());
    let image = interval(&card, ratio(1, 1), ratio(9, 1)).unwrap();
    let (lo, hi) = policies(2);
    assert!(matches!(
        image.to_exact(&lo, &hi, &registry, &mut WorkBudget::new(0).unwrap()),
        Err(CardApplyError::Arithmetic(WideError::WorkLimit { .. }))
    ));
}

#[test]
fn random_piecewise_images_enclose_all_segment_samples_and_interior_knots() {
    let registry = UnitRegistry::embedded().unwrap();
    let mut state = 0x5eed_0049_0050_u64;
    let mut next = || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state
    };
    for _ in 0..32 {
        let mut x = 0_i128;
        let mut points = Vec::new();
        for _ in 0..8 {
            x += i128::from(next() % 10 + 1);
            points.push((x, i128::from(next() % 1001) - 500));
        }
        let card = table(&points, None);
        let binding = CardBinding::new(&card, U, U, &registry).unwrap();
        let registered = book(&card);
        let lo = ratio((points[0].0 + points[1].0) as i64, 2);
        let hi = ratio((points[6].0 + points[7].0) as i64, 2);
        let image = interval(&card, lo, hi).unwrap();
        let mut observed_lower = None;
        let mut observed_upper = None;
        for segment in points.windows(2) {
            for k in 0..=4 {
                let input = ratio(
                    (4 * segment[0].0 + k * (segment[1].0 - segment[0].0)) as i64,
                    4,
                );
                if input < lo || input > hi {
                    continue;
                }
                let expected = ratio(
                    (4 * segment[0].1 + k * (segment[1].1 - segment[0].1)) as i64,
                    4,
                );
                let value = apply_card(
                    &card,
                    &quantity(&card, input, &registry),
                    &binding,
                    &registered,
                    &mut WorkBudget::default(),
                )
                .unwrap()
                .into_quantity();
                assert_eq!(value.fraction(), &WideFrac::from_ratio(expected));
                let mut work = WorkBudget::default();
                assert_ne!(
                    image.lower().cmp(value.fraction(), &mut work).unwrap(),
                    Ordering::Greater
                );
                assert_ne!(
                    image.upper().cmp(value.fraction(), &mut work).unwrap(),
                    Ordering::Less
                );
                observed_lower =
                    Some(observed_lower.map_or(expected, |old: Ratio| old.min(expected)));
                observed_upper =
                    Some(observed_upper.map_or(expected, |old: Ratio| old.max(expected)));
            }
        }
        // The sample grid contains both chosen midpoint endpoints and every
        // interior knot, so its extrema must equal the exact interval image.
        pair(&image, observed_lower.unwrap(), observed_upper.unwrap());
    }
}
