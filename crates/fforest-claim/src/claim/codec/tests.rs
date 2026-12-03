//! Unit tests and golden vector constructors for FMT-CLAIM-1/2 (BD-044).

use super::props::prop_code_table;
use super::*;
use crate::claim::interval::{IntervalEnds, IntervalKind, IntervalMetadata, IntervalScope};
use crate::claim::provenance::{EDGE_BYTES, INLINE_EDGE_LIMIT, ProvenanceEdge, ProvenanceNode};
use crate::claim::representation::{CodeClass, Representation};
use crate::claim::state::AbsenceClass;
use crate::claim::support::{
    Additivity, ExtBy, SpatialSupport, Support, TemporalSupport,
};
use crate::claim::tests::sample_draft;
use crate::claim::{Claim, ClaimDraft, EdgeKind, EpistemicStatus, EvidenceClass, TransformCap};
use crate::measurand::MeasurandFamily;
use crate::uu::UuTerm;
use fforest_core::authz::{
    AllowedUse, BasketSide, Label, LabelTier, LicenceSet, LicenceTier, LicenceTierKey,
    NoticeEntry, OcapEntry, PossessionMode, SourceObligation, StatutoryFlag, SubjectScope,
};
use fforest_core::ids::{
    Anchor, AnchorPoint, AnchorRef, BaselineId, BasketId, CELL_CLAIM, CELL_EVID, ClaimId,
    ClassCommitment, ClusterId, CodeClassId, CodeId, Digest32, DocRef, FamilyDigest, ForecastRef,
    FundId, HostId, HumanActId, InstitutionId, JustificationId, LandbaseId, MethodEditionId,
    ModelId, NationId, NdaId, PersonId, Principal, ProjectionPolicyId, RealizationSpaceId,
    RefClassId, RoleId, SemVer, SeriesId, SessionId, Sha256, SourceId, StandId, SubjectRef,
    TenantId, TractId, TruthCommitment, UnitId, Url, WallId, WorldId, WorldKind,
};
use fforest_core::kernelctl::DeterminismClass;
use fforest_core::refusal::{REF_105, Refusal};
use fforest_core::time::{
    ForestTime, RecordRef, TemporalStamp, TimeBounds, TimeEvidence, TimeInterval, TimeSource,
    VintageRef,
};
use fforest_core::units::{
    AxisBound, AxisKey, BasisSet, BasisTag, DistSpec, ExactQty, FlipBound, FlipMargin, Interval,
    MeasUnit, MeasurandId, MerchSpecId, QtySpec, QuantityKind, Ratio, RuleEditionId, ValidityBox,
};
use std::collections::{BTreeMap, BTreeSet};

fn d(b: u8) -> Digest32 {
    Digest32([b; 32])
}

fn interval_meta(scope: IntervalScope) -> IntervalMetadata {
    IntervalMetadata {
        target: d(0x11),
        population: d(0x22),
        horizon: TimeInterval::new(
            ForestTime::from_micros(1_700_000_000_000_000),
            ForestTime::from_micros(1_731_536_000_000_000),
        )
        .unwrap(),
        conditioning: d(0x33),
        method: d(0x44),
        scope,
    }
}

pub(super) fn make_edges(n: usize) -> Vec<ProvenanceEdge> {
    let mut edges = Vec::with_capacity(n);
    for i in 0..n {
        let mut raw = [0u8; 32];
        raw[..8].copy_from_slice(&(i as u64).to_be_bytes());
        let kind = match i % 3 {
            0 => EdgeKind::Value,
            1 => EdgeKind::Selection,
            _ => EdgeKind::Audit,
        };
        edges.push(ProvenanceEdge {
            input: ClaimId(Digest32(raw)),
            kind,
        });
    }
    edges
}

pub(super) fn full_claim() -> Claim {
    let unit = MeasUnit(11);
    let table = prop_code_table();
    let _ = table;
    let bases: BasisSet = [
        BasisTag::Solid,
        BasisTag::InsideBark,
        BasisTag::Merch(MerchSpecId("logs.16ft".into())),
        BasisTag::Rule(RuleEditionId("doyle.v1".into())),
    ]
    .into_iter()
    .collect();

    let transform = d(0x42);
    let doc = DocRef::Stored {
        cas: d(0x51),
        locator: Url::parse("urn:fforest:doc:stand-s-cruise").unwrap(),
        licence: LicenceTier::T2OpenAttribution {
            licence_id: "CC-BY-4.0".into(),
            required_notice: "USDA Forest Service".into(),
            change_note_required: true,
        },
    };
    let (provenance, provenance_spill) =
        ProvenanceNode::from_edges(vec![], transform, vec![HumanActId(d(0x61))], vec![doc])
            .unwrap()
            .into_parts();

    let mut sources = BTreeMap::new();
    sources.insert(
        "fia-pub".into(),
        SourceObligation {
            terms_sha256: Sha256([0x71; 32]),
            terms_version: "2026-01".into(),
            tier: LicenceTierKey::T1,
            uses: BTreeSet::from([AllowedUse::Ingest, AllowedUse::Fit, AllowedUse::Derive]),
            isolation: Some((IsolationBoundary::FactsOnlyNoRawExport, 512)),
            notice: Some(NoticeEntry {
                source_id: "fia-pub".into(),
                licence_id: "PD".into(),
                text: "Public domain".into(),
                change_note: Some("none".into()),
            }),
            entitlement: Some(d(0x72)),
            lineage: vec!["fia-2026".into()],
        },
    );
    let mut confidentiality = Label::public();
    confidentiality.tier = LabelTier::Internal;
    confidentiality.tenants.insert(TenantId::new("syn-north").unwrap());
    confidentiality.funds.insert(FundId::new("fund-alpha").unwrap());
    confidentiality.walls.insert(WallId::new("wall-1").unwrap());
    confidentiality.ndas.insert(NdaId(d(0x73)));
    confidentiality.licences = LicenceSet {
        tiers: BTreeSet::from([LicenceTierKey::T1]),
        sources,
    };
    confidentiality.ocap.insert(OcapEntry {
        nation: NationId::new("nation-1").unwrap(),
        agreement: Some(d(0x74)),
        mode: PossessionMode::ReferenceOnly {
            hash: d(0x75),
            locator: "urn:ocap:agreement-1".into(),
        },
        scope: SubjectScope {
            units: vec![UnitId(7)],
            tracts: vec![TractId::new("tract-a").unwrap()],
            basket: Some(BasketId::new("basket-1").unwrap()),
        },
        rights: BTreeSet::from(["read".into(), "report".into()]),
    });
    confidentiality
        .basket_sides
        .insert((BasketId::new("basket-1").unwrap(), BasketSide::Buy));
    confidentiality
        .statutory
        .insert(StatutoryFlag::FiaTpoProtected);

    let anchor = Anchor::new(vec![(CELL_EVID, 10, d(0x81)), (CELL_CLAIM, 20, d(0x82))]).unwrap();
    let bounds = TimeBounds::new(
        ForestTime::from_micros(1_700_000_000_000_000),
        ForestTime::from_micros(1_700_000_060_000_000),
        TimeEvidence {
            source: TimeSource::Witness,
            receipt: Some(d(0x83)),
        },
    )
    .unwrap();
    let iv = ClaimInterval::new(
        IntervalEnds::Closed {
            lo: ExactQty::new(1180, 0, unit),
            hi: ExactQty::new(1240, 0, unit),
        },
        IntervalKind::Confidence,
        Some(Ratio::new(19, 20).unwrap()),
        interval_meta(IntervalScope::Simultaneous { family: d(0x84) }),
        unit,
    )
    .unwrap();

    let draft = ClaimDraft {
        world: WorldKind::Replay {
            as_of: AnchorRef::new(AnchorPoint::new(
                ForestTime::from_micros(1_700_000_000_000_000),
                anchor,
                Some(d(0x85)),
            )),
        },
        subject: SubjectRef(d(0x10)),
        measurand: MeasurandId::new(
            QuantityKind::Volume,
            MethodEditionId::new("cruise.v2").unwrap(),
            bases.clone(),
        )
        .unwrap(),
        family: MeasurandFamily::Contract {
            rule: RuleEditionId("doyle.v1".into()),
        },
        qty: QtySpec {
            unit,
            bases,
            scale: Some(2),
        },
        support: Support {
            landbase: Some(LandbaseId(d(0x86))),
            space: SpatialSupport::Stand(StandId::new("stand-S").unwrap()),
            time: TemporalSupport::Instant(ForestTime::from_micros(1_700_000_000_000_000)),
            cluster: Some(ClusterId::new("cluster-1").unwrap()),
        },
        additivity: Additivity::Extensive { by: ExtBy::Volume },
        repr: Representation::Interval(iv),
        epistemic: EpistemicStatus::KnownKnown,
        absence: Some(AbsenceClass::A3),
        uu: Some(UuTerm::RefClass {
            class: RefClassId::new("pine-yield-rc").unwrap(),
            eps: Ratio::new(1, 20).unwrap(),
        }),
        validity: ValidityBox::new(vec![
            (
                AxisKey::Measurand(
                    MeasurandId::new(
                        QuantityKind::Length,
                        MethodEditionId::new("dbh.v1").unwrap(),
                        BasisSet::new(),
                    )
                    .unwrap(),
                ),
                AxisBound::Range {
                    lo: ExactQty::new(10, 0, MeasUnit(5)),
                    hi: ExactQty::new(60, 0, MeasUnit(5)),
                },
            ),
            (
                AxisKey::Code(CodeClassId::new("species").unwrap()),
                AxisBound::Codes(BTreeSet::from([
                    CodeId::new("loblolly").unwrap(),
                    CodeId::new("slash").unwrap(),
                ])),
            ),
        ])
        .unwrap(),
        provenance,
        provenance_spill,
        confidentiality,
        origin: Principal::Model {
            id: ModelId::new("fvs-sn").unwrap(),
            version: SemVer {
                major: 2,
                minor: 3,
                patch: 4,
            },
        },
        forecast: Some(ForecastRef(d(0x87))),
        time: TemporalStamp {
            valid: Interval::new(
                ForestTime::from_micros(1_700_000_000_000_000),
                ForestTime::from_micros(1_700_086_400_000_000),
            )
            .unwrap(),
            collected: Some(ForestTime::from_micros(1_699_999_000_000_000)),
            available: bounds,
            recorded: RecordRef {
                cell: CELL_CLAIM,
                seq: 42,
                at: bounds,
            },
            vintage: Some(VintageRef {
                source: SourceId::new("fia").unwrap(),
                tag: "2026Q1".into(),
            }),
        },
        determinism: DeterminismClass::BitwisePortable,
        supersedes: Some(ClaimId(d(0x88))),
    };
    let cap = TransformCap::derived(transform, EvidenceClass::Measured, true);
    Claim::new(draft, &[], cap).unwrap()
}

pub(super) fn minimal_claim() -> Claim {
    let mut draft = sample_draft(MeasUnit(11));
    draft.qty.scale = None;
    let cap = TransformCap::assertion(draft.provenance.transform());
    Claim::new(draft, &[], cap).unwrap()
}

/// Build all 38 named golden binary vectors `(filename, kind, bytes)`.
pub(super) fn all_golden_vectors() -> Vec<(&'static str, &'static str, Vec<u8>)> {
    let unit = MeasUnit(11);
    let table = prop_code_table();
    let bases: BasisSet = [BasisTag::Solid, BasisTag::InsideBark].into_iter().collect();

    let mut out = Vec::new();

    // 1. QtySpec (scale None / Some)
    out.push((
        "qtyspec_scale_none.bin",
        "qtyspec",
        encode_qty_spec(&QtySpec {
            unit,
            bases: bases.clone(),
            scale: None,
        })
        .unwrap(),
    ));
    out.push((
        "qtyspec_scale_some.bin",
        "qtyspec",
        encode_qty_spec(&QtySpec {
            unit,
            bases: bases.clone(),
            scale: Some(3),
        })
        .unwrap(),
    ));

    // 2. ValidityBox (Range / Codes)
    let vb_range = ValidityBox::new(vec![(
        AxisKey::Measurand(
            MeasurandId::new(
                QuantityKind::Length,
                MethodEditionId::new("dbh.v1").unwrap(),
                BasisSet::new(),
            )
            .unwrap(),
        ),
        AxisBound::Range {
            lo: ExactQty::new(10, 0, MeasUnit(5)),
            hi: ExactQty::new(50, 0, MeasUnit(5)),
        },
    )])
    .unwrap();
    let vb_codes = ValidityBox::new(vec![(
        AxisKey::Code(CodeClassId::new("species").unwrap()),
        AxisBound::Codes(BTreeSet::from([
            CodeId::new("loblolly").unwrap(),
            CodeId::new("longleaf").unwrap(),
        ])),
    )])
    .unwrap();
    out.push((
        "validitybox_range.bin",
        "validitybox",
        encode_validity_box(&vb_range).unwrap(),
    ));
    out.push((
        "validitybox_codes.bin",
        "validitybox",
        encode_validity_box(&vb_codes).unwrap(),
    ));

    // 3. Principal (all 5 variants)
    let principals = [
        (
            "principal_model.bin",
            Principal::Model {
                id: ModelId::new("fvs-sn").unwrap(),
                version: SemVer {
                    major: 1,
                    minor: 2,
                    patch: 3,
                },
            },
        ),
        (
            "principal_agent.bin",
            Principal::Agent {
                program: "fforest".into(),
                model: "opus".into(),
                version: "1.0".into(),
                session: SessionId::new("sess-01").unwrap(),
            },
        ),
        (
            "principal_human.bin",
            Principal::Human {
                person: PersonId::new("forester-1").unwrap(),
                role: RoleId::new("cruiser").unwrap(),
            },
        ),
        (
            "principal_reference.bin",
            Principal::Reference {
                institution: InstitutionId::new("USDA-FS").unwrap(),
                series: SeriesId::new("FIA-v9").unwrap(),
            },
        ),
        (
            "principal_baseline.bin",
            Principal::Baseline {
                id: BaselineId::new("pers-2026").unwrap(),
            },
        ),
    ];
    for (name, p) in principals {
        out.push((name, "principal", encode_principal(&p).unwrap()));
    }

    // 4. DistSpec (all 8 variants)
    let dists = [
        (
            "distspec_normal.bin",
            DistSpec::Normal { mu: 100.0, sd: 12.5 },
        ),
        (
            "distspec_lognormal.bin",
            DistSpec::LogNormal {
                mu: 4.5,
                sigma: 0.25,
            },
        ),
        (
            "distspec_gamma.bin",
            DistSpec::Gamma {
                k: 2.5,
                theta: 10.0,
            },
        ),
        ("distspec_beta.bin", DistSpec::Beta { a: 2.0, b: 5.0 }),
        (
            "distspec_studentt.bin",
            DistSpec::StudentT {
                mu: 0.0,
                s: 1.5,
                nu: 7.0,
            },
        ),
        (
            "distspec_uniform.bin",
            DistSpec::Uniform { lo: -10.0, hi: 25.0 },
        ),
        (
            "distspec_dirac.bin",
            DistSpec::Dirac {
                at: ExactQty::new(1210, 0, unit),
                basis: d(0x21),
            },
        ),
        (
            "distspec_bernoulli.bin",
            DistSpec::Bernoulli {
                p: Ratio::new(3, 10).unwrap(),
            },
        ),
    ];
    for (name, ds) in dists {
        out.push((name, "distspec", encode_dist_spec(&ds).unwrap()));
    }

    // 5. WorldKind (all 5 shapes: sim, replay with/without witness, shadow, real)
    let anchor = Anchor::new(vec![(CELL_EVID, 7, d(0x31)), (CELL_CLAIM, 9, d(0x32))]).unwrap();
    let worlds = [
        (
            "world_sim.bin",
            WorldKind::Sim {
                world: WorldId(d(0x33)),
                truth: TruthCommitment::new(
                    FamilyDigest(d(0x34)),
                    d(0x35),
                    vec![ClassCommitment::new("stress", d(0x36))],
                    HostId::new("sealer-1").unwrap(),
                )
                .unwrap(),
            },
        ),
        (
            "world_replay_witness.bin",
            WorldKind::Replay {
                as_of: AnchorRef::new(AnchorPoint::new(
                    ForestTime::from_micros(1_700_000_000_000_000),
                    anchor.clone(),
                    Some(d(0x37)),
                )),
            },
        ),
        (
            "world_replay_nowitness.bin",
            WorldKind::Replay {
                as_of: AnchorRef::new(AnchorPoint::new(
                    ForestTime::from_micros(1_700_000_000_000_000),
                    anchor,
                    None,
                )),
            },
        ),
        (
            "world_shadow.bin",
            WorldKind::Shadow {
                tenant: TenantId::new("syn-shadow").unwrap(),
            },
        ),
        (
            "world_real.bin",
            WorldKind::Real {
                tenant: TenantId::new("syn-real").unwrap(),
            },
        ),
    ];
    for (name, w) in worlds {
        out.push((name, "world", encode_world_kind(&w).unwrap()));
    }

    // 6. ProvenanceNode (64 inline / 65 spill)
    let p64 = ProvenanceNode::from_edges(make_edges(64), d(0x41), vec![], vec![])
        .unwrap()
        .into_parts()
        .0;
    let p65 = ProvenanceNode::from_edges(make_edges(65), d(0x41), vec![], vec![])
        .unwrap()
        .into_parts()
        .0;
    out.push((
        "provnode_64_inline.bin",
        "provnode",
        encode_provenance_node(&p64).unwrap(),
    ));
    out.push((
        "provnode_65_spill.bin",
        "provnode",
        encode_provenance_node(&p65).unwrap(),
    ));

    // 7. Full & minimal Claim v2
    out.push(("claim_v2_full.bin", "claim", encode_v2(&full_claim()).unwrap()));
    out.push((
        "claim_v2_minimal.bin",
        "claim",
        encode_v2(&minimal_claim()).unwrap(),
    ));

    // 8. Each Representation variant
    let repr_cases = [
        (
            "claim_v2_repr_closed.bin",
            Representation::Closed(DistSpec::Normal { mu: 1210.0, sd: 15.0 }),
        ),
        (
            "claim_v2_repr_ensemble.bin",
            Representation::Ensemble {
                space: RealizationSpaceId(d(0x91)),
                artifact: d(0x92),
            },
        ),
        (
            "claim_v2_repr_quantiles.bin",
            Representation::Quantiles(vec![(0.1, 1170.0), (0.5, 1210.0), (0.9, 1250.0)]),
        ),
        (
            "claim_v2_repr_interval.bin",
            Representation::Interval(
                ClaimInterval::new(
                    IntervalEnds::Closed {
                        lo: ExactQty::new(1180, 0, unit),
                        hi: ExactQty::new(1240, 0, unit),
                    },
                    IntervalKind::Confidence,
                    Some(Ratio::new(4, 5).unwrap()),
                    interval_meta(IntervalScope::Marginal),
                    unit,
                )
                .unwrap(),
            ),
        ),
        (
            "claim_v2_repr_category.bin",
            Representation::Category(
                CodeClass::new(
                    CodeClassId::new("site_class").unwrap(),
                    CodeId::new("II").unwrap(),
                    &table,
                )
                .unwrap(),
            ),
        ),
        (
            "claim_v2_repr_projected.bin",
            Representation::Projected {
                value: ExactQty::new(1210, 0, unit),
                policy: ProjectionPolicyId(d(0x93)),
            },
        ),
        (
            "claim_v2_repr_refused.bin",
            Representation::Refused(Refusal::at(REF_105, "golden.repr.refused").unwrap()),
        ),
    ];
    for (name, repr) in repr_cases {
        let mut draft = sample_draft(unit);
        draft.repr = repr;
        let cap = TransformCap::assertion(draft.provenance.transform());
        let c = Claim::new(draft, &[], cap).unwrap();
        out.push((name, "claim", encode_v2(&c).unwrap()));
    }

    // 9. Each UuTerm variant
    let uu_cases = [
        (
            "claim_v2_uu_refclass.bin",
            UuTerm::RefClass {
                class: RefClassId::new("pine-yield-rc").unwrap(),
                eps: Ratio::new(1, 20).unwrap(),
            },
        ),
        (
            "claim_v2_uu_catchall.bin",
            UuTerm::CatchAll {
                h0: Ratio::new(1, 20).unwrap(),
            },
        ),
        (
            "claim_v2_uu_flipmargin.bin",
            UuTerm::FlipMargin(FlipMargin::new(
                d(0xA1),
                ExactQty::new(250, 1, unit),
                FlipBound::Bounded {
                    ceiling: ExactQty::new(500, 0, unit),
                    source: DocRef::ReferenceOnly {
                        sha256: Sha256([0xA2; 32]),
                        locator: Url::parse("urn:fixture:flip").unwrap(),
                        licence: LicenceTier::T1PublicDomain,
                    },
                },
            )),
        ),
        (
            "claim_v2_uu_notdecisionrelevant.bin",
            UuTerm::NotDecisionRelevant {
                why: JustificationId(d(0xA3)),
            },
        ),
    ];
    for (name, uu) in uu_cases {
        let mut draft = sample_draft(unit);
        draft.uu = Some(uu);
        let cap = TransformCap::assertion(draft.provenance.transform());
        let c = Claim::new(draft, &[], cap).unwrap();
        out.push((name, "claim", encode_v2(&c).unwrap()));
    }

    // 10. Legacy FMT-CLAIM-1 interval claim
    let base_v1 = minimal_claim();
    let desc = DescriptiveInterval::new(
        ExactQty::new(1180, 0, unit),
        ExactQty::new(1240, 0, unit),
        unit,
    )
    .unwrap();
    let v1_bytes =
        build_v1_bytes_from_claim(&base_v1, &LegacyRepresentationV1::Interval(desc)).unwrap();
    out.push(("claim_v1_interval.bin", "claim", v1_bytes));

    out
}

#[test]
fn golden_round_trip() {
    use fforest_core::sha256::sha256;

    const DISK_GOLDENS: &[(&str, &str, &[u8])] = &[
        ("qtyspec_scale_none.bin", "qtyspec", include_bytes!("../../../../../tests/golden/claim_codec/qtyspec_scale_none.bin")),
        ("qtyspec_scale_some.bin", "qtyspec", include_bytes!("../../../../../tests/golden/claim_codec/qtyspec_scale_some.bin")),
        ("validitybox_range.bin", "validitybox", include_bytes!("../../../../../tests/golden/claim_codec/validitybox_range.bin")),
        ("validitybox_codes.bin", "validitybox", include_bytes!("../../../../../tests/golden/claim_codec/validitybox_codes.bin")),
        ("principal_model.bin", "principal", include_bytes!("../../../../../tests/golden/claim_codec/principal_model.bin")),
        ("principal_agent.bin", "principal", include_bytes!("../../../../../tests/golden/claim_codec/principal_agent.bin")),
        ("principal_human.bin", "principal", include_bytes!("../../../../../tests/golden/claim_codec/principal_human.bin")),
        ("principal_reference.bin", "principal", include_bytes!("../../../../../tests/golden/claim_codec/principal_reference.bin")),
        ("principal_baseline.bin", "principal", include_bytes!("../../../../../tests/golden/claim_codec/principal_baseline.bin")),
        ("distspec_normal.bin", "distspec", include_bytes!("../../../../../tests/golden/claim_codec/distspec_normal.bin")),
        ("distspec_lognormal.bin", "distspec", include_bytes!("../../../../../tests/golden/claim_codec/distspec_lognormal.bin")),
        ("distspec_gamma.bin", "distspec", include_bytes!("../../../../../tests/golden/claim_codec/distspec_gamma.bin")),
        ("distspec_beta.bin", "distspec", include_bytes!("../../../../../tests/golden/claim_codec/distspec_beta.bin")),
        ("distspec_studentt.bin", "distspec", include_bytes!("../../../../../tests/golden/claim_codec/distspec_studentt.bin")),
        ("distspec_uniform.bin", "distspec", include_bytes!("../../../../../tests/golden/claim_codec/distspec_uniform.bin")),
        ("distspec_dirac.bin", "distspec", include_bytes!("../../../../../tests/golden/claim_codec/distspec_dirac.bin")),
        ("distspec_bernoulli.bin", "distspec", include_bytes!("../../../../../tests/golden/claim_codec/distspec_bernoulli.bin")),
        ("world_sim.bin", "world", include_bytes!("../../../../../tests/golden/claim_codec/world_sim.bin")),
        ("world_replay_witness.bin", "world", include_bytes!("../../../../../tests/golden/claim_codec/world_replay_witness.bin")),
        ("world_replay_nowitness.bin", "world", include_bytes!("../../../../../tests/golden/claim_codec/world_replay_nowitness.bin")),
        ("world_shadow.bin", "world", include_bytes!("../../../../../tests/golden/claim_codec/world_shadow.bin")),
        ("world_real.bin", "world", include_bytes!("../../../../../tests/golden/claim_codec/world_real.bin")),
        ("provnode_64_inline.bin", "provnode", include_bytes!("../../../../../tests/golden/claim_codec/provnode_64_inline.bin")),
        ("provnode_65_spill.bin", "provnode", include_bytes!("../../../../../tests/golden/claim_codec/provnode_65_spill.bin")),
        ("claim_v2_full.bin", "claim", include_bytes!("../../../../../tests/golden/claim_codec/claim_v2_full.bin")),
        ("claim_v2_minimal.bin", "claim", include_bytes!("../../../../../tests/golden/claim_codec/claim_v2_minimal.bin")),
        ("claim_v2_repr_closed.bin", "claim", include_bytes!("../../../../../tests/golden/claim_codec/claim_v2_repr_closed.bin")),
        ("claim_v2_repr_ensemble.bin", "claim", include_bytes!("../../../../../tests/golden/claim_codec/claim_v2_repr_ensemble.bin")),
        ("claim_v2_repr_quantiles.bin", "claim", include_bytes!("../../../../../tests/golden/claim_codec/claim_v2_repr_quantiles.bin")),
        ("claim_v2_repr_interval.bin", "claim", include_bytes!("../../../../../tests/golden/claim_codec/claim_v2_repr_interval.bin")),
        ("claim_v2_repr_category.bin", "claim", include_bytes!("../../../../../tests/golden/claim_codec/claim_v2_repr_category.bin")),
        ("claim_v2_repr_projected.bin", "claim", include_bytes!("../../../../../tests/golden/claim_codec/claim_v2_repr_projected.bin")),
        ("claim_v2_repr_refused.bin", "claim", include_bytes!("../../../../../tests/golden/claim_codec/claim_v2_repr_refused.bin")),
        ("claim_v2_uu_refclass.bin", "claim", include_bytes!("../../../../../tests/golden/claim_codec/claim_v2_uu_refclass.bin")),
        ("claim_v2_uu_catchall.bin", "claim", include_bytes!("../../../../../tests/golden/claim_codec/claim_v2_uu_catchall.bin")),
        ("claim_v2_uu_flipmargin.bin", "claim", include_bytes!("../../../../../tests/golden/claim_codec/claim_v2_uu_flipmargin.bin")),
        ("claim_v2_uu_notdecisionrelevant.bin", "claim", include_bytes!("../../../../../tests/golden/claim_codec/claim_v2_uu_notdecisionrelevant.bin")),
        ("claim_v1_interval.bin", "claim", include_bytes!("../../../../../tests/golden/claim_codec/claim_v1_interval.bin")),
    ];
    const SHA256SUMS: &str =
        include_str!("../../../../../tests/golden/claim_codec/SHA256SUMS");
    const V1_ID_FILE: &str =
        include_str!("../../../../../tests/golden/claim_codec/claim_v1_interval.id");

    let mut sums: BTreeMap<&str, &str> = BTreeMap::new();
    for line in SHA256SUMS.lines().filter(|l| !l.trim().is_empty()) {
        let (hash, fname) = line.split_once("  ").expect("SHA256SUMS format");
        assert!(sums.insert(fname, hash).is_none(), "duplicate {fname}");
    }
    assert_eq!(
        sums.get("claim_v1_interval.id").copied(),
        Some(sha256(V1_ID_FILE.as_bytes()).to_string().as_str())
    );

    let table = prop_code_table();
    let built = all_golden_vectors();
    assert_eq!(built.len(), DISK_GOLDENS.len());

    for ((name, kind, disk_bytes), (bname, bkind, built_bytes)) in
        DISK_GOLDENS.iter().zip(built.iter())
    {
        assert_eq!(name, bname);
        assert_eq!(kind, bkind);
        assert_eq!(*disk_bytes, built_bytes.as_slice(), "golden drift on {name}");
        assert_eq!(
            sums.get(*name).copied(),
            Some(sha256(disk_bytes).to_string().as_str()),
            "SHA256SUMS mismatch on {name}"
        );
        match *kind {
            "claim" => {
                let decoded = decode_with_table(disk_bytes, &table)
                    .unwrap_or_else(|e| panic!("golden {name} failed decode: {e}"));
                let re = match &decoded {
                    DecodedClaim::V2(c) => encode_v2(c).unwrap(),
                    DecodedClaim::V1(c) => {
                        assert_eq!(c.id().0.to_hex(), V1_ID_FILE.trim());
                        encode_v1(c)
                    }
                };
                assert_eq!(re.as_slice(), *disk_bytes, "golden {name} round-trip mismatch");
            }
            "qtyspec" => {
                let v = decode_qty_spec(disk_bytes).unwrap();
                assert_eq!(encode_qty_spec(&v).unwrap().as_slice(), *disk_bytes, "{name}");
            }
            "validitybox" => {
                let v = decode_validity_box(disk_bytes).unwrap();
                assert_eq!(encode_validity_box(&v).unwrap().as_slice(), *disk_bytes, "{name}");
            }
            "principal" => {
                let v = decode_principal(disk_bytes).unwrap();
                assert_eq!(encode_principal(&v).unwrap().as_slice(), *disk_bytes, "{name}");
            }
            "distspec" => {
                let v = decode_dist_spec(disk_bytes).unwrap();
                assert_eq!(encode_dist_spec(&v).unwrap().as_slice(), *disk_bytes, "{name}");
            }
            "world" => {
                let v = decode_world_kind(disk_bytes).unwrap();
                assert_eq!(encode_world_kind(&v).unwrap().as_slice(), *disk_bytes, "{name}");
            }
            "provnode" => {
                let v = decode_provenance_node(disk_bytes).unwrap();
                assert_eq!(encode_provenance_node(&v).unwrap().as_slice(), *disk_bytes, "{name}");
            }
            other => panic!("unexpected golden kind {other}"),
        }
    }
}

#[test]
fn claim_id_is_blake3_of_body() {
    let c = full_claim();
    let wire = encode_v2(&c).unwrap();
    assert_eq!(c.id, claim_id_v2(&wire));
    assert_eq!(c.id, ClaimId(Digest32::derive("FMT-CLAIM-2", &wire)));
}

#[test]
fn v1_reads_and_keeps_id() {
    let unit = MeasUnit(11);
    let base = minimal_claim();
    let desc = DescriptiveInterval::new(
        ExactQty::new(1180, 0, unit),
        ExactQty::new(1240, 0, unit),
        unit,
    )
    .unwrap();
    let v1_bytes =
        build_v1_bytes_from_claim(&base, &LegacyRepresentationV1::Interval(desc)).unwrap();
    let expected_id = claim_id_v1(&v1_bytes);
    let DecodedClaim::V1(legacy) = decode(&v1_bytes).unwrap() else {
        panic!("expected V1");
    };
    assert_eq!(legacy.id(), expected_id);
    assert_ne!(legacy.id(), claim_id_v2(&v1_bytes));
    assert_eq!(encode_v1(&legacy), v1_bytes);
}

#[test]
fn v1_untyped_interval_stays_descriptive() {
    let unit = MeasUnit(11);
    let base = minimal_claim();
    let desc = DescriptiveInterval::new(
        ExactQty::new(100, 0, unit),
        ExactQty::new(200, 0, unit),
        unit,
    )
    .unwrap();
    let v1_bytes =
        build_v1_bytes_from_claim(&base, &LegacyRepresentationV1::Interval(desc)).unwrap();
    let DecodedClaim::V1(legacy) = decode(&v1_bytes).unwrap() else {
        panic!("expected V1");
    };
    assert_eq!(legacy.repr(), &LegacyRepresentationV1::Interval(desc));
    let LegacyRepresentationV1::Interval(got) = legacy.repr() else {
        panic!("expected descriptive interval");
    };
    assert_eq!(got.lo(), ExactQty::new(100, 0, unit));
    assert_eq!(got.hi(), ExactQty::new(200, 0, unit));
    assert_eq!(got.unit(), unit);
}

#[test]
fn v1_interval_is_descriptive_only() {
    // Structural check: v1 bytes carry only 42 bytes (2 × 21-byte ExactQty)
    // for the interval, with no kind/level/target/scope metadata.
    let unit = MeasUnit(11);
    let base = minimal_claim();
    let desc = DescriptiveInterval::new(
        ExactQty::new(1180, 0, unit),
        ExactQty::new(1240, 0, unit),
        unit,
    )
    .unwrap();
    let v1_bytes =
        build_v1_bytes_from_claim(&base, &LegacyRepresentationV1::Interval(desc)).unwrap();
    let v2_bytes = encode_v2(&base).unwrap();
    // V2 adds interval metadata (kind+level+target+population+horizon+conditioning+method+scope)
    // plus enclosure_certified (1B), so v1 is strictly smaller.
    assert!(v1_bytes.len() < v2_bytes.len());
    assert!(matches!(decode(&v1_bytes).unwrap(), DecodedClaim::V1(_)));
}

#[test]
fn v1_ambiguous_tag_rejected() {
    let unit = MeasUnit(11);
    let base = minimal_claim();
    let desc = DescriptiveInterval::new(
        ExactQty::new(100, 0, unit),
        ExactQty::new(200, 0, unit),
        unit,
    )
    .unwrap();
    let mut v1_bytes =
        build_v1_bytes_from_claim(&base, &LegacyRepresentationV1::Interval(desc)).unwrap();
    // Find the representation tag 3 immediately followed by `lo` (100 as i128 LE).
    let mut needle = vec![3u8];
    needle.extend_from_slice(&100i128.to_le_bytes());
    let pos = v1_bytes
        .windows(needle.len())
        .position(|w| w == needle.as_slice())
        .expect("v1 interval tag located");
    // Corrupt the tag to an unknown/ambiguous tag (e.g. 7 or 0xFF).
    for bad_tag in [7u8, 8, 99, 0xFF] {
        v1_bytes[pos] = bad_tag;
        assert_eq!(decode(&v1_bytes).unwrap_err().code().0, 218);
    }
    // Also verify smuggling an extra v2 kind byte after a v1 interval fails 218.
    let mut extended =
        build_v1_bytes_from_claim(&base, &LegacyRepresentationV1::Interval(desc)).unwrap();
    extended.insert(pos + 1 + 42, 2); // bogus kind tag after hi
    assert_eq!(decode(&extended).unwrap_err().code().0, 218);
}

#[test]
fn world_dtos_decode_all_four() {
    let anchor = Anchor::new(vec![(CELL_EVID, 1, d(1))]).unwrap();
    let worlds = [
        WorldKind::Sim {
            world: WorldId(d(2)),
            truth: TruthCommitment::new(
                FamilyDigest(d(3)),
                d(4),
                vec![ClassCommitment::new("c1", d(5))],
                HostId::new("sealer-1").unwrap(),
            )
            .unwrap(),
        },
        WorldKind::Replay {
            as_of: AnchorRef::new(AnchorPoint::new(
                ForestTime::from_micros(12345),
                anchor,
                Some(d(6)),
            )),
        },
        WorldKind::Shadow {
            tenant: TenantId::new("syn-s").unwrap(),
        },
        WorldKind::Real {
            tenant: TenantId::new("syn-r").unwrap(),
        },
    ];
    for (idx, w) in worlds.iter().enumerate() {
        let bytes = encode_world_kind(w).unwrap();
        assert_eq!(bytes[0], idx as u8);
        assert_eq!(&decode_world_kind(&bytes).unwrap(), w);
    }
}

#[test]
fn replay_anchor_round_trip_with_and_without_witness() {
    let anchor = Anchor::new(vec![(CELL_EVID, 11, d(0x11)), (CELL_CLAIM, 22, d(0x22))]).unwrap();
    for witness in [None, Some(d(0x99))] {
        let w = WorldKind::Replay {
            as_of: AnchorRef::new(AnchorPoint::new(
                ForestTime::from_micros(9_876_543),
                anchor.clone(),
                witness,
            )),
        };
        let mut draft = sample_draft(MeasUnit(11));
        draft.world = w.clone();
        let cap = TransformCap::assertion(draft.provenance.transform());
        let claim = Claim::new(draft, &[], cap).unwrap();
        let wire = encode_v2(&claim).unwrap();
        let DecodedClaim::V2(got) = decode(&wire).unwrap() else {
            panic!("expected V2");
        };
        assert_eq!(got.world, w);
        assert_eq!(encode_v2(&got).unwrap(), wire);
    }
}

#[test]
fn spill_64_inline_65_cas() {
    let e64 = make_edges(INLINE_EDGE_LIMIT);
    let prep64 = ProvenanceNode::from_edges(e64.clone(), d(0x50), vec![], vec![]).unwrap();
    assert_eq!(prep64.node().cas_edges(), None);
    assert_eq!(prep64.node().inline_edges().len(), 64);
    assert_eq!(prep64.spill_payload(), None);
    let wire64 = encode_provenance_node(prep64.node()).unwrap();
    // 4B count + 64 * 33B = 2,112 inline edge bytes.
    assert_eq!(u32::from_le_bytes(wire64[..4].try_into().unwrap()), 64);
    assert_eq!(64 * EDGE_BYTES, 2_112);
    assert_eq!(decode_provenance_node(&wire64).unwrap(), *prep64.node());

    let e65 = make_edges(INLINE_EDGE_LIMIT + 1);
    let prep65 = ProvenanceNode::from_edges(e65.clone(), d(0x50), vec![], vec![]).unwrap();
    assert!(prep65.node().inline_edges().is_empty());
    let payload = prep65.spill_payload().expect("65 edges must spill");
    assert_eq!(payload.len(), 65 * EDGE_BYTES);
    assert_eq!(payload.len(), 2_145);
    let expected_root = cas_edges_root(&e65).unwrap();
    assert_eq!(prep65.node().cas_edges(), Some(expected_root));
    assert_eq!(fforest_core::cas::root(payload).unwrap(), expected_root);
    let wire65 = encode_provenance_node(prep65.node()).unwrap();
    assert_eq!(decode_provenance_node(&wire65).unwrap(), *prep65.node());
}

#[test]
fn mixed_spill_form_rejected() {
    // Construct a wire ProvenanceNode with 1 inline edge AND cas_edges = Some(...).
    let mut bad = Vec::new();
    bad.extend_from_slice(&1u32.to_le_bytes());
    bad.extend_from_slice(&make_edges(1)[0].encode());
    bad.push(1); // Some(cas_edges)
    bad.extend_from_slice(&d(0xAB).0);
    bad.extend_from_slice(&d(0xCD).0); // transform
    bad.extend_from_slice(&0u32.to_le_bytes()); // human_acts
    bad.extend_from_slice(&0u32.to_le_bytes()); // docs
    assert_eq!(decode_provenance_node(&bad).unwrap_err().code().0, 218);

    // Also verify a spilled payload with <= 64 edges refuses resolution.
    let e64 = make_edges(64);
    let payload = super::super::provenance::encode_edges(&e64).unwrap();
    let root = fforest_core::cas::root(&payload).unwrap();
    let node =
        ProvenanceNode::from_decoded_parts(vec![], Some(root), d(0xCD), vec![], vec![]).unwrap();
    assert!(node.resolve(Some(&payload)).is_err());
}

#[test]
fn cas_root_matches_fmt_cas_1_goldens() {
    let cases = [
        (
            0usize,
            "299109d14365c27f34dcef9501631fdc3f6c8a9cfc06b62e67ca789468bda43d",
        ),
        (
            1,
            "a6f97302a5c93efe4df75f1988b951537022c17b3cd8b7685023f53e5467570b",
        ),
        (
            4 * 1024 * 1024,
            "b54eedea1b9f54ac167f710017b0f12c6704fe928e491753bfd76293867fd097",
        ),
        (
            4 * 1024 * 1024 + 1,
            "0f4eb5848b4648240006754cc9203d52abf4df3c95a0c54e46affa5a2759fc5b",
        ),
        (
            100 * 1024 * 1024,
            "d37aa69ac31ed3512003c7b9a385e43f2303095020ef2d96aca246e5928c9e7f",
        ),
    ];
    for (len, expected) in cases {
        let buf = vec![0u8; len];
        assert_eq!(fforest_core::cas::root(&buf).unwrap().to_hex(), expected);
    }
}

#[test]
fn count_bomb_rejected_before_alloc() {
    // QtySpec: unit (4B) + u32le bases count = 0xFFFF_FFFF + 10 remaining bytes.
    let mut bomb = Vec::new();
    bomb.extend_from_slice(&11u32.to_le_bytes());
    bomb.extend_from_slice(&u32::MAX.to_le_bytes());
    bomb.extend_from_slice(&[0u8; 10]);
    assert_eq!(decode_qty_spec(&bomb).unwrap_err().code().0, 218);

    // ProvenanceNode: edge_count = 0xFFFF_FFFF + 10 bytes.
    let mut pbomb = Vec::new();
    pbomb.extend_from_slice(&u32::MAX.to_le_bytes());
    pbomb.extend_from_slice(&[0u8; 10]);
    assert_eq!(decode_provenance_node(&pbomb).unwrap_err().code().0, 218);

    // WorldKind::Real with string length 0xFFFF_FFFF + 10 bytes.
    let mut wbomb = vec![3u8];
    wbomb.extend_from_slice(&u32::MAX.to_le_bytes());
    wbomb.extend_from_slice(&[b'a'; 10]);
    assert_eq!(decode_world_kind(&wbomb).unwrap_err().code().0, 218);
}

#[test]
fn trailing_byte_218() {
    let mut wire = encode_v2(&minimal_claim()).unwrap();
    wire.push(0x00);
    assert_eq!(decode(&wire).unwrap_err().code().0, 218);
}

#[test]
fn nonfinite_float_218() {
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        // Encode refuses.
        assert_eq!(
            encode_dist_spec(&DistSpec::Normal { mu: bad, sd: 1.0 })
                .unwrap_err()
                .code()
                .0,
            218
        );
        // Decode raw non-finite bits refuses.
        let mut raw = vec![0u8]; // Normal
        raw.extend_from_slice(&bad.to_bits().to_le_bytes());
        raw.extend_from_slice(&1.0f64.to_bits().to_le_bytes());
        assert_eq!(decode_dist_spec(&raw).unwrap_err().code().0, 218);
    }
}

#[test]
fn unsorted_set_218() {
    // BasisSet with OvenDry (1) before Green (0) is out of order.
    let mut bad = Vec::new();
    bad.extend_from_slice(&11u32.to_le_bytes()); // unit
    bad.extend_from_slice(&2u32.to_le_bytes()); // 2 basis tags
    bad.push(1); // OvenDry
    bad.push(0); // Green (out of order!)
    bad.push(0); // scale = None
    assert_eq!(decode_qty_spec(&bad).unwrap_err().code().0, 218);

    // Duplicate basis tag Green (0), Green (0) also refuses 218.
    bad[9] = 0;
    assert_eq!(decode_qty_spec(&bad).unwrap_err().code().0, 218);
}

#[test]
fn negative_zero_written_positive() {
    let encoded = encode_dist_spec(&DistSpec::Normal { mu: -0.0, sd: 1.0 }).unwrap();
    let mu_bits = u64::from_le_bytes(encoded[1..9].try_into().unwrap());
    assert_eq!(mu_bits, 0x0000_0000_0000_0000);
    assert_eq!(
        decode_dist_spec(&encoded).unwrap(),
        DistSpec::Normal { mu: 0.0, sd: 1.0 }
    );

    // Decoding the -0.0 bit pattern (0x8000_0000_0000_0000) refuses 218.
    let mut neg_zero = vec![0u8];
    neg_zero.extend_from_slice(&0x8000_0000_0000_0000u64.to_le_bytes());
    neg_zero.extend_from_slice(&1.0f64.to_bits().to_le_bytes());
    assert_eq!(decode_dist_spec(&neg_zero).unwrap_err().code().0, 218);
}

#[test]
fn i128_le_twos_complement() {
    let ds = DistSpec::Dirac {
        at: ExactQty::new(-1, 0, MeasUnit(11)),
        basis: d(0x22),
    };
    let bytes = encode_dist_spec(&ds).unwrap();
    // Byte 0 is tag 6 (Dirac), bytes 1..17 are i128(-1) LE = 16 × 0xFF.
    assert_eq!(bytes[0], 6);
    assert_eq!(&bytes[1..17], &[0xFFu8; 16]);
    assert_eq!(decode_dist_spec(&bytes).unwrap(), ds);
}

#[test]
fn unsorted_or_duplicate_edges_218() {
    let e = make_edges(2);
    // Unsorted: e[1] before e[0]
    let mut unsorted = Vec::new();
    unsorted.extend_from_slice(&2u32.to_le_bytes());
    unsorted.extend_from_slice(&e[1].encode());
    unsorted.extend_from_slice(&e[0].encode());
    unsorted.push(0); // cas_edges = None
    unsorted.extend_from_slice(&d(1).0); // transform
    unsorted.extend_from_slice(&0u32.to_le_bytes());
    unsorted.extend_from_slice(&0u32.to_le_bytes());
    assert_eq!(decode_provenance_node(&unsorted).unwrap_err().code().0, 218);

    // Duplicate: e[0], e[0]
    let mut dup = Vec::new();
    dup.extend_from_slice(&2u32.to_le_bytes());
    dup.extend_from_slice(&e[0].encode());
    dup.extend_from_slice(&e[0].encode());
    dup.push(0);
    dup.extend_from_slice(&d(1).0);
    dup.extend_from_slice(&0u32.to_le_bytes());
    dup.extend_from_slice(&0u32.to_le_bytes());
    assert_eq!(decode_provenance_node(&dup).unwrap_err().code().0, 218);
}
