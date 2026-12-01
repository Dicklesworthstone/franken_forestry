use fforest_core::{
    ids::{Digest32, EvidenceRef, GradeId, MethodEditionId, SpeciesId},
    money::wide::{WideFrac, WorkBudget},
    units::{
        Basis, EvidenceClass, MassGreen, MeasUnit, MeasurandId, MeasuredQty, ProductClass,
        QuantityKind, Ratio, RuleEditionId, UnitRegistry,
    },
};
use fforest_market::market::products::*;

fn registry() -> UnitRegistry {
    UnitRegistry::embedded().unwrap()
}
fn standards() -> Vec<StandardEdition> {
    [
        "fixture-product-v1",
        "fixture-product-v2",
        "fixture-cert-v1",
    ]
    .into_iter()
    .map(|name| StandardEdition {
        id: RuleEditionId(name.into()),
        family: "fixture-quality-standard".into(),
        source: format!("fixture:explicit-assumption-{name}"),
        sha256: None,
        evidence: proof(3, EvidenceClass::Assumed),
    })
    .collect()
}
fn catalog(
    rows: Vec<ProductRegistration>,
    registry: &UnitRegistry,
) -> Result<ProductRegistry, ProductError> {
    ProductRegistry::new_with_standards(rows, standards(), registry)
}
fn proof(n: u8, class: EvidenceClass) -> ProductEvidence {
    ProductEvidence {
        source: EvidenceRef {
            digest: Digest32([n; 32]),
        },
        class,
    }
}
fn mass(method: &str) -> MeasurandId {
    MeasurandId::new(
        QuantityKind::Mass,
        MethodEditionId::new(method).unwrap(),
        MassGreen::tags(),
    )
    .unwrap()
}
fn quantity(registry: &UnitRegistry, n: i128, method: &str) -> MeasuredQty {
    MeasuredQty::from_fraction(WideFrac::integer(n), MeasUnit(4), mass(method), registry).unwrap()
}
fn row(name: &str) -> ProductRegistration {
    ProductRegistration {
        name: name.into(),
        quantity_unit: MeasUnit(4),
        evidence: proof(1, EvidenceClass::Assumed),
        spec: ProductSpec {
            class: ProductClass::Sawlog,
            species: vec![SpeciesId::new("pine").unwrap()],
            grade: None,
            min_sed_mm: Some(180),
            max_sed_mm: Some(450),
            max_butt_dib_mm: Some(550),
            min_len_mm: Some(3000),
            basis: mass("fixture-scale-v1"),
            material: Some(MaterialIdentity {
                class: ProductClass::Sawlog,
                species: vec![],
                min_sed_mm: None,
                max_sed_mm: None,
                max_butt_dib_mm: None,
                min_len_mm: None,
                max_sweep_mm_m: Some(Ratio::new(10, 1).unwrap()),
                defect_limit: Some(Ratio::new(1, 10).unwrap()),
                mc_band: Some(MoistureBand {
                    basis: MoistureBasis::DryMass,
                    lo: Ratio::ZERO,
                    hi: Ratio::new(6, 5).unwrap(),
                }),
            }),
            sku: None,
        },
    }
}
fn facts() -> LogFacts {
    LogFacts {
        species: SpeciesId::new("pine").unwrap(),
        sed_mm: 250,
        butt_dib_mm: 300,
        len_mm: 4000,
        sweep_mm_m: Some(Ratio::new(5, 1).unwrap()),
        defect_fraction: Some(Ratio::new(1, 20).unwrap()),
        moisture: Some(MoistureFact {
            basis: MoistureBasis::DryMass,
            fraction: Ratio::ONE,
        }),
        quality_edition: None,
        visual_grade: None,
        structural_grade: None,
        treatment_use_cat: None,
        retention: None,
        penetration: None,
        acceptance: None,
        certification: vec![],
        evidence: proof(2, EvidenceClass::ModelledUncalibrated),
    }
}
fn with_sku(mut row: ProductRegistration, edition: &str, old: Option<&str>) -> ProductRegistration {
    row.spec.sku = Some(SalesSku {
        sku: row.name.clone(),
        substitutions: vec![],
        use_spec: IntendedUseSpec {
            edition: RuleEditionId(edition.into()),
            visual_grade: None,
            structural_grade: None,
            treatment_use_cat: None,
            retention: None,
            penetration: None,
            acceptance: None,
            supersedes: old.map(|x| RuleEditionId(x.into())),
            certification: vec![],
            scale_rule: row.spec.basis.clone(),
        },
    });
    row
}
fn qualify(
    registry: &UnitRegistry,
    products: &ProductRegistry,
    name: &str,
    facts: &LogFacts,
) -> Qualification {
    products
        .qualify(
            facts,
            products.named(name).unwrap().id(),
            registry,
            &mut WorkBudget::default(),
        )
        .unwrap()
}

#[test]
fn one_log_qualifies_multiple_products_without_promoting_modelled_evidence() {
    let reg = registry();
    let mut pole = with_sku(row("pole-fixture"), "fixture-product-v1", None);
    pole.spec.grade = Some(GradeId::new("pole-grade-fixture").unwrap());
    let products = catalog(vec![row("saw-fixture"), pole], &reg).unwrap();
    let mut log = facts();
    log.quality_edition = Some(RuleEditionId("fixture-product-v1".into()));
    log.visual_grade = Some(GradeId::new("pole-grade-fixture").unwrap());
    for name in ["saw-fixture", "pole-fixture"] {
        let result = qualify(&reg, &products, name, &log);
        assert!(result.qualifies());
        assert_eq!(result.evidence(), &EvidenceClass::Assumed);
    }
    assert_eq!(products.products().count(), 2);
    // Qualification is pure eligibility; no quantity or custody sale is made.
    assert_eq!(log, {
        let mut f = facts();
        f.visual_grade = log.visual_grade.clone();
        f.quality_edition = log.quality_edition.clone();
        f
    });
}

#[test]
fn diameter_acceptance_is_nonmonotone_with_oversize_sed_and_butt_limits() {
    let reg = registry();
    let products = catalog(vec![row("mill")], &reg).unwrap();
    let mut log = facts();
    assert!(qualify(&reg, &products, "mill", &log).qualifies());
    log.sed_mm = 451;
    assert!(
        qualify(&reg, &products, "mill", &log)
            .unmet()
            .contains(&UnmetRequirement::Diameter)
    );
    log.sed_mm = 250;
    log.butt_dib_mm = 551;
    assert!(!qualify(&reg, &products, "mill", &log).qualifies());
    log.butt_dib_mm = 550;
    log.sed_mm = 450;
    assert!(qualify(&reg, &products, "mill", &log).qualifies());
    log.sed_mm = 179;
    assert!(!qualify(&reg, &products, "mill", &log).qualifies());
}

#[test]
fn every_physical_requirement_and_missing_fact_is_checked() {
    let reg = registry();
    let products = catalog(vec![row("saw")], &reg).unwrap();
    let mut examples = vec![];
    let mut f = facts();
    f.species = SpeciesId::new("oak").unwrap();
    examples.push((f, UnmetRequirement::Species));
    let mut f = facts();
    f.len_mm = 2999;
    examples.push((f, UnmetRequirement::Length));
    let mut f = facts();
    f.sweep_mm_m = None;
    examples.push((f, UnmetRequirement::Sweep));
    let mut f = facts();
    f.defect_fraction = Some(Ratio::new(11, 100).unwrap());
    examples.push((f, UnmetRequirement::Defect));
    let mut f = facts();
    f.moisture.as_mut().unwrap().basis = MoistureBasis::WetMass;
    examples.push((f, UnmetRequirement::Moisture));
    for (f, reason) in examples {
        assert!(
            qualify(&reg, &products, "saw", &f)
                .unmet()
                .contains(&reason)
        );
    }
}

#[test]
fn grades_treatment_retention_penetration_acceptance_and_certification_all_apply() {
    let reg = registry();
    let mut r = with_sku(row("treated"), "fixture-product-v1", None);
    let u = &mut r.spec.sku.as_mut().unwrap().use_spec;
    u.visual_grade = Some(GradeId::new("visual-a").unwrap());
    u.structural_grade = Some("structural-a".into());
    u.treatment_use_cat = Some("fixture-use-a".into());
    u.retention = Some(quantity(&reg, 2, "fixture-assay-v1"));
    u.penetration = Some("fixture-zone-a".into());
    u.acceptance = Some("fixture-accept-a".into());
    u.certification = vec![RuleEditionId("fixture-cert-v1".into())];
    let products = catalog(vec![r], &reg).unwrap();
    let mut f = facts();
    let result = qualify(&reg, &products, "treated", &f);
    for reason in [
        UnmetRequirement::VisualGrade,
        UnmetRequirement::StructuralGrade,
        UnmetRequirement::Treatment,
        UnmetRequirement::Retention,
        UnmetRequirement::Penetration,
        UnmetRequirement::Acceptance,
        UnmetRequirement::Certification,
    ] {
        assert!(result.unmet().contains(&reason));
    }
    f.quality_edition = Some(RuleEditionId("fixture-product-v1".into()));
    f.visual_grade = Some(GradeId::new("visual-a").unwrap());
    f.structural_grade = Some("structural-a".into());
    f.treatment_use_cat = Some("fixture-use-a".into());
    f.retention = Some(quantity(&reg, 2, "fixture-assay-v1"));
    f.penetration = Some("fixture-zone-a".into());
    f.acceptance = Some("fixture-accept-a".into());
    f.certification = vec![RuleEditionId("fixture-cert-v1".into())];
    assert!(qualify(&reg, &products, "treated", &f).qualifies());
    f.retention = Some(quantity(&reg, 1, "fixture-assay-v1"));
    assert_eq!(
        qualify(&reg, &products, "treated", &f).unmet(),
        &[UnmetRequirement::Retention]
    );
    f.retention = Some(quantity(&reg, 2, "fixture-other-assay"));
    let error = products
        .qualify(
            &f,
            products.named("treated").unwrap().id(),
            &reg,
            &mut WorkBudget::default(),
        )
        .unwrap_err();
    assert_eq!(error.code().0, 113);
}

#[test]
fn offer_time_treatment_mismatch_is_161() {
    let reg = registry();
    let mut r = with_sku(row("treated"), "fixture-product-v1", None);
    r.spec.sku.as_mut().unwrap().use_spec.treatment_use_cat = Some("use-a".into());
    let products = catalog(vec![r], &reg).unwrap();
    let id = products.named("treated").unwrap().id();
    let err = products
        .require_qualification(&facts(), id, &reg, &mut WorkBudget::default())
        .unwrap_err();
    assert_eq!(err.code().0, 161);
    assert!(err.detail().contains("treatment"));
}

#[test]
fn superseded_edition_refuses_at_use_and_current_edition_qualifies() {
    let reg = registry();
    let old = with_sku(row("old"), "fixture-product-v1", None);
    let initial = catalog(vec![old.clone()], &reg).unwrap();
    let old_id = initial.named("old").unwrap().id();
    assert!(initial.spec_current(old_id).is_ok());
    let new = with_sku(row("new"), "fixture-product-v2", Some("fixture-product-v1"));
    let products = catalog(vec![new, old], &reg).unwrap();
    assert_eq!(products.named("old").unwrap().id(), old_id);
    assert_eq!(products.spec_current(old_id).unwrap_err().code().0, 214);
    assert!(qualify(&reg, &products, "new", &facts()).qualifies());
    let replacement_only = catalog(
        vec![with_sku(
            row("new"),
            "fixture-product-v2",
            Some("fixture-product-v1"),
        )],
        &reg,
    )
    .unwrap();
    assert_eq!(
        spec_current(initial.named("old").unwrap(), &replacement_only)
            .unwrap_err()
            .code()
            .0,
        214
    );
}

#[test]
fn qualification_receipt_binds_full_facts_sources_and_authority_snapshot() {
    let reg = registry();
    let products = catalog(vec![row("saw")], &reg).unwrap();
    let a = qualify(&reg, &products, "saw", &facts());
    let mut changed = facts();
    changed.evidence.source.digest = Digest32([77; 32]);
    let b = qualify(&reg, &products, "saw", &changed);
    assert_eq!(a.qualifies(), b.qualifies());
    assert_ne!(a.facts(), b.facts());
    assert_ne!(a.inputs(), b.inputs());
    assert_eq!(a.registry(), products.id());
    assert!(fforest_core::canonical::decode(a.inputs_p8()).is_ok());
    let extra = catalog(vec![row("saw"), row("other")], &reg).unwrap();
    assert_ne!(a.inputs(), qualify(&reg, &extra, "saw", &facts()).inputs());
}

#[test]
fn product_and_registry_identities_retain_actual_standard_source_definitions() {
    let reg = registry();
    let r = with_sku(row("mill"), "fixture-product-v1", None);
    let a = catalog(vec![r.clone()], &reg).unwrap();
    let mut changed = standards();
    changed[0].source = "fixture:changed-source-v1".into();
    let b = ProductRegistry::new_with_standards(vec![r], changed, &reg).unwrap();
    assert_ne!(a.id(), b.id());
    assert_ne!(a.named("mill").unwrap().id(), b.named("mill").unwrap().id());
    assert_eq!(
        spec_current(a.named("mill").unwrap(), &b)
            .unwrap_err()
            .code()
            .0,
        218
    );
}

#[test]
fn registration_reordering_is_canonical_and_source_changes_are_visible() {
    let reg = registry();
    let a = catalog(vec![row("a"), row("b")], &reg).unwrap();
    let b = catalog(vec![row("b"), row("a")], &reg).unwrap();
    assert_eq!(a.inputs_p8(), b.inputs_p8());
    assert_eq!(a.id(), b.id());
    let mut changed = row("a");
    changed.evidence.source.digest = Digest32([99; 32]);
    let c = catalog(vec![changed, row("b")], &reg).unwrap();
    assert_ne!(a.id(), c.id());
    assert!(fforest_core::canonical::decode(a.inputs_p8()).is_ok());
}

#[test]
fn malformed_unresolved_duplicate_and_cyclic_registrations_are_refused() {
    let reg = registry();
    assert_eq!(
        catalog(vec![row("a"), row("a")], &reg)
            .unwrap_err()
            .code()
            .0,
        218
    );
    let missing = with_sku(row("missing"), "not-registered", None);
    assert_eq!(catalog(vec![missing], &reg).unwrap_err().code().0, 107);
    let mut unresolved = with_sku(row("a"), "fixture-product-v1", None);
    unresolved
        .spec
        .sku
        .as_mut()
        .unwrap()
        .substitutions
        .push("missing-sku".into());
    assert_eq!(catalog(vec![unresolved], &reg).unwrap_err().code().0, 218);
    let a = with_sku(row("a"), "fixture-product-v1", Some("fixture-product-v2"));
    let b = with_sku(row("b"), "fixture-product-v2", Some("fixture-product-v1"));
    assert_eq!(catalog(vec![a, b], &reg).unwrap_err().code().0, 218);
    let mut invalid = row("x");
    invalid.spec.max_sed_mm = Some(100);
    assert_eq!(catalog(vec![invalid], &reg).unwrap_err().code().0, 218);
}

#[test]
fn fact_order_cannot_hide_duplicate_certificates_and_binary_retention_is_not_laundered() {
    let reg = registry();
    let products = catalog(vec![row("saw")], &reg).unwrap();
    let id = products.named("saw").unwrap().id();
    let mut f = facts();
    f.certification = vec![RuleEditionId("fixture-cert-v1".into()); 2];
    assert_eq!(
        products
            .qualify(&f, id, &reg, &mut WorkBudget::default())
            .unwrap_err()
            .code()
            .0,
        218
    );
    f = facts();
    f.retention = Some(
        MeasuredQty::from_f64(
            2.0,
            MeasUnit(4),
            mass("fixture-assay-v1"),
            &reg,
            &mut WorkBudget::default(),
        )
        .unwrap(),
    );
    assert_eq!(
        products
            .qualify(&f, id, &reg, &mut WorkBudget::default())
            .unwrap_err()
            .code()
            .0,
        121
    );
}

#[test]
fn all_quality_facts_are_validated_even_when_the_product_does_not_require_them() {
    let reg = registry();
    let products = catalog(vec![row("saw")], &reg).unwrap();
    let mut f = facts();
    f.defect_fraction = Some(Ratio::new(2, 1).unwrap());
    assert_eq!(
        products
            .qualify(
                &f,
                products.named("saw").unwrap().id(),
                &reg,
                &mut WorkBudget::default()
            )
            .unwrap_err()
            .code()
            .0,
        218
    );
    let mut f = facts();
    f.structural_grade = Some("x".repeat(1025));
    assert_eq!(
        products
            .qualify(
                &f,
                products.named("saw").unwrap().id(),
                &reg,
                &mut WorkBudget::default()
            )
            .unwrap_err()
            .code()
            .0,
        242
    );
}

#[test]
fn superseded_required_certification_stales_an_otherwise_current_product() {
    let reg = registry();
    let mut row = with_sku(row("requires-cert"), "fixture-product-v1", None);
    row.spec.sku.as_mut().unwrap().use_spec.certification =
        vec![RuleEditionId("fixture-cert-v1".into())];
    let prior = catalog(vec![row.clone()], &reg).unwrap();
    let mut editions = standards();
    editions.push(StandardEdition {
        id: RuleEditionId("fixture-cert-v2".into()),
        family: "fixture-certification".into(),
        source: "fixture:certification-revision".into(),
        sha256: None,
        evidence: proof(4, EvidenceClass::Assumed),
    });
    let mut revision = row.clone();
    revision.name = "certification-revision".into();
    revision.spec.sku.as_mut().unwrap().sku = "certification-revision".into();
    revision.spec.sku.as_mut().unwrap().use_spec.edition = RuleEditionId("fixture-cert-v2".into());
    revision.spec.sku.as_mut().unwrap().use_spec.supersedes =
        Some(RuleEditionId("fixture-cert-v1".into()));
    revision
        .spec
        .sku
        .as_mut()
        .unwrap()
        .use_spec
        .certification
        .clear();
    let current = ProductRegistry::new_with_standards(vec![row, revision], editions, &reg).unwrap();
    assert_eq!(
        current
            .spec_current(prior.named("requires-cert").unwrap().id())
            .unwrap_err()
            .code()
            .0,
        214
    );
    assert_eq!(
        spec_current(prior.named("requires-cert").unwrap(), &current)
            .unwrap_err()
            .code()
            .0,
        214
    );
    let mut log = facts();
    log.certification = vec![RuleEditionId("fixture-cert-v1".into())];
    assert_eq!(
        current
            .qualify(
                &log,
                prior.named("requires-cert").unwrap().id(),
                &reg,
                &mut WorkBudget::default()
            )
            .unwrap_err()
            .code()
            .0,
        214
    );
}

#[test]
fn old_quality_labels_do_not_silently_qualify_under_a_new_standard_edition() {
    let reg = registry();
    let mut new = with_sku(
        row("revised"),
        "fixture-product-v2",
        Some("fixture-product-v1"),
    );
    new.spec.sku.as_mut().unwrap().use_spec.visual_grade = Some(GradeId::new("No2").unwrap());
    let products = catalog(vec![new], &reg).unwrap();
    let mut log = facts();
    log.visual_grade = Some(GradeId::new("No2").unwrap());
    log.quality_edition = Some(RuleEditionId("fixture-product-v1".into()));
    let old = qualify(&reg, &products, "revised", &log);
    assert_eq!(old.unmet(), &[UnmetRequirement::QualityEdition]);
    log.quality_edition = Some(RuleEditionId("fixture-product-v2".into()));
    let current = qualify(&reg, &products, "revised", &log);
    assert!(current.qualifies());
    assert_ne!(old.facts(), current.facts());
    log.quality_edition = None;
    assert_eq!(
        products
            .qualify(
                &log,
                products.named("revised").unwrap().id(),
                &reg,
                &mut WorkBudget::default()
            )
            .unwrap_err()
            .code()
            .0,
        218
    );
}

#[test]
fn effective_product_evidence_inherits_required_use_and_certification_standards() {
    let reg = registry();
    let mut product = with_sku(row("declared-measured"), "fixture-product-v1", None);
    product.evidence.class = EvidenceClass::Measured;
    product.spec.sku.as_mut().unwrap().use_spec.certification =
        vec![RuleEditionId("fixture-cert-v1".into())];
    for weakened in [Some("fixture-product-v1"), Some("fixture-cert-v1"), None] {
        let mut editions = standards();
        for standard in &mut editions {
            standard.evidence.class = if weakened == Some(standard.id.0.as_str()) {
                EvidenceClass::Assumed
            } else {
                EvidenceClass::Measured
            };
        }
        let products =
            ProductRegistry::new_with_standards(vec![product.clone()], editions, &reg).unwrap();
        let actual = products
            .effective_evidence(products.named("declared-measured").unwrap().id())
            .unwrap();
        assert_eq!(
            actual,
            if weakened.is_some() {
                EvidenceClass::Assumed
            } else {
                EvidenceClass::Derived
            }
        );
    }
}
