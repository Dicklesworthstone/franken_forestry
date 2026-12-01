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
