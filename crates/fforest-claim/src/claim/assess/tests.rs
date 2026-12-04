//! Unit tests for `fforest_claim::claim::assess` (BD-045; B3D-WP-01a-48/-49/-50/-56/-57/-70/-71).

use super::*;
use crate::claim::calibration::NotCalibReason;
use crate::claim::card::ClaimCard;
use crate::claim::interval::{ClaimInterval, IntervalEnds, IntervalKind, IntervalMetadata, IntervalScope};
use crate::claim::representation::{CodeClass, CodeClassTable, Representation};
use crate::claim::state::AbsenceClass;
use crate::claim::support::{CoarseSupport, FuzzedPoint, SpatialSupport};
use crate::claim::{Claim, EvidenceClass, TransformCap, codec, tests::sample_draft};
use crate::uu::UuTerm;
use fforest_core::authz::{Label, LabelTier};
use fforest_core::canonical;
use fforest_core::data_contract::RowState;
use fforest_core::ids::{
    Anchor, BaselineId, CalibRecordId, CodeClassId, CodeId, Digest32, Fips, ForecastId, HumanActId,
    LandbaseId, PolicyDigest, Principal, ProjectionPolicyId, RealizationSpaceId, VintageSplitId,
};
use fforest_core::refusal::{REF_105, Refusal};
use fforest_core::sha256::sha256;
use fforest_core::time::{ForestTime, TimeInterval};
use fforest_core::units::{
    AxisBound, AxisKey, Color, DistSpec, ExactQty, FlipBound, FlipMargin, Interval, MeasUnit,
    ValidityBox,
};
use std::collections::BTreeSet;

fn base_at() -> AssessAt {
    AssessAt {
        as_of: ForestTime::from_micros(1_700_000_000_000_000),
        anchor: Anchor::new(vec![]).unwrap(),
        policy: PolicyDigest(Digest32([0x11; 32])),
    }
}

fn neutral_facts() -> StateFacts {
    StateFacts {
        rows: RowState::Emitted,
        applicable: true,
        expires: None,
        landbase: None,
        source_revised: false,
        conflicted: false,
        straddles: false,
    }
}

fn certified_leaf() -> Claim {
    let draft = sample_draft(MeasUnit(11));
    let cap = TransformCap::derived(
        draft.provenance.transform(),
        EvidenceClass::Measured,
        true,
    );
    Claim::new(draft, &[], cap).unwrap()
}

fn estimated_leaf() -> Claim {
    let mut draft = sample_draft(MeasUnit(11));
    draft.repr = Representation::Closed(DistSpec::Normal { mu: 10.0, sd: 2.0 });
    let cap = TransformCap::derived(
        draft.provenance.transform(),
        EvidenceClass::ModelledUncalibrated,
        false,
    );
    Claim::new(draft, &[], cap).unwrap()
}

fn eval_with_facts(claim: &Claim, at: AssessAt, facts: &StateFacts) -> ClaimAssessment {
    assess(
        claim,
        at,
        &[],
        &AssessEvidence {
            calibration: &[],
            acts: &[],
            facts,
        },
    )
    .unwrap()
}

#[test]
fn state_not_observable_a0() {
    let mut draft = sample_draft(MeasUnit(11));
    draft.absence = Some(AbsenceClass::A0);
    let cap = TransformCap::derived(draft.provenance.transform(), EvidenceClass::Measured, true);
    let claim = Claim::new(draft, &[], cap).unwrap();
    assert_eq!(
        eval_with_facts(&claim, base_at(), &neutral_facts()).state(),
        KnowledgeState::NotObservable
    );
}

#[test]
fn state_not_observable_a1() {
    let mut draft = sample_draft(MeasUnit(11));
    draft.absence = Some(AbsenceClass::A1);
    let cap = TransformCap::derived(draft.provenance.transform(), EvidenceClass::Measured, true);
    let claim = Claim::new(draft, &[], cap).unwrap();
    assert_eq!(
        eval_with_facts(&claim, base_at(), &neutral_facts()).state(),
        KnowledgeState::NotObservable
    );
}

#[test]
fn state_not_observable_subsupport_fuzzed() {
    let mut draft = sample_draft(MeasUnit(11));
    let fuzzed = FuzzedPoint::new(
        CoarseSupport::County(Fips::new("48001").unwrap()),
        None,
        1_609,
        0,
    )
    .unwrap();
    draft.support.space = SpatialSupport::FuzzedPoint(fuzzed);
    let cap = TransformCap::derived(draft.provenance.transform(), EvidenceClass::Measured, true);
    let claim = Claim::new(draft, &[], cap).unwrap();
    assert_eq!(
        eval_with_facts(&claim, base_at(), &neutral_facts()).state(),
        KnowledgeState::NotObservable
    );

    // Also rows: RowState::NotObservable alone yields NotObservable.
    let mut facts = neutral_facts();
    facts.rows = RowState::NotObservable;
    assert_eq!(
        eval_with_facts(&certified_leaf(), base_at(), &facts).state(),
        KnowledgeState::NotObservable
    );
}

#[test]
fn state_redacted_suppressed_cell() {
    // 6/15 LDAF suppressed-cell fixture shape: rows: Redacted -> Redacted.
    let claim = certified_leaf();
    let mut facts = neutral_facts();
    facts.rows = RowState::Redacted;
    let out = eval_with_facts(&claim, base_at(), &facts);
    assert_eq!(out.state(), KnowledgeState::Redacted);
    assert!(!out.state().permits_number());
}

#[test]
fn state_redacted_mnpi() {
    let mut draft_mnpi = sample_draft(MeasUnit(11));
    let mut lbl = Label::public();
    lbl.tier = LabelTier::Mnpi;
    draft_mnpi.confidentiality = lbl;
    let claim_mnpi = Claim::new(
        draft_mnpi.clone(),
        &[],
        TransformCap::derived(
            draft_mnpi.provenance.transform(),
            EvidenceClass::Measured,
            true,
        ),
    )
    .unwrap();
    assert_eq!(
        eval_with_facts(&claim_mnpi, base_at(), &neutral_facts()).state(),
        KnowledgeState::Redacted
    );

    // Tier Venture with rows: Emitted is NOT Redacted.
    let mut draft_v = sample_draft(MeasUnit(11));
    let mut lbl_v = Label::public();
    lbl_v.tier = LabelTier::Venture;
    draft_v.confidentiality = lbl_v;
    let claim_v = Claim::new(
        draft_v.clone(),
        &[],
        TransformCap::derived(draft_v.provenance.transform(), EvidenceClass::Measured, true),
    )
    .unwrap();
    assert_eq!(
        eval_with_facts(&claim_v, base_at(), &neutral_facts()).state(),
        KnowledgeState::Known
    );
}

#[test]
fn state_stale_expired_cruise() {
    let claim = certified_leaf();
    let at = base_at();
    let mut facts = neutral_facts();
    facts.expires = Some(at.as_of);
    assert_eq!(
        eval_with_facts(&claim, at.clone(), &facts).state(),
        KnowledgeState::Stale
    );

    // Strictly before expiry (as_of - 1 us) is not Stale.
    let before = AssessAt {
        as_of: ForestTime::from_micros(at.as_of.as_micros() - 1),
        ..at
    };
    assert_eq!(
        eval_with_facts(&claim, before, &facts).state(),
        KnowledgeState::Known
    );
}

#[test]
fn state_stale_superseded_landbase() {
    let lb_old = LandbaseId(Digest32([0xA1; 32]));
    let lb_new = LandbaseId(Digest32([0xA2; 32]));
    let mut draft = sample_draft(MeasUnit(11));
    draft.support.landbase = Some(lb_old);
    let claim = Claim::new(
        draft.clone(),
        &[],
        TransformCap::derived(draft.provenance.transform(), EvidenceClass::Measured, true),
    )
    .unwrap();

    // Matching landbase -> Known.
    let mut same = neutral_facts();
    same.landbase = Some(lb_old);
    assert_eq!(
        eval_with_facts(&claim, base_at(), &same).state(),
        KnowledgeState::Known
    );

    // landbase: None alone -> Known (not Stale).
    assert_eq!(
        eval_with_facts(&claim, base_at(), &neutral_facts()).state(),
        KnowledgeState::Known
    );

    // Superseded landbase -> Stale.
    let mut superseded = neutral_facts();
    superseded.landbase = Some(lb_new);
    assert_eq!(
        eval_with_facts(&claim, base_at(), &superseded).state(),
        KnowledgeState::Stale
    );
}

#[test]
fn state_stale_expired_clearance() {
    let claim = certified_leaf();
    let at = base_at();
    let mut facts = neutral_facts();
    facts.expires = Some(ForestTime::from_micros(at.as_of.as_micros() - 10));
    assert_eq!(
        eval_with_facts(&claim, at, &facts).state(),
        KnowledgeState::Stale
    );
}

#[test]
fn state_stale_revised_source() {
    let claim = certified_leaf();
    let mut facts = neutral_facts();
    facts.source_revised = true;
    assert_eq!(
        eval_with_facts(&claim, base_at(), &facts).state(),
        KnowledgeState::Stale
    );
}

#[test]
fn state_conflicted_70t_fixture() {
    // ADR-CLAIM-09 KAT: at 1,000 t, ±30 t and ±40 t enclosures conflict above 70 t
    // (30 + 40 = 70; independent Gaussian 95% diff threshold = sqrt(30^2 + 40^2) = 50 t).
    let half_a: i64 = 30;
    let half_b: i64 = 40;
    let enclosure_threshold = half_a + half_b;
    assert_eq!(enclosure_threshold, 70);
    assert_eq!(half_a * half_a + half_b * half_b, 50 * 50);

    let claim = certified_leaf();
    let mut facts_71 = neutral_facts();
    facts_71.conflicted = 71 > enclosure_threshold;
    assert_eq!(
        eval_with_facts(&claim, base_at(), &facts_71).state(),
        KnowledgeState::Conflicted
    );

    let mut facts_69 = neutral_facts();
    facts_69.conflicted = 69 > enclosure_threshold;
    assert_eq!(
        eval_with_facts(&claim, base_at(), &facts_69).state(),
        KnowledgeState::Known
    );
}

#[test]
fn state_indeterminate_sign_straddle() {
    let claim = certified_leaf();
    let mut facts = neutral_facts();
    facts.straddles = true;
    assert_eq!(
        eval_with_facts(&claim, base_at(), &facts).state(),
        KnowledgeState::Indeterminate
    );
}

#[test]
fn state_estimated_a2() {
    let mut draft = sample_draft(MeasUnit(11));
    draft.absence = Some(AbsenceClass::A2);
    let claim = Claim::new(
        draft.clone(),
        &[],
        TransformCap::derived(draft.provenance.transform(), EvidenceClass::Measured, true),
    )
    .unwrap();
    assert_eq!(
        eval_with_facts(&claim, base_at(), &neutral_facts()).state(),
        KnowledgeState::Estimated
    );
}

#[test]
fn state_known_a3() {
    let mut draft = sample_draft(MeasUnit(11));
    draft.absence = Some(AbsenceClass::A3);
    draft.repr = Representation::Closed(DistSpec::Normal { mu: 10.0, sd: 2.0 });
    let claim = Claim::new(
        draft.clone(),
        &[],
        TransformCap::derived(
            draft.provenance.transform(),
            EvidenceClass::ModelledUncalibrated,
            false,
        ),
    )
    .unwrap();
    assert_eq!(
        eval_with_facts(&claim, base_at(), &neutral_facts()).state(),
        KnowledgeState::Known
    );
}

#[test]
fn state_unknown_a4() {
    let mut draft = sample_draft(MeasUnit(11));
    draft.absence = Some(AbsenceClass::A4);
    let claim = Claim::new(
        draft.clone(),
        &[],
        TransformCap::derived(draft.provenance.transform(), EvidenceClass::Measured, true),
    )
    .unwrap();
    assert_eq!(
        eval_with_facts(&claim, base_at(), &neutral_facts()).state(),
        KnowledgeState::Unknown
    );
}

#[test]
fn state_known_verified_colour() {
    let claim = certified_leaf();
    let out = eval_with_facts(&claim, base_at(), &neutral_facts());
    assert!(matches!(out.color(), Color::Verified { .. }));
    assert_eq!(out.state(), KnowledgeState::Known);
}

#[test]
fn state_estimated_validated_colour() {
    let claim = estimated_leaf();
    let cert = CalibrationEvidence::for_test(
        CalibRecordId(Digest32([0x41; 32])),
        CalibEvidenceKind::WithinToleranceCert,
        claim_scope(&claim),
        Digest32([0x42; 32]),
        None,
        None,
        Some(Digest32([0x43; 32])),
    );
    let facts = neutral_facts();
    let out = assess(
        &claim,
        base_at(),
        &[],
        &AssessEvidence {
            calibration: &[cert],
            acts: &[],
            facts: &facts,
        },
    )
    .unwrap();
    assert!(matches!(out.color(), Color::Validated { .. }));
    assert_eq!(out.state(), KnowledgeState::Estimated);
}

#[test]
fn state_estimated_estimated_colour() {
    let claim = estimated_leaf();
    let out = eval_with_facts(&claim, base_at(), &neutral_facts());
    assert!(matches!(out.color(), Color::Estimated { .. }));
    assert_eq!(out.state(), KnowledgeState::Estimated);
}

#[test]
fn state_unknown_partial_identification() {
    let unit = MeasUnit(11);
    let iv = ClaimInterval::new(
        IntervalEnds::Closed {
            lo: ExactQty::new(0, 0, unit),
            hi: ExactQty::new(1, 0, unit),
        },
        IntervalKind::PartialIdentification,
        None,
        IntervalMetadata {
            target: Digest32([1; 32]),
            population: Digest32([2; 32]),
            horizon: TimeInterval::new(
                ForestTime::from_micros(100),
                ForestTime::from_micros(200),
            )
            .unwrap(),
            conditioning: Digest32([3; 32]),
            method: Digest32([4; 32]),
            scope: IntervalScope::Marginal,
        },
        unit,
    )
    .unwrap();
    let mut draft = sample_draft(unit);
    draft.repr = Representation::Interval(iv);
    let claim = Claim::new(
        draft.clone(),
        &[],
        TransformCap::derived(draft.provenance.transform(), EvidenceClass::Measured, true),
    )
    .unwrap();
    assert_eq!(
        eval_with_facts(&claim, base_at(), &neutral_facts()).state(),
        KnowledgeState::Unknown
    );
}

#[test]
fn state_unknown_refused_repr() {
    let mut draft = sample_draft(MeasUnit(11));
    draft.repr = Representation::Refused(Refusal::at(REF_105, "assess.refused").unwrap());
    let claim = Claim::new(
        draft.clone(),
        &[],
        TransformCap::derived(draft.provenance.transform(), EvidenceClass::Measured, true),
    )
    .unwrap();
    assert_eq!(
        eval_with_facts(&claim, base_at(), &neutral_facts()).state(),
        KnowledgeState::Unknown
    );
}

#[test]
fn state_not_applicable_policy() {
    let claim = certified_leaf();
    let mut facts = neutral_facts();
    facts.applicable = false;
    assert_eq!(
        eval_with_facts(&claim, base_at(), &facts).state(),
        KnowledgeState::NotApplicable
    );
}

#[test]
fn state_indeterminate_unbounded_flip_margin() {
    let mut draft = sample_draft(MeasUnit(11));
    draft.uu = Some(UuTerm::FlipMargin(FlipMargin::new(
        Digest32([0x77; 32]),
        ExactQty::new(10, 0, MeasUnit(11)),
        FlipBound::Unbounded,
    )));
    let claim = Claim::new(
        draft.clone(),
        &[],
        TransformCap::derived(draft.provenance.transform(), EvidenceClass::Measured, true),
    )
    .unwrap();
    assert_eq!(
        eval_with_facts(&claim, base_at(), &neutral_facts()).state(),
        KnowledgeState::Indeterminate
    );
}

#[test]
fn state_precedence_chain() {
    // Precedence from highest (0) to lowest (8):
    // Redacted > NotApplicable > NotObservable > Stale > Conflicted > Indeterminate > Unknown > Estimated > Known
    let order = [
        KnowledgeState::Redacted,
        KnowledgeState::NotApplicable,
        KnowledgeState::NotObservable,
        KnowledgeState::Stale,
        KnowledgeState::Conflicted,
        KnowledgeState::Indeterminate,
        KnowledgeState::Unknown,
        KnowledgeState::Estimated,
        KnowledgeState::Known,
    ];

    let plant = |idx: usize, draft: &mut crate::claim::ClaimDraft, facts: &mut StateFacts, enc: &mut bool| {
        match idx {
            0 => facts.rows = RowState::Redacted,
            1 => facts.applicable = false,
            2 => facts.rows = RowState::NotObservable,
            3 => facts.source_revised = true,
            4 => facts.conflicted = true,
            5 => facts.straddles = true,
            6 => draft.absence = Some(AbsenceClass::A4),
            7 => *enc = false,
            8 => {} // Known baseline (certified leaf, neutral facts)
            _ => unreachable!(),
        }
    };

    let mut pairs_checked = 0usize;
    for hi in 0..9 {
        for lo in (hi + 1)..9 {
            let mut draft = sample_draft(MeasUnit(11));
            let mut facts = neutral_facts();
            let mut enc = true;
            // Plant lower-precedence first, then higher-precedence.
            plant(lo, &mut draft, &mut facts, &mut enc);
            plant(hi, &mut draft, &mut facts, &mut enc);
            // Special case: hi == 0 (Redacted) vs lo == 2 (NotObservable) both use facts.rows;
            // plant Redacted via LabelTier::Mnpi so BOTH conditions hold simultaneously!
            if hi == 0 && lo == 2 {
                facts.rows = RowState::NotObservable;
                draft.confidentiality.tier = LabelTier::Mnpi;
            }
            let cap = TransformCap::derived(
                draft.provenance.transform(),
                EvidenceClass::Measured,
                enc,
            );
            let claim = Claim::new(draft, &[], cap).unwrap();
            let out = eval_with_facts(&claim, base_at(), &facts);
            assert_eq!(
                out.state(),
                order[hi],
                "pair ({:?}, {:?}) should yield {:?}",
                order[hi],
                order[lo],
                order[hi]
            );
            pairs_checked += 1;
        }
    }
    assert_eq!(pairs_checked, 36);
}

fn canonical_full_assessment() -> (Claim, ClaimAssessment) {
    let unit = MeasUnit(11);
    let mut draft = sample_draft(unit);
    draft.validity = ValidityBox::new(vec![(
        AxisKey::Code(CodeClassId::new("species").unwrap()),
        AxisBound::Codes(BTreeSet::from([CodeId::new("loblolly").unwrap()])),
    )])
    .unwrap();
    let claim = Claim::new(
        draft.clone(),
        &[],
        TransformCap::derived(draft.provenance.transform(), EvidenceClass::Measured, true),
    )
    .unwrap();
    let scope = claim_scope(&claim);
    let ev_list = [
        CalibrationEvidence::for_test(
            CalibRecordId(Digest32([0x11; 32])),
            CalibEvidenceKind::ProspectiveReceipt,
            scope,
            Digest32([0x01; 32]),
            None,
            None,
            None,
        ),
        CalibrationEvidence::for_test(
            CalibRecordId(Digest32([0x12; 32])),
            CalibEvidenceKind::QuietMonitor,
            scope,
            Digest32([0x01; 32]),
            None,
            None,
            None,
        ),
        CalibrationEvidence::for_test(
            CalibRecordId(Digest32([0x13; 32])),
            CalibEvidenceKind::WithinToleranceCert,
            scope,
            Digest32([0x01; 32]),
            None,
            None,
            Some(Digest32([0xA5; 32])),
        ),
        CalibrationEvidence::for_test(
            CalibRecordId(Digest32([0x14; 32])),
            CalibEvidenceKind::Crossing,
            scope,
            Digest32([0x01; 32]),
            Some(ForecastId(Digest32([0xB5; 32]))),
            None,
            None,
        ),
        CalibrationEvidence::for_test(
            CalibRecordId(Digest32([0x15; 32])),
            CalibEvidenceKind::Hindcast,
            scope,
            Digest32([0x01; 32]),
            None,
            Some(VintageSplitId(Digest32([0xC5; 32]))),
            None,
        ),
    ];
    let act = VerifiedHumanAct::for_test(
        HumanActId(Digest32([0xD5; 32])),
        Principal::Baseline {
            id: BaselineId::new("steward-1").unwrap(),
        },
        scope,
    );
    let facts = neutral_facts();
    let assessment = assess(
        &claim,
        base_at(),
        &[],
        &AssessEvidence {
            calibration: &ev_list,
            acts: &[act],
            facts: &facts,
        },
    )
    .unwrap();
    (claim, assessment)
}

#[test]
fn assessment_determinism_and_field_sensitivity() {
    let (claim, a1) = canonical_full_assessment();
    let (_, a2) = canonical_full_assessment();
    assert_eq!(a1.p8_bytes(), a2.p8_bytes());
    assert_eq!(a1.digest(), a2.digest());

    // Changing any field changes the FMT-ASSESS-1 digest.
    let base_digest = a1.digest();
    let facts = neutral_facts();

    // 1. Different as_of
    let mut at_time = base_at();
    at_time.as_of = ForestTime::from_micros(at_time.as_of.as_micros() + 1);
    let d_time = eval_with_facts(&claim, at_time, &facts).digest();
    assert_ne!(d_time, base_digest);

    // 2. Different policy
    let mut at_pol = base_at();
    at_pol.policy = PolicyDigest(Digest32([0x22; 32]));
    let d_pol = eval_with_facts(&claim, at_pol, &facts).digest();
    assert_ne!(d_pol, base_digest);

    // 3. Different anchor
    let mut at_anc = base_at();
    at_anc.anchor = Anchor::new(vec![(
        fforest_core::ids::LedgerCell::new(1).unwrap(),
        7,
        Digest32([0x33; 32]),
    )])
    .unwrap();
    let d_anc = eval_with_facts(&claim, at_anc, &facts).digest();
    assert_ne!(d_anc, base_digest);

    // 4. Different state
    let mut f_stale = neutral_facts();
    f_stale.source_revised = true;
    assert_ne!(
        eval_with_facts(&claim, base_at(), &f_stale).digest(),
        eval_with_facts(&claim, base_at(), &facts).digest()
    );

    // 5. Different authority
    let act = VerifiedHumanAct::for_test(
        HumanActId(Digest32([0xD5; 32])),
        Principal::Baseline {
            id: BaselineId::new("steward-1").unwrap(),
        },
        claim_scope(&claim),
    );
    let with_act = assess(
        &claim,
        base_at(),
        &[],
        &AssessEvidence {
            calibration: &[],
            acts: &[act],
            facts: &facts,
        },
    )
    .unwrap();
    assert_ne!(
        with_act.digest(),
        eval_with_facts(&claim, base_at(), &facts).digest()
    );

    // 6. Different claim
    let est_c = estimated_leaf();
    assert_ne!(
        eval_with_facts(&est_c, base_at(), &facts).digest(),
        eval_with_facts(&claim, base_at(), &facts).digest()
    );
}

#[test]
fn card_render_keeps_interval_and_drops_non_interval() {
    let unit = MeasUnit(11);
    let iv_claim = certified_leaf();
    let iv_assess = eval_with_facts(&iv_claim, base_at(), &neutral_facts());
    let iv_card = ClaimCard::render(&iv_claim, &iv_assess);
    assert_eq!(iv_card.id(), iv_claim.id);
    assert_eq!(iv_card.state(), KnowledgeState::Known);
    assert!(iv_card.range().is_some());

    // Every non-Interval Representation produces range: None.
    let cls = CodeClassId::new("site_class").unwrap();
    let code = CodeId::new("II").unwrap();
    let table =
        CodeClassTable::new(vec![(cls.clone(), BTreeSet::from([code.clone()]))]).unwrap();
    let non_intervals = [
        Representation::Closed(DistSpec::Normal { mu: 10.0, sd: 2.0 }),
        Representation::Ensemble {
            space: RealizationSpaceId(Digest32([0x55; 32])),
            artifact: Digest32([0x66; 32]),
        },
        Representation::Quantiles(vec![(0.1, 1.0), (0.5, 2.0), (0.9, 3.0)]),
        Representation::Category(CodeClass::new(cls, code, &table).unwrap()),
        Representation::Projected {
            value: ExactQty::new(1200, 0, unit),
            policy: ProjectionPolicyId(Digest32([0x77; 32])),
        },
        Representation::Refused(Refusal::at(REF_105, "render.refused").unwrap()),
    ];
    for repr in non_intervals {
        let mut draft = sample_draft(unit);
        draft.repr = repr;
        let cap = TransformCap::assertion(draft.provenance.transform());
        let claim = Claim::new(draft, &[], cap).unwrap();
        let a = eval_with_facts(&claim, base_at(), &neutral_facts());
        let card = ClaimCard::render(&claim, &a);
        assert_eq!(card.range(), None);
        assert_eq!(card.state(), a.state());
    }
}

fn golden_entries() -> Vec<(&'static str, Vec<u8>)> {
    let ks_pairs = [
        ("knowledge_state_known.bin", KnowledgeState::Known),
        ("knowledge_state_estimated.bin", KnowledgeState::Estimated),
        ("knowledge_state_unknown.bin", KnowledgeState::Unknown),
        ("knowledge_state_conflicted.bin", KnowledgeState::Conflicted),
        ("knowledge_state_stale.bin", KnowledgeState::Stale),
        (
            "knowledge_state_not_observable.bin",
            KnowledgeState::NotObservable,
        ),
        ("knowledge_state_redacted.bin", KnowledgeState::Redacted),
        (
            "knowledge_state_indeterminate.bin",
            KnowledgeState::Indeterminate,
        ),
        (
            "knowledge_state_not_applicable.bin",
            KnowledgeState::NotApplicable,
        ),
    ];

    let cf_pairs = [
        (
            "calibration_flag_prospectively_evaluated.bin",
            CalibrationFlag::ProspectivelyEvaluated(CalibRecordId(Digest32([0x01; 32]))),
        ),
        (
            "calibration_flag_no_detected_drift.bin",
            CalibrationFlag::NoDetectedDrift(CalibRecordId(Digest32([0x02; 32]))),
        ),
        (
            "calibration_flag_within_tolerance.bin",
            CalibrationFlag::WithinTolerance(CalibRecordId(Digest32([0x03; 32]))),
        ),
        (
            "calibration_flag_skill_demonstrated.bin",
            CalibrationFlag::SkillDemonstrated {
                record: CalibRecordId(Digest32([0x04; 32])),
                baseline: ForecastId(Digest32([0x05; 32])),
            },
        ),
        ("calibration_flag_uncalibrated.bin", CalibrationFlag::Uncalibrated),
        (
            "calibration_flag_drift_alarm.bin",
            CalibrationFlag::DriftAlarm(CalibRecordId(Digest32([0x06; 32]))),
        ),
        (
            "calibration_flag_hindcast_only.bin",
            CalibrationFlag::HindcastOnly {
                split: VintageSplitId(Digest32([0x07; 32])),
            },
        ),
        (
            "calibration_flag_not_calibratable.bin",
            CalibrationFlag::NotCalibratable {
                reason: NotCalibReason::NeverObserved,
            },
        ),
    ];

    let color_pairs = [
        (
            "color_verified.bin",
            Color::Verified {
                enclosure: Interval::new_exact(
                    ExactQty::new(1180, 0, MeasUnit(11)),
                    ExactQty::new(1240, 0, MeasUnit(11)),
                )
                .unwrap(),
            },
        ),
        (
            "color_validated.bin",
            Color::Validated {
                regime: ValidityBox::new(vec![(
                    AxisKey::Code(CodeClassId::new("species").unwrap()),
                    AxisBound::Codes(BTreeSet::from([CodeId::new("loblolly").unwrap()])),
                )])
                .unwrap(),
                dataset: Digest32([0xA5; 32]),
            },
        ),
        (
            "color_estimated_some.bin",
            Color::Estimated {
                estimator: EstimatorId::new("fia.v1").unwrap(),
                dispersion: Some(DistSpec::Normal { mu: 10.0, sd: 2.0 }),
            },
        ),
        (
            "color_estimated_none.bin",
            Color::Estimated {
                estimator: EstimatorId::new("composed").unwrap(),
                dispersion: None,
            },
        ),
    ];

    let mut out: Vec<(&'static str, Vec<u8>)> = Vec::new();
    for (name, st) in ks_pairs {
        out.push((name, codec::encode_knowledge_state(st).to_vec()));
    }
    for (name, fl) in cf_pairs {
        out.push((name, codec::encode_calibration_flag(&fl)));
    }
    for (name, col) in color_pairs {
        out.push((name, canonical::to_bytes(&col).unwrap()));
    }

    let (full_claim, full_assess) = canonical_full_assessment();
    let full_json = full_assess.p8_bytes();
    let full_digest = format!("{}\n", full_assess.digest().to_hex()).into_bytes();
    out.push(("assessment_full.json", full_json));
    out.push(("assessment_full.digest", full_digest));

    let iv_card = ClaimCard::render(&full_claim, &full_assess);
    out.push(("card_render_interval.bin", iv_card.p8_bytes()));

    let cl_claim = estimated_leaf();
    let cl_assess = eval_with_facts(&cl_claim, base_at(), &neutral_facts());
    let cl_card = ClaimCard::render(&cl_claim, &cl_assess);
    out.push(("card_render_closed.bin", cl_card.p8_bytes()));

    out.sort_by_key(|(name, _)| *name);
    out
}

#[test]
fn goldens_roundtrip_and_sha256sums() {
    let entries = golden_entries();
    assert_eq!(entries.len(), 25);

    let frozen: [(&str, &[u8]); 25] = [
        (
            "assessment_full.digest",
            include_bytes!("../../../../../tests/golden/assessment/assessment_full.digest"),
        ),
        (
            "assessment_full.json",
            include_bytes!("../../../../../tests/golden/assessment/assessment_full.json"),
        ),
        (
            "calibration_flag_drift_alarm.bin",
            include_bytes!("../../../../../tests/golden/assessment/calibration_flag_drift_alarm.bin"),
        ),
        (
            "calibration_flag_hindcast_only.bin",
            include_bytes!("../../../../../tests/golden/assessment/calibration_flag_hindcast_only.bin"),
        ),
        (
            "calibration_flag_no_detected_drift.bin",
            include_bytes!("../../../../../tests/golden/assessment/calibration_flag_no_detected_drift.bin"),
        ),
        (
            "calibration_flag_not_calibratable.bin",
            include_bytes!("../../../../../tests/golden/assessment/calibration_flag_not_calibratable.bin"),
        ),
        (
            "calibration_flag_prospectively_evaluated.bin",
            include_bytes!("../../../../../tests/golden/assessment/calibration_flag_prospectively_evaluated.bin"),
        ),
        (
            "calibration_flag_skill_demonstrated.bin",
            include_bytes!("../../../../../tests/golden/assessment/calibration_flag_skill_demonstrated.bin"),
        ),
        (
            "calibration_flag_uncalibrated.bin",
            include_bytes!("../../../../../tests/golden/assessment/calibration_flag_uncalibrated.bin"),
        ),
        (
            "calibration_flag_within_tolerance.bin",
            include_bytes!("../../../../../tests/golden/assessment/calibration_flag_within_tolerance.bin"),
        ),
        (
            "card_render_closed.bin",
            include_bytes!("../../../../../tests/golden/assessment/card_render_closed.bin"),
        ),
        (
            "card_render_interval.bin",
            include_bytes!("../../../../../tests/golden/assessment/card_render_interval.bin"),
        ),
        (
            "color_estimated_none.bin",
            include_bytes!("../../../../../tests/golden/assessment/color_estimated_none.bin"),
        ),
        (
            "color_estimated_some.bin",
            include_bytes!("../../../../../tests/golden/assessment/color_estimated_some.bin"),
        ),
        (
            "color_validated.bin",
            include_bytes!("../../../../../tests/golden/assessment/color_validated.bin"),
        ),
        (
            "color_verified.bin",
            include_bytes!("../../../../../tests/golden/assessment/color_verified.bin"),
        ),
        (
            "knowledge_state_conflicted.bin",
            include_bytes!("../../../../../tests/golden/assessment/knowledge_state_conflicted.bin"),
        ),
        (
            "knowledge_state_estimated.bin",
            include_bytes!("../../../../../tests/golden/assessment/knowledge_state_estimated.bin"),
        ),
        (
            "knowledge_state_indeterminate.bin",
            include_bytes!("../../../../../tests/golden/assessment/knowledge_state_indeterminate.bin"),
        ),
        (
            "knowledge_state_known.bin",
            include_bytes!("../../../../../tests/golden/assessment/knowledge_state_known.bin"),
        ),
        (
            "knowledge_state_not_applicable.bin",
            include_bytes!("../../../../../tests/golden/assessment/knowledge_state_not_applicable.bin"),
        ),
        (
            "knowledge_state_not_observable.bin",
            include_bytes!("../../../../../tests/golden/assessment/knowledge_state_not_observable.bin"),
        ),
        (
            "knowledge_state_redacted.bin",
            include_bytes!("../../../../../tests/golden/assessment/knowledge_state_redacted.bin"),
        ),
        (
            "knowledge_state_stale.bin",
            include_bytes!("../../../../../tests/golden/assessment/knowledge_state_stale.bin"),
        ),
        (
            "knowledge_state_unknown.bin",
            include_bytes!("../../../../../tests/golden/assessment/knowledge_state_unknown.bin"),
        ),
    ];

    let sums_text = include_str!("../../../../../tests/golden/assessment/SHA256SUMS");
    let mut expected_sums = Vec::with_capacity(25);
    let mut full_json: Option<&[u8]> = None;
    let mut full_digest: Option<&[u8]> = None;

    for ((gen_name, gen_bytes), (frz_name, frz_bytes)) in entries.iter().zip(frozen.iter()) {
        assert_eq!(gen_name, frz_name, "golden ordering mismatch");
        assert_eq!(gen_bytes.as_slice(), *frz_bytes, "golden mismatch for {gen_name}");
        expected_sums.push(format!("{}  {gen_name}", sha256(frz_bytes).to_hex()));

        if gen_name.starts_with("knowledge_state_") {
            let dec = codec::decode_knowledge_state(frz_bytes).unwrap();
            assert_eq!(codec::encode_knowledge_state(dec).as_slice(), *frz_bytes);
        } else if gen_name.starts_with("calibration_flag_") {
            let dec = codec::decode_calibration_flag(frz_bytes).unwrap();
            assert_eq!(codec::encode_calibration_flag(&dec).as_slice(), *frz_bytes);
        } else if gen_name.starts_with("color_") {
            let dec: Color = canonical::from_bytes(frz_bytes).unwrap();
            assert_eq!(canonical::to_bytes(&dec).unwrap().as_slice(), *frz_bytes);
        } else if *gen_name == "assessment_full.json" {
            full_json = Some(frz_bytes);
        } else if *gen_name == "assessment_full.digest" {
            full_digest = Some(frz_bytes);
        }
    }

    let expected_sums_text = expected_sums.join("\n") + "\n";
    assert_eq!(sums_text, expected_sums_text, "SHA256SUMS mismatch");

    let json_bytes = full_json.expect("assessment_full.json present");
    let digest_text = std::str::from_utf8(full_digest.expect("assessment_full.digest present"))
        .unwrap()
        .trim();
    assert_eq!(
        digest_text,
        Digest32::derive("FMT-ASSESS-1", json_bytes).to_hex()
    );
}

#[test]
fn e2e_capability_scenarios() {
    // Runs capability-minted scenarios (CalibrationEvidence + VerifiedHumanAct) using
    // the B3D-WP-01a-49 in-crate #[cfg(test)] constructor so zero backdoor public
    // constructors exist and xtask check-caps stays 100% clean.
    let claim = estimated_leaf();
    let cert_leaf = certified_leaf();
    let scope = claim_scope(&claim);
    let cert_scope = claim_scope(&cert_leaf);
    let facts = neutral_facts();
    let at = base_at();

    let run = |step: &str, c: &Claim, cal: &[CalibrationEvidence], acts: &[VerifiedHumanAct]| {
        let out = assess(
            c,
            at.clone(),
            &[],
            &AssessEvidence {
                calibration: cal,
                acts,
                facts: &facts,
            },
        );
        match out {
            Ok(a) => {
                let flags: Vec<String> = a
                    .calibration()
                    .iter()
                    .map(|f| match f {
                        CalibrationFlag::ProspectivelyEvaluated(_) => "ProspectivelyEvaluated".into(),
                        CalibrationFlag::NoDetectedDrift(_) => "NoDetectedDrift".into(),
                        CalibrationFlag::WithinTolerance(_) => "WithinTolerance".into(),
                        CalibrationFlag::SkillDemonstrated { .. } => "SkillDemonstrated".into(),
                        CalibrationFlag::Uncalibrated => "Uncalibrated".into(),
                        CalibrationFlag::DriftAlarm(_) => "DriftAlarm".into(),
                        CalibrationFlag::HindcastOnly { .. } => "HindcastOnly".into(),
                        CalibrationFlag::NotCalibratable { .. } => "NotCalibratable".into(),
                    })
                    .collect();
                let color_tag = match a.color() {
                    Color::Verified { .. } => "Verified",
                    Color::Validated { .. } => "Validated",
                    Color::Estimated { .. } => "Estimated",
                };
                println!(
                    "ASSESS_CAP_RESP:{{\"attested\":{},\"color\":\"{}\",\"digest\":\"{}\",\"flags\":{:?},\"ok\":true,\"state\":\"{}\",\"step\":\"{}\"}}",
                    a.authority().attested,
                    color_tag,
                    a.digest().to_hex(),
                    flags,
                    a.state().as_str(),
                    step,
                );
            }
            Err(r) => {
                println!(
                    "ASSESS_CAP_RESP:{{\"code\":{},\"exit\":{},\"ok\":false,\"step\":\"{}\"}}",
                    r.code().0,
                    r.exit().0,
                    step,
                );
            }
        }
    };

    let r = |n: u8| CalibRecordId(Digest32([n; 32]));
    run(
        "cap_prospective_receipt",
        &claim,
        &[CalibrationEvidence::for_test(
            r(1),
            CalibEvidenceKind::ProspectiveReceipt,
            scope,
            Digest32([1; 32]),
            None,
            None,
            None,
        )],
        &[],
    );
    run(
        "cap_quiet_monitor",
        &claim,
        &[CalibrationEvidence::for_test(
            r(2),
            CalibEvidenceKind::QuietMonitor,
            scope,
            Digest32([1; 32]),
            None,
            None,
            None,
        )],
        &[],
    );
    run(
        "cap_crossing_with_baseline",
        &claim,
        &[CalibrationEvidence::for_test(
            r(3),
            CalibEvidenceKind::Crossing,
            scope,
            Digest32([1; 32]),
            Some(ForecastId(Digest32([9; 32]))),
            None,
            None,
        )],
        &[],
    );
    run(
        "cap_crossing_no_baseline",
        &claim,
        &[CalibrationEvidence::for_test(
            r(4),
            CalibEvidenceKind::Crossing,
            scope,
            Digest32([1; 32]),
            None,
            None,
            None,
        )],
        &[],
    );
    run(
        "cap_within_tolerance_scoped",
        &claim,
        &[CalibrationEvidence::for_test(
            r(5),
            CalibEvidenceKind::WithinToleranceCert,
            scope,
            Digest32([1; 32]),
            None,
            None,
            Some(Digest32([0xA5; 32])),
        )],
        &[],
    );
    run(
        "cap_within_tolerance_unscoped",
        &claim,
        &[CalibrationEvidence::for_test(
            r(6),
            CalibEvidenceKind::WithinToleranceCert,
            Digest32([0xFE; 32]),
            Digest32([1; 32]),
            None,
            None,
            Some(Digest32([0xA5; 32])),
        )],
        &[],
    );
    run(
        "cap_within_tolerance_no_cert",
        &claim,
        &[CalibrationEvidence::for_test(
            r(7),
            CalibEvidenceKind::WithinToleranceCert,
            scope,
            Digest32([1; 32]),
            None,
            None,
            None,
        )],
        &[],
    );
    run(
        "cap_hindcast_trap",
        &claim,
        &[
            CalibrationEvidence::for_test(
                r(8),
                CalibEvidenceKind::Hindcast,
                scope,
                Digest32([1; 32]),
                None,
                Some(VintageSplitId(Digest32([0x55; 32]))),
                None,
            ),
            CalibrationEvidence::for_test(
                r(8),
                CalibEvidenceKind::WithinToleranceCert,
                scope,
                Digest32([1; 32]),
                None,
                None,
                Some(Digest32([0xA5; 32])),
            ),
        ],
        &[],
    );
    run(
        "cap_hindcast_no_split",
        &claim,
        &[CalibrationEvidence::for_test(
            r(9),
            CalibEvidenceKind::Hindcast,
            scope,
            Digest32([1; 32]),
            None,
            None,
            None,
        )],
        &[],
    );
    run(
        "cap_drift_alarm_same_scope_suspends",
        &cert_leaf,
        &[
            CalibrationEvidence::for_test(
                r(10),
                CalibEvidenceKind::WithinToleranceCert,
                cert_scope,
                Digest32([1; 32]),
                None,
                None,
                Some(Digest32([0xA5; 32])),
            ),
            CalibrationEvidence::for_test(
                r(11),
                CalibEvidenceKind::DriftAlarm,
                cert_scope,
                Digest32([1; 32]),
                None,
                None,
                None,
            ),
        ],
        &[],
    );
    run(
        "cap_drift_alarm_other_scope_leaves_validated",
        &cert_leaf,
        &[
            CalibrationEvidence::for_test(
                r(12),
                CalibEvidenceKind::WithinToleranceCert,
                cert_scope,
                Digest32([1; 32]),
                None,
                None,
                Some(Digest32([0xA5; 32])),
            ),
            CalibrationEvidence::for_test(
                r(13),
                CalibEvidenceKind::DriftAlarm,
                Digest32([0xDD; 32]),
                Digest32([1; 32]),
                None,
                None,
                None,
            ),
        ],
        &[],
    );
    run(
        "cap_unbound_receipt_232",
        &claim,
        &[CalibrationEvidence::for_test(
            CalibRecordId(Digest32([0; 32])),
            CalibEvidenceKind::ProspectiveReceipt,
            scope,
            Digest32([1; 32]),
            None,
            None,
            None,
        )],
        &[],
    );
    run(
        "cap_authority_verified_acts",
        &claim,
        &[],
        &[
            VerifiedHumanAct::for_test(
                HumanActId(Digest32([0x99; 32])),
                Principal::Baseline {
                    id: BaselineId::new("steward-1").unwrap(),
                },
                scope,
            ),
            VerifiedHumanAct::for_test(
                HumanActId(Digest32([0x11; 32])),
                Principal::Baseline {
                    id: BaselineId::new("steward-2").unwrap(),
                },
                scope,
            ),
        ],
    );
}
