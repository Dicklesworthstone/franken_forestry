use fforest_core::{
    ids::{MethodEditionId, RoundingSiteId},
    money::{
        Rounding, RoundingRule,
        wide::{WideFrac, WorkBudget},
    },
    units::{
        Basis, ExactQty, MassGreen, MeasUnit, MeasurandId, MeasuredQty, QuantityKind, Ratio,
        UnitRegistry,
    },
};

#[test]
fn exact_consumers_can_detect_rounding_obligations_before_rebuilding_values() {
    let registry = UnitRegistry::embedded().unwrap();
    let measurand = MeasurandId::new(
        QuantityKind::Mass,
        MethodEditionId::new("origin-test-v1").unwrap(),
        MassGreen::tags(),
    )
    .unwrap();
    let mut work = WorkBudget::default();
    let decimal = MeasuredQty::from_exact(
        ExactQty::new(15, 1, MeasUnit(1)),
        measurand.clone(),
        &registry,
        &mut work,
    )
    .unwrap();
    let rational = MeasuredQty::from_ratio(
        Ratio::new(3, 2).unwrap(),
        MeasUnit(1),
        measurand.clone(),
        &registry,
    )
    .unwrap();
    let fraction = MeasuredQty::from_fraction(
        WideFrac::integer(1),
        MeasUnit(1),
        measurand.clone(),
        &registry,
    )
    .unwrap();
    assert!(!decimal.has_binary64_origin());
    assert!(!rational.has_binary64_origin());
    assert!(!fraction.has_binary64_origin());
    for value in [0.0, 1.0, 1.5, 0.1] {
        let binary =
            MeasuredQty::from_f64(value, MeasUnit(1), measurand.clone(), &registry, &mut work)
                .unwrap();
        assert!(binary.has_binary64_origin());
        assert!(binary.to_exact(3, None, &registry, &mut work).is_err());
        let rounding = Rounding {
            site: RoundingSiteId::new("origin-test.export").unwrap(),
            rule: RoundingRule::HalfEven,
            scale: 3,
        };
        let (rounded, record) = binary
            .to_exact(3, Some(&rounding), &registry, &mut work)
            .unwrap();
        assert!(record.is_some());
        let admitted_decimal =
            MeasuredQty::from_exact(rounded.value(), measurand.clone(), &registry, &mut work)
                .unwrap();
        assert!(!admitted_decimal.has_binary64_origin());
    }
}
