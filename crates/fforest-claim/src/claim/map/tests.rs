use std::collections::BTreeSet;

use fforest_core::authz::Label;
use fforest_core::canonical::{self, Value};
use fforest_core::data_contract::{LicenceTier, RowState};
use fforest_core::ids::{
    Anchor, AoaId, BaselineId, CELL_CLAIM, CardId, CodeClassId, CodeId, Digest32, LandbaseId,
    MethodEditionId, PolicyDigest, Principal, ProjectionPolicyId, RegionId, Sha256, StandId,
    SubjectRef, TenantId, Url, WorldKind,
};
use fforest_core::kernelctl::DeterminismClass;
use fforest_core::refusal::REF_210;
use fforest_core::snapshot::DocRef;
use fforest_core::time::{
    ForestTime, RecordRef, SeasonMask, TemporalStamp, TimeBounds, TimeEvidence, TimeInterval,
    TimeSource,
};
use fforest_core::units::{
    AxisBound, AxisKey, BasisSet, BasisTag, CardError, CardForm, CardSupport, Color,
    ConversionCard, DistSpec, EvidenceClass, ExactQty, Interval, MeasUnit, MeasurandId,
    MemCardBook, ProductClass, QtySpec, QuantityKind, Ratio, RuleEditionId, UnitRegistry,
    ValidityBox,
};

use crate::claim::assess::{AssessAt, StateFacts};
use crate::claim::interval::{
    ClaimInterval, IntervalEnds, IntervalKind, IntervalMetadata, IntervalScope,
};
use crate::claim::representation::{CodeClass, CodeClassTable, Representation};
use crate::claim::support::{Additivity, ExtBy, SpatialSupport, Support, TemporalSupport};
use crate::claim::{Claim, ClaimDraft, EdgeKind, EpistemicStatus, ProvenanceNode, TransformCap};
use crate::measurand::MeasurandFamily;

use super::{
    MapRequest, map, map_edition, map_registered, map_request, map_with_context, units_map_json,
    units_map_request_json,
};

fn d(b: u8) -> Digest32 {
    Digest32([b; 32])
}

fn tenant() -> TenantId {
    TenantId::new("ten-map-1").unwrap()
}

fn world() -> WorldKind {
    WorldKind::Real { tenant: tenant() }
}

fn principal() -> Principal {
    Principal::Baseline {
        id: BaselineId::new("map-test").unwrap(),
    }
}

fn doc_ref(tag: &str, byte: u8) -> DocRef {
    DocRef::ReferenceOnly {
        sha256: Sha256([byte; 32]),
        locator: Url::parse(&format!("urn:test:{tag}")).unwrap(),
        licence: LicenceTier::T1PublicDomain,
    }
}

fn interval_meta() -> IntervalMetadata {
    let t = ForestTime::from_micros(1_700_000_000_000_000);
    let t1 = ForestTime::from_micros(1_700_086_400_000_000);
    IntervalMetadata {
        target: d(0x11),
        population: d(0x12),
        horizon: TimeInterval::new(t, t1).unwrap(),
        conditioning: d(0x13),
        method: d(0x14),
        scope: IntervalScope::Marginal,
    }
}

fn stamp() -> TemporalStamp {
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
    TemporalStamp {
        valid: Interval::new(t0, t1).unwrap(),
        collected: None,
        available: tb,
        recorded: RecordRef {
            cell: CELL_CLAIM,
            seq: 1,
            at: tb,
        },
        vintage: None,
    }
}

fn support_stand() -> Support {
    Support {
        space: SpatialSupport::Stand(StandId::new("ST-1").unwrap()),
        time: TemporalSupport::Instant(ForestTime::from_micros(1_700_000_000_000_000)),
        landbase: Some(LandbaseId(d(0x21))),
        cluster: None,
    }
}

fn mass_measurand(method: &str, basis: BasisTag) -> MeasurandId {
    let mut bases = BasisSet::new();
    bases.insert(basis);
    MeasurandId {
        kind: QuantityKind::Mass,
        method: MethodEditionId::new(method).unwrap(),
        bases,
    }
}

fn moisture_measurand(method: &str, basis: BasisTag) -> MeasurandId {
    let mut bases = BasisSet::new();
    bases.insert(basis);
    MeasurandId {
        kind: QuantityKind::Dimensionless,
        method: MethodEditionId::new(method).unwrap(),
        bases,
    }
}

fn eq(mantissa: i128, scale: u8, unit: MeasUnit) -> ExactQty {
    ExactQty::new(mantissa, scale, unit)
}

fn code_axis(cls: &str, vals: &[&str]) -> (AxisKey, AxisBound) {
    let set: BTreeSet<CodeId> = vals.iter().map(|s| CodeId::new(*s).unwrap()).collect();
    (AxisKey::Code(CodeClassId::new(cls).unwrap()), AxisBound::Codes(set))
}

fn range_axis(meas: &MeasurandId, lo: ExactQty, hi: ExactQty) -> (AxisKey, AxisBound) {
    (
        AxisKey::Measurand(meas.clone()),
        AxisBound::Range { lo, hi },
    )
}

fn default_card_support() -> CardSupport {
    CardSupport {
        species_group: CodeId::new("pine").unwrap(),
        product: None,
        region: RegionId::new("US-SE").unwrap(),
        diameter_class: None,
        season: SeasonMask::ALL_YEAR,
        mill: None,
    }
}

fn make_claim(
    measurand: MeasurandId,
    unit: MeasUnit,
    repr: Representation,
    validity: ValidityBox,
    evidence: EvidenceClass,
    enclosure_certified: bool,
    family: MeasurandFamily,
) -> Claim {
    let prov = ProvenanceNode::from_edges(vec![], d(0x10), vec![], vec![])
        .unwrap()
        .into_parts()
        .0;
    let draft = ClaimDraft {
        world: world(),
        subject: SubjectRef(d(0x10)),
        measurand: measurand.clone(),
        family,
        qty: QtySpec {
            unit,
            bases: measurand.bases.clone(),
            scale: Some(2),
        },
        support: support_stand(),
        additivity: Additivity::Extensive { by: ExtBy::Mass },
        repr,
        epistemic: EpistemicStatus::KnownKnown,
        absence: None,
        uu: None,
        validity,
        provenance: prov,
        provenance_spill: None,
        confidentiality: Label::public(),
        origin: principal(),
        forecast: None,
        time: stamp(),
        determinism: DeterminismClass::Exact,
        supersedes: None,
    };
    let cap = TransformCap::derived(d(0x10), evidence, enclosure_certified);
    Claim::new(draft, &[], cap).unwrap()
}

fn closed_interval_repr(lo: ExactQty, hi: ExactQty, unit: MeasUnit) -> Representation {
    let ci = ClaimInterval::new(
        IntervalEnds::Closed { lo, hi },
        IntervalKind::Enclosure,
        None,
        interval_meta(),
        unit,
    )
    .unwrap();
    Representation::Interval(ci)
}

#[allow(clippy::too_many_arguments)]
fn mass_card(
    id: &str,
    from: MeasurandId,
    to: MeasurandId,
    form: CardForm,
    support: CardSupport,
    validity: ValidityBox,
    dispersion: Option<DistSpec>,
    evidence: EvidenceClass,
) -> ConversionCard {
    ConversionCard::new(
        CardId::new(id).unwrap(),
        from,
        to,
        support,
        form,
        dispersion,
        evidence,
        validity,
        doc_ref("DOC-CARD-1", 0x55),
    )
    .unwrap()
}

fn simple_green_to_dry_card() -> (MeasurandId, MeasurandId, ConversionCard, ValidityBox) {
    let from = mass_measurand("scale-green-v1", BasisTag::Green);
    let to = mass_measurand("scale-dry-v1", BasisTag::OvenDry);
    let vbox = ValidityBox::new(vec![range_axis(
        &from,
        eq(0, 0, MeasUnit(1)),
        eq(100, 0, MeasUnit(1)),
    )])
    .unwrap();
    let card = mass_card(
        "CARD-GREEN-DRY-1",
        from.clone(),
        to.clone(),
        CardForm::Constant(eq(5, 1, MeasUnit(21))),
        default_card_support(),
        vbox.clone(),
        Some(DistSpec::Uniform { lo: 0.45, hi: 0.55 }),
        EvidenceClass::Derived,
    );
    (from, to, card, vbox)
}

#[test]
fn map_through_derive() {
    let (from, to, card, vbox) = simple_green_to_dry_card();
    let claim = make_claim(
        from,
        MeasUnit(1),
        Representation::Projected {
            value: eq(20, 0, MeasUnit(1)),
            policy: ProjectionPolicyId(d(0x99)),
        },
        vbox,
        EvidenceClass::Measured,
        true,
        MeasurandFamily::World,
    );
    let out = map(&claim, &card).unwrap();
    assert_eq!(out.measurand, to);
    assert_eq!(out.provenance.transform(), card.card_ref().0);
    assert_eq!(out.evidence(), &EvidenceClass::Derived);
    match out.repr {
        Representation::Projected { value, .. } => {
            assert_eq!(value, eq(10, 0, MeasUnit(1)));
        }
        other => panic!("expected Projected, got {other:?}"),
    }
}

#[test]
fn map_registered_109() {
    let (from, _to, card, vbox) = simple_green_to_dry_card();
    let claim = make_claim(
        from,
        MeasUnit(1),
        Representation::Projected {
            value: eq(20, 0, MeasUnit(1)),
            policy: ProjectionPolicyId(d(0x99)),
        },
        vbox,
        EvidenceClass::Measured,
        true,
        MeasurandFamily::World,
    );
    let empty_book = MemCardBook::new();
    let err = map_registered(&claim, card.id(), &empty_book).unwrap_err();
    assert_eq!(err.code().0, 109);
    assert_eq!(err.exit().0, 3);

    // Request carrying a raw typed-in factor also refuses 109, exit 3.
    let mut book = MemCardBook::new();
    book.insert(card);
    let raw_err = map_request(
        &claim,
        &MapRequest::RawFactor(eq(5, 1, MeasUnit(21))),
        &book,
    )
    .unwrap_err();
    assert_eq!(raw_err.code().0, 109);
    assert_eq!(raw_err.exit().0, 3);

    let verb_raw_err = units_map_request_json(
        &claim,
        &MapRequest::RawFactor(eq(5, 1, MeasUnit(21))),
        &book,
        true,
    )
    .unwrap_err();
    assert_eq!(verb_raw_err.code().0, 109);
    assert_eq!(verb_raw_err.exit().0, 3);
}

#[test]
fn rule2_support_unstated_210() {
    let from = mass_measurand("scale-green-v1", BasisTag::Green);
    let to = mass_measurand("scale-dry-v1", BasisTag::OvenDry);
    let vbox = ValidityBox::new(vec![range_axis(
        &from,
        eq(0, 0, MeasUnit(1)),
        eq(100, 0, MeasUnit(1)),
    )])
    .unwrap();
    let mut sup = default_card_support();
    sup.season = SeasonMask((1 << 11) | (1 << 0) | (1 << 1)); // Winter only
    let card = mass_card(
        "CARD-WINTER-1",
        from.clone(),
        to,
        CardForm::Constant(eq(5, 1, MeasUnit(21))),
        sup,
        vbox.clone(),
        Some(DistSpec::Uniform { lo: 0.45, hi: 0.55 }),
        EvidenceClass::Derived,
    );

    // Claim states no season in its validity box -> 210 at domain.season.
    let claim = make_claim(
        from,
        MeasUnit(1),
        Representation::Projected {
            value: eq(20, 0, MeasUnit(1)),
            policy: ProjectionPolicyId(d(0x99)),
        },
        vbox,
        EvidenceClass::Measured,
        true,
        MeasurandFamily::World,
    );
    let err = map(&claim, &card).unwrap_err();
    assert_eq!(err.code().0, 210);
    assert_eq!(err.where_().as_str(), "domain.season");
}

#[test]
fn rule2_support_outside_range_210() {
    let from = mass_measurand("scale-green-v1", BasisTag::Green);
    let to = mass_measurand("scale-dry-v1", BasisTag::OvenDry);
    let card_box = ValidityBox::new(vec![range_axis(
        &from,
        eq(0, 0, MeasUnit(1)),
        eq(20, 0, MeasUnit(1)),
    )])
    .unwrap();
    let card = mass_card(
        "CARD-RANGE-1",
        from.clone(),
        to,
        CardForm::Table(vec![
            (eq(0, 0, MeasUnit(1)), eq(0, 0, MeasUnit(1))),
            (eq(20, 0, MeasUnit(1)), eq(10, 0, MeasUnit(1))),
        ]),
        default_card_support(),
        card_box.clone(),
        Some(DistSpec::Uniform { lo: 0.45, hi: 0.55 }),
        EvidenceClass::Derived,
    );

    // Claim's validity box is inside [0, 20], but its numeric value 25 exceeds the card's [0, 20] range.
    let claim = make_claim(
        from,
        MeasUnit(1),
        Representation::Projected {
            value: eq(25, 0, MeasUnit(1)),
            policy: ProjectionPolicyId(d(0x99)),
        },
        card_box,
        EvidenceClass::Measured,
        true,
        MeasurandFamily::World,
    );
    let err = map(&claim, &card).unwrap_err();
    assert_eq!(err.code().0, 210);
    assert!(
        err.fix_hint().contains("0") && err.fix_hint().contains("20"),
        "fix_hint must name the range edges [0, 20], got: {}",
        err.fix_hint()
    );
}

#[test]
fn rule2_support_contained_ok() {
    let from = mass_measurand("scale-green-v1", BasisTag::Green);
    let to = mass_measurand("scale-dry-v1", BasisTag::OvenDry);
    let diam_meas = MeasurandId {
        kind: QuantityKind::Length,
        method: MethodEditionId::new("dbh-in-v1").unwrap(),
        bases: BasisSet::new(),
    };
    let mut sup = default_card_support();
    sup.product = Some(ProductClass::Sawlog);
    sup.season = SeasonMask((1 << 11) | (1 << 0) | (1 << 1)); // Winter
    sup.diameter_class =
        Some(Interval::new_exact(eq(8, 0, MeasUnit(7)), eq(16, 0, MeasUnit(7))).unwrap());

    let card_box = ValidityBox::new(vec![range_axis(
        &from,
        eq(0, 0, MeasUnit(1)),
        eq(100, 0, MeasUnit(1)),
    )])
    .unwrap();
    let card = mass_card(
        "CARD-SUP-OK",
        from.clone(),
        to,
        CardForm::Constant(eq(5, 1, MeasUnit(21))),
        sup,
        card_box,
        Some(DistSpec::Uniform { lo: 0.45, hi: 0.55 }),
        EvidenceClass::Derived,
    );

    let claim_box = ValidityBox::new(vec![
        range_axis(&from, eq(10, 0, MeasUnit(1)), eq(50, 0, MeasUnit(1))),
        code_axis("product", &["Sawlog"]),
        code_axis("season", &["Jan", "Feb"]),
        range_axis(&diam_meas, eq(10, 0, MeasUnit(7)), eq(14, 0, MeasUnit(7))),
    ])
    .unwrap();
    let claim = make_claim(
        from,
        MeasUnit(1),
        Representation::Projected {
            value: eq(20, 0, MeasUnit(1)),
            policy: ProjectionPolicyId(d(0x99)),
        },
        claim_box,
        EvidenceClass::Measured,
        true,
        MeasurandFamily::World,
    );
    let out = map(&claim, &card).unwrap();
    assert_eq!(out.evidence(), &EvidenceClass::Derived);
}

#[test]
fn rule3_family_kept() {
    let (from, _to, card, vbox) = simple_green_to_dry_card();
    let contract_fam = MeasurandFamily::Contract {
        rule: RuleEditionId("contract.v1".into()),
    };
    let claim = make_claim(
        from,
        MeasUnit(1),
        Representation::Projected {
            value: eq(20, 0, MeasUnit(1)),
            policy: ProjectionPolicyId(d(0x99)),
        },
        vbox,
        EvidenceClass::Measured,
        true,
        contract_fam.clone(),
    );
    let out = map(&claim, &card).unwrap();
    assert_eq!(out.family, contract_fam);
}

#[test]
fn rule3_family_change_113() {
    let (from, _to, card, vbox) = simple_green_to_dry_card();
    let claim = make_claim(
        from,
        MeasUnit(1),
        Representation::Projected {
            value: eq(20, 0, MeasUnit(1)),
            policy: ProjectionPolicyId(d(0x99)),
        },
        vbox,
        EvidenceClass::Measured,
        true,
        MeasurandFamily::World,
    );
    let mut book = MemCardBook::new();
    book.insert(card.clone());
    let registry = UnitRegistry::embedded().unwrap();
    let target = MeasurandFamily::Contract {
        rule: RuleEditionId("contract.v2".into()),
    };
    let err = map_with_context(
        &claim,
        &card,
        &book,
        &registry,
        None,
        None,
        None,
        None,
        Some(&target),
    )
    .unwrap_err();
    assert_eq!(err.code().0, 113);
    assert_eq!(err.exit().0, 3);
}

#[test]
fn rule4_interior_knot_image() {
    let from = mass_measurand("scale-green-v1", BasisTag::Green);
    let to = mass_measurand("scale-dry-v1", BasisTag::OvenDry);
    let vbox = ValidityBox::new(vec![range_axis(
        &from,
        eq(0, 0, MeasUnit(1)),
        eq(20, 0, MeasUnit(1)),
    )])
    .unwrap();
    let card = mass_card(
        "CARD-INTERIOR-KNOT",
        from.clone(),
        to,
        CardForm::Table(vec![
            (eq(0, 0, MeasUnit(1)), eq(0, 0, MeasUnit(1))),
            (eq(10, 0, MeasUnit(1)), eq(130, 0, MeasUnit(1))),
            (eq(20, 0, MeasUnit(1)), eq(120, 0, MeasUnit(1))),
        ]),
        default_card_support(),
        vbox.clone(),
        Some(DistSpec::Uniform { lo: 0.0, hi: 1.0 }),
        EvidenceClass::Derived,
    );

    let claim = make_claim(
        from,
        MeasUnit(1),
        closed_interval_repr(eq(5, 0, MeasUnit(1)), eq(15, 0, MeasUnit(1)), MeasUnit(1)),
        vbox,
        EvidenceClass::Measured,
        true,
        MeasurandFamily::World,
    );
    let out = map(&claim, &card).unwrap();
    match out.repr {
        Representation::Interval(ci) => match ci.ends() {
            IntervalEnds::Closed { lo, hi } => {
                assert_eq!(lo, eq(65, 0, MeasUnit(1)));
                assert_eq!(hi, eq(130, 0, MeasUnit(1)));
            }
            other => panic!("expected Closed interval, got {other:?}"),
        },
        other => panic!("expected Interval, got {other:?}"),
    }
}

#[test]
fn provenance_transform_is_cardref() {
    let (from, _to, card, vbox) = simple_green_to_dry_card();
    let claim = make_claim(
        from,
        MeasUnit(1),
        Representation::Projected {
            value: eq(10, 0, MeasUnit(1)),
            policy: ProjectionPolicyId(d(0x99)),
        },
        vbox,
        EvidenceClass::Measured,
        true,
        MeasurandFamily::World,
    );
    let out = map(&claim, &card).unwrap();
    let expected_ref = Digest32::derive("FMT-CONVCARD-1", &canonical::to_bytes(&card).unwrap());
    assert_eq!(card.card_ref().0, expected_ref);
    assert_eq!(out.provenance.transform(), expected_ref);
}

#[test]
fn out_of_box_210_domain_axis() {
    let from = mass_measurand("scale-green-v1", BasisTag::Green);
    let to = mass_measurand("scale-dry-v1", BasisTag::OvenDry);

    // 1. A card with zero validity axes is rejected at construction.
    let zero_err = ConversionCard::new(
        CardId::new("CARD-EMPTY-BOX").unwrap(),
        from.clone(),
        to.clone(),
        default_card_support(),
        CardForm::Constant(eq(5, 1, MeasUnit(21))),
        None,
        EvidenceClass::Derived,
        ValidityBox::new(vec![]).unwrap(),
        doc_ref("DOC-1", 1),
    )
    .unwrap_err();
    assert_eq!(zero_err, CardError::EmptyBox);

    // 2. Claim validity box outside one card axis refuses 210 with where_ = domain.<axis>.
    let card_box = ValidityBox::new(vec![
        range_axis(&from, eq(0, 0, MeasUnit(1)), eq(100, 0, MeasUnit(1))),
        code_axis("species_group", &["pine"]),
    ])
    .unwrap();
    let card = mass_card(
        "CARD-AXIS-CHECK",
        from.clone(),
        to,
        CardForm::Constant(eq(5, 1, MeasUnit(21))),
        default_card_support(),
        card_box,
        Some(DistSpec::Uniform { lo: 0.45, hi: 0.55 }),
        EvidenceClass::Derived,
    );

    let wrong_species_box = ValidityBox::new(vec![
        range_axis(&from, eq(0, 0, MeasUnit(1)), eq(50, 0, MeasUnit(1))),
        code_axis("species_group", &["oak"]),
    ])
    .unwrap();
    let wrong_species_claim = make_claim(
        from.clone(),
        MeasUnit(1),
        Representation::Projected {
            value: eq(10, 0, MeasUnit(1)),
            policy: ProjectionPolicyId(d(0x99)),
        },
        wrong_species_box,
        EvidenceClass::Measured,
        true,
        MeasurandFamily::World,
    );
    let err = map(&wrong_species_claim, &card).unwrap_err();
    assert_eq!(err.code().0, 210);
    assert_eq!(err.where_().as_str(), "domain.species_group");

    // 3. Claim missing a declared axis refuses 210 at that axis.
    let missing_axis_box = ValidityBox::new(vec![range_axis(
        &from,
        eq(0, 0, MeasUnit(1)),
        eq(50, 0, MeasUnit(1)),
    )])
    .unwrap();
    let missing_axis_claim = make_claim(
        from,
        MeasUnit(1),
        Representation::Projected {
            value: eq(10, 0, MeasUnit(1)),
            policy: ProjectionPolicyId(d(0x99)),
        },
        missing_axis_box,
        EvidenceClass::Measured,
        true,
        MeasurandFamily::World,
    );
    let err2 = map(&missing_axis_claim, &card).unwrap_err();
    assert_eq!(err2.code().0, 210);
    assert_eq!(err2.where_().as_str(), "domain.species_group");
}

#[test]
fn outward_image_moisture() {
    let from = moisture_measurand("mc-wet-v1", BasisTag::WetBasis);
    let to = moisture_measurand("mc-dry-v1", BasisTag::DryBasis);
    let vbox = ValidityBox::new(vec![range_axis(
        &from,
        eq(0, 2, MeasUnit(21)),
        eq(95, 2, MeasUnit(21)),
    )])
    .unwrap();
    let card = ConversionCard::new(
        CardId::new("CARD-MOISTURE-WET-DRY").unwrap(),
        from.clone(),
        to.clone(),
        default_card_support(),
        CardForm::Constant(eq(1, 0, MeasUnit(21))),
        Some(DistSpec::Dirac {
            at: eq(1, 0, MeasUnit(21)),
            basis: d(0x61),
        }),
        EvidenceClass::Measured,
        vbox.clone(),
        doc_ref("DOC-MOISTURE-84", 0x61),
    )
    .unwrap();

    // [9/20, 11/20] = [0.45, 0.55] -> exact rationals [9/11, 11/9].
    let claim = make_claim(
        from,
        MeasUnit(21),
        closed_interval_repr(
            eq(45, 2, MeasUnit(21)),
            eq(55, 2, MeasUnit(21)),
            MeasUnit(21),
        ),
        vbox,
        EvidenceClass::Measured,
        true,
        MeasurandFamily::World,
    );
    let mut book = MemCardBook::new();
    book.insert(card.clone());
    let registry = UnitRegistry::embedded().unwrap();
    let outcome = map_with_context(
        &claim, &card, &book, &registry, None, None, None, None, None,
    )
    .unwrap();
    assert_eq!(
        outcome.exact_rational_bounds,
        Some((Ratio::from_parts(9, 11).unwrap(), Ratio::from_parts(11, 9).unwrap()))
    );
    // Outward decimal enclosure at scale 6: floor(9/11) = 0.818181 <= 9/11, ceil(11/9) = 1.222223 >= 11/9.
    match &outcome.derived.claim.repr {
        Representation::Interval(ci) => match ci.ends() {
            IntervalEnds::Closed { lo, hi } => {
                assert_eq!(lo, eq(818_181, 6, MeasUnit(21)));
                assert_eq!(hi, eq(1_222_223, 6, MeasUnit(21)));
            }
            other => panic!("expected Closed, got {other:?}"),
        },
        other => panic!("expected Interval, got {other:?}"),
    }
}

#[test]
fn outward_image_affine() {
    // aq + b with a = -2, b = 5 on 10 +/- 1 ([9, 11]) -> [-17, -13], centre -15, half-width 2 = |a|h.
    let from = mass_measurand("scale-in-v1", BasisTag::Green);
    let to = mass_measurand("scale-out-v1", BasisTag::OvenDry);
    let vbox = ValidityBox::new(vec![range_axis(
        &from,
        eq(0, 0, MeasUnit(1)),
        eq(20, 0, MeasUnit(1)),
    )])
    .unwrap();
    let card = mass_card(
        "CARD-AFFINE-NEG2-PLUS5",
        from.clone(),
        to,
        CardForm::Table(vec![
            (eq(0, 0, MeasUnit(1)), eq(5, 0, MeasUnit(1))),
            (eq(20, 0, MeasUnit(1)), eq(-35, 0, MeasUnit(1))),
        ]),
        default_card_support(),
        vbox.clone(),
        Some(DistSpec::Uniform { lo: 0.0, hi: 0.0 }),
        EvidenceClass::Derived,
    );
    let claim = make_claim(
        from,
        MeasUnit(1),
        closed_interval_repr(eq(9, 0, MeasUnit(1)), eq(11, 0, MeasUnit(1)), MeasUnit(1)),
        vbox,
        EvidenceClass::Measured,
        true,
        MeasurandFamily::World,
    );
    let out = map(&claim, &card).unwrap();
    match out.repr {
        Representation::Interval(ci) => match ci.ends() {
            IntervalEnds::Closed { lo, hi } => {
                assert_eq!(lo, eq(-17, 0, MeasUnit(1)));
                assert_eq!(hi, eq(-13, 0, MeasUnit(1)));
                let centre = (lo.mantissa + hi.mantissa) / 2;
                let half_width = (hi.mantissa - lo.mantissa) / 2;
                assert_eq!(centre, -15);
                assert_eq!(half_width, 2);
            }
            other => panic!("expected Closed, got {other:?}"),
        },
        other => panic!("expected Interval, got {other:?}"),
    }
}

#[test]
fn outward_image_nonlinear_table() {
    // Table [(9,81), (10,100), (11,121)] on [9,11] gives [81, 121] (excursions -19/+21 from 100).
    let from = mass_measurand("scale-in-v1", BasisTag::Green);
    let to = mass_measurand("scale-sq-v1", BasisTag::OvenDry);
    let vbox = ValidityBox::new(vec![range_axis(
        &from,
        eq(9, 0, MeasUnit(1)),
        eq(11, 0, MeasUnit(1)),
    )])
    .unwrap();
    let card = mass_card(
        "CARD-SQUARED-TABLE",
        from.clone(),
        to,
        CardForm::Table(vec![
            (eq(9, 0, MeasUnit(1)), eq(81, 0, MeasUnit(1))),
            (eq(10, 0, MeasUnit(1)), eq(100, 0, MeasUnit(1))),
            (eq(11, 0, MeasUnit(1)), eq(121, 0, MeasUnit(1))),
        ]),
        default_card_support(),
        vbox.clone(),
        Some(DistSpec::Uniform { lo: 0.0, hi: 0.0 }),
        EvidenceClass::Derived,
    );
    let claim = make_claim(
        from,
        MeasUnit(1),
        closed_interval_repr(eq(9, 0, MeasUnit(1)), eq(11, 0, MeasUnit(1)), MeasUnit(1)),
        vbox,
        EvidenceClass::Measured,
        true,
        MeasurandFamily::World,
    );
    let out = map(&claim, &card).unwrap();
    match out.repr {
        Representation::Interval(ci) => match ci.ends() {
            IntervalEnds::Closed { lo, hi } => {
                assert_eq!(lo, eq(81, 0, MeasUnit(1)));
                assert_eq!(hi, eq(121, 0, MeasUnit(1)));
                assert_eq!(lo.mantissa - 100, -19);
                assert_eq!(hi.mantissa - 100, 21);
            }
            other => panic!("expected Closed, got {other:?}"),
        },
        other => panic!("expected Interval, got {other:?}"),
    }
}

#[test]
fn insufficient_domain_210() {
    let from = mass_measurand("scale-in-v1", BasisTag::Green);
    let to = mass_measurand("scale-out-v1", BasisTag::OvenDry);
    let vbox = ValidityBox::new(vec![range_axis(
        &from,
        eq(0, 0, MeasUnit(1)),
        eq(20, 0, MeasUnit(1)),
    )])
    .unwrap();
    // Non-monotone table cannot map arbitrary quantiles or unbounded rays -> refuses 210.
    let card = mass_card(
        "CARD-NONMONOTONE",
        from.clone(),
        to,
        CardForm::Table(vec![
            (eq(0, 0, MeasUnit(1)), eq(0, 0, MeasUnit(1))),
            (eq(10, 0, MeasUnit(1)), eq(130, 0, MeasUnit(1))),
            (eq(20, 0, MeasUnit(1)), eq(120, 0, MeasUnit(1))),
        ]),
        default_card_support(),
        vbox.clone(),
        Some(DistSpec::Uniform { lo: 0.0, hi: 0.0 }),
        EvidenceClass::Derived,
    );
    let ray_ci = ClaimInterval::new(
        IntervalEnds::Lower(eq(5, 0, MeasUnit(1))),
        IntervalKind::Enclosure,
        None,
        interval_meta(),
        MeasUnit(1),
    )
    .unwrap();
    let ray_claim = make_claim(
        from.clone(),
        MeasUnit(1),
        Representation::Interval(ray_ci),
        vbox.clone(),
        EvidenceClass::Measured,
        true,
        MeasurandFamily::World,
    );
    assert_eq!(map(&ray_claim, &card).unwrap_err().code().0, 210);

    let q_claim = make_claim(
        from,
        MeasUnit(1),
        Representation::Quantiles(vec![(0.1, 2.0), (0.5, 10.0), (0.9, 18.0)]),
        vbox,
        EvidenceClass::Measured,
        false,
        MeasurandFamily::World,
    );
    assert_eq!(map(&q_claim, &card).unwrap_err().code().0, 210);
}

#[test]
fn nl13_meet_all_pairs() {
    let classes = [
        EvidenceClass::Measured,
        EvidenceClass::Derived,
        EvidenceClass::ModelledCalibrated,
        EvidenceClass::ModelledUncalibrated,
        EvidenceClass::Transferred { aoa: AoaId(d(0x01)) },
        EvidenceClass::Transferred { aoa: AoaId(d(0x02)) },
        EvidenceClass::Elicited,
        EvidenceClass::Assumed,
    ];
    assert_eq!(classes.len(), 8);
    let from = mass_measurand("scale-green-v1", BasisTag::Green);
    let to = mass_measurand("scale-dry-v1", BasisTag::OvenDry);
    let vbox = ValidityBox::new(vec![range_axis(
        &from,
        eq(0, 0, MeasUnit(1)),
        eq(100, 0, MeasUnit(1)),
    )])
    .unwrap();

    for in_cls in &classes {
        let claim = make_claim(
            from.clone(),
            MeasUnit(1),
            Representation::Projected {
                value: eq(20, 0, MeasUnit(1)),
                policy: ProjectionPolicyId(d(0x99)),
            },
            vbox.clone(),
            in_cls.clone(),
            false,
            MeasurandFamily::World,
        );
        for card_cls in &classes {
            let card = mass_card(
                "CARD-NL13-PAIR",
                from.clone(),
                to.clone(),
                CardForm::Constant(eq(5, 1, MeasUnit(21))),
                default_card_support(),
                vbox.clone(),
                Some(DistSpec::Uniform { lo: 0.45, hi: 0.55 }),
                card_cls.clone(),
            );
            let out = map(&claim, &card).unwrap();
            let expected = crate::claim::evidence::meet(in_cls, card_cls);
            assert_eq!(
                out.evidence(),
                &expected,
                "NL-13 mismatch for ({in_cls:?}, {card_cls:?})"
            );
        }
    }
    // Distinct braced classes specifically give ModelledUncalibrated.
    assert_eq!(
        crate::claim::evidence::meet(
            &EvidenceClass::Transferred { aoa: AoaId(d(0x01)) },
            &EvidenceClass::Transferred { aoa: AoaId(d(0x02)) }
        ),
        EvidenceClass::ModelledUncalibrated
    );
}

#[test]
fn unstated_card_estimated_colour() {
    let from = mass_measurand("loblolly-green-v1", BasisTag::Green);
    let to = mass_measurand("loblolly-dry-v1", BasisTag::OvenDry);
    let vbox = ValidityBox::new(vec![range_axis(
        &from,
        eq(0, 0, MeasUnit(1)),
        eq(100, 0, MeasUnit(1)),
    )])
    .unwrap();
    // Unstated uncertainty (dispersion: None) -> computed assessment colour MUST be Estimated.
    let card = mass_card(
        "CARD-LOBLOLLY-UNSTATED",
        from.clone(),
        to,
        CardForm::Constant(eq(5, 1, MeasUnit(21))),
        default_card_support(),
        vbox.clone(),
        None,
        EvidenceClass::Measured,
    );
    let claim = make_claim(
        from,
        MeasUnit(1),
        Representation::Projected {
            value: eq(20, 0, MeasUnit(1)),
            policy: ProjectionPolicyId(d(0x99)),
        },
        vbox,
        EvidenceClass::Measured,
        true,
        MeasurandFamily::World,
    );
    let mut book = MemCardBook::new();
    book.insert(card.clone());
    let registry = UnitRegistry::embedded().unwrap();
    let facts = StateFacts {
        rows: RowState::Emitted,
        applicable: true,
        expires: None,
        landbase: claim.support.landbase,
        source_revised: false,
        conflicted: false,
        straddles: false,
    };
    let at = AssessAt {
        as_of: ForestTime::from_micros(1_700_000_000_000_000),
        anchor: Anchor::new(vec![]).unwrap(),
        policy: PolicyDigest(d(0)),
    };
    let outcome = map_with_context(
        &claim,
        &card,
        &book,
        &registry,
        None,
        Some(at),
        Some(&facts),
        None,
        None,
    )
    .unwrap();
    assert!(!outcome.derived.claim.enclosure_certified());
    assert!(
        matches!(outcome.derived.assessment.color(), Color::Estimated { .. }),
        "unstated card must produce Estimated colour, got {:?}",
        outcome.derived.assessment.color()
    );
}

#[test]
fn category_never_mapped() {
    let (from, _to, card, vbox) = simple_green_to_dry_card();
    let mut codes = BTreeSet::new();
    codes.insert(CodeId::new("pine").unwrap());
    let table =
        CodeClassTable::new(vec![(CodeClassId::new("species").unwrap(), codes)]).unwrap();
    let cc = CodeClass::new(
        CodeClassId::new("species").unwrap(),
        CodeId::new("pine").unwrap(),
        &table,
    )
    .unwrap();
    let claim = make_claim(
        from,
        MeasUnit(1),
        Representation::Category(cc),
        vbox,
        EvidenceClass::Measured,
        false,
        MeasurandFamily::World,
    );
    assert!(map(&claim, &card).is_err());
}

#[test]
fn refused_stays_refused() {
    let (from, _to, card, vbox) = simple_green_to_dry_card();
    let refusal = fforest_core::refusal::Refusal::at(REF_210, "domain.input").unwrap();
    let claim = make_claim(
        from,
        MeasUnit(1),
        Representation::Refused(refusal.clone()),
        vbox,
        EvidenceClass::Measured,
        false,
        MeasurandFamily::World,
    );
    let out = map(&claim, &card).unwrap();
    assert_eq!(out.repr, Representation::Refused(refusal));
}

#[test]
fn provenance_value_edge() {
    let (from, _to, card, vbox) = simple_green_to_dry_card();
    let claim = make_claim(
        from,
        MeasUnit(1),
        Representation::Projected {
            value: eq(20, 0, MeasUnit(1)),
            policy: ProjectionPolicyId(d(0x99)),
        },
        vbox,
        EvidenceClass::Measured,
        true,
        MeasurandFamily::World,
    );
    let before_bytes = crate::claim::codec::encode_v2_body(&claim).unwrap();
    let out = map(&claim, &card).unwrap();
    let after_bytes = crate::claim::codec::encode_v2_body(&claim).unwrap();

    assert_eq!(before_bytes, after_bytes);
    assert_ne!(out.id, claim.id);
    assert_eq!(out.provenance.inline_edges().len(), 1);
    assert_eq!(out.provenance.inline_edges()[0].input, claim.id);
    assert_eq!(out.provenance.inline_edges()[0].kind, EdgeKind::Value);
    assert_eq!(out.provenance.transform(), card.card_ref().0);
    assert!(out.provenance.docs().contains(card.source()));
}

#[test]
fn measurand_mapping_edition_only() {
    let from = mass_measurand("scale-green-v1", BasisTag::Green);
    let to_edition_only = mass_measurand("scale-green-v2", BasisTag::Green);
    let to_diff_basis = mass_measurand("scale-dry-v2", BasisTag::OvenDry);
    let vbox = ValidityBox::new(vec![range_axis(
        &from,
        eq(0, 0, MeasUnit(1)),
        eq(100, 0, MeasUnit(1)),
    )])
    .unwrap();

    let good_card = mass_card(
        "CARD-EDITION-V1-V2",
        from.clone(),
        to_edition_only.clone(),
        CardForm::Constant(eq(1, 0, MeasUnit(21))),
        default_card_support(),
        vbox.clone(),
        Some(DistSpec::Uniform { lo: 0.99, hi: 1.01 }),
        EvidenceClass::Derived,
    );
    let bad_card = mass_card(
        "CARD-BASIS-CHANGE",
        from.clone(),
        to_diff_basis,
        CardForm::Constant(eq(5, 1, MeasUnit(21))),
        default_card_support(),
        vbox.clone(),
        Some(DistSpec::Uniform { lo: 0.45, hi: 0.55 }),
        EvidenceClass::Derived,
    );

    let mut book = MemCardBook::new();
    book.insert(good_card.clone());
    book.insert(bad_card.clone());

    let claim = make_claim(
        from,
        MeasUnit(1),
        Representation::Projected {
            value: eq(20, 0, MeasUnit(1)),
            policy: ProjectionPolicyId(d(0x99)),
        },
        vbox,
        EvidenceClass::Measured,
        true,
        MeasurandFamily::World,
    );

    let mapped = map_edition(&claim, &good_card, &book).unwrap();
    assert_eq!(mapped.measurand, to_edition_only);

    let err = map_edition(&claim, &bad_card, &book).unwrap_err();
    assert_eq!(err.code().0, 113);
    assert_eq!(err.exit().0, 3);
}

#[test]
fn units_map_dry_run_unpersisted() {
    let (from, _to, card, vbox) = simple_green_to_dry_card();
    let claim = make_claim(
        from,
        MeasUnit(1),
        Representation::Projected {
            value: eq(20, 0, MeasUnit(1)),
            policy: ProjectionPolicyId(d(0x99)),
        },
        vbox,
        EvidenceClass::Measured,
        true,
        MeasurandFamily::World,
    );
    let mut book = MemCardBook::new();
    book.insert(card.clone());

    let dry_bytes = units_map_json(&claim, card.id(), &book, true).unwrap();
    let live_bytes = units_map_json(&claim, card.id(), &book, false).unwrap();

    let dry_val: Value = canonical::from_bytes(&dry_bytes).unwrap();
    let live_val: Value = canonical::from_bytes(&live_bytes).unwrap();
    assert_eq!(dry_val.get("dry_run"), Some(&canonical::Value::Bool(true)));
    assert_eq!(live_val.get("dry_run"), Some(&canonical::Value::Bool(false)));
    assert_eq!(
        dry_val.get("persisted"),
        Some(&canonical::Value::Bool(false))
    );
    assert_eq!(
        live_val.get("persisted"),
        Some(&canonical::Value::Bool(false))
    );
    assert_eq!(dry_val.get("claim_id"), live_val.get("claim_id"));
    assert_eq!(dry_val.get("card_ref"), live_val.get("card_ref"));
    // Re-running is byte-identical (pure, unpersisted).
    assert_eq!(
        dry_bytes,
        units_map_json(&claim, card.id(), &book, true).unwrap()
    );
}
