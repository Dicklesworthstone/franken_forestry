use super::*;
use crate::claim::{IntervalEnds, IntervalKind};
use crate::measurand::test_support::*;
use fforest_core::canonical::{Canonical, Value};
use fforest_core::ids::{MethodEditionId, RoundingSiteId};
use fforest_core::money::wide::{WideError, WideFrac, WorkBudget};
use fforest_core::money::{Rounding, RoundingRule};
use fforest_core::time::ForestTime;
use fforest_core::units::*;

fn refused(draft: CausalDraft, reason: &str) {
    let record = CausalEvidence::new(draft).unwrap();
    let error = admit(&record, d(3), None, None).unwrap_err();
    assert_eq!(error.code(), REF_104);
    assert_eq!(error.exit().0, 3);
    assert!(error.where_().as_str().contains(reason), "{error}");
}

#[test]
fn canonical_record_known_answer_and_digest_domain() {
    let expected = include_bytes!("causal_matched_block.json");
    let actual = encode(&record());
    assert_eq!(
        std::str::from_utf8(&actual).unwrap(),
        std::str::from_utf8(expected).unwrap()
    );
    assert_eq!(decode(expected).unwrap(), record());
    assert_eq!(
        record().digest(),
        Digest32::derive("FMT-CAUSAL-1", expected)
    );
    let mut changed = draft();
    changed.estimator = d(77);
    assert_ne!(
        CausalEvidence::new(changed).unwrap().digest(),
        record().digest()
    );
}

#[test]
fn all_study_variant_forms_round_trip_without_becoming_admissions() {
    let assignments = [
        Assignment::Randomized {
            unit: AssignUnit::Individual,
            blocks: None,
            protocol: d(1),
        },
        Assignment::Randomized {
            unit: AssignUnit::Cluster { clusters: d(2) },
            blocks: Some(d(3)),
            protocol: d(4),
        },
        Assignment::Observational {
            unit: AssignUnit::Individual,
        },
        Assignment::Observational {
            unit: AssignUnit::Cluster { clusters: d(2) },
        },
    ];
    let interferences = [
        Interference::Absent {
            why: JustificationId(d(5)),
        },
        Interference::WithinCluster,
        Interference::Exposure { mapping: d(6) },
        Interference::Unmodelled,
    ];
    let identifications = [
        Identification::Randomization,
        Identification::Adjustment {
            covariates: d(7),
            overlap: d(8),
        },
        Identification::Partial { bounds: d(9) },
        Identification::Unidentified,
    ];
    for assignment in assignments {
        for interference in &interferences {
            for identification in &identifications {
                let mut draft = draft();
                draft.assignment = assignment.clone();
                draft.interference = interference.clone();
                draft.identification = identification.clone();
                let record = CausalEvidence::new(draft).unwrap();
                assert_eq!(decode(&encode(&record)).unwrap(), record);
            }
        }
    }
}

#[test]
fn unidentified_confounding_and_wrong_interference_refuse() {
    let mut value = draft();
    value.identification = Identification::Unidentified;
    refused(value, "unidentified");
    let mut value = draft();
    value.assignment = Assignment::Observational {
        unit: AssignUnit::Individual,
    };
    refused(value, "randomization-needs-randomized");
    let mut value = draft();
    value.interference = Interference::Unmodelled;
    refused(value, "interference.unmodelled");
    let mut value = draft();
    value.interference = Interference::WithinCluster;
    refused(value, "needs-cluster-assignment");
    let mut value = draft();
    value.assignment = Assignment::Randomized {
        unit: AssignUnit::Cluster { clusters: d(40) },
        blocks: Some(d(7)),
        protocol: d(8),
    };
    value.interference = Interference::WithinCluster;
    let admitted = admit(&CausalEvidence::new(value).unwrap(), d(3), None, None).unwrap();
    assert_eq!(admitted.ceiling(), &EvidenceClass::Derived);
}

#[test]
fn partial_identification_never_acquires_a_confidence_level() {
    let mut value = draft();
    value.identification = Identification::Partial { bounds: d(40) };
    refused(value.clone(), "partial-needs-identified-set");
    value.uncertainty = interval(IntervalKind::PartialIdentification);
    let record = CausalEvidence::new(value).unwrap();
    let admitted = admit(&record, d(3), None, None).unwrap();
    assert_eq!(
        admitted.record().uncertainty().kind(),
        IntervalKind::PartialIdentification
    );
    assert_eq!(admitted.record().uncertainty().level(), None);
}

#[test]
fn uncertainty_must_bind_the_same_population_and_horizon() {
    let mut value = draft();
    value.population = d(50);
    assert!(CausalEvidence::new(value).is_err());
    let mut value = draft();
    value.horizon =
        TimeInterval::new(ForestTime::from_micros(0), ForestTime::from_micros(11)).unwrap();
    assert!(CausalEvidence::new(value).is_err());
    let mut value = draft();
    value.outcome.method = MethodEditionId(" ".into());
    assert!(CausalEvidence::new(value).is_err());
}

#[test]
fn transported_population_requires_the_exact_successful_mapping() {
    let source = record();
    assert_eq!(
        admit(&source, d(30), None, None).unwrap_err().code(),
        REF_104
    );
    let mut value = draft();
    value.transport = Some(d(31));
    let record = CausalEvidence::new(value).unwrap();
    for result in [
        None,
        Some(TransportResult {
            transport: d(32),
            population: d(30),
        }),
        Some(TransportResult {
            transport: d(31),
            population: d(32),
        }),
    ] {
        let error = admit(&record, d(30), None, result.as_ref()).unwrap_err();
        assert_eq!(error.code(), REF_104);
        assert!(error.where_().as_str().contains(&d(30).to_hex()));
        assert!(error.where_().as_str().contains(&d(31).to_hex()));
    }
    let mapped = TransportResult {
        transport: d(31),
        population: d(30),
    };
    let admitted = admit(&record, d(30), None, Some(&mapped)).unwrap();
    assert_eq!(admitted.population(), d(30));
    assert_eq!(admitted.source_population(), d(3));
    assert_eq!(admitted.record().uncertainty().metadata().population, d(3));
    assert_eq!(admit(&record, d(3), None, None).unwrap().population(), d(3));
}

#[test]
fn adjustment_needs_overlap_for_the_requested_population_even_after_transport() {
    let mut value = draft();
    value.assignment = Assignment::Observational {
        unit: AssignUnit::Individual,
    };
    value.identification = Identification::Adjustment {
        covariates: d(40),
        overlap: d(41),
    };
    value.transport = Some(d(42));
    let record = CausalEvidence::new(value).unwrap();
    let mapping = TransportResult {
        transport: d(42),
        population: d(43),
    };
    for result in [
        None,
        Some(OverlapResult {
            overlap: d(99),
            population: d(43),
            inside: true,
        }),
        Some(OverlapResult {
            overlap: d(41),
            population: d(3),
            inside: true,
        }),
        Some(OverlapResult {
            overlap: d(41),
            population: d(43),
            inside: false,
        }),
    ] {
        assert_eq!(
            admit(&record, d(43), result.as_ref(), Some(&mapping))
                .unwrap_err()
                .code(),
            REF_104
        );
    }
    let overlap = OverlapResult {
        overlap: d(41),
        population: d(43),
        inside: true,
    };
    assert_eq!(
        admit(&record, d(43), Some(&overlap), Some(&mapping))
            .unwrap()
            .ceiling(),
        &EvidenceClass::ModelledUncalibrated
    );
    let source_overlap = OverlapResult {
        population: d(3),
        ..overlap
    };
    assert!(admit(&record, d(3), Some(&source_overlap), None).is_ok());
}

#[test]
fn noncanonical_or_extra_fields_refuse_218() {
    let bytes = encode(&record());
    let text = String::from_utf8(bytes.clone()).unwrap();
    for malformed in [
        format!(" {text}"),
        text.replace("4/5", "8/10"),
        text.replace("0a0a", "0A0A"),
        text.replace("\"transport\":null", "\"transport\":null,\"unexpected\":0"),
    ] {
        assert_eq!(decode(malformed.as_bytes()).unwrap_err().code(), REF_218);
    }
    let mut value = record().to_value();
    if let Value::Object(fields) = &mut value {
        fields.pop();
    }
    assert!(CausalEvidence::from_value(&value).is_err());
    for length in [0, 1, bytes.len() / 2, bytes.len() - 1] {
        assert_eq!(decode(&bytes[..length]).unwrap_err().code(), REF_218);
    }
}

#[test]
fn paired_mean_known_answer_is_exactly_three_and_stays_bound_to_study() {
    let registry = UnitRegistry::embedded().unwrap();
    let pairs = [
        (exact(&registry, 9, 0), exact(&registry, 7, 0)),
        (exact(&registry, 12, 0), exact(&registry, 8, 0)),
    ];
    let admission = admit(&record(), d(3), None, None).unwrap();
    let effect = admission
        .paired_mean(&pairs, &registry, &mut WorkBudget::default())
        .unwrap();
    assert_eq!(effect.quantity().fraction(), &WideFrac::integer(3));
    assert_eq!(effect.quantity().measurand(), &outcome());
    assert_eq!(effect.admission(), &admission);
    assert_eq!(effect.pair_count(), 2);
    let (value, rounding) = effect
        .quantity()
        .to_exact(0, None, &registry, &mut WorkBudget::default())
        .unwrap();
    assert_eq!(value.value(), ExactQty::new(3, 0, MeasUnit(1)));
    assert_eq!(rounding, None);
}

#[test]
fn paired_means_cancel_beyond_i128_and_keep_fractional_answers_until_export() {
    let registry = UnitRegistry::embedded().unwrap();
    let pairs = [
        (
            exact(&registry, i128::MAX, 0),
            exact(&registry, -i128::MAX, 0),
        ),
        (
            exact(&registry, -i128::MAX, 0),
            exact(&registry, i128::MAX, 0),
        ),
    ];
    assert_eq!(
        paired_mean(&outcome(), &pairs, &registry, &mut WorkBudget::default())
            .unwrap()
            .fraction(),
        &WideFrac::integer(0)
    );
    let pairs = [
        (exact(&registry, 1, 0), exact(&registry, 0, 0)),
        (exact(&registry, 0, 0), exact(&registry, 0, 0)),
        (exact(&registry, 0, 0), exact(&registry, 0, 0)),
    ];
    let mean = paired_mean(&outcome(), &pairs, &registry, &mut WorkBudget::default()).unwrap();
    assert_eq!(mean.ratio().unwrap(), Ratio::from_parts(1, 3).unwrap());
    assert_eq!(
        mean.to_exact(2, None, &registry, &mut WorkBudget::default())
            .unwrap_err()
            .refusal()
            .unwrap()
            .code()
            .0,
        121
    );
    let rounding = Rounding {
        site: RoundingSiteId("causal.mean".into()),
        scale: 2,
        rule: RoundingRule::HalfEven,
    };
    let (value, record) = mean
        .to_exact(2, Some(&rounding), &registry, &mut WorkBudget::default())
        .unwrap();
    assert_eq!(value.value(), ExactQty::new(33, 2, MeasUnit(1)));
    assert!(record.is_some());
    let mixed_scales = [
        (exact(&registry, 9, 0), exact(&registry, 70, 1)),
        (exact(&registry, 1200, 2), exact(&registry, 8000, 3)),
    ];
    assert_eq!(
        paired_mean(
            &outcome(),
            &mixed_scales,
            &registry,
            &mut WorkBudget::default()
        )
        .unwrap()
        .fraction(),
        &WideFrac::integer(3)
    );
}

#[test]
fn paired_means_refuse_empty_incompatible_or_exhausted_work() {
    let registry = UnitRegistry::embedded().unwrap();
    assert_eq!(
        paired_mean(&outcome(), &[], &registry, &mut WorkBudget::default())
            .unwrap_err()
            .refusal()
            .unwrap()
            .code(),
        REF_104
    );
    let green = exact(&registry, 1, 0);
    let dry = registry
        .bind_exact(ExactQty::new(1, 0, MeasUnit(1)), MassOvenDry::tags())
        .unwrap();
    assert_eq!(
        paired_mean(
            &outcome(),
            &[(green.clone(), dry)],
            &registry,
            &mut WorkBudget::default()
        ),
        Err(EstimateError::Unit(UnitsError::BasisMismatch))
    );
    let base = include_str!("../../../../../registries/units.toml");
    let registry_a = UnitRegistry::parse(
        format!(
            "{base}\n[[unit]]\nid = 100\ndimension = \"Mass\"\nsi = \"1/1\"\nbases = [\"Green\"]\n"
        )
        .as_bytes(),
    )
    .unwrap();
    let registry_b = UnitRegistry::parse(
        format!(
            "{base}\n[[unit]]\nid = 100\ndimension = \"Mass\"\nsi = \"2/1\"\nbases = [\"Green\"]\n"
        )
        .as_bytes(),
    )
    .unwrap();
    let a = registry_a
        .bind_exact(ExactQty::new(1, 0, MeasUnit(100)), MassGreen::tags())
        .unwrap();
    let b = registry_b
        .bind_exact(ExactQty::new(1, 0, MeasUnit(100)), MassGreen::tags())
        .unwrap();
    assert_eq!(
        paired_mean(
            &outcome(),
            &[(a, b)],
            &registry_a,
            &mut WorkBudget::default()
        ),
        Err(EstimateError::Unit(UnitsError::UnregisteredConversion))
    );
    let error = paired_mean(
        &outcome(),
        &[(green.clone(), green)],
        &registry,
        &mut WorkBudget::new(0).unwrap(),
    )
    .unwrap_err();
    assert!(matches!(
        error,
        EstimateError::Arithmetic(WideError::WorkLimit { .. })
    ));
}

#[test]
fn paired_estimator_cannot_silently_ignore_design_or_transport() {
    let registry = UnitRegistry::embedded().unwrap();
    let pairs = [(exact(&registry, 9, 0), exact(&registry, 7, 0))];
    let mut value = draft();
    value.assignment = Assignment::Randomized {
        unit: AssignUnit::Individual,
        blocks: None,
        protocol: d(8),
    };
    let admitted = admit(&CausalEvidence::new(value).unwrap(), d(3), None, None).unwrap();
    assert_eq!(
        admitted
            .paired_mean(&pairs, &registry, &mut WorkBudget::default())
            .unwrap_err()
            .refusal()
            .unwrap()
            .code(),
        REF_104
    );
    let mut value = draft();
    value.interference = Interference::Exposure { mapping: d(32) };
    let admitted = admit(&CausalEvidence::new(value).unwrap(), d(3), None, None).unwrap();
    assert!(
        admitted
            .paired_mean(&pairs, &registry, &mut WorkBudget::default())
            .is_err()
    );
    let mut value = draft();
    value.transport = Some(d(31));
    let admitted = admit(
        &CausalEvidence::new(value).unwrap(),
        d(30),
        None,
        Some(&TransportResult {
            transport: d(31),
            population: d(30),
        }),
    )
    .unwrap();
    assert!(
        admitted
            .paired_mean(&pairs, &registry, &mut WorkBudget::default())
            .is_err()
    );
    let mut value = draft();
    let metadata = value.uncertainty.metadata().clone();
    value.uncertainty = ClaimInterval::new(
        IntervalEnds::Closed {
            lo: ExactQty::new(1, 0, MeasUnit(2)),
            hi: ExactQty::new(5, 0, MeasUnit(2)),
        },
        IntervalKind::Confidence,
        Some(Ratio::from_parts(4, 5).unwrap()),
        metadata,
        MeasUnit(2),
    )
    .unwrap();
    let admitted = admit(&CausalEvidence::new(value).unwrap(), d(3), None, None).unwrap();
    assert_eq!(
        admitted.paired_mean(&pairs, &registry, &mut WorkBudget::default()),
        Err(EstimateError::Unit(UnitsError::UnregisteredConversion))
    );
}

// --- Named BD-046 causal tests ---

#[test]
fn fmt_causal_1_round_trip() {
    let rec = record();
    let bytes = encode(&rec);
    let dec = decode(&bytes).unwrap();
    assert_eq!(dec, rec);
    assert_eq!(encode(&dec), bytes);
    assert_eq!(digest(&dec), digest(&rec));
}

#[test]
fn paired_mean_kat_is_3() {
    paired_mean_known_answer_is_exactly_three_and_stays_bound_to_study();
}

#[test]
fn randomized_population_effect_is_derived() {
    let adm = admit(&record(), d(3), None, None).unwrap();
    assert_eq!(adm.ceiling(), &EvidenceClass::Derived);
}

#[test]
fn refuse_104_unidentified() {
    let mut v = draft();
    v.identification = Identification::Unidentified;
    refused(v, "causal.identification.unidentified");
}

#[test]
fn refuse_104_randomization_under_observational() {
    let mut v = draft();
    v.assignment = Assignment::Observational {
        unit: AssignUnit::Individual,
    };
    v.identification = Identification::Randomization;
    refused(v, "causal.identification.randomization-needs-randomized-assignment");
}

#[test]
fn refuse_104_population_without_transport() {
    let err = admit(&record(), d(99), None, None).unwrap_err();
    assert_eq!(err.code(), REF_104);
    assert_eq!(err.exit().0, 3);
}

#[test]
fn refuse_104_outside_overlap() {
    let mut v = draft();
    v.assignment = Assignment::Observational {
        unit: AssignUnit::Individual,
    };
    v.identification = Identification::Adjustment {
        covariates: d(11),
        overlap: d(12),
    };
    let rec = CausalEvidence::new(v).unwrap();
    let outside = OverlapResult {
        overlap: d(12),
        population: d(3),
        inside: false,
    };
    let err = admit(&rec, d(3), Some(&outside), None).unwrap_err();
    assert_eq!(err.code(), REF_104);
    assert_eq!(err.exit().0, 3);
}

#[test]
fn refuse_104_unmodelled_interference() {
    let mut v = draft();
    v.interference = Interference::Unmodelled;
    refused(v, "causal.interference.unmodelled");
}

#[test]
fn refuse_104_within_cluster_without_cluster_units() {
    let mut v = draft();
    v.interference = Interference::WithinCluster;
    refused(v, "causal.interference.within-cluster-needs-cluster-assignment");
}

#[test]
fn population_digest_checks() {
    adjustment_needs_overlap_for_the_requested_population_even_after_transport();
}

#[test]
fn transport_result_cases() {
    let mut v = draft();
    let t = d(31);
    let req_pop = d(44);
    v.transport = Some(t);
    let rec = CausalEvidence::new(v).unwrap();

    // 1. transport: Some(t) and no TransportResult -> 104 naming both digests.
    let e1 = admit(&rec, req_pop, None, None).unwrap_err();
    assert_eq!(e1.code(), REF_104);
    assert!(e1.where_().0.contains(&t.to_hex()));
    assert!(e1.where_().0.contains(&req_pop.to_hex()));

    // 2. TransportResult with wrong transport digest -> 104 naming both digests.
    let bad_t = TransportResult {
        transport: d(32),
        population: req_pop,
    };
    let e2 = admit(&rec, req_pop, None, Some(&bad_t)).unwrap_err();
    assert_eq!(e2.code(), REF_104);
    assert!(e2.where_().0.contains(&t.to_hex()));
    assert!(e2.where_().0.contains(&req_pop.to_hex()));

    // 3. TransportResult with wrong population -> 104 naming both digests.
    let bad_p = TransportResult {
        transport: t,
        population: d(45),
    };
    let e3 = admit(&rec, req_pop, None, Some(&bad_p)).unwrap_err();
    assert_eq!(e3.code(), REF_104);
    assert!(e3.where_().0.contains(&t.to_hex()));
    assert!(e3.where_().0.contains(&req_pop.to_hex()));

    // Matching TransportResult admits.
    let ok = TransportResult {
        transport: t,
        population: req_pop,
    };
    assert!(admit(&rec, req_pop, None, Some(&ok)).is_ok());
}

#[test]
fn partial_yields_only_partial_identification() {
    partial_identification_never_acquires_a_confidence_level();
}

#[test]
fn noncanonical_p8_refuses_218() {
    noncanonical_or_extra_fields_refuse_218();
}
