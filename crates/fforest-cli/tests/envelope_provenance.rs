//! Integration tests running `BD-108`'s §33.7 provenance fold through `BD-303`'s `FMT-ENV-1`
//! `Envelope` (`provenance_null_empty`, `provenance_t2_t3_keeps_notice`,
//! `provenance_t2_missing_notice_253`, `provenance_restricted_mask_hidden`,
//! `provenance_synthetic_or`).

use fforest_cli::envelope::{
    AnchorView, CeilingId, Data, Envelope, Epistemic, EpistemicFold, FamilyKind,
    NonDecisionReason, Status, ViewKind, WorldView, validate,
};
use fforest_core::authz::{IsolationBoundary, Label, LabelTier, LicenceTier, LicenceTierKey};
use fforest_core::data_contract::licence_check::admit;
use fforest_core::data_contract::notice_bundle::{TermsEntry, TermsIndex, build_notice, notice_digest};
use fforest_core::data_contract::provenance::{
    AdmittedInput, CallerClearance, GapMaskRef, fold as fold_provenance, is_decision_grade,
};
use fforest_core::data_contract::{DataSourceRecord, MvcTier, ProductPolicy};
use fforest_core::ids::{
    Anchor, BuildDigest, Digest32, LedgerCell, SchemaId, Sha256, TenantId, VerbId, WorldId,
};
use fforest_core::refusal::{
    ArgName, ExitCode, Milestone, REF_253, VerbKind, VerbSpec, VerbTable,
};
use fforest_core::time::{CivilDate, ForestTime, RecordTime, TimeBounds, TimeEvidence, TimeSource};
use fforest_core::units::EvidenceClass;

fn stamp() -> RecordTime {
    let t = ForestTime::from_micros(1_767_225_600_000_000);
    TimeBounds::new(
        t,
        t,
        TimeEvidence {
            source: TimeSource::Mirror,
            receipt: None,
        },
    )
    .expect("valid point record time")
}

fn verbs() -> VerbTable {
    VerbTable::new(
        vec![VerbSpec {
            name: VerbId("triage".to_owned()),
            milestone: Milestone::M0,
            kind: VerbKind::Read,
            args: vec![ArgName::new("--json").unwrap()],
        }],
        Milestone::M1,
    )
    .expect("verbs")
}

fn world() -> WorldView {
    WorldView::m1(ViewKind::Sim, Some(WorldId(Digest32([0x44; 32]))), None, None)
}

fn anchor() -> AnchorView {
    let cells = Anchor::new(vec![(LedgerCell::new(1).unwrap(), 1, Digest32([0x11; 32]))]).unwrap();
    AnchorView {
        as_of: ForestTime::from_micros(1_767_225_600_000_000),
        build: BuildDigest(Digest32([0x22; 32])),
        cells,
        data_hash: Digest32([0x33; 32]),
        freshness: "current".to_owned(),
        stale_parents: vec![],
    }
}

fn t2_input() -> (AdmittedInput, Sha256) {
    let on = CivilDate::new(2026, 4, 1).unwrap();
    let rec = DataSourceRecord {
        source_id: "fx.t2open.a.2026".into(),
        canonical_url: "https://example.org/a".into(),
        retrieved: stamp(),
        content_sha256: Sha256([0x11; 32]),
        terms_url: "https://creativecommons.org/licenses/by/4.0/".into(),
        terms_sha256: Sha256([0xaa; 32]),
        vintage_tag: "2026".into(),
        products: Vec::new(),
        coverage_mask_ref: None,
        licence: LicenceTier::T2OpenAttribution {
            licence_id: "CC-BY-4.0".into(),
            required_notice: "Synthetic T2 Dataset A.".into(),
            change_note_required: false,
        },
        confidentiality: Label::public(),
        mvc_tier: MvcTier::Mvc0Wedge,
        dialect_id: "fx.a.v1".into(),
    };
    let lic = admit(&rec, &ProductPolicy::PublicCore, &[], on).unwrap();
    let mut terms = TermsIndex::new();
    terms.insert(
        "fx.t2open.a.2026",
        TermsEntry {
            licence_url: rec.terms_url.clone(),
            terms_sha256: Some(rec.terms_sha256),
            change_note_required: false,
        },
    );
    let (bundle, _) = build_notice(&lic, &terms).unwrap();
    let d = notice_digest(&bundle).unwrap();
    let input = AdmittedInput {
        synthetic: false,
        mvc_tier: Some(MvcTier::Mvc0Wedge),
        licences: lic,
        confidentiality: Label::public(),
        notice_bundle: Some(bundle),
        notice_digest: Some(d),
        coverage_gaps: vec![GapMaskRef {
            digest: Digest32([0x22; 32]),
            label: Label::public(),
        }],
    };
    (input, d)
}

fn t3_input() -> AdmittedInput {
    let on = CivilDate::new(2026, 4, 1).unwrap();
    let rec = DataSourceRecord {
        source_id: "fx.t3facts.b.2026".into(),
        canonical_url: "https://example.org/b".into(),
        retrieved: stamp(),
        content_sha256: Sha256([0x33; 32]),
        terms_url: "https://example.org/b/terms".into(),
        terms_sha256: Sha256([0xbb; 32]),
        vintage_tag: "2026".into(),
        products: Vec::new(),
        coverage_mask_ref: None,
        licence: LicenceTier::T3IsolatedOrFactsOnly {
            boundary: IsolationBoundary::FactsOnlyNoRawExport,
            max_verbatim_bytes: 280,
        },
        confidentiality: Label::public(),
        mvc_tier: MvcTier::Mvc1DualRegion,
        dialect_id: "fx.b.v1".into(),
    };
    let lic = admit(&rec, &ProductPolicy::PublicCore, &[], on).unwrap();
    let mut restricted_label = Label::public();
    restricted_label.tier = LabelTier::Internal;
    restricted_label
        .tenants
        .insert(TenantId("tenant-secret".into()));
    AdmittedInput {
        synthetic: false,
        mvc_tier: Some(MvcTier::Mvc1DualRegion),
        licences: lic,
        confidentiality: Label::public(),
        notice_bundle: None,
        notice_digest: None,
        coverage_gaps: vec![
            GapMaskRef {
                digest: Digest32([0x11; 32]),
                label: Label::public(),
            },
            GapMaskRef {
                digest: Digest32([0xee; 32]),
                label: restricted_label,
            },
        ],
    }
}

fn fold_with_prov(decision_grade: bool) -> EpistemicFold {
    EpistemicFold {
        decision_grade,
        active_claim_ceiling: CeilingId::new("M1").unwrap(),
        non_decision_reasons: if decision_grade {
            vec![]
        } else {
            vec![NonDecisionReason::EmptyData]
        },
        weakest_class: EvidenceClass::Assertion,
        weakest_color: None,
        states: vec![],
        uu: vec![],
        calibration: vec![],
        families: vec![FamilyKind::World],
        absence: vec![],
    }
}

#[test]
fn provenance_null_empty() {
    let prov = fold_provenance(&[], &CallerClearance::public()).unwrap();
    assert!(!is_decision_grade(&prov, false));
    assert!(prov.mvc_tier.is_none());
    assert!(prov.license_ceiling.is_none());
    assert!(prov.notice_digest.is_none());
    assert!(prov.coverage_gaps.is_empty());

    let env = Envelope::ok(
        VerbId("triage".to_owned()),
        SchemaId("triage.v1".to_owned()),
        world(),
        anchor(),
        Data::Empty,
        Epistemic::compose(fold_with_prov(false), prov),
    );
    let line = env.to_json_line().unwrap();
    validate(line.as_bytes(), &verbs()).unwrap();
    assert!(line.contains("\"mvc_tier\":null"));
    assert!(line.contains("\"license_ceiling\":null"));
    assert!(line.contains("\"notice_digest\":null"));
    assert!(line.contains("\"coverage_gaps\":[]"));
    assert!(line.contains("\"decision_grade\":false"));
}

#[test]
fn provenance_t2_t3_keeps_notice() {
    let (a, expected_notice) = t2_input();
    let b = t3_input();
    let prov = fold_provenance(&[a, b], &CallerClearance::public()).unwrap();
    assert_eq!(prov.notice_digest, Some(expected_notice));
    assert_eq!(prov.license_ceiling, Some(LicenceTierKey::T3));
    assert!(prov
        .confidentiality_join
        .licences
        .sources
        .contains_key("fx.t2open.a.2026"));
    assert!(prov
        .confidentiality_join
        .licences
        .sources
        .contains_key("fx.t3facts.b.2026"));

    let env = Envelope::ok(
        VerbId("triage".to_owned()),
        SchemaId("triage.v1".to_owned()),
        world(),
        anchor(),
        Data::Empty,
        Epistemic::compose(fold_with_prov(false), prov),
    );
    let line = env.to_json_line().unwrap();
    validate(line.as_bytes(), &verbs()).unwrap();
    assert!(line.contains(&expected_notice.to_hex()));
}

#[test]
fn provenance_t2_missing_notice_253() {
    let (mut a, _) = t2_input();
    a.notice_bundle = None;
    let b = t3_input();
    let refusal = fold_provenance(&[a, b], &CallerClearance::public()).unwrap_err();
    assert_eq!(refusal.code(), REF_253);
    assert_eq!(refusal.exit(), ExitCode(7));

    let env = Envelope::refused(
        VerbId("triage".to_owned()),
        world(),
        anchor(),
        refusal,
        Epistemic::empty_data(CeilingId::new("M1").unwrap()),
    );
    assert_eq!(env.status, Status::Refused);
    assert_eq!(env.exit, ExitCode(7));
    let line = env.to_json_line().unwrap();
    validate(line.as_bytes(), &verbs()).unwrap();
    assert!(line.contains("FFOREST-REF-253"));
}

#[test]
fn provenance_restricted_mask_hidden() {
    let (a, _) = t2_input();
    let b = t3_input();
    let restricted = Digest32([0xee; 32]);
    let prov = fold_provenance(&[a, b], &CallerClearance::public()).unwrap();
    assert!(!prov.coverage_gaps.contains(&restricted));

    let env = Envelope::ok(
        VerbId("triage".to_owned()),
        SchemaId("triage.v1".to_owned()),
        world(),
        anchor(),
        Data::Empty,
        Epistemic::compose(fold_with_prov(false), prov),
    );
    let line = env.to_json_line().unwrap();
    validate(line.as_bytes(), &verbs()).unwrap();
    assert!(!line.contains(&restricted.to_hex()));
}

#[test]
fn provenance_synthetic_or() {
    let (mut a, _) = t2_input();
    a.synthetic = true;
    let b = t3_input();
    let prov = fold_provenance(&[a, b], &CallerClearance::public()).unwrap();
    assert!(prov.synthetic);
    assert!(!is_decision_grade(&prov, true));

    let env = Envelope::ok(
        VerbId("triage".to_owned()),
        SchemaId("triage.v1".to_owned()),
        world(),
        anchor(),
        Data::Empty,
        Epistemic::compose(fold_with_prov(false), prov),
    );
    let line = env.to_json_line().unwrap();
    validate(line.as_bytes(), &verbs()).unwrap();
    assert!(line.contains("\"synthetic\":true"));
}
