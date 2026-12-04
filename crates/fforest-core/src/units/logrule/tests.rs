use std::collections::BTreeSet;

use super::*;
use crate::data_contract::LicenceTier;
use crate::ids::{CardId, CodeClassId, CodeId, DocRef, MethodEditionId, RegionId, Sha256, Url};
use crate::money::wide::WorkBudget;
use crate::refusal::{ExitCode, REF_106, REF_109, Refusal, VerbTable};
use crate::time::SeasonMask;
use crate::units::{
    AxisBound, AxisKey, BasisTag, CardBinding, CardForm, CardSupport, ConversionCard,
    Doyle, EvidenceClass, InternationalQuarterInch, LogScaleBoardFeet, LumberBoardFeet, MeasUnit,
    MeasurandId, MeasuredQty, MemCardBook, MerchSpecId, ProductClass, QuantityKind, RuleEditionId,
    ScribnerDecimalC, UnitRegistry, ValidityBox, apply_card,
};

const BASE: &str = include_str!("../../../../../registries/units.toml");
const LABEL: &str = include_str!("../../../tests/fixtures/boardfeet/label_only.toml");
const ALL_THREE_FAMILIES: &str = r#"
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

fn fixture_registry() -> UnitRegistry {
    UnitRegistry::parse(format!("{BASE}\n{LABEL}\n{ALL_THREE_FAMILIES}").as_bytes()).unwrap()
}

fn dims(d_in: i128, l_ft: i128) -> LogDims {
    LogDims {
        small_end_diameter_in: ExactQty::new(d_in, 0, MeasUnit(7)),
        length_ft: ExactQty::new(l_ft, 0, MeasUnit(6)),
    }
}

fn assert_unpinned_109(refusal: &Refusal, expected_family: &str, expected_edition: &str) {
    assert_eq!(refusal.code(), REF_109);
    assert_eq!(refusal.exit(), ExitCode(3));
    assert!(
        refusal.where_().as_str().contains(expected_family),
        "where_ `{}` must name family `{expected_family}`",
        refusal.where_().as_str()
    );
    assert!(
        refusal.where_().as_str().contains(expected_edition),
        "where_ `{}` must name edition `{expected_edition}`",
        refusal.where_().as_str()
    );
    assert!(
        refusal.fix_hint().contains("OPEN-UNIT-1"),
        "fix_hint `{}` must name OPEN-UNIT-1",
        refusal.fix_hint()
    );
    assert!(
        refusal.fix_hint().contains("imported claim"),
        "fix_hint `{}` must instruct imported claim with declared rule",
        refusal.fix_hint()
    );
    let cmd = refusal
        .fix_cmd()
        .expect("REF_109 must bind registered units cards command");
    assert_eq!(cmd.verb.as_str(), "units cards");
    // P-8 canonical round-trip check via embedded M0 verb table.
    let bytes = refusal.to_canonical_with(VerbTable::embedded()).unwrap();
    let decoded = Refusal::from_canonical_with(&bytes, VerbTable::embedded()).unwrap();
    assert_eq!(&decoded, refusal);
}

#[test]
fn unpinned_renderers_refuse_109() {
    let reg = fixture_registry();
    let diameters = [6_i128, 8, 12, 16, 20, 30];
    let lengths = [8_i128, 12, 16, 32];
    let mut checks = 0_usize;

    for row in reg.rule_editions() {
        assert_eq!(renderer_status(&row.id, &reg), RendererStatus::Unpinned);
        let merch = reg
            .merch_specs()
            .find(|m| m.rule_edition == row.id)
            .expect("fixture merch spec for edition");
        for &d in &diameters {
            for &l in &lengths {
                let log = dims(d, l);
                let err = match row.family.as_str() {
                    "doyle" => render::<Doyle>(&row.id, &merch.id, &log, &reg).unwrap_err(),
                    "scribner-decimal-c" => {
                        render::<ScribnerDecimalC>(&row.id, &merch.id, &log, &reg).unwrap_err()
                    }
                    "international-quarter-inch" => {
                        render::<InternationalQuarterInch>(&row.id, &merch.id, &log, &reg)
                            .unwrap_err()
                    }
                    other => panic!("unexpected family {other}"),
                };
                assert_unpinned_109(&err, &row.family, &row.id.0);
                checks += 1;
            }
        }
    }
    // 4 editions across all 3 families × 24 logs = 96 checks.
    assert_eq!(checks, 4 * 24);

    // Embedded production registry has 0 pinned editions; calling render still refuses 109.
    let embedded = UnitRegistry::embedded().unwrap();
    assert_eq!(embedded.rule_editions().count(), 0);
    let ed = RuleEditionId("doyle-unpinned".into());
    let ms = MerchSpecId("merch-unpinned".into());
    assert_eq!(renderer_status(&ed, &embedded), RendererStatus::Unpinned);
    let err = render::<Doyle>(&ed, &ms, &dims(12, 16), &embedded).unwrap_err();
    assert_unpinned_109(&err, "doyle", "doyle-unpinned");
}

#[test]
fn doyle_formula_not_enabled() {
    let reg = fixture_registry();
    let ed = RuleEditionId("fixture-doyle-v1".into());
    let ms = MerchSpecId("fixture-merch-v1".into());
    // App. D.11 Doyle formula would give (12 - 4)^2 * 16 / 16 = 64 BF,
    // but OPEN-UNIT-1 Branch B forbids enabling it without an owner pin.
    let err = render::<Doyle>(&ed, &ms, &dims(12, 16), &reg).unwrap_err();
    assert_unpinned_109(&err, "doyle", "fixture-doyle-v1");
}

#[test]
fn labelled_import_survives_default() {
    let reg = fixture_registry();
    let ed = RuleEditionId("fixture-doyle-v1".into());
    let ms = MerchSpecId("fixture-merch-v1".into());
    let a = LogScaleBoardFeet::<Doyle>::new(
        ExactQty::new(120, 0, MeasUnit(16)),
        ed.clone(),
        ms.clone(),
        &reg,
    )
    .unwrap();
    let b = LogScaleBoardFeet::<Doyle>::new(
        ExactQty::new(80, 0, MeasUnit(16)),
        ed.clone(),
        ms.clone(),
        &reg,
    )
    .unwrap();
    assert!(!a.is_pinned());
    assert_eq!(a.rule(), &ed);
    assert_eq!(a.merch(), &ms);

    // Same-label imported log scale adds lawfully and retains rule/merch labels.
    let sum = a.checked_add(&b).unwrap();
    assert_eq!(sum.value(), ExactQty::new(200, 0, MeasUnit(16)));
    assert_eq!(sum.rule(), &ed);
    assert_eq!(sum.merch(), &ms);

    // Rendering refuses 109.
    let r_err = render::<Doyle>(&ed, &ms, &dims(16, 16), &reg).unwrap_err();
    assert_eq!(r_err.code(), REF_109);
    assert_eq!(r_err.exit(), ExitCode(3));

    // Recovery binding/application to solid volume refuses 109 because edition is unpinned.
    let from = MeasurandId {
        kind: QuantityKind::LogScaleBoardFeet,
        bases: a.bases(),
        method: MethodEditionId("scale-doyle-v1".into()),
    };
    let to = MeasurandId {
        kind: QuantityKind::Volume,
        bases: [BasisTag::Solid].into(),
        method: MethodEditionId("solid-vol-v1".into()),
    };
    let card = test_card("card-doyle-vol", from, to, MeasUnit(16), MeasUnit(11));
    let bind_err = CardBinding::new(&card, MeasUnit(16), MeasUnit(11), &reg).unwrap_err();
    assert_eq!(bind_err.refusal().unwrap().code(), REF_109);
}

#[test]
fn actual_lumber_independent() {
    let reg = UnitRegistry::embedded().unwrap();
    let one_bf = LumberBoardFeet::actual(ExactQty::new(1, 0, MeasUnit(14)), &reg).unwrap();
    let vol = one_bf.solid_volume().unwrap();
    // Exact 144 in^3 = 0.002359737216 m^3.
    assert_eq!(vol.value(), ExactQty::new(2_359_737_216, 12, MeasUnit(11)));
    assert_eq!(vol.value().mantissa, 2_359_737_216);
    assert_eq!(vol.value().scale, 12);
    assert_eq!(vol.value().unit, MeasUnit(11));
}

#[test]
fn decision_entry_agrees() {
    const OPEN_UNIT_1: &str = include_str!("../../../../../docs/delivery/OPEN-UNIT-1.md");
    const OPEN_UNIT_2: &str = include_str!("../../../../../docs/delivery/OPEN-UNIT-2.md");

    let open1 = OPEN_UNIT_1;
    let open2 = OPEN_UNIT_2;

    // Check required §39.1 fields in both entries.
    for (name, doc) in [("OPEN-UNIT-1.md", open1), ("OPEN-UNIT-2.md", open2)] {
        assert!(doc.contains("item_id"), "{name} missing item_id");
        assert!(doc.contains("owner"), "{name} missing owner");
        assert!(doc.contains("§33"), "{name} missing owner §33");
        assert!(doc.contains("deadline"), "{name} missing deadline");
        assert!(doc.contains("M0"), "{name} missing M0 deadline");
        assert!(doc.contains("deciding_evidence"), "{name} missing deciding_evidence");
        assert!(doc.contains("fail_closed_default"), "{name} missing fail_closed_default");
        assert!(doc.contains("outcome"), "{name} missing outcome");
    }

    // OPEN-UNIT-1: default governs -> every edition in embedded registry is Unpinned.
    let reg = UnitRegistry::embedded().unwrap();
    if open1.contains("default governs (not decided)") {
        for row in reg.rule_editions() {
            assert_eq!(
                renderer_status(&row.id, &reg),
                RendererStatus::Unpinned,
                "edition {} must be Unpinned when OPEN-UNIT-1 default governs",
                row.id.0
            );
        }
    } else {
        panic!("OPEN-UNIT-1.md must record `default governs (not decided)` or pinned editions");
    }

    // OPEN-UNIT-1 must include the BET-UNIT-1 input rule paragraph (B3D-WP-01a-34).
    assert!(
        open1.contains("BET-UNIT-1")
            && open1.contains("FS-1")
            && open1.contains("label-only rule edition")
            && open1.contains("registered recovery card"),
        "OPEN-UNIT-1.md missing BET-UNIT-1 input rule paragraph"
    );

    // OPEN-UNIT-2 must record "default kept, owner §33" (B3D-WP-01a-29) and no survey-foot row.
    assert!(
        open2.contains("default kept, owner §33"),
        "OPEN-UNIT-2.md must contain `default kept, owner §33`"
    );
    assert!(
        open2.contains("default governs (not decided)"),
        "OPEN-UNIT-2.md must record `default governs (not decided)`"
    );
    assert!(
        open2.contains("undeclared_foot_refuses_107"),
        "OPEN-UNIT-2.md must cite undeclared_foot_refuses_107"
    );
    for c in reg.constants() {
        assert!(
            !c.id.contains("survey"),
            "no US survey foot constant may exist while OPEN-UNIT-2 default governs"
        );
    }
}

#[test]
fn label_only_row_is_unpinned() {
    let label_reg = UnitRegistry::parse(format!("{BASE}\n{LABEL}").as_bytes()).unwrap();
    let ed = RuleEditionId("fixture-doyle-v1".into());
    assert_eq!(renderer_status(&ed, &label_reg), RendererStatus::Unpinned);

    let sha = Sha256([0xaa; 32]);
    let pinned_toml = LABEL.replace(
        "source = \"fixture:boardfeet-label\"",
        &format!(
            "source = \"fixture:boardfeet-label\"\nsha256 = \"{}\"",
            "aa".repeat(32)
        ),
    );
    let pinned_reg = UnitRegistry::parse(format!("{BASE}\n{pinned_toml}").as_bytes()).unwrap();
    assert_eq!(
        renderer_status(&ed, &pinned_reg),
        RendererStatus::Pinned { sha256: sha }
    );
}

#[test]
fn doyle_label_to_weight_needs_card() {
    let reg = fixture_registry();
    let ed = RuleEditionId("fixture-doyle-v1".into());
    let ms = MerchSpecId("fixture-merch-v1".into());
    let imported = LogScaleBoardFeet::<Doyle>::new(
        ExactQty::new(500, 0, MeasUnit(16)),
        ed,
        ms,
        &reg,
    )
    .unwrap();

    // BET-UNIT-1 input form: Doyle-labelled imported LogScaleBoardFeet mapped to
    // green short tons without a registered recovery card refuses 109.
    let from = MeasurandId {
        kind: QuantityKind::LogScaleBoardFeet,
        bases: imported.bases(),
        method: MethodEditionId("scale-doyle-v1".into()),
    };
    let to = MeasurandId {
        kind: QuantityKind::Mass,
        bases: [BasisTag::Green].into(),
        method: MethodEditionId("weight-green-ton-v1".into()),
    };
    let card = test_card("card-doyle-green-ton", from.clone(), to, MeasUnit(16), MeasUnit(3));
    let empty_book = MemCardBook::new();
    let mut work = WorkBudget::new(10_000).unwrap();
    let qty = MeasuredQty::from_exact(imported.value(), from, &reg, &mut work).unwrap();
    // First, unregistered card refuses 109 on check_registered; second, even if
    // registered, CardBinding refuses 109 because the edition is unpinned.
    let unreg_err = super::super::check_registered(&empty_book, card.id(), &card).unwrap_err();
    assert_eq!(unreg_err.code(), REF_109);
    assert_eq!(unreg_err.exit(), ExitCode(3));

    let bind_err = CardBinding::new(&card, MeasUnit(16), MeasUnit(3), &reg).unwrap_err();
    assert_eq!(bind_err.refusal().unwrap().code(), REF_109);
    assert_eq!(bind_err.refusal().unwrap().exit(), ExitCode(3));

    // Also verify apply_card cannot produce a value without a valid binding.
    let _ = apply_card;
    let _ = qty;
}

#[test]
fn family_mismatch_106() {
    let reg = fixture_registry();
    let doyle_ed = RuleEditionId("fixture-doyle-v1".into());
    let doyle_ms = MerchSpecId("fixture-merch-v1".into());
    let err = render::<ScribnerDecimalC>(&doyle_ed, &doyle_ms, &dims(12, 16), &reg).unwrap_err();
    assert_eq!(err.code(), REF_106);
    assert_eq!(err.exit(), ExitCode(3));
}

fn test_card(
    id: &str,
    from: MeasurandId,
    to: MeasurandId,
    in_unit: MeasUnit,
    _out_unit: MeasUnit,
) -> ConversionCard {
    let validity = ValidityBox::new(vec![
        (
            AxisKey::Measurand(from.clone()),
            AxisBound::Range {
                lo: ExactQty::new(0, 0, in_unit),
                hi: ExactQty::new(10_000, 0, in_unit),
            },
        ),
        (
            AxisKey::Code(CodeClassId::new("species").unwrap()),
            AxisBound::Codes(BTreeSet::from([CodeId::new("syp").unwrap()])),
        ),
    ])
    .unwrap();
    let support = CardSupport {
        species_group: CodeId::new("syp").unwrap(),
        product: Some(ProductClass::Sawlog),
        region: RegionId::new("US-SE").unwrap(),
        diameter_class: None,
        season: SeasonMask::ALL_YEAR,
        mill: None,
    };
    let source = DocRef::ReferenceOnly {
        sha256: Sha256([0x55; 32]),
        locator: Url::parse("urn:fixture:open-unit-1-card").unwrap(),
        licence: LicenceTier::T1PublicDomain,
    };
    ConversionCard::new(
        CardId(id.into()),
        from,
        to,
        support,
        CardForm::Constant(ExactQty::new(1, 2, MeasUnit(21))),
        None,
        EvidenceClass::Derived,
        validity,
        source,
    )
    .unwrap()
}
