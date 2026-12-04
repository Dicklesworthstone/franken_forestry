//! Integration tests for OPEN-UNIT-1 recovery mappings through BD-050's
//! `fforest-claim::claim::map` (BD-036, §8.7; B3D-WP-01b-32).
//!
//! Under OPEN-UNIT-1 Branch B (`default governs (not decided)`), every
//! log-scale recovery mapping to solid volume, green tons, ovendry tons, or
//! lumber BF refuses `FFOREST-REF-109` (exit 3), whether no card is registered
//! or a recovery card exists on an unpinned rule edition. Actual lumber
//! conversion (`LumberBoardFeet::actual`) remains independent.

use std::collections::BTreeSet;

use fforest_claim::claim::map::{MapRequest, map, map_registered, map_request, map_with_context};
use fforest_claim::claim::provenance::ProvenanceNode;
use fforest_claim::claim::representation::Representation;
use fforest_claim::claim::support::{Additivity, ExtBy, SpatialSupport, Support, TemporalSupport};
use fforest_claim::claim::{Claim, ClaimDraft, EpistemicStatus, TransformCap};
use fforest_claim::measurand::MeasurandFamily;
use fforest_core::authz::Label;
use fforest_core::data_contract::LicenceTier;
use fforest_core::ids::{
    BaselineId, CELL_CLAIM, CardId, CodeClassId, CodeId, Digest32, DocRef, LandbaseId,
    MethodEditionId, Principal, ProjectionPolicyId, RegionId, StandId, SubjectRef, TenantId, Url,
    WorldKind,
};
use fforest_core::kernelctl::DeterminismClass;
use fforest_core::refusal::{ExitCode, REF_109};
use fforest_core::time::{
    ForestTime, RecordRef, SeasonMask, TemporalStamp, TimeBounds, TimeEvidence, TimeSource,
};
use fforest_core::units::{
    AxisBound, AxisKey, BasisSet, BasisTag, CardForm, CardSupport, ConversionCard, EvidenceClass,
    ExactQty, Interval, LumberBoardFeet, MeasUnit, MeasurandId, MemCardBook, MerchSpecId, QtySpec,
    QuantityKind, RuleEditionId, UnitRegistry, ValidityBox,
};

const BASE_UNITS: &str = include_str!("../../../registries/units.toml");
const LABEL_ONLY: &str =
    include_str!("../../fforest-core/tests/fixtures/boardfeet/label_only.toml");

fn d(b: u8) -> Digest32 {
    Digest32([b; 32])
}

fn label_only_registry() -> UnitRegistry {
    UnitRegistry::parse(format!("{BASE_UNITS}\n{LABEL_ONLY}").as_bytes()).unwrap()
}

fn doyle_claim() -> Claim {
    let t0 = ForestTime::from_micros(1_700_000_000_000_000);
    let t1 = ForestTime::from_micros(1_700_086_400_000_000);
    let tb = TimeBounds::new(
        t0,
        ForestTime::from_micros(1_700_000_100_000_000),
        TimeEvidence {
            source: TimeSource::Publisher,
            receipt: None,
        },
    )
    .unwrap();
    let bases: BasisSet = [
        BasisTag::Rule(RuleEditionId("fixture-doyle-v1".into())),
        BasisTag::Merch(MerchSpecId("fixture-merch-v1".into())),
    ]
    .into();
    let measurand = MeasurandId {
        kind: QuantityKind::LogScaleBoardFeet,
        bases: bases.clone(),
        method: MethodEditionId("scale-doyle-v1".into()),
    };
    let validity = ValidityBox::new(vec![
        (
            AxisKey::Measurand(measurand.clone()),
            AxisBound::Range {
                lo: ExactQty::new(100, 0, MeasUnit(16)),
                hi: ExactQty::new(1_000, 0, MeasUnit(16)),
            },
        ),
        (
            AxisKey::Code(CodeClassId::new("species").unwrap()),
            AxisBound::Codes(BTreeSet::from([CodeId::new("syp").unwrap()])),
        ),
    ])
    .unwrap();
    let prov = ProvenanceNode::from_edges(vec![], d(0x41), vec![], vec![])
        .unwrap()
        .into_parts()
        .0;
    let draft = ClaimDraft {
        world: WorldKind::Real {
            tenant: TenantId::new("tenant-a").unwrap(),
        },
        subject: SubjectRef(d(0x11)),
        measurand,
        family: MeasurandFamily::Contract {
            rule: RuleEditionId("fixture-doyle-v1".into()),
        },
        qty: QtySpec {
            unit: MeasUnit(16),
            bases,
            scale: Some(0),
        },
        support: Support {
            space: SpatialSupport::Stand(StandId::new("ST-1").unwrap()),
            time: TemporalSupport::Instant(t0),
            landbase: Some(LandbaseId(d(0x20))),
            cluster: None,
        },
        additivity: Additivity::Extensive { by: ExtBy::Area },
        repr: Representation::Projected {
            value: ExactQty::new(500, 0, MeasUnit(16)),
            policy: ProjectionPolicyId(d(0x31)),
        },
        epistemic: EpistemicStatus::KnownKnown,
        absence: None,
        uu: None,
        validity,
        provenance: prov,
        provenance_spill: None,
        confidentiality: Label::public(),
        origin: Principal::Baseline {
            id: BaselineId::new("open-unit-1").unwrap(),
        },
        forecast: None,
        time: TemporalStamp {
            valid: Interval::new(t0, t1).unwrap(),
            collected: None,
            available: tb,
            recorded: RecordRef {
                cell: CELL_CLAIM,
                seq: 1,
                at: tb,
            },
            vintage: None,
        },
        determinism: DeterminismClass::Exact,
        supersedes: None,
    };
    Claim::new(draft, &[], TransformCap::assertion(d(0x41))).unwrap()
}

fn recovery_card(
    id: &str,
    from: &MeasurandId,
    to: MeasurandId,
    out_unit: MeasUnit,
) -> ConversionCard {
    let validity = ValidityBox::new(vec![
        (
            AxisKey::Measurand(from.clone()),
            AxisBound::Range {
                lo: ExactQty::new(0, 0, MeasUnit(16)),
                hi: ExactQty::new(10_000, 0, MeasUnit(16)),
            },
        ),
        (
            AxisKey::Code(CodeClassId::new("species").unwrap()),
            AxisBound::Codes(BTreeSet::from([CodeId::new("syp").unwrap()])),
        ),
    ])
    .unwrap();
    let support = CardSupport {
        species_group: CodeId::new("syp").unwrap(),
        product: None,
        region: RegionId::new("US-SE").unwrap(),
        diameter_class: None,
        season: SeasonMask::ALL_YEAR,
        mill: None,
    };
    let source = DocRef::ReferenceOnly {
        sha256: fforest_core::ids::Sha256([0x66; 32]),
        locator: Url::parse("urn:fixture:open-unit-1-recovery").unwrap(),
        licence: LicenceTier::T1PublicDomain,
    };
    let rows = vec![
        (ExactQty::new(0, 0, MeasUnit(16)), ExactQty::new(0, 0, out_unit)),
        (
            ExactQty::new(10_000, 0, MeasUnit(16)),
            ExactQty::new(50, 0, out_unit),
        ),
    ];
    ConversionCard::new(
        CardId(id.into()),
        from.clone(),
        to,
        support,
        CardForm::Table(rows),
        None,
        EvidenceClass::Derived,
        validity,
        source,
    )
    .unwrap()
}

fn four_targets() -> Vec<(&'static str, MeasurandId, MeasUnit)> {
    vec![
        (
            "solid_volume",
            MeasurandId {
                kind: QuantityKind::Volume,
                bases: [BasisTag::Solid].into(),
                method: MethodEditionId("solid-vol-v1".into()),
            },
            MeasUnit(11),
        ),
        (
            "green_tons",
            MeasurandId {
                kind: QuantityKind::Mass,
                bases: [BasisTag::Green].into(),
                method: MethodEditionId("green-ton-v1".into()),
            },
            MeasUnit(3),
        ),
        (
            "ovendry_tons",
            MeasurandId {
                kind: QuantityKind::Mass,
                bases: [BasisTag::OvenDry].into(),
                method: MethodEditionId("od-ton-v1".into()),
            },
            MeasUnit(3),
        ),
        (
            "lumber_bf",
            MeasurandId {
                kind: QuantityKind::LumberBoardFeet,
                bases: BasisSet::new(),
                method: MethodEditionId("lumber-bf-v1".into()),
            },
            MeasUnit(14),
        ),
    ]
}

#[test]
fn log_scale_map_without_card_refuses_109() {
    let claim = doyle_claim();
    let empty_book = MemCardBook::new();
    for (label, _to, _out_unit) in four_targets() {
        let missing_id = CardId(format!("unregistered-doyle-to-{label}"));
        let err = map_registered(&claim, &missing_id, &empty_book).unwrap_err();
        assert_eq!(err.code(), REF_109, "target={label} missing card must refuse 109");
        assert_eq!(err.exit(), ExitCode(3));

        // Typed-in numeric factor also refuses 109 (G-UNIT-3).
        let raw_err = map_request(
            &claim,
            &MapRequest::RawFactor(ExactQty::new(5, 3, MeasUnit(21))),
            &empty_book,
        )
        .unwrap_err();
        assert_eq!(raw_err.code(), REF_109, "target={label} raw factor must refuse 109");
        assert_eq!(raw_err.exit(), ExitCode(3));
    }
}

#[test]
fn log_scale_map_with_card_on_unpinned_edition_refuses_109() {
    let claim = doyle_claim();
    let label_reg = label_only_registry();
    for (label, to, out_unit) in four_targets() {
        let card = recovery_card(
            &format!("card-doyle-to-{label}"),
            &claim.measurand,
            to,
            out_unit,
        );
        // 1. Direct BD-050 `map(claim, card)` (embedded registry, OPEN-UNIT-1 default) refuses 109.
        let err_embedded = map(&claim, &card).unwrap_err();
        assert_eq!(
            err_embedded.code(),
            REF_109,
            "target={label} map(claim, card) must refuse 109 under OPEN-UNIT-1 default"
        );
        assert_eq!(err_embedded.exit(), ExitCode(3));

        // 2. Registered card in a CardBook against a registry carrying the label-only edition
        //    still refuses 109 because the edition's table is unpinned.
        let mut book = MemCardBook::new();
        book.insert(card.clone());
        let err_label_only =
            map_with_context(&claim, &card, &book, &label_reg, None, None, None, None, None)
                .unwrap_err();
        assert_eq!(
            err_label_only.code(),
            REF_109,
            "target={label} label-only edition recovery mapping must refuse 109"
        );
        assert_eq!(err_label_only.exit(), ExitCode(3));
    }

    // Actual lumber conversion remains independent of OPEN-UNIT-1.
    let embedded = UnitRegistry::embedded().unwrap();
    let bf = LumberBoardFeet::actual(ExactQty::new(1, 0, MeasUnit(14)), &embedded).unwrap();
    let vol = bf.solid_volume().unwrap();
    assert_eq!(vol.value(), ExactQty::new(2_359_737_216, 12, MeasUnit(11)));
}
