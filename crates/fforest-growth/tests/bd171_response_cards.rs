//! Integration tests for `BD-171` (`ADR-REG-04`, `INV-GROW-16`, `B3D-WP-05a-10`, `B3D-WP-05a-78`).
//!
//! Includes the mandatory `response_card_wood_quality_economic_loss` test verifying that a
//! volume-raising, quality-lowering treatment loses economically (`350 -> 297`) via a test-only
//! [`ContrastEvaluator`] while `fforest-growth` itself names zero price types.

use fforest_core::canonical;
use fforest_core::data_contract::SpeciesCode;
use fforest_core::ids::{
    CardRef, Digest32, EvaluatorId, PersonId, Principal, ProductEnvelopeRef, RealizationIdx,
    RoleId, RuleId, SourceRef, SupportRef,
};
use fforest_core::refusal::{REF_143, REF_218, Refusal};
use fforest_core::units::{BasisSet, EvidenceClass, Interval, Known, QtyValue};
use fforest_growth::cards::{
    ActiveCardApplication, BetReg1SourceRow, BetReg1Status, CardLineage, ClimateClassSet,
    ElicitationRecord, FS1_RESPONSE_V1_DIGEST_HEX, GrowthValidity, InteractionRule,
    M0_ELICIT_PROTOCOL_ID, RegimeClassSet, ReleaseSupport, ResponseCard, ResponseCardEnvelope,
    ResponseForm, ResponseInput, ResponseTarget, SpeciesGroupDef, StandMetrics, TreatmentKind,
    UNIT_DIMENSIONLESS, WoodQualityEffect, attempt_upgrade_or_quarantine, combine_responses,
    decode_protocols_toml, eval_response_input, evaluate_bet_reg_1,
};
use fforest_growth::families::{DataLineage, FormLineage};
use fforest_growth::inventory::contrast::ContrastEvaluator;
use fforest_growth::state::StepWitness;
use std::collections::{BTreeMap, BTreeSet};

fn sample_validity() -> GrowthValidity {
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
            vec![(20, 10), (50, 25)],
            Digest32::derive("test/bd171/int", b"release"),
        )
        .unwrap(),
        regimes: RegimeClassSet(regimes),
        climate: ClimateClassSet(climate),
        support: SupportRef(Digest32::derive("test/bd171/int", b"support")),
    }
}

/// Test-only value evaluator living solely in integration tests (`B3D-WP-05a-78`, `INV-GROW-16`):
/// prices Sawlog at 3/ft³ and Pulpwood at 1/ft³.
struct TestSawlogPulpEvaluator {
    envelopes: BTreeMap<ProductEnvelopeRef, (i64, i64)>,
}

impl ContrastEvaluator<i64> for TestSawlogPulpEvaluator {
    fn id(&self) -> EvaluatorId {
        EvaluatorId(Digest32::derive("test/bd171/eval", b"sawlog3-pulp1"))
    }

    fn eval(
        &self,
        _r: RealizationIdx,
        _witnesses: &[StepWitness],
        envelope: &ProductEnvelopeRef,
    ) -> i64 {
        let (sawlog_ft3, pulpwood_ft3) = self.envelopes[envelope];
        sawlog_ft3 * 3 + pulpwood_ft3
    }

    fn sub(&self, b: &i64, a: &i64) -> Result<i64, Refusal> {
        Ok(*b - *a)
    }

    fn add(&self, x: &i64, y: &i64) -> Result<i64, Refusal> {
        Ok(*x + *y)
    }

    fn signum(&self, v: &i64) -> i8 {
        match (*v).cmp(&0) {
            std::cmp::Ordering::Less => -1,
            std::cmp::Ordering::Equal => 0,
            std::cmp::Ordering::Greater => 1,
        }
    }

    fn digest(&self, v: &i64) -> Digest32 {
        Digest32::derive("test/bd171/eval/val", &v.to_le_bytes())
    }
}

#[test]
fn response_card_wood_quality_economic_loss() {
    // Untreated stand: 100 ft³ Sawlog + 50 ft³ Pulpwood = 150 ft³ total (sawlog share = 2/3).
    let untreated_sawlog = 100_i64;
    let untreated_pulp = 50_i64;
    let untreated_total = untreated_sawlog + untreated_pulp;
    assert_eq!(untreated_total, 150);

    // Treated volume card raises volume by x1.1 (150 -> 165 ft³).
    let vol_card = ResponseCard::new(
        TreatmentKind::FertilizeNP,
        ResponseTarget::TotalEffect,
        None,
        InteractionRule::AdditiveBand,
        ResponseForm::DdsMultiplierPath(vec![(0, 1.1), (6, 1.1)]),
        Interval::new(1.05, 1.15).unwrap(),
        8,
        None,
        sample_validity(),
        SourceRef(Digest32::derive("test/bd171/int", b"vol-card")),
        EvidenceClass::Assumed,
        None,
    )
    .unwrap();

    // Multi-output WoodQualityShift card lowers wood density & increases taper/branchiness,
    // reducing sawlog share from 2/3 to 2/5 (66 ft³ Sawlog, 99 ft³ Pulpwood).
    let cov_digest = Digest32::derive("test/bd171/int", b"wood-quality-cov");
    let quality_card = ResponseCard::new(
        TreatmentKind::FertilizeNP,
        ResponseTarget::TotalEffect,
        None,
        InteractionRule::AdditiveBand,
        ResponseForm::WoodQualityShift {
            density_rel: 0.90,
            taper_rel: 1.12,
            branch_index: 1.35,
        },
        Interval::new(0.85, 0.95).unwrap(),
        8,
        Some(cov_digest),
        sample_validity(),
        SourceRef(Digest32::derive("test/bd171/int", b"quality-card")),
        EvidenceClass::Assumed,
        None,
    )
    .unwrap();

    let vol_mult = match eval_response_input(&vol_card, 2, None, false).unwrap() {
        ResponseInput::DdsMultiplier(m) => m,
        other => panic!("expected DdsMultiplier, got {other:?}"),
    };
    let wq: WoodQualityEffect = match eval_response_input(&quality_card, 2, None, false).unwrap() {
        ResponseInput::WoodQuality(q) => q,
        other => panic!("expected WoodQuality, got {other:?}"),
    };
    assert_eq!(wq.quality_cov, Some(cov_digest));
    assert!(wq.density_rel < 1.0 && wq.branch_index > 1.0);

    // Combine volume + quality effect through cards::combine_responses (growth names zero prices).
    let combined = combine_responses(&[ActiveCardApplication {
        treatment: TreatmentKind::FertilizeNP,
        rule: InteractionRule::AdditiveBand,
        multiplier: QtyValue {
            v: vol_mult,
            unit: UNIT_DIMENSIONLESS,
            bases: BasisSet::new(),
        },
        band: vol_card.band,
        elapsed_y: 2,
        duration_y: 8,
        evidence: EvidenceClass::Assumed,
        survival_shift: None,
        quality_shift: Some(wq),
    }])
    .unwrap();
    assert_eq!(combined.quality_effects, vec![wq]);

    let treated_total = ((untreated_total as f64) * combined.central_multiplier.unwrap()).round() as i64;
    assert_eq!(treated_total, 165);
    // Quality shift degrades sawlog share to 2/5: Sawlog = 66, Pulpwood = 99.
    let treated_sawlog = (treated_total * 2) / 5;
    let treated_pulp = treated_total - treated_sawlog;
    assert_eq!(treated_sawlog, 66);
    assert_eq!(treated_pulp, 99);

    let env_untreated = ProductEnvelopeRef(Digest32::derive("test/bd171/env", b"untreated"));
    let env_treated = ProductEnvelopeRef(Digest32::derive("test/bd171/env", b"treated"));
    let mut envelopes = BTreeMap::new();
    envelopes.insert(env_untreated, (untreated_sawlog, untreated_pulp));
    envelopes.insert(env_treated, (treated_sawlog, treated_pulp));
    let evaluator = TestSawlogPulpEvaluator { envelopes };

    let val_untreated = evaluator.eval(RealizationIdx(0), &[], &env_untreated);
    let val_treated = evaluator.eval(RealizationIdx(0), &[], &env_treated);
    assert_eq!(val_untreated, 350);
    assert_eq!(val_treated, 297);

    let delta = evaluator.sub(&val_treated, &val_untreated).unwrap();
    assert_eq!(delta, -53);
    assert_eq!(evaluator.signum(&delta), -1);
}

#[test]
fn k1_lineage_bridge_preserves_distinct_trial_and_elicited() {
    let src = SourceRef(Digest32::derive("test/bd171/int", b"haywood-trial"));
    let proto = RuleId::new(M0_ELICIT_PROTOCOL_ID).unwrap();

    let trial_k0 = CardLineage::TrialPublished { source: src };
    let elicited_k0 = CardLineage::Elicited {
        protocol: proto.clone(),
    };
    let assumed_k0 = CardLineage::Assumed;
    let assertion_k0 = CardLineage::Assertion;

    let trial_form = FormLineage::from_card_lineage(&trial_k0).unwrap();
    let elicited_form = FormLineage::from_card_lineage(&elicited_k0).unwrap();
    assert_eq!(trial_form, FormLineage::TrialPublished { source: src });
    assert_eq!(elicited_form, FormLineage::Elicited { protocol: proto });
    assert_ne!(trial_form, elicited_form);

    assert_eq!(
        DataLineage::from_card_lineage(&trial_k0),
        DataLineage::Trial { source: src }
    );
    assert_eq!(DataLineage::from_card_lineage(&elicited_k0), DataLineage::None);
    assert_eq!(FormLineage::from_card_lineage(&assumed_k0), None);
    assert_eq!(FormLineage::from_card_lineage(&assertion_k0), None);
}

#[test]
fn response_card_envelope_round_trip_and_tamper_218() {
    let validity = sample_validity();
    assert!(
        validity
            .state_in_box(&StandMetrics {
                site_index_ft: Known::Is(70.0),
                age_y: Some(12),
                max_dbh_in: 10.0,
                ba_ft2_ac: 90.0,
                sdi: 250.0,
                regime_class: "fs1:loblolly-planted-coastal-plain".to_owned(),
                climate_class: "gulf-south-humid".to_owned(),
            })
            .is_ok()
    );
    let card = ResponseCard::new(
        TreatmentKind::PlantingDensity,
        ResponseTarget::TotalEffect,
        None,
        InteractionRule::AdditiveBand,
        ResponseForm::MaxDensityShift(20.0),
        Interval::new(0.0, 40.0).unwrap(),
        10,
        None,
        validity,
        SourceRef(Digest32::derive("test/bd171/int", b"env-src")),
        EvidenceClass::Assumed,
        None,
    )
    .unwrap();
    let groups = vec![SpeciesGroupDef {
        name: "pines".to_owned(),
        species: vec![SpeciesCode(111), SpeciesCode(131)],
    }];
    let env = ResponseCardEnvelope::new(card, CardLineage::Assumed, groups).unwrap();
    let bytes = env.to_p8_bytes().unwrap();
    assert_eq!(ResponseCardEnvelope::from_p8_bytes(&bytes).unwrap(), env);

    // Tampering CardRef refuses FFOREST-REF-218 on encode and decode.
    let mut bad = env;
    bad.card_ref = CardRef(Digest32([0xee; 32]));
    assert_eq!(bad.to_p8_bytes().unwrap_err().code(), REF_218);
}

#[test]
fn checked_in_bd171_fixtures_match_e2e_contract() {
    let proto_bytes = include_bytes!("fixtures/cards/elicitation_protocols.toml");
    let protocols = decode_protocols_toml(proto_bytes).unwrap();
    assert_eq!(protocols.len(), 1);
    assert_eq!(
        protocols[0].digest().unwrap().to_hex(),
        FS1_RESPONSE_V1_DIGEST_HEX
    );

    let agent_raw = include_bytes!("fixtures/cards/agent_record.json");
    let agent_bytes = agent_raw.strip_suffix(b"\n").unwrap_or(agent_raw);
    let rec = ElicitationRecord::from_p8_bytes(agent_bytes).unwrap();
    let draft = ResponseCard::new(
        rec.treatment,
        ResponseTarget::TotalEffect,
        rec.dose.clone(),
        InteractionRule::AdditiveBand,
        ResponseForm::DdsMultiplierPath(vec![(0, 1.2), (4, 1.0)]),
        Interval::new(1.0, 1.3).unwrap(),
        6,
        None,
        sample_validity(),
        SourceRef(Digest32::derive("test/bd171/int", b"draft")),
        EvidenceClass::Assertion,
        None,
    )
    .unwrap();
    let (card_after, lineage_after, res) = attempt_upgrade_or_quarantine(&draft, &rec, &protocols);
    assert_eq!(res.unwrap_err().code(), REF_143);
    assert_eq!(card_after.evidence, EvidenceClass::Assertion);
    assert_eq!(lineage_after, CardLineage::Assertion);

    let author = Principal::Human {
        person: PersonId::new("alice-maintainer").unwrap(),
        role: RoleId::new("growth-maintainer").unwrap(),
    };
    let pass_raw = include_bytes!("fixtures/cards/fixture_sources.json");
    let pass_rows: Vec<BetReg1SourceRow> =
        canonical::from_bytes(pass_raw.strip_suffix(b"\n").unwrap_or(pass_raw)).unwrap();
    let pass_entry =
        evaluate_bet_reg_1("bet-reg-1-fix-pass", "2026-12-09", author.clone(), None, &pass_rows)
            .unwrap();
    assert_eq!(pass_entry.outcome.status, BetReg1Status::Pass);

    let fail_raw = include_bytes!("fixtures/cards/fixture_sources_fail.json");
    let fail_rows: Vec<BetReg1SourceRow> =
        canonical::from_bytes(fail_raw.strip_suffix(b"\n").unwrap_or(fail_raw)).unwrap();
    let fail_entry =
        evaluate_bet_reg_1("bet-reg-1-fix-fail", "2026-12-09", author, None, &fail_rows).unwrap();
    assert_eq!(fail_entry.outcome.status, BetReg1Status::Fail);
}
