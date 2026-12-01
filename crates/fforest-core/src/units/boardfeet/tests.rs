use super::*;
use crate::units::{Doyle, InternationalQuarterInch, QtyValue, ScribnerDecimalC};

const BASE: &str = include_str!("../../../../../registries/units.toml");
const LABEL: &str = include_str!("../../../tests/fixtures/boardfeet/label_only.toml");
const OTHERS: &str = r#"
[[rule_edition]]
id = "fixture-doyle-v2"
family = "doyle"
source = "fixture:second-edition"
[[rule_edition]]
id = "fixture-scribner-v1"
family = "scribner-decimal-c"
source = "fixture:scribner"
[[rule_edition]]
id = "fixture-international-v1"
family = "international-quarter-inch"
source = "fixture:international"
[[merch_spec]]
id = "fixture-merch-v1b"
rule_edition = "fixture-doyle-v1"
limits = []
deductions = []
[[merch_spec]]
id = "fixture-merch-v2"
rule_edition = "fixture-doyle-v2"
limits = []
deductions = []
[[merch_spec]]
id = "fixture-merch-scribner"
rule_edition = "fixture-scribner-v1"
limits = []
deductions = []
[[merch_spec]]
id = "fixture-merch-international"
rule_edition = "fixture-international-v1"
limits = []
deductions = []
"#;
fn registry() -> UnitRegistry {
    UnitRegistry::parse(format!("{BASE}\n{LABEL}\n{OTHERS}").as_bytes()).unwrap()
}
fn q(n: i128, unit: u32) -> ExactQty {
    ExactQty::new(n, 0, MeasUnit(unit))
}
fn code<T: fmt::Debug>(r: Result<T, BoardFeetError>, n: u16) {
    assert_eq!(r.unwrap_err().code(), Some(RefusalCode(n)));
}
fn doyle(reg: &UnitRegistry, n: i128, edition: &str, merch: &str) -> LogScaleBoardFeet<Doyle> {
    LogScaleBoardFeet::new(
        q(n, 16),
        RuleEditionId(edition.into()),
        MerchSpecId(merch.into()),
        reg,
    )
    .unwrap()
}

#[test]
fn label_only_and_pinned_registry_rows_are_distinct_without_production_tables() {
    assert_eq!(UnitRegistry::embedded().unwrap().rule_editions().count(), 0);
    let reg = registry();
    let rule = reg
        .rule_edition(&RuleEditionId("fixture-doyle-v1".into()))
        .unwrap();
    assert!(!rule.is_pinned());
    let value = doyle(&reg, 100, "fixture-doyle-v1", "fixture-merch-v1");
    assert!(!value.is_pinned());
    let pin = LABEL.replace(
        "source = \"fixture:boardfeet-label\"",
        &format!(
            "source = \"fixture:boardfeet-label\"\nsha256 = \"{}\"",
            "a".repeat(64)
        ),
    );
    let pinned = UnitRegistry::parse(format!("{BASE}\n{pin}").as_bytes()).unwrap();
    assert!(pinned.rule_edition(&rule.id).unwrap().is_pinned());
    assert!(doyle(&pinned, 100, "fixture-doyle-v1", "fixture-merch-v1").is_pinned());
    code(
        value.checked_add(&doyle(&pinned, 100, "fixture-doyle-v1", "fixture-merch-v1")),
        109,
    );
}

#[test]
fn rule_and_merch_registry_rows_are_strict() {
    let invalid = [
        (
            LABEL.replace("family = \"doyle\"", "family = \"unknown\""),
            "family",
        ),
        (
            LABEL.replace("source = \"fixture:boardfeet-label\"", "source = \"\""),
            "source",
        ),
        (
            LABEL.replace(
                "rule_edition = \"fixture-doyle-v1\"",
                "rule_edition = \"missing\"",
            ),
            "rule_edition",
        ),
        (
            LABEL.replace("limits = []", "limits = [\"d >= 8\"]"),
            "limits",
        ),
        (
            LABEL.replace("deductions = []", "deductions = [\"trim\"]"),
            "deductions",
        ),
        (format!("{LABEL}\n{LABEL}"), "id"),
        (
            format!(
                "{LABEL}\n[[merch_spec]]\nid=\"fixture-merch-v1\"\nrule_edition=\"fixture-doyle-v1\"\nlimits=[]\ndeductions=[]\n"
            ),
            "id",
        ),
        (
            LABEL.replace(
                "source = \"fixture:boardfeet-label\"",
                "source = \"fixture:boardfeet-label\"\ntable = \"invented\"",
            ),
            "table",
        ),
    ];
    for (fixture, field) in invalid {
        let err = UnitRegistry::parse(format!("{BASE}\n{fixture}").as_bytes()).unwrap_err();
        assert_eq!(err.field, field, "{err}");
        assert!(err.row.starts_with("rule_edition[") || err.row.starts_with("merch_spec["));
    }
    for digest in [
        "a".repeat(63),
        "A".repeat(64),
        "g".repeat(64),
        String::new(),
    ] {
        let invalid = LABEL.replace(
            "source = \"fixture:boardfeet-label\"",
            &format!("source = \"fixture:boardfeet-label\"\nsha256 = \"{digest}\""),
        );
        let err = UnitRegistry::parse(format!("{BASE}\n{invalid}").as_bytes()).unwrap_err();
        assert_eq!(err.field, "sha256");
    }
}

#[test]
fn doyle_scribner_estimates_coexist_without_physical_conservation_claims() {
    let reg = registry();
    let a = doyle(&reg, 100, "fixture-doyle-v1", "fixture-merch-v1");
    let b = LogScaleBoardFeet::<ScribnerDecimalC>::new(
        q(130, 16),
        RuleEditionId("fixture-scribner-v1".into()),
        MerchSpecId("fixture-merch-scribner".into()),
        &reg,
    )
    .unwrap();
    assert_ne!(a.value(), b.value());
    let av = QtyValue {
        v: 100.0,
        unit: MeasUnit(16),
        bases: a.bases(),
    };
    let bv = QtyValue {
        v: 130.0,
        unit: MeasUnit(16),
        bases: b.bases(),
    };
    assert_eq!(av.checked_add(&bv, &reg), Err(UnitsError::LogRuleMix));
    code(a.to_physical(&reg), 109);
    code(b.to_physical(&reg), 109);
    assert_eq!(
        InternationalQuarterInch::FAMILY,
        "international-quarter-inch"
    );
}

#[test]
fn same_family_editions_and_merch_specs_must_match() {
    let reg = registry();
    let a = doyle(&reg, 100, "fixture-doyle-v1", "fixture-merch-v1");
    let edition = doyle(&reg, 100, "fixture-doyle-v2", "fixture-merch-v2");
    let merch = doyle(&reg, 100, "fixture-doyle-v1", "fixture-merch-v1b");
    for (b, first, second) in [
        (&edition, "fixture-doyle-v1", "fixture-doyle-v2"),
        (&merch, "fixture-merch-v1", "fixture-merch-v1b"),
    ] {
        let err = a.checked_add(b).unwrap_err();
        assert_eq!(err.code(), Some(REF_106));
        let refusal = err.as_refusal().unwrap();
        assert!(refusal.where_().as_str().contains(first));
        assert!(refusal.where_().as_str().contains(second));
    }
    assert_eq!((a.clone() + a).unwrap().value(), q(200, 16));
}

#[test]
fn constructors_reject_unknown_missing_or_wrong_family_metadata() {
    let reg = registry();
    for (rule, merch, expected) in [
        ("", "fixture-merch-v1", 107),
        ("missing", "fixture-merch-v1", 107),
        ("fixture-doyle-v1", "", 107),
        ("fixture-doyle-v1", "missing", 107),
        ("fixture-scribner-v1", "fixture-merch-scribner", 106),
        ("fixture-doyle-v1", "fixture-merch-v2", 106),
        ("bad\nrule", "fixture-merch-v1", 107),
    ] {
        code(
            LogScaleBoardFeet::<Doyle>::new(
                q(1, 16),
                RuleEditionId(rule.into()),
                MerchSpecId(merch.into()),
                &reg,
            ),
            expected,
        );
    }
    code(
        LogScaleBoardFeet::<Doyle>::new(
            q(1, 14),
            RuleEditionId("fixture-doyle-v1".into()),
            MerchSpecId("fixture-merch-v1".into()),
            &reg,
        ),
        106,
    );
    code(
        LogScaleBoardFeet::<Doyle>::new(
            q(1, 999),
            RuleEditionId("fixture-doyle-v1".into()),
            MerchSpecId("fixture-merch-v1".into()),
            &reg,
        ),
        107,
    );
}

#[test]
fn exact_tagged_values_keep_both_labels_and_explicit_mbf_conversion() {
    let reg = registry();
    let bases: BasisSet = ["Rule:fixture-doyle-v1", "Merch:fixture-merch-v1"]
        .into_iter()
        .map(|s| s.parse().unwrap())
        .collect();
    let a = LogScaleBoardFeet::<Doyle>::from_exact(q(1, 17), &bases, &reg).unwrap();
    assert_eq!(a.bases(), bases);
    let converted = reg
        .convert_exact(a.value(), &bases, "mbf-to-bf", 0, None)
        .unwrap();
    let b =
        LogScaleBoardFeet::<Doyle>::from_exact(converted.value, &converted.bases, &reg).unwrap();
    assert_eq!(b.value(), q(1000, 16));
    code(a.checked_add(&b), 109);
    let missing = [BasisTag::Merch(MerchSpecId("fixture-merch-v1".into()))].into();
    code(
        LogScaleBoardFeet::<Doyle>::from_exact(q(1, 16), &missing, &reg),
        107,
    );
    let unknown = [
        BasisTag::Rule(RuleEditionId("unknown".into())),
        BasisTag::Merch(MerchSpecId("fixture-merch-v1".into())),
    ]
    .into();
    assert_eq!(
        reg.validate_log_scale_basis(&unknown),
        Err(UnitsError::UndeclaredUnitOrBasis)
    );
    let mismatched = [
        BasisTag::Rule(RuleEditionId("fixture-doyle-v2".into())),
        BasisTag::Merch(MerchSpecId("fixture-merch-v1".into())),
    ]
    .into();
    assert_eq!(
        reg.validate_log_scale_basis(&mismatched),
        Err(UnitsError::LogRuleMix)
    );
}

#[test]
fn actual_piece_is_exactly_one_bf_and_exact_cubic_metres() {
    let reg = registry();
    let value = LumberBoardFeet::from_piece_actual(q(1, 7), q(12, 7), q(12, 7), &reg).unwrap();
    assert_eq!(value.value(), q(1, 14));
    assert_eq!(
        value.solid_volume().unwrap().value(),
        ExactQty::new(2_359_737_216, 12, MeasUnit(11))
    );
    assert_eq!(
        LumberBoardFeet::actual_piece_ratio(q(1, 7), q(12, 7), q(12, 7), &reg).unwrap(),
        Ratio::ONE
    );
}

#[test]
fn one_cubic_inch_keeps_its_rational_value_instead_of_rounding() {
    let reg = registry();
    assert_eq!(
        LumberBoardFeet::actual_piece_ratio(q(1, 7), q(1, 7), q(1, 7), &reg).unwrap(),
        Ratio::new(1, 144).unwrap()
    );
    code(
        LumberBoardFeet::from_piece_actual(q(1, 7), q(1, 7), q(1, 7), &reg),
        121,
    );
    code(
        LumberBoardFeet::from_piece_actual(q(1, 6), q(12, 7), q(12, 7), &reg),
        107,
    );
    // i128::MAX is not divisible by 3: its cube divided by 144 still has
    // a factor of 9 in the denominator, so exact decimal admission fails first.
    code(
        LumberBoardFeet::from_piece_actual(q(i128::MAX, 7), q(i128::MAX, 7), q(i128::MAX, 7), &reg),
        121,
    );
    // Cancelling the 144 gives an integer BF count that exceeds i128.
    assert!(matches!(
        LumberBoardFeet::from_piece_actual(q(i128::MAX, 7), q(i128::MAX, 7), q(144, 7), &reg),
        Err(BoardFeetError::Numeric(UnitsError::Overflow))
    ));
    let tiny = LumberBoardFeet::from_piece_actual(
        ExactQty::new(1, 255, MeasUnit(7)),
        q(144, 7),
        q(1, 7),
        &reg,
    )
    .unwrap();
    assert_eq!(tiny.value(), ExactQty::new(1, 255, MeasUnit(14)));
    code(tiny.solid_volume(), 121);
}

#[test]
fn nominal_two_by_four_retains_stated_dimensions_and_refuses_physical_guess() {
    let reg = registry();
    let value = LumberBoardFeet::nominal(
        q(8, 15),
        q(2, 7),
        q(4, 7),
        RuleEditionId("fixture-doyle-v1".into()),
        &reg,
    )
    .unwrap();
    assert_eq!(
        value.basis(),
        &DimensionBasis::Nominal {
            thickness: q(2, 7),
            width: q(4, 7),
            sale_rule: RuleEditionId("fixture-doyle-v1".into())
        }
    );
    code(value.solid_volume(), 106);
    code(LumberBoardFeet::actual(q(8, 15), &reg), 106);
    code(
        LumberBoardFeet::nominal(
            q(8, 14),
            q(2, 7),
            q(4, 7),
            RuleEditionId("fixture-doyle-v1".into()),
            &reg,
        ),
        106,
    );
    code(
        LumberBoardFeet::nominal(
            q(8, 15),
            q(2, 7),
            q(4, 7),
            RuleEditionId("unknown".into()),
            &reg,
        ),
        107,
    );
    let actual = LumberBoardFeet::from_piece_actual(
        ExactQty::new(15, 1, MeasUnit(7)),
        ExactQty::new(35, 1, MeasUnit(7)),
        q(144, 7),
        &reg,
    )
    .unwrap();
    assert_eq!(actual.value(), ExactQty::new(525, 2, MeasUnit(14)));
}

#[test]
fn physical_definition_admission_is_not_an_unchecked_numeric_unit_id() {
    let base = BASE.replace(
        "id = 11\ndimension = \"Volume\"\nsi = \"1/1\"",
        "id = 11\ndimension = \"Volume\"\nsi = \"2/1\"",
    );
    let reg = UnitRegistry::parse(base.as_bytes()).unwrap();
    code(LumberBoardFeet::actual(q(1, 14), &reg), 109);
    let base = BASE.replace(
        "id = 14\ndimension = \"LumberBoardFeet\"\nsi = \"18435447/7812500000\"",
        "id = 14\ndimension = \"LumberBoardFeet\"\nsi = \"1/1\"",
    );
    let reg = UnitRegistry::parse(base.as_bytes()).unwrap();
    code(
        LumberBoardFeet::from_piece_actual(q(1, 7), q(12, 7), q(12, 7), &reg),
        109,
    );
    code(LumberBoardFeet::actual(q(1, 14), &reg), 109);
}

#[test]
fn canonical_wire_goldens_require_complete_declared_bases() {
    let reg = registry();
    let log = include_bytes!("../../../tests/golden/units/boardfeet_log_doyle.json");
    let actual = include_bytes!("../../../tests/golden/units/boardfeet_actual.json");
    let nominal = include_bytes!("../../../tests/golden/units/boardfeet_nominal.json");
    assert_eq!(
        doyle(&reg, 100, "fixture-doyle-v1", "fixture-merch-v1").p8_bytes(),
        log
    );
    assert_eq!(
        LogScaleBoardFeet::<Doyle>::from_p8(log, &reg)
            .unwrap()
            .p8_bytes(),
        log
    );
    code(
        LogScaleBoardFeet::<ScribnerDecimalC>::from_p8(log, &reg),
        106,
    );
    for bytes in [actual.as_slice(), nominal.as_slice()] {
        assert_eq!(
            LumberBoardFeet::from_p8(bytes, &reg).unwrap().p8_bytes(),
            bytes
        );
    }
    assert_eq!(
        LumberBoardFeet::actual(q(1, 14), &reg).unwrap().p8_bytes(),
        actual
    );
    for bytes in [
        br#"1"#.as_slice(),
        br#"{"merch":"fixture-merch-v1","v":{"mantissa":"1","scale":0,"unit":16}}"#.as_slice(),
        br#"{"rule":"fixture-doyle-v1","v":{"mantissa":"1","scale":0,"unit":16}}"#.as_slice(),
    ] {
        code(LogScaleBoardFeet::<Doyle>::from_p8(bytes, &reg), 107);
    }
    code(
        LumberBoardFeet::from_p8(br#"{"v":{"mantissa":"1","scale":0,"unit":14}}"#, &reg),
        107,
    );
    code(
        LumberBoardFeet::from_p8(br#"{"basis":"Actual"}"#, &reg),
        218,
    );
    let alternate = String::from_utf8(log.to_vec())
        .unwrap()
        .replace("\"100\"", "100");
    code(
        LogScaleBoardFeet::<Doyle>::from_p8(alternate.as_bytes(), &reg),
        218,
    );
}

#[test]
fn ten_thousand_rule_and_merch_pairs_never_silently_combine() {
    let reg = registry();
    let labels = [
        ("fixture-doyle-v1", "fixture-merch-v1"),
        ("fixture-doyle-v1", "fixture-merch-v1b"),
        ("fixture-doyle-v2", "fixture-merch-v2"),
        ("fixture-scribner-v1", "fixture-merch-scribner"),
        ("fixture-international-v1", "fixture-merch-international"),
    ];
    let mut seed = 0x9c9e_adaf_3341_2987_u64;
    let mut next = || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed
    };
    for _ in 0..10_000 {
        let left = labels[next() as usize % labels.len()];
        let right = labels[next() as usize % labels.len()];
        let a = (next() % 10_000) as f64;
        let b = (next() % 10_000) as f64;
        let value = |v, (r, m): (&str, &str)| QtyValue {
            v,
            unit: MeasUnit(16),
            bases: [
                BasisTag::Rule(RuleEditionId(r.into())),
                BasisTag::Merch(MerchSpecId(m.into())),
            ]
            .into(),
        };
        let result = value(a, left).checked_add(&value(b, right), &reg);
        if left == right {
            assert_eq!(result.unwrap().v, a + b);
        } else {
            assert_eq!(result, Err(UnitsError::LogRuleMix));
        }
    }
}
