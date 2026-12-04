use super::*;
use crate::data_contract::LicenceTier;
use crate::ids::{
    CodeClassId, CodeId, DocRef, MethodEditionId, RegionId, RoundingSiteId, Sha256, Url,
};
use crate::money::RoundingRule;
use crate::time::SeasonMask;
use crate::units::{CardSupport, EvidenceClass, MerchSpecId, RuleEditionId, ValidityBox};

const U: MeasUnit = MeasUnit(21);

fn exact(n: i128) -> ExactQty {
    ExactQty::new(n, 0, U)
}

fn measure(kind: QuantityKind, method: &str, bases: &[BasisTag]) -> MeasurandId {
    MeasurandId::new(
        kind,
        MethodEditionId(method.into()),
        bases.iter().cloned().collect(),
    )
    .unwrap()
}

fn dimensionless(method: &str) -> MeasurandId {
    measure(QuantityKind::Dimensionless, method, &[])
}

fn other_axis() -> ValidityBox {
    ValidityBox::new(vec![(
        AxisKey::Code(CodeClassId("fixture-species".into())),
        AxisBound::Codes([CodeId("fixture-pine".into())].into_iter().collect()),
    )])
    .unwrap()
}

fn fixture(
    from: MeasurandId,
    to: MeasurandId,
    form: CardForm,
    validity: ValidityBox,
) -> ConversionCard {
    // These are synthetic arithmetic fixtures, never admitted forestry factors.
    ConversionCard::new(
        CardId("fixture-conversion".into()),
        from,
        to,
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
        validity,
        DocRef::ReferenceOnly {
            sha256: Sha256([0x5a; 32]),
            locator: Url::parse("urn:fixture:conversion-application").unwrap(),
            licence: LicenceTier::T1PublicDomain,
        },
    )
    .unwrap()
}

fn card(form: CardForm) -> ConversionCard {
    fixture(
        dimensionless("input-v1"),
        dimensionless("output-v1"),
        form,
        other_axis(),
    )
}

fn table(points: &[(i128, i128)]) -> ConversionCard {
    card(CardForm::Table(
        points.iter().map(|&(x, y)| (exact(x), exact(y))).collect(),
    ))
}

fn book(card: &ConversionCard) -> BTreeMap<CardId, ConversionCard> {
    [(card.id().clone(), card.clone())].into_iter().collect()
}

fn ratio(n: i64, d: u64) -> Ratio {
    Ratio::from_parts(n, d).unwrap()
}

fn point(card: &ConversionCard, n: i64, d: u64, registry: &UnitRegistry) -> MeasuredQty {
    MeasuredQty::from_ratio(ratio(n, d), U, card.from().clone(), registry).unwrap()
}

fn evaluate(card: &ConversionCard, n: i64, d: u64) -> Result<CardEvaluation, CardApplyError> {
    let registry = UnitRegistry::embedded().unwrap();
    let binding = CardBinding::new(card, U, U, &registry)?;
    apply_card(
        card,
        &point(card, n, d, &registry),
        &binding,
        &book(card),
        &mut WorkBudget::default(),
    )
}

fn refused(error: CardApplyError, code: u16, locator: &str) {
    let refusal = error.refusal().expect("expected a catalogue refusal");
    assert_eq!(refusal.code().0, code);
    assert_eq!(refusal.where_().as_str(), locator);
}

#[test]
fn registration_requires_the_requested_key_and_identical_card_content() {
    let original = table(&[(0, 0), (10, 20)]);
    let changed = table(&[(0, 0), (10, 21)]);
    assert_eq!(original.id(), changed.id());
    assert_ne!(original.card_ref(), changed.card_ref());
    assert!(check_registered(&book(&original), original.id(), &original).is_ok());
    for registry in [BTreeMap::new(), book(&changed)] {
        let error = check_registered(&registry, original.id(), &original).unwrap_err();
        assert_eq!(error.code().0, 109);
        assert_eq!(error.exit().0, 3);
    }
    let wrong_key = CardId("different-key".into());
    let mismatched: BTreeMap<_, _> = [(wrong_key.clone(), original.clone())]
        .into_iter()
        .collect();
    assert_eq!(
        check_registered(&mismatched, &wrong_key, &original)
            .unwrap_err()
            .code()
            .0,
        109
    );

    let binding = CardBinding::new(&original, U, U, &UnitRegistry::embedded().unwrap()).unwrap();
    let input = point(&original, 5, 1, &UnitRegistry::embedded().unwrap());
    refused(
        apply_card(
            &original,
            &input,
            &binding,
            &book(&changed),
            &mut WorkBudget::default(),
        )
        .unwrap_err(),
        109,
        "card.registration",
    );
}

#[test]
fn point_applicability_distinguishes_kind_basis_and_method() {
    let registry = UnitRegistry::embedded().unwrap();
    let from = measure(QuantityKind::Mass, "weigh-v1", &[BasisTag::Green]);
    let to = measure(QuantityKind::Mass, "weigh-v1", &[BasisTag::OvenDry]);
    let card = fixture(
        from,
        to,
        CardForm::Constant(ExactQty::new(5, 1, U)),
        other_axis(),
    );
    let binding = CardBinding::new(&card, MeasUnit(1), MeasUnit(1), &registry).unwrap();
    for (measurand, unit, code, locator) in [
        (
            measure(QuantityKind::Length, "weigh-v1", &[]),
            MeasUnit(5),
            109,
            "quantity.measurand.kind",
        ),
        (
            measure(QuantityKind::Mass, "weigh-v1", &[BasisTag::OvenDry]),
            MeasUnit(1),
            105,
            "quantity.measurand.bases",
        ),
        (
            measure(QuantityKind::Mass, "weigh-v2", &[BasisTag::Green]),
            MeasUnit(1),
            106,
            "quantity.measurand.method",
        ),
    ] {
        let input = MeasuredQty::from_ratio(Ratio::ONE, unit, measurand, &registry).unwrap();
        refused(
            apply_card(
                &card,
                &input,
                &binding,
                &book(&card),
                &mut WorkBudget::default(),
            )
            .unwrap_err(),
            code,
            locator,
        );
    }
    let input =
        MeasuredQty::from_ratio(ratio(12, 1), MeasUnit(1), card.from().clone(), &registry).unwrap();
    let output = apply_card(
        &card,
        &input,
        &binding,
        &book(&card),
        &mut WorkBudget::default(),
    )
    .unwrap();
    assert_eq!(output.quantity().ratio().unwrap(), ratio(6, 1));
    assert_eq!(output.quantity().measurand(), card.to());
    assert_eq!(output.quantity().unit(), MeasUnit(1));
    // Reversing the output is not an admitted inverse mapping.
    refused(
        apply_card(
            &card,
            output.quantity(),
            &binding,
            &book(&card),
            &mut WorkBudget::default(),
        )
        .unwrap_err(),
        105,
        "quantity.measurand.bases",
    );
}

#[test]
fn table_and_curve_interpolate_every_segment_and_exact_knots() {
    for card in [
        table(&[(0, 0), (10, 130), (20, 120)]),
        card(CardForm::Curve {
            knots: vec![(0.0, 0.0), (10.0, 130.0), (20.0, 120.0)],
        }),
    ] {
        for (input, expected) in [(0, 0), (5, 65), (10, 130), (15, 125), (20, 120)] {
            let result = evaluate(&card, input, 1).unwrap();
            assert_eq!(result.quantity().ratio().unwrap(), ratio(expected, 1));
            assert_eq!(result.card_ref(), card.card_ref());
        }
        for (n, d) in [(-1, 10), (201, 10)] {
            refused(evaluate(&card, n, d).unwrap_err(), 210, "domain.input");
        }
    }
    assert_eq!(
        evaluate(&table(&[(0, 5), (20, -35)]), 10, 1)
            .unwrap()
            .quantity()
            .ratio()
            .unwrap(),
        ratio(-15, 1)
    );
    let squared = table(&[(9, 81), (10, 100), (11, 121)]);
    for (x, y) in [(9, 81), (10, 100), (11, 121)] {
        assert_eq!(
            evaluate(&squared, x, 1)
                .unwrap()
                .quantity()
                .ratio()
                .unwrap(),
            ratio(y, 1)
        );
    }
}

#[test]
fn input_axis_is_closed_and_never_authorizes_extrapolation() {
    let from = dimensionless("input-v1");
    let form = CardForm::Table(vec![
        (exact(9), exact(81)),
        (exact(10), exact(100)),
        (exact(11), exact(121)),
    ]);
    let narrow = fixture(
        from.clone(),
        dimensionless("output-v1"),
        form.clone(),
        ValidityBox::new(vec![(
            AxisKey::Measurand(from.clone()),
            AxisBound::Range {
                lo: exact(9),
                hi: exact(10),
            },
        )])
        .unwrap(),
    );
    for x in [9, 10] {
        assert!(evaluate(&narrow, x, 1).is_ok());
    }
    refused(evaluate(&narrow, 21, 2).unwrap_err(), 210, "domain.input");
    let broad = fixture(
        from.clone(),
        dimensionless("output-v1"),
        form,
        ValidityBox::new(vec![(
            AxisKey::Measurand(from),
            AxisBound::Range {
                lo: exact(8),
                hi: exact(12),
            },
        )])
        .unwrap(),
    );
    for (n, d) in [(17, 2), (23, 2)] {
        refused(evaluate(&broad, n, d).unwrap_err(), 210, "domain.input");
    }
}

#[test]
fn singleton_forms_support_exactly_their_one_input() {
    for card in [
        table(&[(9, 81)]),
        card(CardForm::Curve {
            knots: vec![(9.0, 81.0)],
        }),
    ] {
        assert_eq!(
            evaluate(&card, 9, 1).unwrap().quantity().ratio().unwrap(),
            ratio(81, 1)
        );
        for input in [8, 10] {
            refused(evaluate(&card, input, 1).unwrap_err(), 210, "domain.input");
        }
    }
}

#[test]
fn rational_images_do_not_round_until_the_explicit_export_boundary() {
    let result = evaluate(&table(&[(0, 0), (3, 1)]), 1, 1).unwrap();
    let q = result.quantity();
    assert_eq!(q.ratio().unwrap(), ratio(1, 3));
    let registry = UnitRegistry::embedded().unwrap();
    refused(
        q.to_exact(2, None, &registry, &mut WorkBudget::default())
            .unwrap_err(),
        121,
        "quantity.rounding",
    );
    let rounding = Rounding {
        rule: RoundingRule::HalfEven,
        scale: 2,
        site: RoundingSiteId("fixture-output".into()),
    };
    let (value, record) = q
        .to_exact(2, Some(&rounding), &registry, &mut WorkBudget::default())
        .unwrap();
    assert_eq!(value.value(), ExactQty::new(33, 2, U));
    let record = record.unwrap();
    assert_eq!(
        record.input,
        RoundingInput::Fraction(q.fraction().to_bytes())
    );
    assert_eq!(record.output, value.value());
    assert_eq!(record.site, rounding.site);
    refused(
        q.to_exact(3, Some(&rounding), &registry, &mut WorkBudget::default())
            .unwrap_err(),
        121,
        "quantity.rounding.scale",
    );

    let exact = MeasuredQty::from_ratio(ratio(5, 4), U, dimensionless("v1"), &registry).unwrap();
    let (value, record) = exact
        .to_exact(2, None, &registry, &mut WorkBudget::default())
        .unwrap();
    assert_eq!(value.value(), ExactQty::new(125, 2, U));
    assert!(record.is_none());
}

#[test]
fn signed_outward_rounding_uses_the_correct_side_of_zero() {
    let registry = UnitRegistry::embedded().unwrap();
    for (n, rule, expected) in [
        (1, RoundingRule::Floor, 33),
        (1, RoundingRule::Ceiling, 34),
        (-1, RoundingRule::Floor, -34),
        (-1, RoundingRule::Ceiling, -33),
    ] {
        let q = MeasuredQty::from_ratio(ratio(n, 3), U, dimensionless("v1"), &registry).unwrap();
        let rule = Rounding {
            rule,
            scale: 2,
            site: RoundingSiteId("fixture-bound".into()),
        };
        let (value, record) = q
            .to_exact(2, Some(&rule), &registry, &mut WorkBudget::default())
            .unwrap();
        assert_eq!(value.value().mantissa, expected);
        assert!(record.is_some());
    }
}

fn coordinate_registry(scale: &str) -> UnitRegistry {
    let text = format!(
        r#"version = 1
[[unit]]
id = 21
dimension = "Dimensionless"
si = "1/1"
bases = []
[[unit]]
id = 22
dimension = "Dimensionless"
si = "{scale}"
bases = []
"#
    );
    UnitRegistry::parse(text.as_bytes()).unwrap()
}

#[test]
fn binding_identity_captures_explicit_coordinate_units_and_definitions() {
    let card = card(CardForm::Curve {
        knots: vec![(0.0, 0.0), (10.0, 20.0)],
    });
    let registry = coordinate_registry("1/100");
    let binding = CardBinding::new(&card, U, U, &registry).unwrap();
    let percent = CardBinding::new(&card, MeasUnit(22), U, &registry).unwrap();
    let alternate_registry = coordinate_registry("1/10");
    let alternate = CardBinding::new(&card, MeasUnit(22), U, &alternate_registry).unwrap();
    assert_ne!(binding.id(), percent.id());
    assert_ne!(percent.id(), alternate.id());
    assert_eq!(
        canonical::encode(&canonical::decode(&percent.p8_bytes()).unwrap()).unwrap(),
        percent.p8_bytes()
    );
    assert_eq!(percent.card_ref(), card.card_ref());
    let input =
        MeasuredQty::from_ratio(ratio(5, 1), MeasUnit(22), card.from().clone(), &registry).unwrap();
    let result = apply_card(
        &card,
        &input,
        &percent,
        &book(&card),
        &mut WorkBudget::default(),
    )
    .unwrap();
    assert_eq!(result.quantity().ratio().unwrap(), ratio(10, 1));
    assert_eq!(result.binding_id(), percent.id());
    refused(
        apply_card(
            &card,
            &input,
            &binding,
            &book(&card),
            &mut WorkBudget::default(),
        )
        .unwrap_err(),
        109,
        "quantity.unit.definition",
    );
    refused(
        apply_card(
            &card,
            &input,
            &alternate,
            &book(&card),
            &mut WorkBudget::default(),
        )
        .unwrap_err(),
        109,
        "quantity.unit.definition",
    );
    refused(
        input
            .to_exact(0, None, &alternate_registry, &mut WorkBudget::default())
            .unwrap_err(),
        109,
        "quantity.unit.definition",
    );
}

#[test]
fn tables_and_declared_input_ranges_cannot_be_rebound_to_other_units() {
    let registry = coordinate_registry("1/100");
    let card = table(&[(0, 0), (10, 20)]);
    for (input, output) in [(MeasUnit(22), U), (U, MeasUnit(22))] {
        refused(
            CardBinding::new(&card, input, output, &registry).unwrap_err(),
            109,
            "card.coordinates",
        );
    }
    let from = dimensionless("input-v1");
    let card = fixture(
        from.clone(),
        dimensionless("output-v1"),
        CardForm::Constant(exact(1)),
        ValidityBox::new(vec![(
            AxisKey::Measurand(from),
            AxisBound::Range {
                lo: exact(0),
                hi: exact(10),
            },
        )])
        .unwrap(),
    );
    refused(
        CardBinding::new(&card, MeasUnit(22), U, &registry).unwrap_err(),
        109,
        "card.input.unit",
    );
}

#[test]
fn coefficients_are_registered_dimensionless_values_in_bound_coordinates() {
    let registry = coordinate_registry("1/100");
    let card = card(CardForm::Constant(ExactQty::new(50, 0, MeasUnit(22))));
    let binding = CardBinding::new(&card, U, U, &registry).unwrap();
    let result = apply_card(
        &card,
        &point(&card, 12, 1, &registry),
        &binding,
        &book(&card),
        &mut WorkBudget::default(),
    )
    .unwrap();
    assert_eq!(result.quantity().ratio().unwrap(), ratio(6, 1));
    let physical = fixture(
        card.from().clone(),
        card.to().clone(),
        CardForm::Constant(ExactQty::new(1, 0, MeasUnit(5))),
        other_axis(),
    );
    refused(
        CardBinding::new(&physical, U, U, &UnitRegistry::embedded().unwrap()).unwrap_err(),
        109,
        "card.coefficient.unit",
    );
    let unknown = fixture(
        card.from().clone(),
        card.to().clone(),
        CardForm::Constant(ExactQty::new(1, 0, MeasUnit(999))),
        other_axis(),
    );
    refused(
        CardBinding::new(&unknown, U, U, &registry).unwrap_err(),
        107,
        "card.coefficient.unit",
    );
}

#[test]
fn foreign_or_changed_card_bindings_refuse_even_when_the_input_matches() {
    let registry = UnitRegistry::embedded().unwrap();
    let original = table(&[(0, 0), (10, 20)]);
    let changed = table(&[(0, 0), (10, 21)]);
    let binding = CardBinding::new(&original, U, U, &registry).unwrap();
    refused(
        apply_card(
            &changed,
            &point(&changed, 5, 1, &registry),
            &binding,
            &book(&changed),
            &mut WorkBudget::default(),
        )
        .unwrap_err(),
        109,
        "card.binding",
    );
}

#[test]
fn finite_binary64_inputs_preserve_their_exact_bits_and_require_logged_export() {
    let registry = UnitRegistry::embedded().unwrap();
    let from = dimensionless("v1");
    let q =
        MeasuredQty::from_f64(0.1, U, from.clone(), &registry, &mut WorkBudget::default()).unwrap();
    assert_eq!(
        q.ratio().unwrap(),
        ratio(3_602_879_701_896_397, 36_028_797_018_963_968)
    );
    let policy = Rounding {
        rule: RoundingRule::HalfEven,
        scale: 1,
        site: RoundingSiteId("fixture-float-export".into()),
    };
    for value in [0.0, -0.0, 1.5] {
        let q = MeasuredQty::from_f64(
            value,
            U,
            from.clone(),
            &registry,
            &mut WorkBudget::default(),
        )
        .unwrap();
        refused(
            q.to_exact(1, None, &registry, &mut WorkBudget::default())
                .unwrap_err(),
            121,
            "quantity.rounding",
        );
        let (_, record) = q
            .to_exact(1, Some(&policy), &registry, &mut WorkBudget::default())
            .unwrap();
        assert_eq!(
            record.unwrap().input,
            RoundingInput::F64Bits(value.to_bits())
        );
    }
    let tiny = MeasuredQty::from_f64(
        f64::from_bits(1),
        U,
        from.clone(),
        &registry,
        &mut WorkBudget::default(),
    )
    .unwrap();
    assert_eq!(tiny.fraction().numerator(), &WideInt::from_u128(1));
    assert_eq!(tiny.fraction().denominator().bit_len(), 1075);
    assert!(tiny.ratio().is_err());
    let largest = MeasuredQty::from_f64(
        f64::MAX,
        U,
        from.clone(),
        &registry,
        &mut WorkBudget::default(),
    )
    .unwrap();
    assert_eq!(largest.fraction().denominator(), &WideInt::from_u128(1));
    assert_eq!(largest.fraction().numerator().bit_len(), 1024);
    for value in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        refused(
            MeasuredQty::from_f64(
                value,
                U,
                from.clone(),
                &registry,
                &mut WorkBudget::default(),
            )
            .unwrap_err(),
            218,
            "quantity.value",
        );
    }
}

#[test]
fn curve_and_float_derived_images_keep_the_logged_rounding_requirement() {
    let registry = UnitRegistry::embedded().unwrap();
    let curve = card(CardForm::Curve {
        knots: vec![(0.0, 0.0), (10.0, 20.0)],
    });
    let table = table(&[(0, 0), (10, 20)]);
    let binding = CardBinding::new(&table, U, U, &registry).unwrap();
    let input = MeasuredQty::from_f64(
        5.0,
        U,
        table.from().clone(),
        &registry,
        &mut WorkBudget::default(),
    )
    .unwrap();
    let float_table = apply_card(
        &table,
        &input,
        &binding,
        &book(&table),
        &mut WorkBudget::default(),
    )
    .unwrap();
    let curve_output = evaluate(&curve, 5, 1).unwrap();
    let policy = Rounding {
        rule: RoundingRule::HalfEven,
        scale: 0,
        site: RoundingSiteId("fixture-derived-export".into()),
    };
    for evaluation in [float_table, curve_output] {
        let q = evaluation.quantity();
        assert_eq!(q.ratio().unwrap(), ratio(10, 1));
        refused(
            q.to_exact(0, None, &registry, &mut WorkBudget::default())
                .unwrap_err(),
            121,
            "quantity.rounding",
        );
        let (_, record) = q
            .to_exact(0, Some(&policy), &registry, &mut WorkBudget::default())
            .unwrap();
        assert_eq!(
            record.unwrap().input,
            RoundingInput::Fraction(q.fraction().to_bytes())
        );
    }
}

#[test]
fn arithmetic_limits_are_typed_failures_without_money_specific_refusals() {
    let registry = UnitRegistry::embedded().unwrap();
    let card = table(&[(0, 0), (10, 20)]);
    let binding = CardBinding::new(&card, U, U, &registry).unwrap();
    let error = apply_card(
        &card,
        &point(&card, 5, 1, &registry),
        &binding,
        &book(&card),
        &mut WorkBudget::new(0).unwrap(),
    )
    .unwrap_err();
    assert!(matches!(
        error,
        CardApplyError::Arithmetic(WideError::WorkLimit { .. })
    ));
    assert!(error.refusal().is_none());
    let error = MeasuredQty::from_exact(
        exact(10),
        card.from().clone(),
        &registry,
        &mut WorkBudget::new(0).unwrap(),
    )
    .unwrap_err();
    assert!(matches!(
        error,
        CardApplyError::Arithmetic(WideError::WorkLimit { .. })
    ));
}

#[test]
fn raw_quantity_admission_rejects_missing_basis_unknown_units_and_wrong_dimension() {
    let registry = UnitRegistry::embedded().unwrap();
    for (unit, measurand, code) in [
        (MeasUnit(999), dimensionless("v1"), 107),
        (MeasUnit(1), measure(QuantityKind::Mass, "v1", &[]), 107),
        (MeasUnit(5), dimensionless("v1"), 105),
        (
            MeasUnit(1),
            measure(
                QuantityKind::Mass,
                "v1",
                &[BasisTag::Green, BasisTag::OvenDry],
            ),
            105,
        ),
    ] {
        refused(
            MeasuredQty::from_ratio(Ratio::ONE, unit, measurand, &registry).unwrap_err(),
            code,
            "quantity.unit",
        );
    }
}

#[test]
fn nominal_lumber_requires_dimension_basis_metadata_that_this_adapter_cannot_supply() {
    let registry = UnitRegistry::embedded().unwrap();
    let from = measure(QuantityKind::LumberBoardFeet, "fixture-tally-v1", &[]);
    refused(
        MeasuredQty::from_ratio(Ratio::ONE, MeasUnit(15), from.clone(), &registry).unwrap_err(),
        107,
        "quantity.unit",
    );
    assert!(MeasuredQty::from_ratio(Ratio::ONE, MeasUnit(14), from.clone(), &registry).is_ok());
    let nominal = fixture(
        from.clone(),
        from,
        CardForm::Constant(exact(1)),
        other_axis(),
    );
    refused(
        CardBinding::new(&nominal, MeasUnit(15), MeasUnit(14), &registry).unwrap_err(),
        107,
        "card.input.unit",
    );
}

fn log_registry(pin: Option<&str>) -> UnitRegistry {
    let pin = pin
        .map(|sha| format!("sha256 = \"{sha}\"\n"))
        .unwrap_or_default();
    let text = format!(
        r#"version = 1
[[unit]]
id = 16
dimension = "LogScaleBoardFeet"
bases = []
[[unit]]
id = 11
dimension = "Volume"
si = "1/1"
bases = []
[[unit]]
id = 21
dimension = "Dimensionless"
si = "1/1"
bases = []
[[rule_edition]]
id = "fixture-doyle-v1"
family = "doyle"
source = "urn:fixture:rule-table"
{pin}
[[merch_spec]]
id = "fixture-sawlog"
rule_edition = "fixture-doyle-v1"
limits = []
deductions = []
"#
    );
    UnitRegistry::parse(text.as_bytes()).unwrap()
}

fn log_measurand() -> MeasurandId {
    measure(
        QuantityKind::LogScaleBoardFeet,
        "fixture-scale-v1",
        &[
            BasisTag::Rule(RuleEditionId("fixture-doyle-v1".into())),
            BasisTag::Merch(MerchSpecId("fixture-sawlog".into())),
        ],
    )
}

#[test]
fn label_only_log_rules_can_be_imported_but_cannot_acquire_physical_recovery() {
    let registry = log_registry(None);
    let from = log_measurand();
    let to = measure(
        QuantityKind::Volume,
        "fixture-volume-v1",
        &[BasisTag::Solid],
    );
    let card = fixture(
        from.clone(),
        to,
        CardForm::Table(vec![
            (
                ExactQty::new(1, 0, MeasUnit(16)),
                ExactQty::new(1, 0, MeasUnit(11)),
            ),
            (
                ExactQty::new(2, 0, MeasUnit(16)),
                ExactQty::new(3, 0, MeasUnit(11)),
            ),
        ]),
        other_axis(),
    );
    assert!(MeasuredQty::from_ratio(Ratio::ONE, MeasUnit(16), from.clone(), &registry).is_ok());
    refused(
        CardBinding::new(&card, MeasUnit(16), MeasUnit(11), &registry).unwrap_err(),
        109,
        "card.rule_edition",
    );
    let missing = UnitRegistry::embedded().unwrap();
    refused(
        MeasuredQty::from_ratio(Ratio::ONE, MeasUnit(16), from, &missing).unwrap_err(),
        107,
        "quantity.unit",
    );
}

#[test]
fn log_rule_pin_and_merch_admission_are_bound_into_quantity_and_card_identity() {
    let first = log_registry(Some(&"1a".repeat(32)));
    let second = log_registry(Some(&"2b".repeat(32)));
    let from = log_measurand();
    let to = measure(
        QuantityKind::Volume,
        "fixture-volume-v1",
        &[BasisTag::Solid],
    );
    let card = fixture(
        from.clone(),
        to,
        CardForm::Table(vec![
            (
                ExactQty::new(1, 0, MeasUnit(16)),
                ExactQty::new(1, 0, MeasUnit(11)),
            ),
            (
                ExactQty::new(2, 0, MeasUnit(16)),
                ExactQty::new(3, 0, MeasUnit(11)),
            ),
        ]),
        other_axis(),
    );
    let original = CardBinding::new(&card, MeasUnit(16), MeasUnit(11), &first).unwrap();
    let changed = CardBinding::new(&card, MeasUnit(16), MeasUnit(11), &second).unwrap();
    assert_ne!(original.id(), changed.id());
    let input = MeasuredQty::from_ratio(ratio(3, 2), MeasUnit(16), from, &first).unwrap();
    assert_eq!(
        apply_card(
            &card,
            &input,
            &original,
            &book(&card),
            &mut WorkBudget::default()
        )
        .unwrap()
        .quantity()
        .ratio()
        .unwrap(),
        ratio(2, 1)
    );
    refused(
        apply_card(
            &card,
            &input,
            &changed,
            &book(&card),
            &mut WorkBudget::default(),
        )
        .unwrap_err(),
        109,
        "quantity.unit.definition",
    );
    refused(
        input
            .to_exact(1, None, &second, &mut WorkBudget::default())
            .unwrap_err(),
        109,
        "quantity.unit.definition",
    );
}

#[test]
fn random_strictly_ascending_tables_have_exact_knots_and_segmentwise_monotone_images() {
    let registry = UnitRegistry::embedded().unwrap();
    let mut state = 0x4d59_5df4_d0f3_3173_u64;
    let mut next = || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state
    };
    for _ in 0..64 {
        let mut x = -100_i128;
        let mut rows = Vec::new();
        for _ in 0..8 {
            x += i128::from(next() % 20 + 1);
            let y = i128::from(next() % 2001) - 1000;
            rows.push((x, y));
        }
        let card = table(&rows);
        let binding = CardBinding::new(&card, U, U, &registry).unwrap();
        let registered = book(&card);
        let eval = |n, d| {
            apply_card(
                &card,
                &point(&card, n, d, &registry),
                &binding,
                &registered,
                &mut WorkBudget::default(),
            )
            .unwrap()
            .quantity()
            .ratio()
            .unwrap()
        };
        for &(x, y) in &rows {
            assert_eq!(eval(x as i64, 1), ratio(y as i64, 1));
        }
        for pair in rows.windows(2) {
            let (x0, y0) = pair[0];
            let (x1, y1) = pair[1];
            let mut previous = ratio(y0 as i64, 1);
            for k in 1..=4 {
                let image = eval((4 * x0 + k * (x1 - x0)) as i64, 4);
                assert_eq!(image, ratio((4 * y0 + k * (y1 - y0)) as i64, 4));
                assert!(if y1 >= y0 {
                    image >= previous
                } else {
                    image <= previous
                });
                previous = image;
            }
        }
    }
}

// ---------- BD-049 Named Specification Tests ----------

#[test]
fn typed_in_factor_109() {
    let c = table(&[(0, 0), (10, 20)]);
    let empty = MemCardBook::new();
    let err = check_registered(&empty, c.id(), &c).unwrap_err();
    assert_eq!(err.code().0, 109);
    assert_eq!(err.exit().0, 3);
    assert!(
        err.fix_cmd().is_none() || err.fix_cmd().unwrap().verb.as_str() == "units cards",
        "unexpected fix_cmd: {:?}",
        err.fix_cmd()
    );
}

#[test]
fn rule1_basis_mismatch_105() {
    let registry = UnitRegistry::embedded().unwrap();
    let from = measure(QuantityKind::Mass, "mass.v1", &[BasisTag::Green]);
    let to = measure(QuantityKind::Mass, "mass.v2", &[BasisTag::OvenDry]);
    let c = fixture(from, to, CardForm::Constant(exact(1)), other_axis());
    let binding = CardBinding::new(&c, MeasUnit(1), MeasUnit(2), &registry).unwrap();
    let wrong_m = measure(QuantityKind::Mass, "mass.v1", &[BasisTag::OvenDry]);
    let q = MeasuredQty::from_ratio(ratio(1, 1), MeasUnit(1), wrong_m, &registry).unwrap();
    let registered = book(&c);
    refused(
        apply_card(&c, &q, &binding, &registered, &mut WorkBudget::default()).unwrap_err(),
        105,
        "quantity.measurand.bases",
    );
}

#[test]
fn rule1_log_rule_mismatch_105() {
    let pin = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
    let text = format!(
        r#"version = 1
[[unit]]
id = 16
dimension = "LogScaleBoardFeet"
bases = []
[[unit]]
id = 11
dimension = "Volume"
si = "1/1"
bases = []
[[unit]]
id = 21
dimension = "Dimensionless"
si = "1/1"
bases = []
[[rule_edition]]
id = "fixture-doyle-v1"
family = "doyle"
source = "urn:fixture:doyle"
sha256 = "{pin}"
[[rule_edition]]
id = "fixture-scribner-v1"
family = "scribner-decimal-c"
source = "urn:fixture:scribner"
sha256 = "{pin}"
[[merch_spec]]
id = "fixture-sawlog"
rule_edition = "fixture-doyle-v1"
limits = []
deductions = []
[[merch_spec]]
id = "fixture-scribner-sawlog"
rule_edition = "fixture-scribner-v1"
limits = []
deductions = []
"#
    );
    let registry = UnitRegistry::parse(text.as_bytes()).unwrap();
    let from = log_measurand();
    let to = measure(
        QuantityKind::Volume,
        "vol.v1",
        &[BasisTag::Solid, BasisTag::InsideBark],
    );
    let c = fixture(from, to, CardForm::Constant(exact(1)), other_axis());
    let binding = CardBinding::new(&c, MeasUnit(16), MeasUnit(11), &registry).unwrap();
    let wrong_m = measure(
        QuantityKind::LogScaleBoardFeet,
        "fixture-scale-v1",
        &[
            BasisTag::Rule(RuleEditionId("fixture-scribner-v1".into())),
            BasisTag::Merch(MerchSpecId("fixture-scribner-sawlog".into())),
        ],
    );
    let q = MeasuredQty::from_ratio(ratio(1, 1), MeasUnit(16), wrong_m, &registry).unwrap();
    let registered = book(&c);
    refused(
        apply_card(&c, &q, &binding, &registered, &mut WorkBudget::default()).unwrap_err(),
        105,
        "quantity.measurand.bases",
    );
}

#[test]
fn rule1_method_only_106() {
    let registry = UnitRegistry::embedded().unwrap();
    let c = table(&[(0, 0), (10, 100)]);
    let binding = CardBinding::new(&c, U, U, &registry).unwrap();
    let wrong_m = dimensionless("other-method.v2");
    let q = MeasuredQty::from_ratio(ratio(5, 1), U, wrong_m, &registry).unwrap();
    let registered = book(&c);
    refused(
        apply_card(&c, &q, &binding, &registered, &mut WorkBudget::default()).unwrap_err(),
        106,
        "quantity.measurand.method",
    );
}

#[test]
fn rule1_other_kind_109() {
    let registry = UnitRegistry::embedded().unwrap();
    let c = table(&[(0, 0), (10, 100)]);
    let binding = CardBinding::new(&c, U, U, &registry).unwrap();
    let wrong_m = measure(QuantityKind::Mass, "from", &[BasisTag::Green]);
    let q = MeasuredQty::from_ratio(ratio(5, 1), MeasUnit(1), wrong_m, &registry).unwrap();
    let registered = book(&c);
    refused(
        apply_card(&c, &q, &binding, &registered, &mut WorkBudget::default()).unwrap_err(),
        109,
        "quantity.measurand.kind",
    );
}

#[test]
fn rule5_cardbook_absent_109() {
    let c = table(&[(0, 0), (10, 100)]);
    let empty = MemCardBook::new();
    let err = check_registered(&empty, c.id(), &c).unwrap_err();
    assert_eq!(err.code().0, 109);
    assert_eq!(err.exit().0, 3);
}

#[test]
fn rule5_cardbook_bytes_differ_109() {
    let c1 = table(&[(0, 0), (10, 100)]);
    let c2 = table(&[(0, 0), (10, 101)]);
    assert_eq!(c1.id(), c2.id());
    assert_ne!(c1.card_ref(), c2.card_ref());
    let mut mem = MemCardBook::new();
    mem.insert(c1);
    let err = check_registered(&mem, c2.id(), &c2).unwrap_err();
    assert_eq!(err.code().0, 109);
    assert_eq!(err.exit().0, 3);
}

#[test]
fn rule5_cardbook_registered_ok() {
    let c = table(&[(0, 0), (10, 100)]);
    let mut mem = MemCardBook::new();
    mem.insert(c.clone());
    check_registered(&mem, c.id(), &c).unwrap();
}

#[test]
fn apply_card_moisture_points() {
    // §8.4 exact moisture law (wet-basis [9/20, 11/20] -> dry-basis [9/11, 11/9]).
    assert_eq!(
        crate::units::moisture::dry_from_wet(ratio(9, 20)).unwrap(),
        ratio(9, 11)
    );
    assert_eq!(
        crate::units::moisture::dry_from_wet(ratio(11, 20)).unwrap(),
        ratio(11, 9)
    );
}

#[test]
fn apply_card_affine_point() {
    // aq + b with a = -2, b = 5: at 0 -> 5, at 10 -> -15, at 5 -> -5.
    let c = table(&[(0, 5), (10, -15)]);
    assert_eq!(
        evaluate(&c, 10, 1).unwrap().quantity().ratio().unwrap(),
        ratio(-15, 1)
    );
    assert_eq!(
        evaluate(&c, 5, 1).unwrap().quantity().ratio().unwrap(),
        ratio(-5, 1)
    );
}

#[test]
fn apply_card_table_points() {
    let c = table(&[(9, 81), (10, 100), (11, 121)]);
    assert_eq!(
        evaluate(&c, 9, 1).unwrap().quantity().ratio().unwrap(),
        ratio(81, 1)
    );
    assert_eq!(
        evaluate(&c, 10, 1).unwrap().quantity().ratio().unwrap(),
        ratio(100, 1)
    );
    assert_eq!(
        evaluate(&c, 11, 1).unwrap().quantity().ratio().unwrap(),
        ratio(121, 1)
    );
}

#[test]
fn apply_card_piecewise_linear() {
    let c = table(&[(0, 0), (10, 130), (20, 120)]);
    assert_eq!(
        evaluate(&c, 5, 1).unwrap().quantity().ratio().unwrap(),
        ratio(65, 1)
    );
    assert_eq!(
        evaluate(&c, 10, 1).unwrap().quantity().ratio().unwrap(),
        ratio(130, 1)
    );
    assert_eq!(
        evaluate(&c, 15, 1).unwrap().quantity().ratio().unwrap(),
        ratio(125, 1)
    );
}

#[test]
fn apply_card_outside_input_range_210() {
    // 1. Table [(9,81),(10,100),(11,121)] with no declared range: 12 refuses 210 domain.input; 9 and 11 pass.
    let c_unbounded = table(&[(9, 81), (10, 100), (11, 121)]);
    refused(evaluate(&c_unbounded, 12, 1).unwrap_err(), 210, "domain.input");
    refused(evaluate(&c_unbounded, 8, 1).unwrap_err(), 210, "domain.input");
    assert_eq!(
        evaluate(&c_unbounded, 9, 1).unwrap().quantity().ratio().unwrap(),
        ratio(81, 1)
    );
    assert_eq!(
        evaluate(&c_unbounded, 11, 1).unwrap().quantity().ratio().unwrap(),
        ratio(121, 1)
    );

    // 2. Declared range [9, 10] overrides knot span [9, 11]: 21/2 refuses 210 domain.input; 9 and 10 pass.
    let from = dimensionless("from");
    let to = dimensionless("to");
    let v_bounded = ValidityBox::new(vec![(
        AxisKey::Measurand(from.clone()),
        AxisBound::Range {
            lo: exact(9),
            hi: exact(10),
        },
    )])
    .unwrap();
    let c_bounded = fixture(
        from,
        to,
        CardForm::Table(vec![
            (exact(9), exact(81)),
            (exact(10), exact(100)),
            (exact(11), exact(121)),
        ]),
        v_bounded,
    );
    refused(evaluate(&c_bounded, 21, 2).unwrap_err(), 210, "domain.input");
    refused(evaluate(&c_bounded, 17, 2).unwrap_err(), 210, "domain.input");
    assert_eq!(
        evaluate(&c_bounded, 9, 1).unwrap().quantity().ratio().unwrap(),
        ratio(81, 1)
    );
    assert_eq!(
        evaluate(&c_bounded, 10, 1).unwrap().quantity().ratio().unwrap(),
        ratio(100, 1)
    );
}

#[test]
fn apply_card_pure() {
    let c = table(&[(0, 0), (10, 130), (20, 120)]);
    let r1 = evaluate(&c, 5, 1).unwrap();
    let r2 = evaluate(&c, 5, 1).unwrap();
    assert_eq!(r1, r2);
}
