use super::*;
use fforest_core::canonical::{self, Canonical, Value};
use fforest_core::refusal::{ConservationContext, REF_101, REF_105, REF_130};
use fforest_core::units::{BasisTag, MeasUnit, MerchSpecId, RuleEditionId, UnitRegistry};

fn mass(n: i128, scale: u8) -> ExactValue {
    UnitRegistry::embedded()
        .unwrap()
        .bind_exact(
            ExactQty::new(n, scale, MeasUnit(1)),
            [BasisTag::Green].into(),
        )
        .unwrap()
}
fn balance(
    inputs: &[ExactValue],
    outputs: &[ExactValue],
    tolerance: &ExactValue,
) -> Result<ConservationBalance, ConservationError> {
    check_conservation(
        ConservationKind::Mass,
        inputs,
        outputs,
        tolerance,
        None,
        &mut WorkBudget::default(),
    )
}
fn failed(inputs: &[ExactValue], outputs: &[ExactValue], tolerance: &ExactValue) -> Refusal {
    match balance(inputs, outputs, tolerance).unwrap_err() {
        ConservationError::Refused(value) => value,
        error => panic!("expected a balance refusal: {error}"),
    }
}
fn fraction(n: i128, scale: u8) -> WideFrac {
    let mut work = WorkBudget::default();
    WideFrac::new(
        WideInt::from_i128(n),
        WideInt::from_u128(10)
            .pow(u128::from(scale), &mut work)
            .unwrap(),
        &mut work,
    )
    .unwrap()
}

#[test]
fn signed_residual_and_explicit_tolerance_are_carried_by_101_exit_8() {
    for (input, output, residual) in [(10, 7, 3), (7, 10, -3)] {
        let tolerance = mass(10, 1);
        let refusal = failed(&[mass(input, 0)], &[mass(output, 0)], &tolerance);
        assert_eq!(refusal.code(), REF_101);
        assert_eq!(refusal.exit().0, 8);
        assert!(!refusal.retryable());
        assert!(refusal.fix_cmd().is_none());
        assert!(refusal.what().contains(&format!("residual {residual}")));
        assert!(refusal.what().contains("tolerance 1"));
        assert!(refusal.fix_hint().contains("reconciliation"));
        let context = refusal.conservation_context().unwrap().unwrap();
        assert_eq!(context.kind(), ConservationKind::Mass);
        assert_eq!(context.residual(), &WideFrac::integer(residual));
        assert_eq!(context.tolerance(), tolerance.value());
        assert_eq!(context.unit_definition(), tolerance.unit_definition());
        assert_eq!(context.bases(), tolerance.bases());
        let bytes = canonical::to_bytes(&refusal).unwrap();
        let restored: Refusal = canonical::from_bytes(&bytes).unwrap();
        assert_eq!(restored, refusal);
        assert_eq!(restored.conservation_context().unwrap().unwrap(), context);
    }
}

#[test]
fn tolerance_boundary_is_inclusive_for_both_residual_signs() {
    for residual in [-3, 0, 3] {
        let tolerance = mass(30, 1);
        let result = balance(&[mass(residual, 0)], &[], &tolerance).unwrap();
        assert_eq!(result.residual(), &WideFrac::integer(residual));
        assert_eq!(result.tolerance(), &tolerance);
        assert_eq!(result.bases(), tolerance.bases());
        assert_eq!(result.unit_definition(), tolerance.unit_definition());
        assert_eq!((result.input_count(), result.output_count()), (1, 0));
    }
    let just_above = failed(&[mass(301, 2)], &[], &mass(3, 0));
    assert_eq!(
        just_above
            .conservation_context()
            .unwrap()
            .unwrap()
            .residual(),
        &fraction(301, 2)
    );
}

#[test]
fn empty_and_zero_balances_use_the_explicit_tolerance_context() {
    let result = balance(&[], &[], &mass(0, 0)).unwrap();
    assert_eq!(result.residual(), &WideFrac::integer(0));
    assert_eq!((result.input_count(), result.output_count()), (0, 0));
    assert_eq!(result.unit_definition().id, MeasUnit(1));
    let result = balance(&[mass(0, 255)], &[mass(0, 0)], &mass(0, 19)).unwrap();
    assert_eq!(result.residual(), &WideFrac::integer(0));
}

#[test]
fn totals_beyond_i128_cancel_before_any_narrowing() {
    let inputs = [mass(i128::MAX, 0), mass(i128::MAX, 0), mass(7, 0)];
    let outputs = [mass(i128::MAX, 0), mass(i128::MAX, 0), mass(6, 0)];
    let result = balance(&inputs, &outputs, &mass(1, 0)).unwrap();
    assert_eq!(result.residual(), &WideFrac::integer(1));
    assert_eq!((result.input_count(), result.output_count()), (3, 3));
    let signed = [i128::MAX, i128::MAX, i128::MIN, i128::MIN, 2];
    for rotate in 0..signed.len() {
        let inputs: Vec<_> = signed
            .iter()
            .cycle()
            .skip(rotate)
            .take(signed.len())
            .map(|&n| mass(n, 0))
            .collect();
        let result = check_conservation(
            ConservationKind::RollForward,
            &inputs,
            &[],
            &mass(0, 0),
            None,
            &mut WorkBudget::default(),
        )
        .unwrap();
        assert_eq!(result.residual(), &WideFrac::integer(0));
    }
}

#[test]
fn a_large_failed_residual_is_reported_exactly_instead_of_overflowing() {
    let refusal = failed(&[mass(i128::MAX, 0), mass(i128::MAX, 0)], &[], &mass(0, 0));
    let context = refusal.conservation_context().unwrap().unwrap();
    let mut work = WorkBudget::default();
    let expected = WideFrac::integer(i128::MAX)
        .add(&WideFrac::integer(i128::MAX), &mut work)
        .unwrap();
    assert_eq!(context.residual(), &expected);
    assert!(
        refusal
            .what()
            .contains("340282366920938463463374607431768211454")
    );
    assert!(context.residual().numerator().to_i128().is_err());
    let bytes = canonical::to_bytes(&refusal).unwrap();
    assert_eq!(canonical::from_bytes::<Refusal>(&bytes).unwrap(), refusal);
}

#[test]
fn i128_min_absolute_residual_never_overflows() {
    let refusal = failed(&[mass(i128::MIN, 0)], &[], &mass(i128::MAX, 0));
    let context = refusal.conservation_context().unwrap().unwrap();
    assert_eq!(context.residual(), &WideFrac::integer(i128::MIN));
    assert!(
        refusal
            .what()
            .contains("-170141183460469231731687303715884105728")
    );
    assert_eq!(refusal.exit().0, 8);
}

#[test]
fn mixed_scales_and_tiny_decimal_residuals_remain_exact() {
    let inputs = [mass(i128::MAX, 0), mass(i128::MAX, 0), mass(1, 255)];
    let outputs = [mass(i128::MAX, 0), mass(i128::MAX, 0)];
    let result = balance(&inputs, &outputs, &mass(1, 255)).unwrap();
    assert_eq!(result.residual(), &fraction(1, 255));
    let refusal = failed(&inputs, &outputs, &mass(0, 0));
    assert_eq!(
        refusal.conservation_context().unwrap().unwrap().residual(),
        &fraction(1, 255)
    );
    assert!(refusal.what().contains(&format!("1/1{}", "0".repeat(255))));
    let exact_zero = balance(&[mass(1, 0), mass(25, 2)], &[mass(125, 2)], &mass(0, 0)).unwrap();
    assert_eq!(exact_zero.residual(), &WideFrac::integer(0));
}

#[test]
fn negative_tolerance_is_a_parameter_error_not_conservation_failure() {
    let error = balance(&[mass(0, 0)], &[], &mass(-1, 255)).unwrap_err();
    assert_eq!(error, ConservationError::NegativeTolerance);
    assert!(error.refusal().is_none());
}

#[test]
fn basis_unit_and_definition_mismatches_stay_distinct_from_residuals() {
    let registry = UnitRegistry::embedded().unwrap();
    let dry = registry
        .bind_exact(ExactQty::new(1, 0, MeasUnit(1)), [BasisTag::OvenDry].into())
        .unwrap();
    assert_eq!(
        balance(&[dry], &[], &mass(100, 0)),
        Err(ConservationError::Unit(UnitsError::BasisMismatch))
    );
    let pounds = registry
        .bind_exact(ExactQty::new(1, 0, MeasUnit(2)), [BasisTag::Green].into())
        .unwrap();
    assert_eq!(
        balance(&[pounds], &[], &mass(100, 0)),
        Err(ConservationError::Unit(UnitsError::UnregisteredConversion))
    );
    let alternate = UnitRegistry::parse(
        br#"version = 1
[[unit]]
id = 1
dimension = "Mass"
si = "2/1"
bases = []
"#,
    )
    .unwrap();
    let other = alternate
        .bind_exact(ExactQty::new(1, 0, MeasUnit(1)), [BasisTag::Green].into())
        .unwrap();
    assert_eq!(
        balance(&[], &[other], &mass(100, 0)),
        Err(ConservationError::Unit(UnitsError::UnregisteredConversion))
    );
}

#[test]
fn richer_log_and_nominal_context_cannot_be_bypassed_by_raw_exact_values() {
    let registry = UnitRegistry::embedded().unwrap();
    let log = registry
        .bind_exact(
            ExactQty::new(0, 0, MeasUnit(16)),
            [
                BasisTag::Rule(RuleEditionId("label-only".into())),
                BasisTag::Merch(MerchSpecId("unregistered-merch".into())),
            ]
            .into(),
        )
        .unwrap();
    let nominal = registry
        .bind_exact(ExactQty::new(0, 0, MeasUnit(15)), BasisSet::new())
        .unwrap();
    for (tolerance, kind) in [
        (log, QuantityKind::LogScaleBoardFeet),
        (nominal, QuantityKind::LumberBoardFeet),
    ] {
        assert_eq!(
            balance(&[], &[], &tolerance),
            Err(ConservationError::UnsupportedQuantityContext(kind))
        );
    }
}

#[test]
fn resource_failures_produce_no_residual_refusal_or_money_code() {
    let error = check_conservation(
        ConservationKind::Mass,
        &[mass(1, 0)],
        &[],
        &mass(0, 0),
        None,
        &mut WorkBudget::new(0).unwrap(),
    )
    .unwrap_err();
    assert!(matches!(
        error,
        ConservationError::Arithmetic(WideError::WorkLimit { .. })
    ));
    assert!(error.refusal().is_none());
    assert!(!error.to_string().contains("242"));
    // Metadata preflight retains its own error even with no arithmetic budget.
    let registry = UnitRegistry::embedded().unwrap();
    let dry = registry
        .bind_exact(
            ExactQty::new(1, 255, MeasUnit(1)),
            [BasisTag::OvenDry].into(),
        )
        .unwrap();
    assert_eq!(
        check_conservation(
            ConservationKind::Mass,
            &[dry],
            &[],
            &mass(0, 0),
            None,
            &mut WorkBudget::new(0).unwrap()
        ),
        Err(ConservationError::Unit(UnitsError::BasisMismatch))
    );
}

#[test]
fn owner_codes_never_silently_fall_back_to_generic_101() {
    for code in [173, 105, 999] {
        for value in [0, 3] {
            let error = check_conservation(
                ConservationKind::Mass,
                &[mass(value, 0)],
                &[],
                &mass(1, 0),
                Some(RefusalCode(code)),
                &mut WorkBudget::default(),
            )
            .unwrap_err();
            assert!(
                matches!(error, ConservationError::Configuration(_)),
                "code {code}: {error}"
            );
            assert!(error.refusal().is_none());
        }
    }
    let error = check_conservation_residual(
        ConservationKind::Mass,
        &mass(3, 0),
        &mass(1, 0),
        Some(REF_101),
        &mut WorkBudget::default(),
    )
    .unwrap_err();
    assert_eq!(error.refusal().unwrap().code(), REF_101);
    // Owner admission is independent of the balance kind and of the residual.
    for value in [0, 3] {
        let result = check_conservation(
            ConservationKind::Mass,
            &[mass(value, 0)],
            &[],
            &mass(1, 0),
            Some(REF_130),
            &mut WorkBudget::default(),
        );
        if value == 0 {
            assert!(result.unwrap().residual().is_zero());
        } else {
            assert_eq!(result.unwrap_err().refusal().unwrap().code(), REF_130);
        }
    }
    for code in [
        fforest_core::refusal::REF_165,
        fforest_core::refusal::REF_701,
        fforest_core::refusal::REF_711,
    ] {
        let success = check_conservation(
            ConservationKind::RollForward,
            &[mass(3, 0)],
            &[mass(3, 0)],
            &mass(0, 0),
            Some(code),
            &mut WorkBudget::default(),
        )
        .unwrap();
        assert!(success.residual().is_zero());
        let failure = check_conservation(
            ConservationKind::RollForward,
            &[mass(3, 0)],
            &[mass(2, 0)],
            &mass(0, 0),
            Some(code),
            &mut WorkBudget::default(),
        )
        .unwrap_err();
        assert_eq!(failure.refusal().unwrap().code(), code);
        assert!(
            failure
                .refusal()
                .unwrap()
                .conservation_context()
                .unwrap()
                .is_some()
        );
    }
}

#[test]
fn coverage_owner_preserves_signed_square_centimetres_and_tolerance() {
    let registry = UnitRegistry::embedded().unwrap();
    let area = |cm2| {
        registry
            .bind_exact(ExactQty::new(cm2, 4, MeasUnit(8)), BasisSet::new())
            .unwrap()
    };
    let tolerance = area(1);
    for residual in [-2, -1, 0, 1, 2] {
        let result = check_conservation(
            ConservationKind::Coverage,
            &[area(10 + residual)],
            &[area(10)],
            &tolerance,
            Some(REF_130),
            &mut WorkBudget::default(),
        );
        if residual.abs() <= 1 {
            assert_eq!(result.unwrap().residual(), &fraction(residual, 4));
            continue;
        }
        let error = result.unwrap_err();
        let refusal = error.refusal().unwrap();
        assert_eq!(refusal.code(), REF_130);
        assert_eq!(refusal.exit().0, 8);
        let restored: Refusal =
            canonical::from_bytes(&canonical::to_bytes(refusal).unwrap()).unwrap();
        assert_eq!(&restored, refusal);
        let context = restored.conservation_context().unwrap().unwrap();
        assert_eq!(context.kind(), ConservationKind::Coverage);
        assert_eq!(context.residual(), &fraction(residual, 4));
        assert_eq!(context.tolerance(), tolerance.value());
        assert_eq!(context.unit_definition(), tolerance.unit_definition());
        assert_eq!(context.bases(), tolerance.bases());
    }
}

fn set(value: &mut Value, name: &str, replacement: Value) {
    let Value::Object(fields) = value else {
        panic!("object expected");
    };
    fields.iter_mut().find(|(key, _)| key == name).unwrap().1 = replacement;
}
fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

#[test]
fn refusal_teaching_text_cannot_be_changed_independently_of_exact_context() {
    let refusal = failed(&[mass(3, 0)], &[], &mass(1, 0));
    for field in ["what", "fix_hint"] {
        let mut forged = refusal.to_value();
        set(
            &mut forged,
            field,
            Value::str("forged conservation explanation"),
        );
        assert!(canonical::from_bytes::<Refusal>(&canonical::encode(&forged).unwrap()).is_err());
    }
    assert!(Refusal::at(REF_105, refusal.where_().as_str()).is_err());
    let plain = Refusal::at(REF_101, "balance").unwrap();
    assert_eq!(plain.conservation_context().unwrap(), None);
}

#[test]
fn false_or_malformed_numeric_context_is_rejected_even_when_json_is_canonical() {
    let refusal = failed(&[mass(3, 0)], &[], &mass(1, 0));
    let context = refusal.conservation_context().unwrap().unwrap();
    for (field, replacement) in [
        (
            "residual",
            Value::str(hex(&WideFrac::integer(1).to_bytes())),
        ),
        ("tolerance", ExactQty::new(-1, 0, MeasUnit(1)).to_value()),
        ("tolerance", ExactQty::new(1, 0, MeasUnit(4)).to_value()),
        ("residual", Value::str("ABCDEF")),
        ("residual", Value::str("0")),
        ("residual", Value::str("0001000200000000010002000000")), // unreduced 2/2
    ] {
        let mut forged = context.to_value();
        set(&mut forged, field, replacement);
        assert!(
            canonical::from_bytes::<ConservationContext>(&canonical::encode(&forged).unwrap())
                .is_err()
        );
        let locator = format!(
            "conservation/balance/{}",
            hex(&canonical::encode(&forged).unwrap())
        );
        assert!(Refusal::at(REF_101, locator).is_err());
    }
    assert!(
        Refusal::conservation_residual(
            ConservationKind::Mass,
            &WideFrac::integer(1),
            &mass(1, 0),
            None
        )
        .is_err()
    );
    assert!(
        Refusal::conservation_residual(
            ConservationKind::Mass,
            &WideFrac::integer(0),
            &mass(0, 0),
            None
        )
        .is_err()
    );
}

#[test]
fn context_preserves_valid_escaped_unicode_unit_basis_metadata() {
    let registry = UnitRegistry::parse(
        br#"version = 1
[[unit]]
id = 90
dimension = "Mass"
si = "1/1"
bases = ["Green", "Rule:quoted\"r\u00e9gle\\edition"]
"#,
    )
    .unwrap();
    let row = registry.row(MeasUnit(90)).unwrap();
    let tolerance = registry
        .bind_exact(ExactQty::new(1, 0, MeasUnit(90)), row.bases.clone())
        .unwrap();
    let residual = registry
        .bind_exact(ExactQty::new(3, 0, MeasUnit(90)), row.bases.clone())
        .unwrap();
    let refusal = match check_conservation_residual(
        ConservationKind::Mass,
        &residual,
        &tolerance,
        None,
        &mut WorkBudget::default(),
    )
    .unwrap_err()
    {
        ConservationError::Refused(refusal) => refusal,
        other => panic!("unexpected {other}"),
    };
    let bytes = canonical::to_bytes(&refusal).unwrap();
    assert_eq!(canonical::from_bytes::<Refusal>(&bytes).unwrap(), refusal);
    assert_eq!(
        refusal
            .conservation_context()
            .unwrap()
            .unwrap()
            .unit_definition(),
        row
    );
}

#[test]
fn splitting_and_reordering_flows_preserve_the_exact_balance() {
    let tolerance = mass(1, 2);
    for n in 1..=64_i128 {
        let whole = balance(&[mass(n * 100, 2)], &[mass(n * 100 - 1, 2)], &tolerance).unwrap();
        let split = balance(
            &[mass(n * 30, 2), mass(n * 70, 2)],
            &[mass(n * 100 - 1, 2)],
            &tolerance,
        )
        .unwrap();
        let reverse = balance(
            &[mass(n * 70, 2), mass(n * 30, 2)],
            &[mass(n * 100 - 1, 2)],
            &tolerance,
        )
        .unwrap();
        assert_eq!(whole.residual(), split.residual());
        assert_eq!(whole.residual(), reverse.residual());
        assert_eq!(whole.residual(), &fraction(1, 2));
    }
}
