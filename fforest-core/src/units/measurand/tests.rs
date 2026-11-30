use super::*;
use crate::canonical::{from_bytes, to_bytes};
use crate::ids::Digest32;
use crate::units::{BasisTag, MerchSpecId, RuleEditionId};
use std::collections::{BTreeSet, HashSet};

fn measurand(method: &str) -> MeasurandId {
    MeasurandId::new(
        QuantityKind::Mass,
        MethodEditionId::new(method).unwrap(),
        [BasisTag::Green, BasisTag::OutsideBark].into(),
    )
    .unwrap()
}

fn card(byte: u8) -> CardRef {
    CardRef(Digest32([byte; 32]))
}

#[test]
fn method_edition_inequality() {
    let a = measurand("nsvb-2023");
    let b = measurand("nsvb-2024");
    assert_ne!(a, b);
    assert!(a < b);
    assert!(a.differs_only_in_method(&b));
    assert_eq!(BTreeSet::from([a.clone(), b.clone()]).len(), 2);
    assert_eq!(HashSet::from([a, b]).len(), 2);
    assert_ne!(
        RuleEditionId("doyle-2023".into()),
        RuleEditionId("doyle-2024".into())
    );
}

#[test]
fn p8_goldens() {
    let plain = measurand("nsvb-2023");
    let mut merch = plain.clone();
    merch
        .bases
        .insert(BasisTag::Merch(MerchSpecId("ms-sawlog-1".into())));
    let mut rule = plain.clone();
    rule.bases = [
        BasisTag::OutsideBark,
        BasisTag::Merch(MerchSpecId("ms-sawlog-1".into())),
        BasisTag::Rule(RuleEditionId("doyle-ldaf".into())),
    ]
    .into();
    for (value, golden) in [
        (
            &plain,
            include_bytes!("../../../tests/golden/units/measurand_plain.json").as_slice(),
        ),
        (
            &merch,
            include_bytes!("../../../tests/golden/units/measurand_merch.json").as_slice(),
        ),
        (
            &rule,
            include_bytes!("../../../tests/golden/units/measurand_rule.json").as_slice(),
        ),
    ] {
        assert_eq!(to_bytes(value).unwrap(), golden);
        assert_eq!(from_bytes::<MeasurandId>(golden).unwrap(), *value);
    }
    for (value, golden) in [
        (
            &plain.bases,
            include_bytes!("../../../tests/golden/units/basisset_plain.json").as_slice(),
        ),
        (
            &rule.bases,
            include_bytes!("../../../tests/golden/units/basisset_rule.json").as_slice(),
        ),
    ] {
        assert_eq!(to_bytes(value).unwrap(), golden);
        assert_eq!(from_bytes::<BasisSet>(golden).unwrap(), *value);
    }
}

#[test]
fn codec_rejects_missing_extra_unknown_unsorted_and_duplicate_fields() {
    for bytes in [
        r#"{"bases":["OutsideBark","Green"],"kind":"Mass","method":"nsvb-2023"}"#,
        r#"{"bases":["Green","Green"],"kind":"Mass","method":"nsvb-2023"}"#,
        r#"{"bases":["Unknown"],"kind":"Mass","method":"nsvb-2023"}"#,
        r#"{"bases":[],"kind":"Unknown","method":"nsvb-2023"}"#,
        r#"{"bases":[],"kind":"Mass"}"#,
        r#"{"bases":[],"extra":false,"kind":"Mass","method":"nsvb-2023"}"#,
        r#"{"bases":[],"kind":"Mass","method":""}"#,
        r#"{"bases":["Rule:doyle"],"kind":"Mass","method":"nsvb-2023"}"#,
    ] {
        assert_eq!(
            from_bytes::<MeasurandId>(bytes.as_bytes())
                .unwrap_err()
                .code(),
            218
        );
    }
}

#[test]
fn method_edition_grammar_only() {
    for method in ["new-unregistered-method", "NSVB 2024", "é", "a.b"] {
        let value = measurand(method);
        assert_eq!(
            from_bytes::<MeasurandId>(&to_bytes(&value).unwrap()).unwrap(),
            value
        );
    }
    for method in ["", " spaced", "spaced ", "a\nb", "a\0b"] {
        assert!(MethodEditionId::new(method).is_err());
        assert!(
            MeasurandId::new(
                QuantityKind::Mass,
                MethodEditionId(method.into()),
                BasisSet::new()
            )
            .is_err()
        );
    }
}

#[test]
fn registered_mapping_permits_and_is_directional() {
    let (a, b, c) = (
        measurand("nsvb-2023"),
        measurand("nsvb-2024"),
        measurand("nsvb-2025"),
    );
    let mut index = MappingIndex::new();
    index
        .register(MappingKey {
            from: a.clone(),
            to: b.clone(),
            card: card(0x11),
        })
        .unwrap();
    index
        .register(MappingKey {
            from: b.clone(),
            to: c.clone(),
            card: card(0x22),
        })
        .unwrap();
    assert_eq!(
        check_edition_mix(&a, &b, &index),
        Ok(EditionMix::Mapped(card(0x11)))
    );
    assert_eq!(check_edition_mix(&a, &a, &index), Ok(EditionMix::Same));
    assert_eq!(
        check_edition_mix(&b, &a, &index).unwrap_err().code(),
        REF_113
    );
    // Chaining mappings needs an explicit caller decision and actual conversions.
    assert_eq!(
        check_edition_mix(&a, &c, &index).unwrap_err().code(),
        REF_113
    );
}

#[test]
fn unmapped_edition_mix_refuses_113() {
    let (a, b) = (measurand("nsvb-2023"), measurand("nsvb-2024"));
    let error = check_edition_mix(&a, &b, &MappingIndex::new()).unwrap_err();
    assert_eq!(error.code(), REF_113);
    assert_eq!(error.exit().0, 3);
    assert!(!error.retryable());
    assert!(error.where_().as_str().contains("nsvb-2023"));
    assert!(error.where_().as_str().contains("nsvb-2024"));
    assert!(error.fix_hint().contains("MeasurandMapping"));
    assert_eq!(
        from_bytes::<Refusal>(&to_bytes(&error).unwrap()).unwrap(),
        error
    );
}

#[test]
fn registration_rejects_non_edition_change_and_preserves_existing_mapping() {
    let a = measurand("nsvb-2023");
    let b = measurand("nsvb-2024");
    let mut kind = b.clone();
    kind.kind = QuantityKind::Volume;
    let mut bases = b.clone();
    bases.bases = [BasisTag::OvenDry].into();
    let mut index = MappingIndex::new();
    for other in [&a, &kind, &bases] {
        assert_eq!(
            index
                .register(MappingKey {
                    from: a.clone(),
                    to: other.clone(),
                    card: card(0x11)
                })
                .unwrap_err()
                .code(),
            REF_113
        );
        assert!(index.is_empty());
    }
    for other in [&kind, &bases] {
        assert_eq!(
            check_edition_mix(&a, other, &index),
            Ok(EditionMix::NotEditionOnly)
        );
    }
    index
        .register(MappingKey {
            from: a.clone(),
            to: b.clone(),
            card: card(0x11),
        })
        .unwrap();
    for proposed in [card(0x11), card(0x22)] {
        let before = index.clone();
        let error = index
            .register(MappingKey {
                from: a.clone(),
                to: b.clone(),
                card: proposed,
            })
            .unwrap_err();
        assert_eq!(error.code(), REF_113);
        assert!(error.where_().as_str().contains(&card(0x11).0.to_string()));
        assert!(error.where_().as_str().contains(&proposed.0.to_string()));
        assert_eq!(index, before);
        assert_eq!(index.len(), 1);
    }
}

#[test]
fn public_tuple_bypasses_cannot_enter_mapping_or_storage() {
    let a = measurand("nsvb-2023");
    let mut invalid = a.clone();
    invalid.method = MethodEditionId("".into());
    let mut bad_basis = a.clone();
    bad_basis
        .bases
        .insert(BasisTag::Rule(RuleEditionId("bad\nkey".into())));
    for bad in [invalid, bad_basis] {
        assert_eq!(to_bytes(&bad).unwrap_err().code(), 218);
        let mut index = MappingIndex::new();
        assert_eq!(
            index
                .register(MappingKey {
                    from: bad.clone(),
                    to: a.clone(),
                    card: card(1)
                })
                .unwrap_err()
                .code(),
            REF_218
        );
        assert_eq!(
            check_edition_mix(&bad, &bad, &index).unwrap_err().code(),
            REF_218
        );
        assert!(index.is_empty());
    }
}

#[test]
fn valid_unicode_and_locator_metacharacters_never_panic_or_merge() {
    let a = measurand("NSVB 2023.é%");
    let b = measurand("NSVB 2024.é%");
    let error = check_edition_mix(&a, &b, &MappingIndex::new()).unwrap_err();
    assert_eq!(error.code(), REF_113);
    assert_eq!(
        error.where_().as_str(),
        "measurand.from=NSVB%202023%2E%C3%A9%25.to=NSVB%202024%2E%C3%A9%25"
    );
    assert_eq!(
        from_bytes::<Refusal>(&to_bytes(&error).unwrap()).unwrap(),
        error
    );
}

#[test]
fn edition_mix_props() {
    let kinds = [
        QuantityKind::Mass,
        QuantityKind::Volume,
        QuantityKind::Count,
        QuantityKind::LumberBoardFeet,
    ];
    let bases: [BasisSet; 4] = [
        BasisSet::new(),
        [BasisTag::Green].into(),
        [BasisTag::OvenDry].into(),
        [BasisTag::OutsideBark].into(),
    ];
    let mut values = Vec::new();
    for kind in kinds {
        for method in ["one", "two", "three"] {
            for basis in &bases {
                values.push(
                    MeasurandId::new(kind, MethodEditionId::new(method).unwrap(), basis.clone())
                        .unwrap(),
                );
            }
        }
    }
    let mut index = MappingIndex::new();
    for a in &values {
        for b in &values {
            if a.differs_only_in_method(b) && a.method.as_str() == "one" {
                index
                    .register(MappingKey {
                        from: a.clone(),
                        to: b.clone(),
                        card: card(1),
                    })
                    .unwrap();
            }
        }
    }
    let mut seed = 0x732e_a91c_0d48_53fbu64;
    let mut draw = || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        (seed % values.len() as u64) as usize
    };
    for _ in 0..100_000 {
        let (a, b) = (&values[draw()], &values[draw()]);
        let observed = check_edition_mix(a, b, &index);
        assert_eq!(a.cmp(b).is_eq(), a == b);
        if a == b {
            assert_eq!(observed, Ok(EditionMix::Same));
        } else if a.kind != b.kind || a.bases != b.bases {
            assert_eq!(observed, Ok(EditionMix::NotEditionOnly));
        } else if a.method.as_str() == "one" {
            assert_eq!(observed, Ok(EditionMix::Mapped(card(1))));
        } else {
            assert_eq!(observed.unwrap_err().code(), REF_113);
        }
    }
}
