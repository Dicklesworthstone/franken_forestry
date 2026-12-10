//! Comprehensive `BD-171` unit tests under `fforest_growth::cards::tests` covering all five
//! FS-1 treatment response cards, `GrowthValidity` boxes, `WorldKind` Sim-only gating,
//! `B3D-LEAD-21e` planting-density dose summing, `ResponseTarget` no-double-counting thinning
//! foil, `InteractionRule` (no silent multiplication, Haywood factorial holdout, repeated-dose
//! saturation, water-stressed fertilization), `FMT-ELICIT-1` protocol registry + human-only
//! `ElicitationRecord` upgrade + `Principal::Agent` quarantine, sourced-vs-elicited separation,
//! `FFOREST-REF-709` FVS refusal, and `BET-REG-1` P-8 decision-log entries.

use super::elicit::*;
use super::growth::*;
use super::response::*;
use fforest_core::canonical;
use fforest_core::data_contract::{FIA_UNIT_INCHES, FIA_UNIT_TREES_PER_ACRE, SpeciesCode};
use fforest_core::ids::{
    Anchor, AnchorPoint, AnchorRef, CELL_EVID, CardRef, Digest32, FamilyDigest, HostId, MemberId,
    PersonId, Principal, RoleId, RuleId, SessionId, SourceRef, SupportRef, TenantId,
    TruthCommitment, WorldId, WorldKind,
};
use fforest_core::refusal::{REF_109, REF_143, REF_218, REF_527, REF_709};
use fforest_core::time::ForestTime;
use fforest_core::units::{BasisSet, EvidenceClass, Interval, Known, MeasUnit, QtyValue, Ratio};
use std::collections::BTreeSet;
use std::str::FromStr;

const REGISTRY_BYTES: &[u8] = include_bytes!("../../../../registries/elicitation_protocols.toml");
const UNIT_LB_PER_ACRE: MeasUnit = MeasUnit(1003);

fn qty(v: f64, unit: MeasUnit) -> QtyValue {
    QtyValue {
        v,
        unit,
        bases: BasisSet::new(),
    }
}

fn sim_world() -> WorldKind {
    WorldKind::Sim {
        world: WorldId(Digest32::derive("test/bd171", b"world")),
        truth: TruthCommitment::new(
            FamilyDigest(Digest32::derive("test/bd171", b"family")),
            Digest32::derive("test/bd171", b"truth"),
            Vec::new(),
            HostId::new("sim-sealer").unwrap(),
        )
        .unwrap(),
    }
}

fn shadow_world() -> WorldKind {
    WorldKind::Shadow {
        tenant: TenantId::new("tenant-alpha").unwrap(),
    }
}

fn replay_world() -> WorldKind {
    WorldKind::Replay {
        as_of: AnchorRef::new(AnchorPoint::new(
            ForestTime::from_str("2026-06-01T00:00:00.000000Z").unwrap(),
            Anchor::new(vec![(
                CELL_EVID,
                1,
                Digest32::derive("test/bd171", b"replay-head"),
            )])
            .unwrap(),
            None,
        )),
    }
}

fn real_world() -> WorldKind {
    WorldKind::Real {
        tenant: TenantId::new("tenant-alpha").unwrap(),
    }
}

fn human(person: &str, role: &str) -> Principal {
    Principal::Human {
        person: PersonId::new(person).unwrap(),
        role: RoleId::new(role).unwrap(),
    }
}

fn agent(program: &str) -> Principal {
    Principal::Agent {
        program: program.to_owned(),
        model: "claude-opus".to_owned(),
        version: "1.0".to_owned(),
        session: SessionId::new("sess-1").unwrap(),
    }
}

fn standard_validity() -> GrowthValidity {
    let mut regimes = BTreeSet::new();
    regimes.insert("fs1:loblolly-planted-coastal-plain".to_owned());
    let mut climate = BTreeSet::new();
    climate.insert("gulf-south-humid".to_owned());
    GrowthValidity {
        site_index: Interval::new(50.0, 90.0).unwrap(),
        age_y: Interval::new(0.0, 40.0).unwrap(),
        dbh_in_max: 24.0,
        ba_ft2_ac: Interval::new(0.0, 180.0).unwrap(),
        sdi_max: 450.0,
        release: ReleaseSupport::new(
            vec![(20, 10), (30, 15), (50, 25)],
            Digest32::derive("test/bd171", b"release-fit"),
        )
        .unwrap(),
        regimes: RegimeClassSet(regimes),
        climate: ClimateClassSet(climate),
        support: SupportRef(Digest32::derive("test/bd171", b"support")),
    }
}

fn in_box_metrics() -> StandMetrics {
    StandMetrics {
        site_index_ft: Known::Is(70.0),
        age_y: Some(12),
        max_dbh_in: 10.5,
        ba_ft2_ac: 95.0,
        sdi: 260.0,
        regime_class: "fs1:loblolly-planted-coastal-plain".to_owned(),
        climate_class: "gulf-south-humid".to_owned(),
    }
}

fn in_box_stand(dose: Option<QtyValue>) -> StandFacts {
    StandFacts {
        metrics: in_box_metrics(),
        removal: None,
        active_member: Some(MemberId::new("m-fia-sn").unwrap()),
        supports_counterfactual_covariates: true,
        dose,
        planting_entries: Vec::new(),
        years_since_treatment: 2,
        prior_applications: Vec::new(),
    }
}

struct EntrySpec {
    treatment: TreatmentKind,
    target: ResponseTarget,
    dose: Option<QtyValue>,
    form: ResponseForm,
    band: Interval,
    duration_y: u16,
    evidence: EvidenceClass,
    lineage: CardLineage,
    species_groups: Vec<SpeciesGroupDef>,
}

fn make_entry(spec: EntrySpec) -> ResponseCardEntry {
    let card = ResponseCard::new(
        spec.treatment,
        spec.target,
        spec.dose,
        InteractionRule::AdditiveBand,
        spec.form,
        spec.band,
        spec.duration_y,
        None,
        standard_validity(),
        SourceRef(Digest32::derive(
            "test/bd171/fixture",
            spec.treatment.as_str().as_bytes(),
        )),
        spec.evidence,
        None,
    )
    .unwrap();
    ResponseCardEnvelope::new(card, spec.lineage, spec.species_groups)
        .unwrap()
        .into_entry()
        .unwrap()
}

fn verify_fs1_treatment_card(
    treatment: TreatmentKind,
    dose: Option<QtyValue>,
    form: ResponseForm,
    band: Interval,
    expected_central: ResponseInput,
) {
    let entry = make_entry(EntrySpec {
        treatment,
        target: ResponseTarget::TotalEffect,
        dose: dose.clone(),
        form,
        band,
        duration_y: 8,
        evidence: EvidenceClass::Assumed,
        lineage: CardLineage::Assumed,
        species_groups: Vec::new(),
    });
    let cards = CardSet::new(vec![entry]).unwrap();
    let stand = in_box_stand(dose);

    // 1. In-box stand in Sim gets the card and expected central response input.
    let choice = applicable_card(treatment, &stand, &sim_world(), &cards).unwrap();
    assert_eq!(choice.evidence, EvidenceClass::Assumed);
    assert!(choice.contrasts_indeterminate);
    assert_eq!(choice.central_input, expected_central);

    // 2. Out-of-box along each GrowthValidity axis refuses 143.
    let mut bad_si = stand.clone();
    bad_si.metrics.site_index_ft = Known::Is(105.0);
    assert_eq!(
        applicable_card(treatment, &bad_si, &sim_world(), &cards)
            .unwrap_err()
            .code(),
        REF_143
    );

    let mut bad_age = stand.clone();
    bad_age.metrics.age_y = Some(55);
    assert_eq!(
        applicable_card(treatment, &bad_age, &sim_world(), &cards)
            .unwrap_err()
            .code(),
        REF_143
    );

    let mut bad_dbh = stand.clone();
    bad_dbh.metrics.max_dbh_in = 30.0;
    assert_eq!(
        applicable_card(treatment, &bad_dbh, &sim_world(), &cards)
            .unwrap_err()
            .code(),
        REF_143
    );

    let mut bad_ba = stand.clone();
    bad_ba.metrics.ba_ft2_ac = 220.0;
    assert_eq!(
        applicable_card(treatment, &bad_ba, &sim_world(), &cards)
            .unwrap_err()
            .code(),
        REF_143
    );

    let mut bad_sdi = stand.clone();
    bad_sdi.metrics.sdi = 500.0;
    assert_eq!(
        applicable_card(treatment, &bad_sdi, &sim_world(), &cards)
            .unwrap_err()
            .code(),
        REF_143
    );

    let mut bad_climate = stand.clone();
    bad_climate.metrics.climate_class = "arid-west".to_owned();
    assert_eq!(
        applicable_card(treatment, &bad_climate, &sim_world(), &cards)
            .unwrap_err()
            .code(),
        REF_143
    );

    // 3. No card for stand type refuses 143.
    let mut wrong_type = stand.clone();
    wrong_type.metrics.regime_class = "fs2:coastal-douglas-fir".to_owned();
    let err = applicable_card(treatment, &wrong_type, &sim_world(), &cards).unwrap_err();
    assert_eq!(err.code(), REF_143);
    assert_eq!(err.exit().0, 3);

    // 4. Assumed card is Sim-only: Shadow / Replay / Real refuse 143.
    assert_eq!(
        applicable_card(treatment, &stand, &shadow_world(), &cards)
            .unwrap_err()
            .code(),
        REF_143
    );
    assert_eq!(
        applicable_card(treatment, &stand, &replay_world(), &cards)
            .unwrap_err()
            .code(),
        REF_143
    );
    assert_eq!(
        applicable_card(treatment, &stand, &real_world(), &cards)
            .unwrap_err()
            .code(),
        REF_143
    );
}

#[test]
fn response_card_site_prep() {
    verify_fs1_treatment_card(
        TreatmentKind::SitePrep,
        None,
        ResponseForm::SiteIndexShift(3.5),
        Interval::new(1.5, 5.5).unwrap(),
        ResponseInput::SiteIndexShift(3.5),
    );
}

#[test]
fn response_card_herbicide() {
    verify_fs1_treatment_card(
        TreatmentKind::Herbicide,
        None,
        ResponseForm::DdsMultiplierPath(vec![(0, 1.25), (4, 1.15)]),
        Interval::new(1.05, 1.35).unwrap(),
        ResponseInput::DdsMultiplier(f64::from(1.25_f32) + 0.5 * (f64::from(1.15_f32) - f64::from(1.25_f32))),
    );
}

#[test]
fn response_card_fertilize_np() {
    verify_fs1_treatment_card(
        TreatmentKind::FertilizeNP,
        Some(qty(200.0, UNIT_LB_PER_ACRE)),
        ResponseForm::DdsMultiplierPath(vec![(0, 1.25), (4, 1.0)]),
        Interval::new(1.05, 1.35).unwrap(),
        ResponseInput::DdsMultiplier(1.125),
    );
}

#[test]
fn response_card_genetics() {
    verify_fs1_treatment_card(
        TreatmentKind::Genetics,
        None,
        ResponseForm::HtMultiplierPath(vec![(0, 1.125), (8, 1.125)]),
        Interval::new(1.0, 1.25).unwrap(),
        ResponseInput::HtMultiplier(1.125),
    );
}

#[test]
fn response_card_planting_density() {
    verify_fs1_treatment_card(
        TreatmentKind::PlantingDensity,
        Some(qty(600.0, FIA_UNIT_TREES_PER_ACRE)),
        ResponseForm::MaxDensityShift(25.0),
        Interval::new(0.0, 50.0).unwrap(),
        ResponseInput::MaxDensityShift(25.0),
    );
}

#[test]
fn assumed_card_sim_only() {
    let assumed = make_entry(EntrySpec {
        treatment: TreatmentKind::Genetics,
        target: ResponseTarget::TotalEffect,
        dose: None,
        form: ResponseForm::HtMultiplierPath(vec![(0, 1.1), (6, 1.1)]),
        band: Interval::new(1.0, 1.2).unwrap(),
        duration_y: 10,
        evidence: EvidenceClass::Assumed,
        lineage: CardLineage::Assumed,
        species_groups: Vec::new(),
    });
    let cards = CardSet::new(vec![assumed]).unwrap();
    let stand = in_box_stand(None);

    let sim_ok = applicable_card(TreatmentKind::Genetics, &stand, &sim_world(), &cards).unwrap();
    assert_eq!(sim_ok.evidence, EvidenceClass::Assumed);
    assert!(sim_ok.contrasts_indeterminate);

    let err_shadow =
        applicable_card(TreatmentKind::Genetics, &stand, &shadow_world(), &cards).unwrap_err();
    assert_eq!(err_shadow.code(), REF_143);
    assert_eq!(err_shadow.exit().0, 3);

    // An Assertion draft is not applicable in Replay, Shadow, Real, or Sim.
    let draft = make_entry(EntrySpec {
        treatment: TreatmentKind::Genetics,
        target: ResponseTarget::TotalEffect,
        dose: None,
        form: ResponseForm::HtMultiplierPath(vec![(0, 1.1), (6, 1.1)]),
        band: Interval::new(1.0, 1.2).unwrap(),
        duration_y: 10,
        evidence: EvidenceClass::Assertion,
        lineage: CardLineage::Assertion,
        species_groups: Vec::new(),
    });
    let draft_set = CardSet::new(vec![draft]).unwrap();
    for w in [sim_world(), replay_world(), shadow_world(), real_world()] {
        assert_eq!(
            applicable_card(TreatmentKind::Genetics, &stand, &w, &draft_set)
                .unwrap_err()
                .code(),
            REF_143
        );
    }
}

#[test]
fn stand_type_class_key_coverage() {
    let entry = make_entry(EntrySpec {
        treatment: TreatmentKind::SitePrep,
        target: ResponseTarget::TotalEffect,
        dose: None,
        form: ResponseForm::SiteIndexShift(2.0),
        band: Interval::new(0.5, 3.5).unwrap(),
        duration_y: 10,
        evidence: EvidenceClass::Assumed,
        lineage: CardLineage::Assumed,
        species_groups: Vec::new(),
    });
    let cards = CardSet::new(vec![entry]).unwrap();
    let stand = in_box_stand(None);
    assert!(applicable_card(TreatmentKind::SitePrep, &stand, &sim_world(), &cards).is_ok());

    // Key differing by one character refuses 143.
    let mut off_by_one = stand.clone();
    off_by_one.metrics.regime_class = "fs1:loblolly-planted-coastal-plaiN".to_owned();
    assert_eq!(
        applicable_card(TreatmentKind::SitePrep, &off_by_one, &sim_world(), &cards)
            .unwrap_err()
            .code(),
        REF_143
    );

    // Exact key but outside box at treatment date refuses 143.
    let mut out_of_box = stand;
    out_of_box.metrics.ba_ft2_ac = 210.0;
    assert_eq!(
        applicable_card(TreatmentKind::SitePrep, &out_of_box, &sim_world(), &cards)
            .unwrap_err()
            .code(),
        REF_143
    );
}

#[test]
fn dose_unit_mismatch_refuses_109() {
    let fert = make_entry(EntrySpec {
        treatment: TreatmentKind::FertilizeNP,
        target: ResponseTarget::TotalEffect,
        dose: Some(qty(200.0, UNIT_LB_PER_ACRE)),
        form: ResponseForm::DdsMultiplierPath(vec![(0, 1.2), (4, 1.0)]),
        band: Interval::new(1.0, 1.3).unwrap(),
        duration_y: 6,
        evidence: EvidenceClass::Assumed,
        lineage: CardLineage::Assumed,
        species_groups: Vec::new(),
    });
    let undosed = make_entry(EntrySpec {
        treatment: TreatmentKind::SitePrep,
        target: ResponseTarget::TotalEffect,
        dose: None,
        form: ResponseForm::SiteIndexShift(2.0),
        band: Interval::new(0.0, 4.0).unwrap(),
        duration_y: 6,
        evidence: EvidenceClass::Assumed,
        lineage: CardLineage::Assumed,
        species_groups: Vec::new(),
    });
    let cards = CardSet::new(vec![fert, undosed]).unwrap();

    // Wrong dose unit (trees/ac instead of lb/ac) refuses 109.
    let bad_unit = in_box_stand(Some(qty(200.0, FIA_UNIT_TREES_PER_ACRE)));
    let err =
        applicable_card(TreatmentKind::FertilizeNP, &bad_unit, &sim_world(), &cards).unwrap_err();
    assert_eq!(err.code(), REF_109);
    assert_eq!(err.exit().0, 3);

    // None does not match a dosed card -> 109; Some does not match a None card -> 109.
    let none_for_dosed = in_box_stand(None);
    assert_eq!(
        applicable_card(TreatmentKind::FertilizeNP, &none_for_dosed, &sim_world(), &cards)
            .unwrap_err()
            .code(),
        REF_109
    );
    let some_for_none = in_box_stand(Some(qty(10.0, UNIT_LB_PER_ACRE)));
    assert_eq!(
        applicable_card(TreatmentKind::SitePrep, &some_for_none, &sim_world(), &cards)
            .unwrap_err()
            .code(),
        REF_109
    );
}

#[test]
fn response_path_interpolation() {
    let form = ResponseForm::DdsMultiplierPath(vec![(0u16, 1.2_f32), (4, 1.0_f32)]);
    let m2 = eval_multiplier_path(&form, 2, 6);
    assert!((m2 - 1.1).abs() < 1e-6, "got {m2}");

    // First point holds before first knot.
    let form_delayed = ResponseForm::HtMultiplierPath(vec![(2u16, 1.25_f32), (6, 1.0_f32)]);
    assert_eq!(eval_multiplier_path(&form_delayed, 0, 8), 1.25);
    assert_eq!(eval_multiplier_path(&form_delayed, 1, 8), 1.25);
    assert_eq!(eval_multiplier_path(&form_delayed, 4, 8), 1.125);

    // Exact 1.0 from t = duration_y onward.
    assert_eq!(
        eval_multiplier_path(&form_delayed, 8, 8).to_bits(),
        1.0_f64.to_bits()
    );
    assert_eq!(
        eval_multiplier_path(&form_delayed, 20, 8).to_bits(),
        1.0_f64.to_bits()
    );
}

#[test]
fn response_card_age_from_cohorts() {
    // Earliest live Planted/Natural cohort is 2012; Ingrowth from 2005 is excluded.
    let cohorts = [
        CohortSummary {
            origin: CohortOrigin::Ingrowth,
            cohort_year: 2005,
            live_tpa: qty(80.0, FIA_UNIT_TREES_PER_ACRE),
        },
        CohortSummary {
            origin: CohortOrigin::Planted,
            cohort_year: 2012,
            live_tpa: qty(450.0, FIA_UNIT_TREES_PER_ACRE),
        },
        CohortSummary {
            origin: CohortOrigin::Natural,
            cohort_year: 2015,
            live_tpa: qty(50.0, FIA_UNIT_TREES_PER_ACRE),
        },
        // Zero-tpa dead cohort from 2000 is not live and excluded.
        CohortSummary {
            origin: CohortOrigin::Planted,
            cohort_year: 2000,
            live_tpa: qty(0.0, FIA_UNIT_TREES_PER_ACRE),
        },
    ];
    assert_eq!(stand_age_from_cohorts(2026, &cohorts), Some(14));

    // Ingrowth-only list -> None -> out of box on age_y -> refuses 143.
    let ingrowth_only = [CohortSummary {
        origin: CohortOrigin::Ingrowth,
        cohort_year: 2010,
        live_tpa: qty(120.0, FIA_UNIT_TREES_PER_ACRE),
    }];
    assert_eq!(stand_age_from_cohorts(2026, &ingrowth_only), None);

    let entry = make_entry(EntrySpec {
        treatment: TreatmentKind::SitePrep,
        target: ResponseTarget::TotalEffect,
        dose: None,
        form: ResponseForm::SiteIndexShift(2.0),
        band: Interval::new(0.0, 4.0).unwrap(),
        duration_y: 8,
        evidence: EvidenceClass::Assumed,
        lineage: CardLineage::Assumed,
        species_groups: Vec::new(),
    });
    let cards = CardSet::new(vec![entry]).unwrap();
    let mut stand = in_box_stand(None);
    stand.metrics.age_y = stand_age_from_cohorts(2026, &ingrowth_only);
    assert_eq!(
        applicable_card(TreatmentKind::SitePrep, &stand, &sim_world(), &cards)
            .unwrap_err()
            .code(),
        REF_143
    );

    // Reineke SDI check: 400 TPA at QMD 10 in -> exact 400.
    let sdi = reineke_sdi(
        &qty(400.0, FIA_UNIT_TREES_PER_ACRE),
        &qty(10.0, FIA_UNIT_INCHES),
    )
    .unwrap();
    assert!((sdi.v - 400.0).abs() < 1e-12);
}

#[test]
fn stand_level_metric_pairing() {
    let valid_cases = [
        (
            ResponseForm::DdsMultiplierPath(vec![(0, 1.1)]),
            Some(StandResponseMetric::BaIncrementRatio),
        ),
        (
            ResponseForm::HtMultiplierPath(vec![(0, 1.05)]),
            Some(StandResponseMetric::TopHeightRatio),
        ),
        (
            ResponseForm::SiteIndexShift(2.0),
            Some(StandResponseMetric::TopHeightRatio),
        ),
        (
            ResponseForm::SurvivalShift(-0.02),
            Some(StandResponseMetric::SurvivingTpaRatio),
        ),
        (
            ResponseForm::MaxDensityShift(15.0),
            Some(StandResponseMetric::SdiMaxRatio),
        ),
        (
            ResponseForm::WoodQualityShift {
                density_rel: 0.95,
                taper_rel: 1.05,
                branch_index: 1.1,
            },
            None,
        ),
    ];

    for (form, metric) in valid_cases {
        let sl = metric.map(|m| StandLevelResponse {
            metric: m,
            band: Interval::new(0.9, 1.2).unwrap(),
        });
        let card = ResponseCard::new(
            TreatmentKind::SitePrep,
            ResponseTarget::TotalEffect,
            None,
            InteractionRule::AdditiveBand,
            form,
            Interval::new(0.9, 1.2).unwrap(),
            5,
            None,
            standard_validity(),
            SourceRef(Digest32::derive("test/bd171", b"sl-valid")),
            EvidenceClass::Assumed,
            sl,
        )
        .unwrap();
        let bytes = card.to_p8_bytes().unwrap();
        assert_eq!(ResponseCard::from_p8_bytes(&bytes).unwrap(), card);
    }

    // WoodQualityShift with Some refuses 218.
    let bad_wq = ResponseCard::new(
        TreatmentKind::FertilizeNP,
        ResponseTarget::TotalEffect,
        None,
        InteractionRule::AdditiveBand,
        ResponseForm::WoodQualityShift {
            density_rel: 0.92,
            taper_rel: 1.08,
            branch_index: 1.15,
        },
        Interval::new(0.9, 1.1).unwrap(),
        5,
        None,
        standard_validity(),
        SourceRef(Digest32::derive("test/bd171", b"sl-bad-wq")),
        EvidenceClass::Assumed,
        Some(StandLevelResponse {
            metric: StandResponseMetric::BaIncrementRatio,
            band: Interval::new(0.9, 1.1).unwrap(),
        }),
    )
    .unwrap_err();
    assert_eq!(bad_wq.code(), REF_218);

    // SurvivalShift with TopHeightRatio refuses 218.
    let bad_surv = ResponseCard::new(
        TreatmentKind::Herbicide,
        ResponseTarget::TotalEffect,
        None,
        InteractionRule::AdditiveBand,
        ResponseForm::SurvivalShift(-0.05),
        Interval::new(-0.1, 0.0).unwrap(),
        5,
        None,
        standard_validity(),
        SourceRef(Digest32::derive("test/bd171", b"sl-bad-surv")),
        EvidenceClass::Assumed,
        Some(StandLevelResponse {
            metric: StandResponseMetric::TopHeightRatio,
            band: Interval::new(0.9, 1.0).unwrap(),
        }),
    )
    .unwrap_err();
    assert_eq!(bad_surv.code(), REF_218);
}

#[test]
fn planting_dose_group_sum() {
    let groups = [SpeciesGroupDef {
        name: "pines".to_owned(),
        species: vec![SpeciesCode(111), SpeciesCode(131)],
    }];
    let entries = [
        PlantingEntry {
            species: Some(SpeciesCode(131)),
            tpa: qty(500.0, FIA_UNIT_TREES_PER_ACRE),
        },
        PlantingEntry {
            species: Some(SpeciesCode(111)),
            tpa: qty(100.0, FIA_UNIT_TREES_PER_ACRE),
        },
        PlantingEntry {
            species: Some(SpeciesCode(121)),
            tpa: qty(50.0, FIA_UNIT_TREES_PER_ACRE),
        },
    ];
    let resolved = resolve_planting_doses(&entries, &groups).unwrap();
    assert_eq!(resolved.len(), 1);
    assert_eq!(resolved[0].0.as_deref(), Some("pines"));
    assert_eq!(resolved[0].1.v, 600.0);
    assert_eq!(resolved[0].1.unit, FIA_UNIT_TREES_PER_ACRE);

    // Card with dose = 600 trees/ac matches via applicable_card.
    let card_entry = make_entry(EntrySpec {
        treatment: TreatmentKind::PlantingDensity,
        target: ResponseTarget::TotalEffect,
        dose: Some(qty(600.0, FIA_UNIT_TREES_PER_ACRE)),
        form: ResponseForm::MaxDensityShift(20.0),
        band: Interval::new(0.0, 40.0).unwrap(),
        duration_y: 10,
        evidence: EvidenceClass::Assumed,
        lineage: CardLineage::Assumed,
        species_groups: groups.to_vec(),
    });
    let cards = CardSet::new(vec![card_entry]).unwrap();
    let mut stand = in_box_stand(None);
    stand.planting_entries = entries.to_vec();
    let choice = applicable_card(TreatmentKind::PlantingDensity, &stand, &sim_world(), &cards)
        .unwrap();
    assert_eq!(choice.planting_group_doses[0].1.v, 600.0);
}

#[test]
fn planting_dose_ungrouped_total() {
    let entries = [
        PlantingEntry {
            species: Some(SpeciesCode(131)),
            tpa: qty(500.0, FIA_UNIT_TREES_PER_ACRE),
        },
        PlantingEntry {
            species: None,
            tpa: qty(300.0, FIA_UNIT_TREES_PER_ACRE),
        },
    ];
    let resolved = resolve_planting_doses(&entries, &[]).unwrap();
    assert_eq!(resolved.len(), 1);
    assert_eq!(resolved[0].0, None);
    assert_eq!(resolved[0].1.v, 800.0);
}

#[test]
fn planting_dose_none_never_grouped() {
    let groups = [SpeciesGroupDef {
        name: "pines".to_owned(),
        species: vec![SpeciesCode(111), SpeciesCode(131)],
    }];
    let entries = [PlantingEntry {
        species: None,
        tpa: qty(300.0, FIA_UNIT_TREES_PER_ACRE),
    }];
    let grouped = resolve_planting_doses(&entries, &groups).unwrap();
    assert_eq!(grouped.len(), 1);
    assert_eq!(grouped[0].0.as_deref(), Some("pines"));
    assert_eq!(grouped[0].1.v, 0.0);

    let ungrouped = resolve_planting_doses(&entries, &[]).unwrap();
    assert_eq!(ungrouped.len(), 1);
    assert_eq!(ungrouped[0].0, None);
    assert_eq!(ungrouped[0].1.v, 300.0);
}

#[test]
fn response_card_neutral_is_identity() {
    let mult_card = ResponseCard::new(
        TreatmentKind::Herbicide,
        ResponseTarget::TotalEffect,
        None,
        InteractionRule::AdditiveBand,
        ResponseForm::DdsMultiplierPath(vec![(0, 1.0), (5, 1.0)]),
        Interval::new(1.0, 1.2).unwrap(),
        5,
        None,
        standard_validity(),
        SourceRef(Digest32::derive("test/bd171", b"neutral-mult")),
        EvidenceClass::Assumed,
        None,
    )
    .unwrap();
    let at_zero = eval_response_input(&mult_card, 1, Some(Ratio::new(0, 1).unwrap()), false).unwrap();
    assert!(at_zero.is_neutral());
    assert_eq!(at_zero, ResponseInput::neutral_for(&mult_card.form));
    if let ResponseInput::DdsMultiplier(v) = at_zero {
        assert_eq!(v.to_bits(), 1.0_f64.to_bits());
    } else {
        panic!("expected DdsMultiplier");
    }

    let shift_card = ResponseCard::new(
        TreatmentKind::SitePrep,
        ResponseTarget::TotalEffect,
        None,
        InteractionRule::AdditiveBand,
        ResponseForm::SiteIndexShift(0.0),
        Interval::new(0.0, 3.0).unwrap(),
        5,
        None,
        standard_validity(),
        SourceRef(Digest32::derive("test/bd171", b"neutral-shift")),
        EvidenceClass::Assumed,
        None,
    )
    .unwrap();
    let shift_neutral =
        eval_response_input(&shift_card, 1, Some(Ratio::new(0, 1).unwrap()), false).unwrap();
    assert!(shift_neutral.is_neutral());
    if let ResponseInput::SiteIndexShift(v) = shift_neutral {
        assert_eq!(v.to_bits(), 0.0_f64.to_bits());
    } else {
        panic!("expected SiteIndexShift");
    }
}

#[test]
fn response_card_thin_prune_release_band() {
    let m_fia = MemberId::new("m-fia-sn").unwrap();
    let thin_entry = make_entry(EntrySpec {
        treatment: TreatmentKind::Thin,
        target: ResponseTarget::ResidualOverReference {
            ref_model: m_fia.clone(),
        },
        dose: None,
        form: ResponseForm::DdsMultiplierPath(vec![(0, 1.1), (5, 1.0)]),
        band: Interval::new(1.0, 1.2).unwrap(),
        duration_y: 6,
        evidence: EvidenceClass::Assumed,
        lineage: CardLineage::Assumed,
        species_groups: Vec::new(),
    });
    let prune_entry = make_entry(EntrySpec {
        treatment: TreatmentKind::Prune,
        target: ResponseTarget::ResidualOverReference { ref_model: m_fia },
        dose: None,
        form: ResponseForm::HtMultiplierPath(vec![(0, 1.0), (5, 1.0)]),
        band: Interval::new(0.95, 1.05).unwrap(),
        duration_y: 6,
        evidence: EvidenceClass::Assumed,
        lineage: CardLineage::Assumed,
        species_groups: Vec::new(),
    });
    let cards = CardSet::new(vec![thin_entry, prune_entry]).unwrap();

    // In-box removal cell (120 - 70 = 50, 60 - 35 = 25) -> (50, 25) in ReleaseSupport.
    let mut stand = in_box_stand(None);
    stand.removal = Some((
        EffectiveDensity {
            ba_ft2_ac: 120.0,
            pbal_ft2_ac: 60.0,
        },
        EffectiveDensity {
            ba_ft2_ac: 70.0,
            pbal_ft2_ac: 35.0,
        },
    ));
    let thin_choice = applicable_card(TreatmentKind::Thin, &stand, &sim_world(), &cards).unwrap();
    assert!(thin_choice.release_band_only);
    let prune_choice = applicable_card(TreatmentKind::Prune, &stand, &sim_world(), &cards).unwrap();
    assert!(prune_choice.release_band_only);

    // Out-of-box removal cell (120 -> 20 => dBA = 100, not in bins) refuses 143.
    stand.removal = Some((
        EffectiveDensity {
            ba_ft2_ac: 120.0,
            pbal_ft2_ac: 60.0,
        },
        EffectiveDensity {
            ba_ft2_ac: 20.0,
            pbal_ft2_ac: 5.0,
        },
    ));
    assert_eq!(
        applicable_card(TreatmentKind::Thin, &stand, &sim_world(), &cards)
            .unwrap_err()
            .code(),
        REF_143
    );
}

#[test]
fn response_card_thinning_foil_no_double_count() {
    let ref_model = MemberId::new("toy-release-model").unwrap();
    let other_model = MemberId::new("other-growth-model").unwrap();
    let endogenous_release = qty(1.3, UNIT_DIMENSIONLESS);

    // TotalEffect x1.3 over endogenous x1.3 gives 1.3 (counterfactual BA/PBAL), never 1.69.
    let total_card = ResponseCard::new(
        TreatmentKind::Thin,
        ResponseTarget::TotalEffect,
        None,
        InteractionRule::AdditiveBand,
        ResponseForm::DdsMultiplierPath(vec![(0, 1.3), (5, 1.3)]),
        Interval::new(1.1, 1.4).unwrap(),
        6,
        None,
        standard_validity(),
        SourceRef(Digest32::derive("test/bd171", b"thin-total")),
        EvidenceClass::Assumed,
        None,
    )
    .unwrap();
    let total_res =
        apply_thinning_response(&endogenous_release, &total_card, 1, &ref_model, true).unwrap();
    assert!((total_res.v - 1.3).abs() < 1e-6, "got {}", total_res.v);
    assert!((total_res.v - 1.69).abs() > 0.3);

    // TotalEffect on a member that cannot take counterfactual covariates refuses 143.
    assert_eq!(
        apply_thinning_response(&endogenous_release, &total_card, 1, &ref_model, false)
            .unwrap_err()
            .code(),
        REF_143
    );

    // ResidualOverReference x1.1 over ref_model's x1.3 gives 1.43.
    let resid_card = ResponseCard::new(
        TreatmentKind::Thin,
        ResponseTarget::ResidualOverReference {
            ref_model: ref_model.clone(),
        },
        None,
        InteractionRule::AdditiveBand,
        ResponseForm::DdsMultiplierPath(vec![(0, 1.1), (5, 1.1)]),
        Interval::new(1.0, 1.2).unwrap(),
        6,
        None,
        standard_validity(),
        SourceRef(Digest32::derive("test/bd171", b"thin-resid")),
        EvidenceClass::Assumed,
        None,
    )
    .unwrap();
    let resid_res =
        apply_thinning_response(&endogenous_release, &resid_card, 1, &ref_model, false).unwrap();
    assert!((resid_res.v - 1.43).abs() < 1e-6, "got {}", resid_res.v);

    // Same ResidualOverReference card on a non-ref_model member refuses 143.
    assert_eq!(
        apply_thinning_response(&endogenous_release, &resid_card, 1, &other_model, true)
            .unwrap_err()
            .code(),
        REF_143
    );
}

#[test]
fn response_card_interaction_never_multiplies() {
    let card_a_add = ActiveCardApplication {
        treatment: TreatmentKind::FertilizeNP,
        rule: InteractionRule::AdditiveBand,
        multiplier: qty(1.2, UNIT_DIMENSIONLESS),
        band: Interval::new(1.1, 1.3).unwrap(),
        elapsed_y: 1,
        duration_y: 6,
        evidence: EvidenceClass::Elicited,
        survival_shift: None,
        quality_shift: None,
    };
    let card_b_add = ActiveCardApplication {
        treatment: TreatmentKind::Herbicide,
        rule: InteractionRule::AdditiveBand,
        multiplier: qty(1.1, UNIT_DIMENSIONLESS),
        band: Interval::new(1.05, 1.15).unwrap(),
        elapsed_y: 1,
        duration_y: 6,
        evidence: EvidenceClass::Elicited,
        survival_shift: None,
        quality_shift: None,
    };

    // AdditiveBand: 1.2 + 1.1 -> 1.3; bands [1.1, 1.3] + [1.05, 1.15] -> [1.15, 1.45].
    let add = combine_responses(&[card_a_add.clone(), card_b_add.clone()]).unwrap();
    assert_eq!(add.rule_applied, ResolvedInteraction::AdditiveBand);
    assert!((add.central_multiplier.unwrap() - 1.3).abs() < 1e-12);
    assert!((add.band.lo() - 1.15).abs() < 1e-12);
    assert!((add.band.hi() - 1.45).abs() < 1e-12);
    assert!(!add.contrasts_indeterminate);

    // UnidentifiedBand: 1.2 and 1.1 -> hull [1.1, 1.32], no bare product central point,
    // contrasts Indeterminate.
    let mut card_a_unid = card_a_add;
    card_a_unid.rule = InteractionRule::UnidentifiedBand;
    let mut card_b_unid = card_b_add;
    card_b_unid.rule = InteractionRule::UnidentifiedBand;
    let unid = combine_responses(&[card_a_unid, card_b_unid]).unwrap();
    assert_eq!(unid.rule_applied, ResolvedInteraction::UnidentifiedBand);
    assert_eq!(unid.central_multiplier, None);
    assert!((unid.central_envelope.lo() - 1.1).abs() < 1e-12);
    assert!((unid.central_envelope.hi() - 1.32).abs() < 1e-12);
    assert!(unid.contrasts_indeterminate);
}

#[test]
fn response_card_factorial_holdout() {
    // 2x2 factorial (FertilizeNP x Herbicide) with Haywood-style adverse survival interaction.
    let joint = ActiveCardApplication {
        treatment: TreatmentKind::FertilizeNP,
        rule: InteractionRule::JointCalibrated {
            combo: vec![TreatmentKind::FertilizeNP, TreatmentKind::Herbicide],
        },
        multiplier: qty(1.25, UNIT_DIMENSIONLESS),
        band: Interval::new(1.15, 1.35).unwrap(),
        elapsed_y: 2,
        duration_y: 8,
        evidence: EvidenceClass::ModelledCalibrated,
        survival_shift: Some(qty(-0.04, UNIT_DIMENSIONLESS)),
        quality_shift: None,
    };
    let herb = ActiveCardApplication {
        treatment: TreatmentKind::Herbicide,
        rule: InteractionRule::AdditiveBand,
        multiplier: qty(1.15, UNIT_DIMENSIONLESS),
        band: Interval::new(1.05, 1.25).unwrap(),
        elapsed_y: 2,
        duration_y: 8,
        evidence: EvidenceClass::ModelledCalibrated,
        survival_shift: Some(qty(-0.01, UNIT_DIMENSIONLESS)),
        quality_shift: None,
    };

    // Exact {A, B} uses JointCalibrated x1.25 and carries the adverse survival interaction.
    let ab = combine_responses(&[joint.clone(), herb.clone()]).unwrap();
    assert_eq!(ab.rule_applied, ResolvedInteraction::JointCalibrated);
    assert!((ab.central_multiplier.unwrap() - 1.25).abs() < 1e-12);
    assert!((ab.survival_shift - (-0.04)).abs() < 1e-12);
    assert!(!ab.contrasts_indeterminate);

    // Held-out {A, B, C} (adding SitePrep) falls back to UnidentifiedBand with Indeterminate contrasts.
    let site_prep = ActiveCardApplication {
        treatment: TreatmentKind::SitePrep,
        rule: InteractionRule::AdditiveBand,
        multiplier: qty(1.10, UNIT_DIMENSIONLESS),
        band: Interval::new(1.0, 1.2).unwrap(),
        elapsed_y: 2,
        duration_y: 8,
        evidence: EvidenceClass::ModelledCalibrated,
        survival_shift: None,
        quality_shift: None,
    };
    let abc = combine_responses(&[joint, herb, site_prep]).unwrap();
    assert_eq!(abc.rule_applied, ResolvedInteraction::UnidentifiedBand);
    assert_eq!(abc.central_multiplier, None);
    assert!(abc.contrasts_indeterminate);
}

#[test]
fn response_card_repeated_dose_saturation() {
    let first_active = ActiveCardApplication {
        treatment: TreatmentKind::FertilizeNP,
        rule: InteractionRule::AdditiveBand,
        multiplier: qty(1.2, UNIT_DIMENSIONLESS),
        band: Interval::new(1.1, 1.3).unwrap(),
        elapsed_y: 3,
        duration_y: 6,
        evidence: EvidenceClass::Elicited,
        survival_shift: None,
        quality_shift: None,
    };
    let repeat_within = ActiveCardApplication {
        treatment: TreatmentKind::FertilizeNP,
        rule: InteractionRule::AdditiveBand,
        multiplier: qty(1.2, UNIT_DIMENSIONLESS),
        band: Interval::new(1.1, 1.3).unwrap(),
        elapsed_y: 0,
        duration_y: 6,
        evidence: EvidenceClass::Elicited,
        survival_shift: None,
        quality_shift: None,
    };
    // Repeat within duration_y adds zero response (stays 1.2, not 1.4).
    let sat = combine_responses(&[first_active, repeat_within.clone()]).unwrap();
    assert_eq!(sat.saturated_repeats, vec![TreatmentKind::FertilizeNP]);
    assert!((sat.central_multiplier.unwrap() - 1.2).abs() < 1e-12);

    // Repeat after duration_y (elapsed_y = 6 >= 6) starts a new active path.
    let expired_prior = ActiveCardApplication {
        treatment: TreatmentKind::FertilizeNP,
        rule: InteractionRule::AdditiveBand,
        multiplier: qty(1.2, UNIT_DIMENSIONLESS),
        band: Interval::new(1.1, 1.3).unwrap(),
        elapsed_y: 6,
        duration_y: 6,
        evidence: EvidenceClass::Elicited,
        survival_shift: None,
        quality_shift: None,
    };
    let fresh = combine_responses(&[expired_prior, repeat_within]).unwrap();
    assert!(fresh.saturated_repeats.is_empty());
    assert!((fresh.central_multiplier.unwrap() - 1.2).abs() < 1e-12);

    // Also verify applicable_card flags saturated_by_prior and emits neutral input.
    let fert = make_entry(EntrySpec {
        treatment: TreatmentKind::FertilizeNP,
        target: ResponseTarget::TotalEffect,
        dose: Some(qty(200.0, UNIT_LB_PER_ACRE)),
        form: ResponseForm::DdsMultiplierPath(vec![(0, 1.25), (6, 1.0)]),
        band: Interval::new(1.1, 1.3).unwrap(),
        duration_y: 6,
        evidence: EvidenceClass::Assumed,
        lineage: CardLineage::Assumed,
        species_groups: Vec::new(),
    });
    let cards = CardSet::new(vec![fert]).unwrap();
    let mut stand = in_box_stand(Some(qty(200.0, UNIT_LB_PER_ACRE)));
    stand.prior_applications.push(PriorApplication {
        treatment: TreatmentKind::FertilizeNP,
        elapsed_y: 2,
        duration_y: 6,
    });
    let choice = applicable_card(TreatmentKind::FertilizeNP, &stand, &sim_world(), &cards).unwrap();
    assert!(choice.saturated_by_prior);
    assert!(choice.central_input.is_neutral());
}

#[test]
fn response_card_water_stressed_fertilization() {
    let fert = make_entry(EntrySpec {
        treatment: TreatmentKind::FertilizeNP,
        target: ResponseTarget::TotalEffect,
        dose: Some(qty(200.0, UNIT_LB_PER_ACRE)),
        form: ResponseForm::DdsMultiplierPath(vec![(0, 1.25), (6, 1.0)]),
        band: Interval::new(1.1, 1.35).unwrap(),
        duration_y: 6,
        evidence: EvidenceClass::Assumed,
        lineage: CardLineage::Assumed,
        species_groups: Vec::new(),
    });
    let cards = CardSet::new(vec![fert]).unwrap();
    let mut dry_stand = in_box_stand(Some(qty(200.0, UNIT_LB_PER_ACRE)));
    dry_stand.metrics.climate_class = "water-stressed-drought".to_owned();
    let err =
        applicable_card(TreatmentKind::FertilizeNP, &dry_stand, &sim_world(), &cards).unwrap_err();
    assert_eq!(err.code(), REF_143);
    assert_eq!(err.exit().0, 3);
}

#[test]
fn elicitation_protocols_registry_roundtrip() {
    let rows = decode_protocols_toml(REGISTRY_BYTES).unwrap();
    assert_eq!(rows.len(), 1);
    let row = &rows[0];
    assert_eq!(row.id.as_str(), M0_ELICIT_PROTOCOL_ID);
    assert_eq!(row.method, M0_ELICIT_METHOD);
    assert_eq!(row.min_experts, 3);
    assert_eq!(row.quantiles, vec!["0.05".to_owned(), "0.95".to_owned()]);
    assert_eq!(row.digest().unwrap().to_hex(), FS1_RESPONSE_V1_DIGEST_HEX);

    // P-8 canonical round-trip.
    let p8 = encode_protocols_canonical(&rows).unwrap();
    let decoded: Vec<ElicitationProtocol> = canonical::from_bytes(&p8).unwrap();
    assert_eq!(decoded, rows);

    // Unknown method refuses 218.
    let bad_method = br#"
[[protocol]]
id = "fs1-response-v1"
method = "bayesian-pooling"
min_experts = 3
quantiles = ["0.05", "0.95"]
"#;
    assert_eq!(decode_protocols_toml(bad_method).unwrap_err().code(), REF_218);

    // Duplicate ids refuse 218.
    let dup_id = br#"
[[protocol]]
id = "fs1-response-v1"
method = "individual-interval-hull"
min_experts = 3
quantiles = ["0.05", "0.95"]

[[protocol]]
id = "fs1-response-v1"
method = "individual-interval-hull"
min_experts = 3
quantiles = ["0.05", "0.95"]
"#;
    assert_eq!(decode_protocols_toml(dup_id).unwrap_err().code(), REF_218);

    // Unknown field refuses 218.
    let extra_field = br#"
[[protocol]]
id = "fs1-response-v1"
method = "individual-interval-hull"
min_experts = 3
quantiles = ["0.05", "0.95"]
extra = "nope"
"#;
    assert_eq!(decode_protocols_toml(extra_field).unwrap_err().code(), REF_218);

    // Excluded TOML form (inline table) refuses 527.
    let excluded_toml = br#"
protocol = [{ id = "fs1-response-v1", method = "individual-interval-hull", min_experts = 3, quantiles = ["0.05", "0.95"] }]
"#;
    assert_eq!(
        decode_protocols_toml(excluded_toml).unwrap_err().code(),
        REF_527
    );
}

#[test]
fn elicitation_record_digest() {
    let rec = ElicitationRecord {
        protocol: RuleId::new(M0_ELICIT_PROTOCOL_ID).unwrap(),
        elicitor: human("alice-maintainer", "growth-maintainer"),
        at: ForestTime::from_str("2026-06-01T00:00:00.000000Z").unwrap(),
        treatment: TreatmentKind::FertilizeNP,
        age_y: 4,
        dose: None,
        intervals: vec![
            (human("expert-1", "silviculturist"), 0.75, 1.25),
            (human("expert-2", "silviculturist"), 1.0, 1.5),
            (human("expert-3", "silviculturist"), 0.875, 1.375),
        ],
    };
    let bytes = rec.to_p8_bytes().unwrap();
    assert_eq!(ElicitationRecord::from_p8_bytes(&bytes).unwrap(), rec);

    let dig = rec.digest().unwrap();
    assert_eq!(
        dig.to_hex(),
        "03ba0f186f83bf4c69794b9d30a0c902f0861e5ea21e8685eec44cbbf1978e25"
    );
    assert_ne!(dig.to_hex(), FS1_RESPONSE_V1_DIGEST_HEX);
}

#[test]
fn human_elicitation_upgrades_to_elicited() {
    let protocols = decode_protocols_toml(REGISTRY_BYTES).unwrap();
    let base_card = ResponseCard::new(
        TreatmentKind::FertilizeNP,
        ResponseTarget::TotalEffect,
        Some(qty(200.0, UNIT_LB_PER_ACRE)),
        InteractionRule::AdditiveBand,
        ResponseForm::DdsMultiplierPath(vec![(0, 1.15), (4, 1.0)]),
        Interval::new(1.0, 1.2).unwrap(),
        6,
        None,
        standard_validity(),
        SourceRef(Digest32::derive("test/bd171", b"assumed-fert")),
        EvidenceClass::Assumed,
        None,
    )
    .unwrap();
    let rec = ElicitationRecord {
        protocol: RuleId::new(M0_ELICIT_PROTOCOL_ID).unwrap(),
        elicitor: human("alice-maintainer", "growth-maintainer"),
        at: ForestTime::from_str("2026-06-01T00:00:00.000000Z").unwrap(),
        treatment: TreatmentKind::FertilizeNP,
        age_y: 4,
        dose: Some(qty(200.0, UNIT_LB_PER_ACRE)),
        intervals: vec![
            (human("expert-1", "silviculturist"), 0.9, 1.2),
            (human("expert-2", "silviculturist"), 1.0, 1.3),
            (human("expert-3", "silviculturist"), 0.95, 1.25),
        ],
    };

    let upgraded = upgrade_card(&base_card, &rec, &protocols).unwrap();
    assert_eq!(upgraded.card.evidence, EvidenceClass::Elicited);
    assert_eq!(
        upgraded.lineage,
        CardLineage::Elicited {
            protocol: RuleId::new(M0_ELICIT_PROTOCOL_ID).unwrap()
        }
    );
    assert!((upgraded.card.band.lo() - 0.9).abs() < 1e-6);
    assert!((upgraded.card.band.hi() - 1.3).abs() < 1e-6);

    // Upgraded Elicited card now applies even in Shadow / Real worlds.
    let env = ResponseCardEnvelope::new(upgraded.card, upgraded.lineage, Vec::new()).unwrap();
    let cards = CardSet::new(vec![env.into_entry().unwrap()]).unwrap();
    let stand = in_box_stand(Some(qty(200.0, UNIT_LB_PER_ACRE)));
    let choice = applicable_card(TreatmentKind::FertilizeNP, &stand, &shadow_world(), &cards)
        .unwrap();
    assert_eq!(choice.evidence, EvidenceClass::Elicited);
    assert!(!choice.contrasts_indeterminate);
}

#[test]
fn agent_elicited_card_refused() {
    let protocols = decode_protocols_toml(REGISTRY_BYTES).unwrap();
    let draft = ResponseCard::new(
        TreatmentKind::FertilizeNP,
        ResponseTarget::TotalEffect,
        None,
        InteractionRule::AdditiveBand,
        ResponseForm::DdsMultiplierPath(vec![(0, 1.2), (4, 1.0)]),
        Interval::new(1.0, 1.3).unwrap(),
        6,
        None,
        standard_validity(),
        SourceRef(Digest32::derive("test/bd171", b"agent-draft")),
        EvidenceClass::Assertion,
        None,
    )
    .unwrap();

    // 1. Agent as elicitor refused 143; draft stays quarantined Assertion.
    let agent_elicitor = ElicitationRecord {
        protocol: RuleId::new(M0_ELICIT_PROTOCOL_ID).unwrap(),
        elicitor: agent("claude-code"),
        at: ForestTime::from_str("2026-06-01T00:00:00.000000Z").unwrap(),
        treatment: TreatmentKind::FertilizeNP,
        age_y: 4,
        dose: None,
        intervals: vec![
            (human("expert-1", "silviculturist"), 0.9, 1.2),
            (human("expert-2", "silviculturist"), 1.0, 1.3),
            (human("expert-3", "silviculturist"), 0.95, 1.25),
        ],
    };
    let (card_after, lineage_after, res) =
        attempt_upgrade_or_quarantine(&draft, &agent_elicitor, &protocols);
    let err = res.unwrap_err();
    assert_eq!(err.code(), REF_143);
    assert_eq!(err.exit().0, 3);
    assert_eq!(card_after.evidence, EvidenceClass::Assertion);
    assert_eq!(lineage_after, CardLineage::Assertion);

    // 2. Agent as one of the interval experts also refused 143; draft stays Assertion.
    let agent_expert = ElicitationRecord {
        protocol: RuleId::new(M0_ELICIT_PROTOCOL_ID).unwrap(),
        elicitor: human("alice-maintainer", "growth-maintainer"),
        at: ForestTime::from_str("2026-06-01T00:00:00.000000Z").unwrap(),
        treatment: TreatmentKind::FertilizeNP,
        age_y: 4,
        dose: None,
        intervals: vec![
            (human("expert-1", "silviculturist"), 0.9, 1.2),
            (agent("codex"), 1.0, 1.3),
            (human("expert-3", "silviculturist"), 0.95, 1.25),
        ],
    };
    let (card_after2, lineage_after2, res2) =
        attempt_upgrade_or_quarantine(&draft, &agent_expert, &protocols);
    assert_eq!(res2.unwrap_err().code(), REF_143);
    assert_eq!(card_after2.evidence, EvidenceClass::Assertion);
    assert_eq!(lineage_after2, CardLineage::Assertion);
}

#[test]
fn elicitation_below_min_experts_refused() {
    let protocols = decode_protocols_toml(REGISTRY_BYTES).unwrap();
    let card = ResponseCard::new(
        TreatmentKind::SitePrep,
        ResponseTarget::TotalEffect,
        None,
        InteractionRule::AdditiveBand,
        ResponseForm::SiteIndexShift(2.0),
        Interval::new(1.0, 3.0).unwrap(),
        6,
        None,
        standard_validity(),
        SourceRef(Digest32::derive("test/bd171", b"min-exp")),
        EvidenceClass::Assumed,
        None,
    )
    .unwrap();
    let rec = ElicitationRecord {
        protocol: RuleId::new(M0_ELICIT_PROTOCOL_ID).unwrap(),
        elicitor: human("alice-maintainer", "growth-maintainer"),
        at: ForestTime::from_str("2026-06-01T00:00:00.000000Z").unwrap(),
        treatment: TreatmentKind::SitePrep,
        age_y: 2,
        dose: None,
        intervals: vec![
            (human("expert-1", "silviculturist"), 1.0, 2.5),
            (human("expert-2", "silviculturist"), 1.5, 3.0),
        ],
    };
    assert_eq!(upgrade_card(&card, &rec, &protocols).unwrap_err().code(), REF_218);
}

#[test]
fn elicitation_unregistered_protocol_refused() {
    let protocols = decode_protocols_toml(REGISTRY_BYTES).unwrap();
    let card = ResponseCard::new(
        TreatmentKind::SitePrep,
        ResponseTarget::TotalEffect,
        None,
        InteractionRule::AdditiveBand,
        ResponseForm::SiteIndexShift(2.0),
        Interval::new(1.0, 3.0).unwrap(),
        6,
        None,
        standard_validity(),
        SourceRef(Digest32::derive("test/bd171", b"unreg-proto")),
        EvidenceClass::Assumed,
        None,
    )
    .unwrap();
    let rec = ElicitationRecord {
        protocol: RuleId::new("unregistered-proto-v9").unwrap(),
        elicitor: human("alice-maintainer", "growth-maintainer"),
        at: ForestTime::from_str("2026-06-01T00:00:00.000000Z").unwrap(),
        treatment: TreatmentKind::SitePrep,
        age_y: 2,
        dose: None,
        intervals: vec![
            (human("expert-1", "silviculturist"), 1.0, 2.5),
            (human("expert-2", "silviculturist"), 1.5, 3.0),
            (human("expert-3", "silviculturist"), 1.2, 2.8),
        ],
    };
    assert_eq!(upgrade_card(&card, &rec, &protocols).unwrap_err().code(), REF_218);
}

#[test]
fn elicitation_duplicate_person_refused() {
    let protocols = decode_protocols_toml(REGISTRY_BYTES).unwrap();
    let card = ResponseCard::new(
        TreatmentKind::SitePrep,
        ResponseTarget::TotalEffect,
        None,
        InteractionRule::AdditiveBand,
        ResponseForm::SiteIndexShift(2.0),
        Interval::new(1.0, 3.0).unwrap(),
        6,
        None,
        standard_validity(),
        SourceRef(Digest32::derive("test/bd171", b"dup-person")),
        EvidenceClass::Assumed,
        None,
    )
    .unwrap();
    let rec = ElicitationRecord {
        protocol: RuleId::new(M0_ELICIT_PROTOCOL_ID).unwrap(),
        elicitor: human("alice-maintainer", "growth-maintainer"),
        at: ForestTime::from_str("2026-06-01T00:00:00.000000Z").unwrap(),
        treatment: TreatmentKind::SitePrep,
        age_y: 2,
        dose: None,
        intervals: vec![
            (human("expert-1", "silviculturist"), 1.0, 2.5),
            (human("expert-1", "biometrician"), 1.5, 3.0),
            (human("expert-2", "silviculturist"), 1.2, 2.8),
        ],
    };
    assert_eq!(upgrade_card(&card, &rec, &protocols).unwrap_err().code(), REF_218);
}

#[test]
fn elicitor_is_expert_refused() {
    let protocols = decode_protocols_toml(REGISTRY_BYTES).unwrap();
    let card = ResponseCard::new(
        TreatmentKind::SitePrep,
        ResponseTarget::TotalEffect,
        None,
        InteractionRule::AdditiveBand,
        ResponseForm::SiteIndexShift(2.0),
        Interval::new(1.0, 3.0).unwrap(),
        6,
        None,
        standard_validity(),
        SourceRef(Digest32::derive("test/bd171", b"elicitor-expert")),
        EvidenceClass::Assumed,
        None,
    )
    .unwrap();
    let rec = ElicitationRecord {
        protocol: RuleId::new(M0_ELICIT_PROTOCOL_ID).unwrap(),
        elicitor: human("alice-maintainer", "growth-maintainer"),
        at: ForestTime::from_str("2026-06-01T00:00:00.000000Z").unwrap(),
        treatment: TreatmentKind::SitePrep,
        age_y: 2,
        dose: None,
        intervals: vec![
            (human("alice-maintainer", "silviculturist"), 1.0, 2.5),
            (human("expert-2", "silviculturist"), 1.5, 3.0),
            (human("expert-3", "silviculturist"), 1.2, 2.8),
        ],
    };
    assert_eq!(upgrade_card(&card, &rec, &protocols).unwrap_err().code(), REF_218);
}

#[test]
fn sourced_and_elicited_are_distinct() {
    let trial_src = SourceRef(Digest32::derive("test/bd171", b"haywood-2003"));
    let trial_entry = make_entry(EntrySpec {
        treatment: TreatmentKind::Herbicide,
        target: ResponseTarget::TotalEffect,
        dose: None,
        form: ResponseForm::DdsMultiplierPath(vec![(0, 1.2), (6, 1.0)]),
        band: Interval::new(1.1, 1.3).unwrap(),
        duration_y: 6,
        evidence: EvidenceClass::ModelledCalibrated,
        lineage: CardLineage::TrialPublished { source: trial_src },
        species_groups: Vec::new(),
    });
    let elicited_entry = make_entry(EntrySpec {
        treatment: TreatmentKind::Herbicide,
        target: ResponseTarget::TotalEffect,
        dose: None,
        form: ResponseForm::DdsMultiplierPath(vec![(0, 1.15), (6, 1.0)]),
        band: Interval::new(1.0, 1.3).unwrap(),
        duration_y: 6,
        evidence: EvidenceClass::Elicited,
        lineage: CardLineage::Elicited {
            protocol: RuleId::new(M0_ELICIT_PROTOCOL_ID).unwrap(),
        },
        species_groups: Vec::new(),
    });

    let set = CardSet::new(vec![trial_entry.clone(), elicited_entry.clone()]).unwrap();
    assert_eq!(set.entries().len(), 2);
    assert_ne!(trial_entry.card_ref, elicited_entry.card_ref);
    assert_ne!(trial_entry.lineage, elicited_entry.lineage);
    assert_ne!(trial_entry.card.evidence, elicited_entry.card.evidence);

    // Mixing TrialPublished lineage with Elicited evidence class is refused (218).
    assert_eq!(
        validate_card_lineage(
            &EvidenceClass::Elicited,
            &CardLineage::TrialPublished { source: trial_src },
            false,
        )
        .unwrap_err()
        .code(),
        REF_218
    );
    // Mixing Elicited lineage with ModelledCalibrated evidence class is refused (218).
    assert_eq!(
        validate_card_lineage(
            &EvidenceClass::ModelledCalibrated,
            &CardLineage::Elicited {
                protocol: RuleId::new(M0_ELICIT_PROTOCOL_ID).unwrap()
            },
            false,
        )
        .unwrap_err()
        .code(),
        REF_218
    );
}

#[test]
fn fvs_output_as_card_source_refused_709() {
    let card = ResponseCard::new(
        TreatmentKind::PlantingDensity,
        ResponseTarget::TotalEffect,
        None,
        InteractionRule::AdditiveBand,
        ResponseForm::MaxDensityShift(15.0),
        Interval::new(0.0, 30.0).unwrap(),
        8,
        None,
        standard_validity(),
        SourceRef(Digest32::derive("test/bd171", b"fvs-sn-dummy")),
        EvidenceClass::ModelledCalibrated,
        None,
    )
    .unwrap();
    let fvs_entry = ResponseCardEntry {
        card_ref: CardRef(Digest32::derive("test/bd171", b"fvs-card-ref")),
        card,
        lineage: CardLineage::TrialPublished {
            source: SourceRef(Digest32::derive("test/bd171", b"fvs-sn-dummy")),
        },
        species_groups: Vec::new(),
        fvs_origin: true,
    };
    let err = CardSet::new(vec![fvs_entry]).unwrap_err();
    assert_eq!(err.code(), REF_709);
    assert_eq!(err.exit().0, 3);
}

#[test]
fn bet_reg_1_record() {
    let d1 = Digest32::derive("test/bd171/mirror", b"usfs-rda-spacing");
    let d2 = Digest32::derive("test/bd171/mirror", b"usfs-rda-fert");
    let d3 = Digest32::derive("test/bd171/mirror", b"treesearch-haywood-2003");
    let d4 = Digest32::derive("test/bd171/mirror", b"missing-se-report");

    // Passing table: 3/5 qualifying sources, 2 USFS RDA loblolly held out; row 4 lacks SE so does
    // not count, row 5 lacks box so does not count.
    let pass_rows = vec![
        BetReg1SourceRow {
            treatment: TreatmentKind::SitePrep,
            source: Some(SourceRef(d3)),
            mirror_digest: Some(d3),
            citable_public: true,
            quantitative_with_se_or_interval: true,
            validity_box_stated: true,
            held_out_usfs_rda_loblolly: false,
        },
        BetReg1SourceRow {
            treatment: TreatmentKind::Herbicide,
            source: Some(SourceRef(d1)),
            mirror_digest: Some(d1),
            citable_public: true,
            quantitative_with_se_or_interval: true,
            validity_box_stated: true,
            held_out_usfs_rda_loblolly: true,
        },
        BetReg1SourceRow {
            treatment: TreatmentKind::FertilizeNP,
            source: Some(SourceRef(d2)),
            mirror_digest: Some(d2),
            citable_public: true,
            quantitative_with_se_or_interval: true,
            validity_box_stated: true,
            held_out_usfs_rda_loblolly: true,
        },
        // Has source/mirror but no interval/SE -> must NOT count!
        BetReg1SourceRow {
            treatment: TreatmentKind::Genetics,
            source: Some(SourceRef(d4)),
            mirror_digest: Some(d4),
            citable_public: true,
            quantitative_with_se_or_interval: false,
            validity_box_stated: true,
            held_out_usfs_rda_loblolly: false,
        },
        // No validity box -> must NOT count!
        BetReg1SourceRow {
            treatment: TreatmentKind::PlantingDensity,
            source: None,
            mirror_digest: None,
            citable_public: false,
            quantitative_with_se_or_interval: false,
            validity_box_stated: false,
            held_out_usfs_rda_loblolly: false,
        },
    ];

    let entry = evaluate_bet_reg_1(
        "bet-reg-1-2026-m0",
        "2026-12-09",
        human("alice-maintainer", "growth-maintainer"),
        None,
        &pass_rows,
    )
    .unwrap();
    assert_eq!(entry.outcome.status, BetReg1Status::Pass);
    assert_eq!(entry.outcome.sourced_count, 3);
    assert_eq!(entry.outcome.held_out_rda_count, 2);
    assert_eq!(
        entry.outcome.adr_reg_04_treatments,
        vec![TreatmentKind::Genetics, TreatmentKind::PlantingDensity]
    );
    // Inputs are sorted ascending and contain all checked capture digests.
    let mut expected_inputs = vec![d1, d2, d3, d4];
    expected_inputs.sort();
    assert_eq!(entry.inputs, expected_inputs);

    // Canonical P-8 round-trip with every B3D-WP-04-17 field and no FMT-GATEREC-1 disposition.
    let p8 = entry.to_p8_bytes().unwrap();
    let p8_str = std::str::from_utf8(&p8).unwrap();
    assert!(!p8_str.contains("FMT-GATEREC-1"));
    assert!(!p8_str.contains("disposition"));
    assert_eq!(BetReg1DecisionEntry::from_p8_bytes(&p8).unwrap(), entry);

    // Failing table: 2/5 qualifying sources -> status Fail, naming the 3 ADR-REG-04 treatments.
    let mut fail_rows = pass_rows;
    fail_rows[0].validity_box_stated = false;
    let fail_entry = evaluate_bet_reg_1(
        "bet-reg-1-2026-m0-fail",
        "2026-12-09",
        human("alice-maintainer", "growth-maintainer"),
        None,
        &fail_rows,
    )
    .unwrap();
    assert_eq!(fail_entry.outcome.status, BetReg1Status::Fail);
    assert_eq!(fail_entry.outcome.sourced_count, 2);
    assert_eq!(
        fail_entry.outcome.adr_reg_04_treatments,
        vec![
            TreatmentKind::SitePrep,
            TreatmentKind::Genetics,
            TreatmentKind::PlantingDensity,
        ]
    );
}
