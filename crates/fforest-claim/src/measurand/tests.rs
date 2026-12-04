use super::test_support::*;
use super::*;
use crate::claim::calibration::CalibrationFlag::*;
use fforest_core::canonical::{Canonical, Value};
use fforest_core::ids::*;
use fforest_core::time::ForestTime;
use fforest_core::units::*;

fn families() -> Vec<MeasurandFamily> {
    vec![
        MeasurandFamily::World,
        MeasurandFamily::Contract {
            rule: RuleEditionId("rule.v1".into()),
        },
        MeasurandFamily::Counterfactual {
            branch: BranchRef(d(1)),
        },
        MeasurandFamily::PopulationEffect {
            evidence: record().digest(),
        },
        MeasurandFamily::ModelContrast {
            branch: BranchRef(d(1)),
        },
    ]
}
fn expect_code<T: std::fmt::Debug>(value: Result<T, Refusal>, code: u16) {
    let error = value.unwrap_err();
    assert_eq!(error.code().0, code);
    assert_eq!(error.exit().0, if code == 218 { 8 } else { 3 });
}

#[test]
fn no_implicit_family_change_and_no_return_to_observation() {
    let fs = families();
    for (i, from) in fs.iter().enumerate() {
        for (j, to) in fs.iter().enumerate() {
            assert_eq!(change_family(from, to, None).is_ok(), i == j);
        }
    }
    let admission = causal::admit(&record(), d(3), None, None).unwrap();
    let rule = RuleEditionId("rule.v1".into());
    for from in &fs {
        for via in [
            FamilyTransform::Renderer { rule: &rule },
            FamilyTransform::Causal(&admission),
            FamilyTransform::Branch(BranchRef(d(1))),
        ] {
            expect_code(change_family(from, &MeasurandFamily::World, Some(via)), 113);
        }
    }
}

#[test]
fn complete_nl9_renderer_causal_and_branch_table() {
    let fs = families();
    let admission = causal::admit(&record(), d(3), None, None).unwrap();
    let rule = RuleEditionId("rule.v1".into());
    for (i, from) in fs.iter().enumerate() {
        for (j, to) in fs.iter().enumerate() {
            assert_eq!(
                change_family(from, to, Some(FamilyTransform::Renderer { rule: &rule })).is_ok(),
                i <= 1 && j == 1,
                "renderer {i}->{j}"
            );
            assert_eq!(
                change_family(from, to, Some(FamilyTransform::Causal(&admission))).is_ok(),
                i == 0 && j == 3,
                "causal {i}->{j}"
            );
            assert_eq!(
                change_family(from, to, Some(FamilyTransform::Branch(BranchRef(d(1))))).is_ok(),
                (i == 0 || i == 4) && (j == 2 || j == 4),
                "branch {i}->{j}"
            );
        }
    }
    expect_code(
        change_family(
            &fs[0],
            &fs[1],
            Some(FamilyTransform::Renderer {
                rule: &RuleEditionId("wrong".into()),
            }),
        ),
        113,
    );
    expect_code(
        change_family(
            &fs[0],
            &fs[2],
            Some(FamilyTransform::Branch(BranchRef(d(9)))),
        ),
        113,
    );
    expect_code(
        change_family(
            &fs[0],
            &MeasurandFamily::PopulationEffect { evidence: d(99) },
            Some(FamilyTransform::Causal(&admission)),
        ),
        113,
    );
}

#[test]
fn cards_cannot_change_any_family() {
    let measurand = |method: &str| {
        MeasurandId::new(
            QuantityKind::Dimensionless,
            MethodEditionId(method.into()),
            BasisSet::new(),
        )
        .unwrap()
    };
    let card = ConversionCard::new(
        CardId("unit-card".into()),
        measurand("method.v1"),
        measurand("method.v2"),
        CardSupport {
            species_group: CodeId("pine".into()),
            product: None,
            region: RegionId("test".into()),
            diameter_class: None,
            season: fforest_core::time::SeasonMask::ALL_YEAR,
            mill: None,
        },
        CardForm::Constant(ExactQty::new(1, 0, MeasUnit(21))),
        None,
        EvidenceClass::Assumed,
        ValidityBox::new(vec![(
            AxisKey::Code(CodeClassId("species".into())),
            AxisBound::Codes([CodeId("pine".into())].into_iter().collect()),
        )])
        .unwrap(),
        DocRef::ReferenceOnly {
            sha256: Sha256([1; 32]),
            locator: Url::parse("urn:test:card").unwrap(),
            licence: fforest_core::data_contract::LicenceTier::T1PublicDomain,
        },
    )
    .unwrap();
    for from in families() {
        for to in families() {
            assert_eq!(
                change_family(&from, &to, Some(FamilyTransform::Card(&card))).is_ok(),
                from == to
            );
        }
    }
}

#[test]
fn edition_mappings_stay_directional_and_do_not_erase_basis_or_family() {
    let from = outcome();
    let mut to = from.clone();
    to.method = MethodEditionId("tally.v2".into());
    let world = MeasurandFamily::World;
    let mut mappings = MappingIndex::new();
    expect_code(
        check_mix((&world, &from), (&world, &to), None, &mappings),
        113,
    );
    let card = CardRef(d(42));
    mappings
        .register(MappingKey {
            from: from.clone(),
            to: to.clone(),
            card,
        })
        .unwrap();
    assert_eq!(
        check_mix((&world, &from), (&world, &to), None, &mappings).unwrap(),
        EditionMix::Mapped(card)
    );
    expect_code(
        check_mix((&world, &to), (&world, &from), None, &mappings),
        113,
    );
    let rule = RuleEditionId("rule.v1".into());
    let contract = MeasurandFamily::Contract { rule: rule.clone() };
    expect_code(
        check_mix((&world, &from), (&contract, &from), None, &mappings),
        113,
    );
    assert!(check_mix((&world, &from), (&contract, &from), Some(&rule), &mappings).is_ok());
    let counterfactual = MeasurandFamily::Counterfactual {
        branch: BranchRef(d(1)),
    };
    expect_code(
        check_mix(
            (&counterfactual, &from),
            (&contract, &from),
            Some(&rule),
            &mappings,
        ),
        113,
    );
    let mut dry = from.clone();
    dry.bases = MassOvenDry::tags();
    expect_code(
        check_mix((&world, &from), (&world, &dry), None, &mappings),
        105,
    );
    let mut different_kind = from.clone();
    different_kind.kind = QuantityKind::Volume;
    expect_code(
        check_mix((&world, &from), (&world, &different_kind), None, &mappings),
        105,
    );
}

#[test]
fn contract_meets_class_and_keeps_all_shared_calibration_records() {
    let first = [ProspectivelyEvaluated(CalibRecordId(d(1)))];
    let second = [
        ProspectivelyEvaluated(CalibRecordId(d(2))),
        NoDetectedDrift(CalibRecordId(d(3))),
    ];
    let inputs = [
        ContractInput {
            class: &EvidenceClass::Measured,
            calibration: &first,
        },
        ContractInput {
            class: &EvidenceClass::Derived,
            calibration: &second,
        },
    ];
    assert_eq!(
        contract_inherit(&inputs),
        (
            EvidenceClass::Derived,
            vec![first[0].clone(), second[0].clone()]
        )
    );
    let alarm = [DriftAlarm(CalibRecordId(d(4)))];
    let transferred = EvidenceClass::Transferred { aoa: AoaId(d(5)) };
    assert_eq!(
        contract_inherit(&[
            ContractInput {
                class: &transferred,
                calibration: &first
            },
            ContractInput {
                class: &EvidenceClass::Elicited,
                calibration: &alarm
            },
        ]),
        (EvidenceClass::ModelledUncalibrated, alarm.to_vec())
    );
    assert_eq!(
        contract_inherit(&[]),
        (EvidenceClass::Assertion, vec![Uncalibrated])
    );
}

#[test]
fn unobserved_individual_outcomes_cannot_gain_class_from_partial_order_meet() {
    let cf = MeasurandFamily::Counterfactual {
        branch: BranchRef(d(1)),
    };
    let real = WorldKind::Real {
        tenant: TenantId::new("test-tenant").unwrap(),
    };
    for class in [
        EvidenceClass::Measured,
        EvidenceClass::Derived,
        EvidenceClass::ModelledCalibrated,
        EvidenceClass::ModelledUncalibrated,
        EvidenceClass::Transferred { aoa: AoaId(d(7)) },
    ] {
        expect_code(
            check_construction(&cf, &support(false), &real, &class, None),
            104,
        );
    }
    for class in [
        EvidenceClass::Elicited,
        EvidenceClass::Assumed,
        EvidenceClass::Assertion,
    ] {
        check_construction(&cf, &support(false), &real, &class, None).unwrap();
    }
    assert_eq!(
        counterfactual_calibration(),
        [NotCalibratable {
            reason: NotCalibReason::NeverObserved
        }]
    );
    assert_eq!(family_cap(&cf, &support(true)), EvidenceClass::Derived);
}

#[test]
fn sealed_support_requires_sim_and_the_same_truth_family() {
    let worlds = [
        WorldKind::Real {
            tenant: TenantId::new("test-tenant").unwrap(),
        },
        WorldKind::Shadow {
            tenant: TenantId::new("test-tenant").unwrap(),
        },
        WorldKind::Replay {
            as_of: AnchorRef::new(AnchorPoint::new(
                ForestTime::from_micros(0),
                Anchor::new(vec![]).unwrap(),
                None,
            )),
        },
    ];
    for world in worlds {
        expect_code(
            check_construction(
                &MeasurandFamily::World,
                &support(true),
                &world,
                &EvidenceClass::Derived,
                None,
            ),
            114,
        );
    }
    check_construction(
        &MeasurandFamily::World,
        &support(true),
        &sim(),
        &EvidenceClass::Measured,
        None,
    )
    .unwrap();
    let mut mismatched = support(true);
    mismatched.space = SpatialSupport::SealedWorld {
        family: FamilyDigest(d(88)),
        draw: DrawId(d(21)),
    };
    expect_code(
        check_construction(
            &MeasurandFamily::World,
            &mismatched,
            &sim(),
            &EvidenceClass::Measured,
            None,
        ),
        114,
    );
}

#[test]
fn population_class_requires_matching_scope_admission() {
    let admission = causal::admit(&record(), d(3), None, None).unwrap();
    let family = MeasurandFamily::PopulationEffect {
        evidence: admission.evidence_id(),
    };
    let world = WorldKind::Real {
        tenant: TenantId::new("test-tenant").unwrap(),
    };
    expect_code(
        check_construction(
            &family,
            &support(false),
            &world,
            &EvidenceClass::Derived,
            None,
        ),
        104,
    );
    check_construction(
        &family,
        &support(false),
        &world,
        &EvidenceClass::Derived,
        Some(&admission),
    )
    .unwrap();
    expect_code(
        check_construction(
            &family,
            &support(false),
            &world,
            &EvidenceClass::Measured,
            Some(&admission),
        ),
        104,
    );
    let wrong = MeasurandFamily::PopulationEffect { evidence: d(99) };
    expect_code(
        check_construction(
            &wrong,
            &support(false),
            &world,
            &EvidenceClass::Derived,
            Some(&admission),
        ),
        104,
    );
    let mut observational = draft();
    observational.assignment = causal::Assignment::Observational {
        unit: causal::AssignUnit::Individual,
    };
    observational.identification = causal::Identification::Adjustment {
        covariates: d(11),
        overlap: d(12),
    };
    let record = causal::CausalEvidence::new(observational).unwrap();
    let overlap = causal::OverlapResult {
        overlap: d(12),
        population: d(3),
        inside: true,
    };
    let admission = causal::admit(&record, d(3), Some(&overlap), None).unwrap();
    let family = MeasurandFamily::PopulationEffect {
        evidence: admission.evidence_id(),
    };
    expect_code(
        check_construction(
            &family,
            &support(false),
            &world,
            &EvidenceClass::Derived,
            Some(&admission),
        ),
        104,
    );
    check_construction(
        &family,
        &support(false),
        &world,
        &EvidenceClass::ModelledUncalibrated,
        Some(&admission),
    )
    .unwrap();
}

#[test]
fn model_contrasts_are_modelled_on_real_support_and_never_measured() {
    let family = MeasurandFamily::ModelContrast {
        branch: BranchRef(d(2)),
    };
    let real = WorldKind::Real {
        tenant: TenantId::new("test-tenant").unwrap(),
    };
    expect_code(
        check_construction(
            &family,
            &support(false),
            &real,
            &EvidenceClass::Derived,
            None,
        ),
        104,
    );
    check_construction(
        &family,
        &support(false),
        &real,
        &EvidenceClass::ModelledUncalibrated,
        None,
    )
    .unwrap();
    check_construction(
        &family,
        &support(true),
        &sim(),
        &EvidenceClass::Derived,
        None,
    )
    .unwrap();
    expect_code(
        check_construction(
            &family,
            &support(true),
            &sim(),
            &EvidenceClass::Measured,
            None,
        ),
        104,
    );
}

#[test]
fn family_codec_checks_rule_keys_and_rejects_extra_draw_keys() {
    for family in families() {
        let bytes = canonical::to_bytes(&family).unwrap();
        assert_eq!(
            canonical::from_bytes::<MeasurandFamily>(&bytes).unwrap(),
            family
        );
    }
    let wrong = MeasurandFamily::Contract {
        rule: RuleEditionId(" ".into()),
    };
    assert!(canonical::to_bytes(&wrong).is_err());
    expect_code(change_family(&wrong, &wrong, None), 218);
    let mut value = families()[2].to_value();
    if let Value::Object(outer) = &mut value {
        if let Value::Object(fields) = &mut outer[0].1 {
            fields.push(("draw".into(), d(88).to_value()));
        }
    }
    assert!(MeasurandFamily::from_value(&value).is_err());
}

// --- Named BD-046 tests (plan & B3 acceptance names) ---

fn fixture_branch_spec() -> BranchSpec {
    BranchSpec {
        world: WorldId(d(0x31)),
        at: ForestTime::from_micros(1_700_000_000_000_000),
        intervention: InterventionId(d(0x32)),
        draw: DrawKey(d(0x9E)),
    }
}

fn fixture_branch_claim(family: MeasurandFamily) -> crate::claim::Claim {
    let mut draft = crate::claim::tests::sample_draft(MeasUnit(11));
    draft.family = family;
    draft.support = support(true);
    draft.world = sim();
    let cap = crate::claim::TransformCap::derived(
        draft.provenance.transform(),
        EvidenceClass::Derived,
        false,
    );
    crate::claim::Claim::new(draft, &[], cap).unwrap()
}

#[test]
fn change_family_needs_transform_else_113() {
    let fs = families();
    for (i, from) in fs.iter().enumerate() {
        for (j, to) in fs.iter().enumerate() {
            let r = change_family(from, to, None);
            if i == j {
                assert!(r.is_ok());
            } else {
                expect_code(r, 113);
            }
        }
    }
}

#[test]
fn renderer_rule_must_match() {
    let a = RuleEditionId("rule.a".into());
    let b = RuleEditionId("rule.b".into());
    let to_b = MeasurandFamily::Contract { rule: b };
    expect_code(
        change_family(
            &MeasurandFamily::World,
            &to_b,
            Some(FamilyTransform::Renderer { rule: &a }),
        ),
        113,
    );
}

#[test]
fn nl9_table_exact() {
    complete_nl9_renderer_causal_and_branch_table();
}

#[test]
fn nothing_becomes_world() {
    let fs = families();
    let admission = causal::admit(&record(), d(3), None, None).unwrap();
    let rule = RuleEditionId("rule.v1".into());
    for from in &fs {
        for via in [
            FamilyTransform::Renderer { rule: &rule },
            FamilyTransform::Causal(&admission),
            FamilyTransform::Branch(BranchRef(d(1))),
        ] {
            expect_code(change_family(from, &MeasurandFamily::World, Some(via)), 113);
        }
    }
}

#[test]
fn card_preserves_family() {
    cards_cannot_change_any_family();
}

#[test]
fn mix_without_renderer_113() {
    let from = outcome();
    let world = MeasurandFamily::World;
    let contract = MeasurandFamily::Contract {
        rule: RuleEditionId("rule.v1".into()),
    };
    let mappings = MappingIndex::new();
    expect_code(
        check_mix((&world, &from), (&contract, &from), None, &mappings),
        113,
    );
}

#[test]
fn edition_mix_without_mapping_113() {
    let from = outcome();
    let mut to = from.clone();
    to.method = MethodEditionId("tally.v2".into());
    let world = MeasurandFamily::World;
    let mappings = MappingIndex::new();
    expect_code(
        check_mix((&world, &from), (&world, &to), None, &mappings),
        113,
    );
}

#[test]
fn edition_mix_with_mapping_ok() {
    let from = outcome();
    let mut to = from.clone();
    to.method = MethodEditionId("tally.v2".into());
    let world = MeasurandFamily::World;
    let card = ConversionCard::new(
        CardId("ed-map-1".into()),
        from.clone(),
        to.clone(),
        CardSupport {
            species_group: CodeId("pine".into()),
            product: None,
            region: RegionId("se".into()),
            diameter_class: None,
            season: fforest_core::time::SeasonMask::ALL_YEAR,
            mill: None,
        },
        CardForm::Constant(ExactQty::new(1, 0, MeasUnit(1))),
        None,
        EvidenceClass::Derived,
        ValidityBox::new(vec![(
            AxisKey::Code(CodeClassId("species".into())),
            AxisBound::Codes([CodeId("pine".into())].into_iter().collect()),
        )])
        .unwrap(),
        DocRef::ReferenceOnly {
            sha256: Sha256([2; 32]),
            locator: Url::parse("urn:test:ed-map-1").unwrap(),
            licence: fforest_core::data_contract::LicenceTier::T1PublicDomain,
        },
    )
    .unwrap();
    let mapping = MeasurandMapping::new(card).unwrap();
    let card_ref = mapping.card().card_ref();
    let mut mappings = MappingIndex::new();
    mapping.register(&mut mappings).unwrap();

    assert_eq!(
        check_mix((&world, &from), (&world, &to), None, &mappings).unwrap(),
        EditionMix::Mapped(card_ref)
    );
    // Directional: reversed pair still refuses 113.
    expect_code(
        check_mix((&world, &to), (&world, &from), None, &mappings),
        113,
    );
}

#[test]
fn contract_takes_class_meet() {
    let a = [ProspectivelyEvaluated(CalibRecordId(d(1)))];
    let (c1, _) = contract_inherit(&[
        ContractInput {
            class: &EvidenceClass::Measured,
            calibration: &a,
        },
        ContractInput {
            class: &EvidenceClass::Derived,
            calibration: &a,
        },
    ]);
    assert_eq!(c1, EvidenceClass::Derived);

    let (c2, _) = contract_inherit(&[
        ContractInput {
            class: &EvidenceClass::Transferred { aoa: AoaId(d(5)) },
            calibration: &a,
        },
        ContractInput {
            class: &EvidenceClass::Elicited,
            calibration: &a,
        },
    ]);
    assert_eq!(c2, EvidenceClass::ModelledUncalibrated);
}

#[test]
fn contract_takes_calibration_meet() {
    contract_meets_class_and_keeps_all_shared_calibration_records();
}

#[test]
fn real_counterfactual_capped_at_elicited() {
    let cf = MeasurandFamily::Counterfactual {
        branch: BranchRef(d(1)),
    };
    let real = WorldKind::Real {
        tenant: TenantId::new("test-tenant").unwrap(),
    };
    for class in [
        EvidenceClass::Measured,
        EvidenceClass::Derived,
        EvidenceClass::ModelledCalibrated,
        EvidenceClass::ModelledUncalibrated,
        EvidenceClass::Transferred { aoa: AoaId(d(7)) },
    ] {
        let err = check_construction(&cf, &support(false), &real, &class, None).unwrap_err();
        assert_eq!(err.code().0, 104);
        assert_eq!(err.exit().0, 3);
        assert!(err.where_().0.contains("elicited-flip-margin"));
        assert!(err.where_().0.contains("population-effect"));
    }
    for class in [
        EvidenceClass::Elicited,
        EvidenceClass::Assumed,
        EvidenceClass::Assertion,
    ] {
        check_construction(&cf, &support(false), &real, &class, None).unwrap();
    }
}

#[test]
fn sealed_world_on_real_subject_fails() {
    sealed_support_requires_sim_and_the_same_truth_family();
}

#[test]
fn counterfactual_not_calibratable() {
    assert_eq!(
        counterfactual_calibration(),
        [NotCalibratable {
            reason: NotCalibReason::NeverObserved
        }]
    );
}

#[test]
fn branch_ref_of_golden() {
    let spec = fixture_branch_spec();
    let bref = BranchRef::of(&spec);
    let mut changed = spec;
    changed.draw = DrawKey(d(0x9F));
    assert_ne!(BranchRef::of(&changed), bref);
    let spec_p8 = canonical::to_bytes(&spec).unwrap();
    assert_eq!(bref, BranchRef(Digest32::derive("BranchRef", &spec_p8)));
    let expected_hex = include_str!("../../../../tests/golden/measurand/branch_ref.txt").trim();
    assert_eq!(bref.0.to_hex(), expected_hex);
}

#[test]
fn model_contrast_derived_only_if_sealed() {
    model_contrasts_are_modelled_on_real_support_and_never_measured();
}

#[test]
fn no_drawkey_in_body() {
    // 1. Type-level scan: no production line in claim / measurand / uu / absence sources names DrawKey.
    let sources: [(&str, &str); 14] = [
        ("claim.rs", include_str!("../claim.rs")),
        ("claim/assess.rs", include_str!("../claim/assess.rs")),
        ("claim/calibration.rs", include_str!("../claim/calibration.rs")),
        ("claim/card.rs", include_str!("../claim/card.rs")),
        ("claim/codec.rs", include_str!("../claim/codec.rs")),
        ("claim/color.rs", include_str!("../claim/color.rs")),
        ("claim/conservation.rs", include_str!("../claim/conservation.rs")),
        ("claim/evidence.rs", include_str!("../claim/evidence.rs")),
        ("claim/interval.rs", include_str!("../claim/interval.rs")),
        ("claim/provenance.rs", include_str!("../claim/provenance.rs")),
        ("claim/representation.rs", include_str!("../claim/representation.rs")),
        ("claim/state.rs", include_str!("../claim/state.rs")),
        ("claim/support.rs", include_str!("../claim/support.rs")),
        ("measurand.rs", include_str!("../measurand.rs")),
    ];
    for (file, src) in sources {
        let prod = src.split("#[cfg(test)]").next().unwrap_or(src);
        for (ln, line) in prod.lines().enumerate() {
            let trimmed = line.trim_start();
            if trimmed.starts_with("//") {
                continue;
            }
            assert!(
                !trimmed.contains("DrawKey"),
                "production source {file}:{} must not reference DrawKey",
                ln + 1
            );
        }
    }

    // 2. Byte-level check: fixture DrawKey's 32 bytes never occur in either live or frozen branch golden.
    let spec = fixture_branch_spec();
    let bref = BranchRef::of(&spec);
    let draw_bytes = spec.draw.0.0;
    let cf_claim = fixture_branch_claim(MeasurandFamily::Counterfactual { branch: bref });
    let mc_claim = fixture_branch_claim(MeasurandFamily::ModelContrast { branch: bref });
    let cf_bytes = crate::claim::codec::encode_v2(&cf_claim).unwrap();
    let mc_bytes = crate::claim::codec::encode_v2(&mc_claim).unwrap();
    let cf_golden = include_bytes!("../../../../tests/golden/measurand/claim_counterfactual_branch.bin");
    let mc_golden = include_bytes!("../../../../tests/golden/measurand/claim_modelcontrast_branch.bin");
    assert_eq!(cf_bytes.as_slice(), cf_golden);
    assert_eq!(mc_bytes.as_slice(), mc_golden);
    assert!(!cf_golden.windows(32).any(|w| w == draw_bytes));
    assert!(!mc_golden.windows(32).any(|w| w == draw_bytes));
}

#[test]
fn measurand_goldens_roundtrip_and_sha256sums() {
    use fforest_core::sha256::sha256;

    let spec = fixture_branch_spec();
    let spec_p8 = canonical::to_bytes(&spec).unwrap();
    let bref = BranchRef::of(&spec);
    let bref_txt = format!("{}\n", bref.0.to_hex()).into_bytes();

    let rec = record();
    let rec_p8 = causal::encode(&rec);

    let cf_fam = MeasurandFamily::Counterfactual { branch: bref };
    let mc_fam = MeasurandFamily::ModelContrast { branch: bref };
    let contract_fam = MeasurandFamily::Contract {
        rule: RuleEditionId("doyle.v1".into()),
    };
    let pop_fam = MeasurandFamily::PopulationEffect {
        evidence: rec.digest(),
    };
    let world_fam = MeasurandFamily::World;

    let cf_claim = fixture_branch_claim(cf_fam.clone());
    let mc_claim = fixture_branch_claim(mc_fam.clone());

    let cases: [(&str, Vec<u8>, &[u8]); 10] = [
        (
            "branch_ref.txt",
            bref_txt,
            include_bytes!("../../../../tests/golden/measurand/branch_ref.txt"),
        ),
        (
            "branch_spec.json",
            spec_p8,
            include_bytes!("../../../../tests/golden/measurand/branch_spec.json"),
        ),
        (
            "causal_matched_block.json",
            rec_p8,
            include_bytes!("../../../../tests/golden/measurand/causal_matched_block.json"),
        ),
        (
            "claim_counterfactual_branch.bin",
            crate::claim::codec::encode_v2(&cf_claim).unwrap(),
            include_bytes!("../../../../tests/golden/measurand/claim_counterfactual_branch.bin"),
        ),
        (
            "claim_modelcontrast_branch.bin",
            crate::claim::codec::encode_v2(&mc_claim).unwrap(),
            include_bytes!("../../../../tests/golden/measurand/claim_modelcontrast_branch.bin"),
        ),
        (
            "family_contract.bin",
            crate::claim::codec::encode_measurand_family(&contract_fam).unwrap(),
            include_bytes!("../../../../tests/golden/measurand/family_contract.bin"),
        ),
        (
            "family_counterfactual.bin",
            crate::claim::codec::encode_measurand_family(&cf_fam).unwrap(),
            include_bytes!("../../../../tests/golden/measurand/family_counterfactual.bin"),
        ),
        (
            "family_modelcontrast.bin",
            crate::claim::codec::encode_measurand_family(&mc_fam).unwrap(),
            include_bytes!("../../../../tests/golden/measurand/family_modelcontrast.bin"),
        ),
        (
            "family_popeffect.bin",
            crate::claim::codec::encode_measurand_family(&pop_fam).unwrap(),
            include_bytes!("../../../../tests/golden/measurand/family_popeffect.bin"),
        ),
        (
            "family_world.bin",
            crate::claim::codec::encode_measurand_family(&world_fam).unwrap(),
            include_bytes!("../../../../tests/golden/measurand/family_world.bin"),
        ),
    ];

    // Round-trip every frozen golden.
    assert_eq!(canonical::from_bytes::<BranchSpec>(cases[1].2).unwrap(), spec);
    assert_eq!(causal::decode(cases[2].2).unwrap(), rec);
    assert_eq!(
        crate::claim::codec::decode(cases[3].2).unwrap(),
        crate::claim::codec::DecodedClaim::V2(cf_claim)
    );
    assert_eq!(
        crate::claim::codec::decode(cases[4].2).unwrap(),
        crate::claim::codec::DecodedClaim::V2(mc_claim)
    );
    assert_eq!(crate::claim::codec::decode_measurand_family(cases[5].2).unwrap(), contract_fam);
    assert_eq!(crate::claim::codec::decode_measurand_family(cases[6].2).unwrap(), cf_fam);
    assert_eq!(crate::claim::codec::decode_measurand_family(cases[7].2).unwrap(), mc_fam);
    assert_eq!(crate::claim::codec::decode_measurand_family(cases[8].2).unwrap(), pop_fam);
    assert_eq!(crate::claim::codec::decode_measurand_family(cases[9].2).unwrap(), world_fam);

    let mut expected_sums = String::new();
    for (name, actual, frozen) in cases {
        assert_eq!(actual.as_slice(), frozen, "golden mismatch for {name}");
        expected_sums.push_str(&format!("{}  {name}\n", sha256(frozen).to_hex()));
    }
    let committed_sums = include_str!("../../../../tests/golden/measurand/SHA256SUMS");
    assert_eq!(committed_sums, expected_sums);
}
