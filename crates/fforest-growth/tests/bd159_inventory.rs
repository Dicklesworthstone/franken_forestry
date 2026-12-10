//! Comprehensive BD-159 persisted inventory-belief types, `BindsLandbase` stub-preimage check,
//! `MAX_SOBOL_DIM` `FFOREST-REF-715` cap, `B3D-WP-05a-15` `(scope, w_world, r_stand)` matrix
//! (`FFOREST-REF-718`), frozen `RealizationSet` + prefix index preservation, order-independent
//! `EvidenceCut` known-answer digest, pure append-only `EvidenceLog`, `Custom(501)` contract
//! registration, `FFOREST-REF-706`, strict `FMT-BELIEF-1` P-8 canonical JSON v1 rejection tests,
//! all 7 persisted record round-trips (encode(decode(b)) == b and decode(encode(x)) == x), and a
//! 512-case Philox property round-trip covering every `Evidence` variant.

use fforest_core::canonical::{self, Canonical};
use fforest_core::ids::{
    CardRef, CorpusId, CoverageRef, Digest32, EventRef, EvidenceCutId, LandbaseId, MemberId,
    MetricsRef, ObsModelRef, ParamVecRef, PlotId, PriorSetRef, RealizationIdx, RealizationSetId,
    ScaleTicketRef, SnapshotDigest, SourceRef, SpecHash, StandId, SupportRef, TallyRef,
};
use fforest_core::lift::hash::hash_bytes;
use fforest_core::lift::philox::philox4x32_10;
use fforest_core::lift::qmc::MAX_SOBOL_DIM;
use fforest_core::refusal::{REF_218, REF_706, REF_715, REF_718};
use fforest_core::time::ForestTime;
use fforest_core::units::{
    BasisSet, BasisTag, EvidenceClass, ExactQty, Interval, MeasUnit, MoistureBasis, ProductClass,
    QtyValue, Ratio,
};
use fforest_growth::cards::{
    ClimateClassSet, GrowthValidity, InteractionRule, RegimeClassSet, ReleaseSupport, ResponseCard,
    ResponseForm, ResponseTarget, TreatmentKind,
};
use fforest_growth::families::{
    AxisMember, AxisSelection, CoherenceBundle, CoherenceMode, DataLineage, FluxAxis, FormLineage,
    GrowthFamily, SpatialResidualSpec, WorldDraw,
};
use fforest_growth::inventory::{
    AgeProductCell, BeliefScope, BeliefSpec, CUSTOM_GROWTH_EVIDENCE, Evidence, EvidenceCut,
    EvidenceLog, FamilyUpdate, ModelCandidateId, NullCellCounts, PairedBound, RealizationSet,
    RollForwardRecord, Score, SkillTest, UNIT_METRE, UNIT_SHORT_TON, fmt_belief,
    reject_projection_as_evidence,
};
use fforest_growth::state::{Design, ObsBiasDraw, Period, SeedRoot};
use fforest_landbase::{BindsLandbase, Vintage};
use std::collections::BTreeSet;
use std::str::FromStr;

fn ts(s: &str) -> ForestTime {
    ForestTime::from_str(s).unwrap()
}

fn sid(s: &str) -> StandId {
    StandId::new(s).unwrap()
}

fn mid(s: &str) -> MemberId {
    MemberId::new(s).unwrap()
}

fn green_basis() -> BasisSet {
    let mut b = BasisSet::new();
    b.insert(BasisTag::Green);
    b
}

fn sample_cut() -> EvidenceCut {
    EvidenceCut::from_event_digests(
        ts("2027-01-01T00:00:00.000000Z"),
        LandbaseId(Digest32::derive("test/bd159/lb", b"lb-a")),
        &[
            Digest32::derive("test/bd159/ev", b"e1"),
            Digest32::derive("test/bd159/ev", b"e2"),
        ],
    )
}

fn sample_validity() -> GrowthValidity {
    GrowthValidity {
        site_index: Interval::new(50.0, 90.0).unwrap(),
        age_y: Interval::new(5.0, 60.0).unwrap(),
        dbh_in_max: 24.0,
        ba_ft2_ac: Interval::new(10.0, 220.0).unwrap(),
        sdi_max: 450.0,
        release: ReleaseSupport::new(vec![(12, 0), (14, 1)], Digest32::derive("test/rel", b"r"))
            .unwrap(),
        regimes: RegimeClassSet(BTreeSet::from(["planted-pine".to_owned()])),
        climate: ClimateClassSet(BTreeSet::from(["gulf-plain".to_owned()])),
        support: SupportRef(Digest32::derive("test/sup", b"s")),
    }
}

fn sample_family() -> GrowthFamily {
    let ax = FluxAxis::DiameterGrowth;
    let m1 = mid("m-fvs");
    let m2 = mid("m-fia");
    let b_joint = CoherenceBundle::new(
        CoherenceMode::CoherentJoint,
        AxisSelection::new(vec![(ax, m1.clone())]).unwrap(),
        Digest32::derive("test/cov", b"1"),
        Digest32::derive("test/inv", b"1"),
        None,
    );
    let b_adv = CoherenceBundle::new(
        CoherenceMode::AdversarialIncoherent,
        AxisSelection::new(vec![(ax, m2.clone())]).unwrap(),
        Digest32::derive("test/cov", b"2"),
        Digest32::derive("test/inv", b"2"),
        Some(Digest32::derive("test/hb", b"2")),
    );
    GrowthFamily::new(
        vec![(
            ax,
            vec![
                (m1, Ratio::new(1, 2).unwrap()),
                (m2, Ratio::new(1, 2).unwrap()),
            ],
        )],
        vec![b_joint, b_adv],
        vec![Digest32::derive("test/sealed", b"opaque-1")],
    )
}

fn sample_spec(
    scope: BeliefScope,
    w_world: u16,
    r_stand: u8,
    qmc_axes: Vec<FluxAxis>,
    coherence: CoherenceMode,
) -> Result<BeliefSpec, fforest_core::refusal::Refusal> {
    BeliefSpec::new(
        sample_cut(),
        sample_family().id,
        PriorSetRef(Digest32::derive("test/priors", b"p1")),
        vec![ObsModelRef(Digest32::derive("test/obs", b"o1"))],
        SeedRoot([42u8; 32]),
        w_world,
        scope,
        r_stand,
        qmc_axes,
        coherence,
    )
}

fn sample_draw(r: u32, coherence: CoherenceMode) -> WorldDraw {
    WorldDraw {
        r: RealizationIdx(r),
        members: AxisSelection::new(vec![(FluxAxis::DiameterGrowth, mid("m-fvs"))]).unwrap(),
        coherence,
        params: ParamVecRef(Digest32::derive("test/params", &r.to_le_bytes())),
        biases: ObsBiasDraw {
            cruiser: 1.0,
            scale_mc: 1.01,
            lidar: 0.99,
        },
        spatial: Some(SpatialResidualSpec {
            rho: Ratio::new(5, 100).unwrap(),
            range_m: QtyValue {
                v: 0.0,
                unit: UNIT_METRE,
                bases: BasisSet::new(),
            },
            stand_sd: Ratio::new(77, 1000).unwrap(),
        }),
    }
}

fn assert_canonical_roundtrip<T>(record: &T) -> Vec<u8>
where
    T: fmt_belief::BeliefRecord + PartialEq + std::fmt::Debug,
{
    let bytes = fmt_belief::encode(record).expect("encode succeeds");
    let decoded: T = fmt_belief::decode(&bytes).expect("decode succeeds");
    assert_eq!(&decoded, record);
    let reencoded = fmt_belief::encode(&decoded).expect("reencode succeeds");
    assert_eq!(reencoded, bytes);
    bytes
}

#[test]
fn landbase_id_in_seed_cut_certificate() {
    let mut b1 = [0x11u8; 32];
    let lb1 = LandbaseId(Digest32(b1));
    b1[31] ^= 0x01;
    let lb2 = LandbaseId(Digest32(b1));
    let ev = [Digest32::derive("test/ev", b"row-1")];
    let c1 = EvidenceCut::from_event_digests(ts("2027-01-01T00:00:00.000000Z"), lb1, &ev);
    let c2 = EvidenceCut::from_event_digests(ts("2027-01-01T00:00:00.000000Z"), lb2, &ev);
    assert_eq!(BindsLandbase::landbase(&c1), &lb1);
    assert_eq!(BindsLandbase::landbase(&c2), &lb2);
    assert_eq!(c1.events, c2.events);
    assert_ne!(c1.id, c2.id);
}

#[test]
fn qmc_axes_over_10_rejected() {
    assert_eq!(MAX_SOBOL_DIM, 10);
    let err = sample_spec(
        BeliefScope::World,
        64,
        1,
        FluxAxis::ALL[..11].to_vec(),
        CoherenceMode::CoherentJoint,
    )
    .unwrap_err();
    assert_eq!(err.code(), REF_715);
    assert_eq!(err.exit().0, 3);

    assert!(sample_spec(
        BeliefScope::World,
        64,
        1,
        FluxAxis::ALL[..10].to_vec(),
        CoherenceMode::CoherentJoint,
    )
    .is_ok());
    assert!(sample_spec(
        BeliefScope::World,
        64,
        1,
        Vec::new(),
        CoherenceMode::CoherentJoint,
    )
    .is_ok());
}

#[test]
fn qmc_split_in_spec_hash() {
    let a = sample_spec(
        BeliefScope::World,
        64,
        1,
        vec![FluxAxis::DiameterGrowth, FluxAxis::HeightGrowth],
        CoherenceMode::CoherentJoint,
    )
    .unwrap();
    let removed = sample_spec(
        BeliefScope::World,
        64,
        1,
        vec![FluxAxis::DiameterGrowth],
        CoherenceMode::CoherentJoint,
    )
    .unwrap();
    let reordered = sample_spec(
        BeliefScope::World,
        64,
        1,
        vec![FluxAxis::HeightGrowth, FluxAxis::DiameterGrowth],
        CoherenceMode::CoherentJoint,
    )
    .unwrap();
    assert_ne!(a.spec_hash(), removed.spec_hash());
    assert_ne!(a.spec_hash(), reordered.spec_hash());
}

#[test]
fn r_stand_8_single_stand_only() {
    assert!(sample_spec(BeliefScope::World, 64, 1, Vec::new(), CoherenceMode::CoherentJoint).is_ok());
    let err =
        sample_spec(BeliefScope::World, 64, 8, Vec::new(), CoherenceMode::CoherentJoint).unwrap_err();
    assert_eq!(err.code(), REF_718);
    assert_eq!(err.exit().0, 3);
    assert!(sample_spec(
        BeliefScope::SingleStand(sid("S-1")),
        64,
        8,
        Vec::new(),
        CoherenceMode::CoherentJoint,
    )
    .is_ok());
}

#[test]
fn belief_scale_legal_set() {
    let legal = [
        (BeliefScope::World, 64, 1),
        (BeliefScope::SingleStand(sid("S-1")), 64, 1),
        (BeliefScope::SingleStand(sid("S-1")), 64, 8),
        (BeliefScope::BoundaryConvergence(vec![sid("A"), sid("B")]), 128, 1),
        (BeliefScope::BoundaryConvergence(vec![sid("A"), sid("B")]), 64, 8),
    ];
    for (scope, w, r) in legal {
        let spec = sample_spec(scope, w, r, Vec::new(), CoherenceMode::CoherentJoint).unwrap();
        assert_canonical_roundtrip(&spec);
    }

    let illegal = [
        (BeliefScope::World, 128, 8),
        (BeliefScope::World, 64, 2),
        (BeliefScope::World, 32, 1),
        (BeliefScope::SingleStand(sid("S-1")), 128, 1),
        (BeliefScope::BoundaryConvergence(vec![]), 128, 1),
        (BeliefScope::BoundaryConvergence(vec![sid("B"), sid("A")]), 128, 1),
        (BeliefScope::BoundaryConvergence(vec![sid("A"), sid("A")]), 64, 8),
    ];
    let base = sample_spec(BeliefScope::World, 64, 1, Vec::new(), CoherenceMode::CoherentJoint)
        .unwrap();
    for (scope, w, r) in illegal {
        let err = sample_spec(scope.clone(), w, r, Vec::new(), CoherenceMode::CoherentJoint)
            .unwrap_err();
        assert_eq!(err.code(), REF_718);
        assert_eq!(err.exit().0, 3);

        let raw_spec = BeliefSpec {
            scope,
            w_world: w,
            r_stand: r,
            ..base.clone()
        };
        let raw_bytes = canonical::encode(&raw_spec.to_value()).unwrap();
        let dec_err = fmt_belief::decode::<BeliefSpec>(&raw_bytes).unwrap_err();
        assert_eq!(dec_err.code(), REF_718);
        assert_eq!(dec_err.exit().0, 3);
    }
}

#[test]
fn spec_hash_covers_scope_and_coherence() {
    let w = sample_spec(
        BeliefScope::World,
        64,
        1,
        vec![FluxAxis::DiameterGrowth],
        CoherenceMode::CoherentJoint,
    )
    .unwrap();
    let ss = sample_spec(
        BeliefScope::SingleStand(sid("S-1")),
        64,
        1,
        vec![FluxAxis::DiameterGrowth],
        CoherenceMode::CoherentJoint,
    )
    .unwrap();
    let adv = sample_spec(
        BeliefScope::World,
        64,
        1,
        vec![FluxAxis::DiameterGrowth],
        CoherenceMode::AdversarialIncoherent,
    )
    .unwrap();
    assert_ne!(w.spec_hash(), ss.spec_hash());
    assert_ne!(w.spec_hash(), adv.spec_hash());

    let p8 = fmt_belief::encode(&w).unwrap();
    assert_eq!(w.spec_hash(), SpecHash(Digest32::derive("SpecHash", &p8)));
}

#[test]
fn realization_set_roster_frozen_prefix_and_id_rule() {
    let spec = sample_spec(BeliefScope::World, 64, 1, Vec::new(), CoherenceMode::CoherentJoint)
        .unwrap();
    let sh = spec.spec_hash();

    let draws: Vec<WorldDraw> = (0..64)
        .map(|r| sample_draw(r, CoherenceMode::CoherentJoint))
        .collect();
    let set = RealizationSet::freeze(sh, draws.clone()).unwrap();
    let _: RealizationSetId = set.id;
    assert_eq!(set.id, RealizationSet::compute_id(sh, &draws));

    // Out-of-order and duplicate r are refused 218.
    let mut swapped = draws.clone();
    swapped.swap(2, 3);
    assert_eq!(
        RealizationSet::freeze(sh, swapped).unwrap_err().to_refusal().code(),
        REF_218
    );
    let mut dup = draws.clone();
    dup[4].r = dup[3].r;
    assert_eq!(
        RealizationSet::freeze(sh, dup).unwrap_err().to_refusal().code(),
        REF_218
    );

    // Mutating any field of one draw alters RealizationSetId.
    let mut altered = draws.clone();
    altered[0].biases.lidar = 0.98;
    assert_ne!(RealizationSet::freeze(sh, altered).unwrap().id, set.id);

    // Prefix preserves original indices verbatim under a distinct id.
    let prefix = set.prefix(16);
    assert_eq!(prefix.len(), 16);
    assert_ne!(prefix.id, set.id);
    for (i, d) in prefix.draws().iter().enumerate() {
        assert_eq!(d.r.0, i as u32);
        assert_eq!(d, &set.draws()[i]);
    }
    assert_canonical_roundtrip(&prefix);
}

#[test]
fn evidence_cut_order_independent_and_known_answer() {
    let mut d1 = Digest32([0x10u8; 32]);
    let mut d2 = Digest32([0x20u8; 32]);
    if d1.0 > d2.0 {
        std::mem::swap(&mut d1, &mut d2);
    }
    let lb = LandbaseId(Digest32([0x33u8; 32]));
    let at = ts("2027-06-01T00:00:00.000000Z");
    let c_fwd = EvidenceCut::from_event_digests(at, lb, &[d1, d2, d2]);
    let c_rev = EvidenceCut::from_event_digests(at, lb, &[d2, d1, d1]);
    assert_eq!(c_fwd.events, c_rev.events);
    assert_eq!(c_fwd.id, c_rev.id);

    let mut concat = [0u8; 64];
    concat[..32].copy_from_slice(&d1.0);
    concat[32..].copy_from_slice(&d2.0);
    assert_eq!(c_fwd.events, Digest32(hash_bytes(&concat).0));
    let body_bytes = canonical::encode(&c_fwd.body_value()).unwrap();
    assert_eq!(
        c_fwd.id,
        EvidenceCutId(Digest32::derive("EvidenceCutId", &body_bytes))
    );
}

#[test]
fn fmt_belief_noncanonical_trailing_truncated_and_nonfinite_218() {
    let cut = sample_cut();
    let bytes = fmt_belief::encode(&cut).unwrap();
    let text = String::from_utf8(bytes.clone()).unwrap();

    // Whitespace / noncanonical formatting.
    let spaced = format!(" {text}");
    assert_eq!(fmt_belief::decode::<EvidenceCut>(spaced.as_bytes()).unwrap_err().code(), REF_218);

    // Reordered keys.
    let reordered = format!(
        "{{\"landbase\":\"{}\",\"as_of\":{},\"events\":\"{}\",\"id\":\"{}\"}}",
        cut.landbase.0.to_hex(),
        String::from_utf8(canonical::to_bytes(&cut.as_of).unwrap()).unwrap(),
        cut.events.to_hex(),
        cut.id.0.to_hex(),
    );
    assert_eq!(
        fmt_belief::decode::<EvidenceCut>(reordered.as_bytes()).unwrap_err().code(),
        REF_218
    );

    // Unknown key.
    let mut with_extra = text.clone();
    with_extra.pop();
    with_extra.push_str(",\"zz_extra\":1}");
    assert_eq!(
        fmt_belief::decode::<EvidenceCut>(with_extra.as_bytes()).unwrap_err().code(),
        REF_218
    );

    // Trailing byte and truncated bytes.
    let mut trailing = bytes.clone();
    trailing.push(b' ');
    assert_eq!(fmt_belief::decode::<EvidenceCut>(&trailing).unwrap_err().code(), REF_218);
    assert_eq!(
        fmt_belief::decode::<EvidenceCut>(&bytes[..bytes.len() - 1]).unwrap_err().code(),
        REF_218
    );

    // Non-minimal number (1.00).
    let update = FamilyUpdate {
        axis: FluxAxis::DiameterGrowth,
        corpus: CorpusId(Digest32([1u8; 32])),
        ess_over_n: 0.5,
        log_bf: vec![(ModelCandidateId(Digest32([2u8; 32])), 1.0)],
        skill: Vec::new(),
        preferred: None,
    };
    let u_text = String::from_utf8(fmt_belief::encode(&update).unwrap()).unwrap();
    let non_minimal = u_text.replacen(",1]", ",1.00]", 1);
    assert_ne!(non_minimal, u_text);
    assert_eq!(
        fmt_belief::decode::<FamilyUpdate>(non_minimal.as_bytes()).unwrap_err().code(),
        REF_218
    );

    // Non-finite floats refused at encode.
    let mut bad_nan = update.clone();
    bad_nan.ess_over_n = f32::NAN;
    assert_eq!(fmt_belief::encode(&bad_nan).unwrap_err().code(), REF_218);

    let mut bad_inf = update;
    bad_inf.log_bf[0].1 = f64::INFINITY;
    assert_eq!(fmt_belief::encode(&bad_inf).unwrap_err().code(), REF_218);
}

#[test]
fn fmt_belief_unit_checks_218_and_projection_706() {
    let ok = Evidence::scale_ticket(
        ScaleTicketRef::new("T-100").unwrap(),
        ProductClass::Sawlog,
        QtyValue {
            v: 28.5,
            unit: UNIT_SHORT_TON,
            bases: green_basis(),
        },
        MoistureBasis::WetBasis,
    )
    .unwrap();
    assert_canonical_roundtrip(&ok);

    // lb (MeasUnit(2)) refused at construction and decode.
    let lb_qty = QtyValue {
        v: 5000.0,
        unit: MeasUnit(2),
        bases: green_basis(),
    };
    assert_eq!(
        Evidence::scale_ticket(
            ScaleTicketRef::new("T-101").unwrap(),
            ProductClass::Pulpwood,
            lb_qty.clone(),
            MoistureBasis::WetBasis,
        )
        .unwrap_err()
        .code(),
        REF_218
    );
    let raw_lb = Evidence::ScaleTicket {
        ticket: ScaleTicketRef::new("T-101").unwrap(),
        product: ProductClass::Pulpwood,
        green_tons: lb_qty,
        mc_basis: MoistureBasis::WetBasis,
    };
    let raw_lb_bytes = canonical::encode(&raw_lb.to_value()).unwrap();
    assert_eq!(fmt_belief::decode::<Evidence>(&raw_lb_bytes).unwrap_err().code(), REF_218);

    // Short ton missing Green basis refused at construction and decode.
    let no_basis_qty = QtyValue {
        v: 12.0,
        unit: UNIT_SHORT_TON,
        bases: BasisSet::new(),
    };
    assert_eq!(
        Evidence::scale_ticket(
            ScaleTicketRef::new("T-102").unwrap(),
            ProductClass::ChipNSaw,
            no_basis_qty.clone(),
            MoistureBasis::DryBasis,
        )
        .unwrap_err()
        .code(),
        REF_218
    );
    let raw_nb = Evidence::ScaleTicket {
        ticket: ScaleTicketRef::new("T-102").unwrap(),
        product: ProductClass::ChipNSaw,
        green_tons: no_basis_qty,
        mc_basis: MoistureBasis::DryBasis,
    };
    let raw_nb_bytes = canonical::encode(&raw_nb.to_value()).unwrap();
    assert_eq!(fmt_belief::decode::<Evidence>(&raw_nb_bytes).unwrap_err().code(), REF_218);

    // Projection submitted as evidence refuses FFOREST-REF-706 (exit 3).
    let r706 = reject_projection_as_evidence("growth.inventory.evidence.yield_table");
    assert_eq!(r706.code(), REF_706);
    assert_eq!(r706.exit().0, 3);
}

#[test]
fn evidence_log_push_supersede_only_and_contract_custom_record() {
    let mut log = EvidenceLog::new();
    let e0 = Evidence::Disturbance {
        event: EventRef(Digest32([1u8; 32])),
    };
    let e1 = Evidence::OwnerPsp {
        plot: PlotId::new("PSP-7").unwrap(),
    };
    let id0 = log.push(e0.clone());
    let id1 = log.supersede(id0, e1.clone());
    assert_eq!(id0, 0);
    assert_eq!(id1, 1);
    assert_eq!(log.len(), 2);
    assert_eq!(log.get(0).unwrap().event, e0);
    assert_eq!(log.get(0).unwrap().supersedes, None);
    assert_eq!(log.get(1).unwrap().event, e1);
    assert_eq!(log.get(1).unwrap().supersedes, Some(0));

    let inv_contract = include_str!("../src/inventory/CONTRACT.md");
    let token = format!("Custom({CUSTOM_GROWTH_EVIDENCE})");
    assert_eq!(inv_contract.matches(&token).count(), 1);
    assert!(inv_contract.contains("author_required = false"));
    // Ensure the line declaring Custom(501) does not trip line-based author_required extraction.
    for line in inv_contract.lines() {
        if line.contains(&token) {
            assert!(!line.contains("author_required"));
        }
    }
}

#[test]
fn fmt_belief_roundtrip_all_7_records() {
    let cut = sample_cut();
    let family = sample_family();
    let spec = sample_spec(
        BeliefScope::SingleStand(sid("STAND-1")),
        64,
        8,
        vec![FluxAxis::DiameterGrowth, FluxAxis::Climate],
        CoherenceMode::CoherentJoint,
    )
    .unwrap();
    let member = AxisMember {
        axis: FluxAxis::DiameterGrowth,
        id: mid("m-fvs"),
        form: FormLineage::ProcessPhysiology,
        data: DataLineage::None,
        validity: sample_validity(),
        card: CardRef(Digest32::derive("test/card", b"1")),
        evidence: EvidenceClass::ModelledCalibrated,
        reads_site_index: true,
        reads_eco_unit: false,
    };
    let response_card = ResponseCard::new(
        TreatmentKind::FertilizeNP,
        ResponseTarget::ResidualOverReference {
            ref_model: mid("m-fvs"),
        },
        None,
        InteractionRule::JointCalibrated {
            combo: vec![TreatmentKind::FertilizeNP, TreatmentKind::Herbicide],
        },
        ResponseForm::WoodQualityShift {
            density_rel: 0.96,
            taper_rel: 1.02,
            branch_index: 1.05,
        },
        Interval::new(0.85, 1.15).unwrap(),
        10,
        Some(Digest32::derive("test/qcov", b"1")),
        sample_validity(),
        SourceRef(Digest32::derive("test/src", b"1")),
        EvidenceClass::ModelledCalibrated,
        None,
    )
    .unwrap();
    let c1 = ModelCandidateId(Digest32::derive("test/cand", b"1"));
    let c2 = ModelCandidateId(Digest32::derive("test/cand", b"2"));
    let skill_pair = |score: Score| SkillTest {
        panel: SnapshotDigest(Digest32::derive("test/panel", b"p")),
        clusters: 48,
        score,
        vs_null: PairedBound {
            mean_reduction: 0.12,
            lower_95_holm: 0.04,
        },
        vs_inflated_single: PairedBound {
            mean_reduction: 0.03,
            lower_95_holm: -0.01,
        },
        null_cells: NullCellCounts {
            exact: 120,
            pooled_origin: 15,
            age_only: 5,
            stdage_unknown: 3,
        },
    };
    let update = FamilyUpdate {
        axis: FluxAxis::DiameterGrowth,
        corpus: CorpusId(Digest32::derive("test/corpus", b"fia-south")),
        ess_over_n: 0.5499,
        log_bf: vec![(c1, 2.995732273553991), (c2, 0.0)],
        skill: vec![
            (c1, skill_pair(Score::Crps)),
            (c1, skill_pair(Score::Mae)),
            (c2, skill_pair(Score::Crps)),
            (c2, skill_pair(Score::Mae)),
        ],
        preferred: None,
    };
    let q = |m: i128| ExactQty::new(m, 2, UNIT_SHORT_TON);
    let rf = RollForwardRecord {
        cell: AgeProductCell::new(sid("STAND-1"), 4, ProductClass::Sawlog).unwrap(),
        period: Period::new(ts("2027-01-01T00:00:00.000000Z"), 5).unwrap(),
        opening: q(10000),
        growth: q(2500),
        mortality: q(300),
        harvest: q(1200),
        remeasure: q(-50),
        reclass_in: q(100),
        reclass_out: q(50),
        closing: q(11000),
    };

    assert_canonical_roundtrip(&spec);
    assert_canonical_roundtrip(&cut);
    assert_canonical_roundtrip(&family);
    assert_canonical_roundtrip(&member);
    assert_canonical_roundtrip(&response_card);
    assert_canonical_roundtrip(&update);
    assert_canonical_roundtrip(&rf);
}

#[test]
fn fmt_belief_roundtrip_512_cases() {
    let key = [0xBD15_9001u32, 0x05A0_0001u32];
    let products = fforest_growth::inventory::PRODUCTS;
    for case in 0..512u32 {
        let w = philox4x32_10([case, 0, 1, 2], key);
        let d = Digest32::derive("test/bd159/prop", &case.to_le_bytes());
        let prod = products[(w[0] as usize) % products.len()];
        let ev = match case % 9 {
            0 => Evidence::CruisePlot {
                design: if w[1] & 1 == 0 {
                    Design::Cruise {
                        prism_baf: Some(10.0 + f32::from((w[1] >> 1) as u8)),
                        plot_ac: None,
                        points: (w[2] as u16).max(1),
                    }
                } else {
                    Design::Lidar
                },
                tally: TallyRef(d),
            },
            1 => Evidence::LidarAba {
                metrics: MetricsRef(d),
                model: CardRef(Digest32::derive("test/bd159/m", &case.to_le_bytes())),
            },
            2 => Evidence::scale_ticket(
                ScaleTicketRef::new(format!("TK-{case}")).unwrap(),
                prod,
                QtyValue {
                    v: f64::from(w[1] % 100_000) / 100.0,
                    unit: UNIT_SHORT_TON,
                    bases: green_basis(),
                },
                if w[2] & 1 == 0 {
                    MoistureBasis::WetBasis
                } else {
                    MoistureBasis::DryBasis
                },
            )
            .unwrap(),
            3 => Evidence::HarvesterStems { file: d },
            4 => Evidence::TreeMapPrior {
                cells: CoverageRef(d),
                vintage: Vintage {
                    year: 2016 + ((w[1] % 12) as u16),
                    edition: format!("ed-{}", w[2] % 5),
                },
            },
            5 => Evidence::FiaPair {
                corpus: CorpusId(d),
                row: w[1],
            },
            6 => Evidence::OwnerPsp {
                plot: PlotId::new(format!("P-{case}")).unwrap(),
            },
            7 => Evidence::Treatment {
                kind: TreatmentKind::ALL[(w[1] as usize) % TreatmentKind::ALL.len()],
                dose: (w[2] & 1 == 0).then(|| QtyValue {
                    v: f64::from(w[3] % 500) / 10.0,
                    unit: MeasUnit(2),
                    bases: BasisSet::new(),
                }),
                at: ts("2027-01-01T00:00:00.000000Z"),
            },
            _ => Evidence::Disturbance { event: EventRef(d) },
        };
        assert_canonical_roundtrip(&ev);

        let cut = EvidenceCut::from_event_digests(
            ts("2027-01-01T00:00:00.000000Z"),
            LandbaseId(d),
            &[d, Digest32::derive("test/bd159/ev2", &w[0].to_le_bytes())],
        );
        assert_canonical_roundtrip(&cut);

        let rf = RollForwardRecord {
            cell: AgeProductCell::new(sid(&format!("ST-{}", case % 32)), (w[0] % 20) as u8, prod)
                .unwrap(),
            period: Period::new(ts("2027-01-01T00:00:00.000000Z"), ((w[1] % 5) + 1) as u8)
                .unwrap(),
            opening: ExactQty::new(i128::from(w[0]), 2, UNIT_SHORT_TON),
            growth: ExactQty::new(i128::from(w[1]), 2, UNIT_SHORT_TON),
            mortality: ExactQty::new(i128::from(w[2] % 10_000), 2, UNIT_SHORT_TON),
            harvest: ExactQty::new(i128::from(w[3] % 10_000), 2, UNIT_SHORT_TON),
            remeasure: ExactQty::new(i128::from((w[2] as i32) % 500), 2, UNIT_SHORT_TON),
            reclass_in: ExactQty::new(0, 2, UNIT_SHORT_TON),
            reclass_out: ExactQty::new(0, 2, UNIT_SHORT_TON),
            closing: ExactQty::new(i128::from(w[0]) + i128::from(w[1]), 2, UNIT_SHORT_TON),
        };
        assert_canonical_roundtrip(&rf);
    }
}
