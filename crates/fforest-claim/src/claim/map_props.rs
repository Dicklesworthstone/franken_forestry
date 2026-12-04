//! Philox-driven property and metamorphic tests for `claim::map` (BD-050; §8.4, NL-13).

use std::cmp::Ordering;

use fforest_core::authz::Label;
use fforest_core::data_contract::LicenceTier;
use fforest_core::ids::{
    AoaId, BaselineId, CELL_CLAIM, CardId, CodeId, Digest32, LandbaseId, MethodEditionId,
    Principal, ProjectionPolicyId, RegionId, Sha256, StandId, SubjectRef, TenantId, Url, WorldKind,
};
use fforest_core::kernelctl::DeterminismClass;
use fforest_core::lift::philox::philox4x32_10;
use fforest_core::snapshot::DocRef;
use fforest_core::time::{
    ForestTime, RecordRef, SeasonMask, TemporalStamp, TimeBounds, TimeEvidence, TimeInterval,
    TimeSource,
};
use fforest_core::units::{
    AxisBound, AxisKey, BasisSet, BasisTag, CardForm, CardSupport, ConversionCard, DistSpec,
    EvidenceClass, ExactQty, Interval, MeasUnit, MeasurandId, QtySpec, QuantityKind, ValidityBox,
};

use crate::claim::interval::{
    ClaimInterval, IntervalEnds, IntervalKind, IntervalMetadata, IntervalScope, compare_decimal,
};
use crate::claim::map::map;
use crate::claim::representation::Representation;
use crate::claim::support::{Additivity, ExtBy, SpatialSupport, Support, TemporalSupport};
use crate::claim::{Claim, ClaimDraft, EpistemicStatus, ProvenanceNode, TransformCap};
use crate::measurand::MeasurandFamily;

struct PhiloxRng {
    key: [u32; 2],
    counter: u64,
}

impl PhiloxRng {
    fn new(tag: &[u8]) -> Self {
        let h = Digest32::derive("WP01-TEST/map-props", tag);
        let k0 = u32::from_le_bytes([h.0[0], h.0[1], h.0[2], h.0[3]]);
        let k1 = u32::from_le_bytes([h.0[4], h.0[5], h.0[6], h.0[7]]);
        Self {
            key: [k0, k1],
            counter: 0,
        }
    }

    fn next_block(&mut self) -> [u32; 4] {
        let lo = self.counter as u32;
        let hi = (self.counter >> 32) as u32;
        self.counter += 1;
        philox4x32_10([lo, hi, 0, 0], self.key)
    }
}

fn prop_doc_ref(tag: &str, byte: u8) -> DocRef {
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

fn d(b: u8) -> Digest32 {
    Digest32([b; 32])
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

fn eq(mantissa: i128, scale: u8, unit: MeasUnit) -> ExactQty {
    ExactQty::new(mantissa, scale, unit)
}

fn base_claim(
    from: MeasurandId,
    repr: Representation,
    vbox: ValidityBox,
    ev: EvidenceClass,
) -> Claim {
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
    let prov = ProvenanceNode::from_edges(vec![], d(0x10), vec![], vec![])
        .unwrap()
        .into_parts()
        .0;
    let draft = ClaimDraft {
        world: WorldKind::Real {
            tenant: TenantId::new("ten-map-prop").unwrap(),
        },
        subject: SubjectRef(d(0x10)),
        measurand: from.clone(),
        family: MeasurandFamily::World,
        qty: QtySpec {
            unit: MeasUnit(1),
            bases: from.bases.clone(),
            scale: Some(2),
        },
        support: Support {
            space: SpatialSupport::Stand(StandId::new("ST-1").unwrap()),
            time: TemporalSupport::Instant(t0),
            landbase: Some(LandbaseId(d(0x21))),
            cluster: None,
        },
        additivity: Additivity::Extensive { by: ExtBy::Mass },
        repr,
        epistemic: EpistemicStatus::KnownKnown,
        absence: None,
        uu: None,
        validity: vbox,
        provenance: prov,
        provenance_spill: None,
        confidentiality: Label::public(),
        origin: Principal::Baseline {
            id: BaselineId::new("map-prop").unwrap(),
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
    Claim::new(draft, &[], TransformCap::derived(d(0x10), ev, true)).unwrap()
}

fn evidence_rank(ev: &EvidenceClass) -> u8 {
    match ev {
        EvidenceClass::Measured => 5,
        EvidenceClass::Derived => 4,
        EvidenceClass::ModelledCalibrated => 3,
        EvidenceClass::ModelledUncalibrated
        | EvidenceClass::Transferred { .. }
        | EvidenceClass::Elicited => 2,
        EvidenceClass::Assumed => 1,
        EvidenceClass::Assertion => 0,
    }
}

fn pick_evidence(raw: u32) -> EvidenceClass {
    match raw % 9 {
        0 => EvidenceClass::Measured,
        1 => EvidenceClass::Derived,
        2 => EvidenceClass::ModelledCalibrated,
        3 => EvidenceClass::ModelledUncalibrated,
        4 => EvidenceClass::Transferred { aoa: AoaId(d(0x11)) },
        5 => EvidenceClass::Transferred { aoa: AoaId(d(0x22)) },
        6 => EvidenceClass::Elicited,
        7 => EvidenceClass::Assumed,
        _ => EvidenceClass::Assertion,
    }
}

fn card_support() -> CardSupport {
    CardSupport {
        species_group: CodeId::new("pine").unwrap(),
        product: None,
        region: RegionId::new("US-SE").unwrap(),
        diameter_class: None,
        season: SeasonMask::ALL_YEAR,
        mill: None,
    }
}

#[test]
fn nl13_never_raises() {
    let mut rng = PhiloxRng::new(b"bd050-map-nl13-v1");
    let from = mass_measurand("scale-green-v1", BasisTag::Green);
    let to = mass_measurand("scale-dry-v1", BasisTag::OvenDry);
    let vbox = ValidityBox::new(vec![(
        AxisKey::Measurand(from.clone()),
        AxisBound::Range {
            lo: eq(0, 0, MeasUnit(1)),
            hi: eq(1000, 0, MeasUnit(1)),
        },
    )])
    .unwrap();

    for i in 0..500u32 {
        let blk = rng.next_block();
        let in_ev = pick_evidence(blk[0]);
        let card_ev = pick_evidence(blk[1]);
        let factor = i128::from((blk[2] % 90) + 10);
        let val = i128::from(blk[3] % 500);

        let claim = base_claim(
            from.clone(),
            Representation::Projected {
                value: eq(val, 0, MeasUnit(1)),
                policy: ProjectionPolicyId(d(0x99)),
            },
            vbox.clone(),
            in_ev.clone(),
        );
        let card = ConversionCard::new(
            CardId::new(format!("CARD-PROP-{i}")).unwrap(),
            from.clone(),
            to.clone(),
            card_support(),
            CardForm::Constant(eq(factor, 2, MeasUnit(21))),
            Some(DistSpec::Uniform { lo: 0.1, hi: 0.99 }),
            card_ev.clone(),
            vbox.clone(),
            prop_doc_ref("doc-prop", 0x33),
        )
        .unwrap();

        let out = map(&claim, &card).unwrap();
        let expected = crate::claim::evidence::meet(&in_ev, &card_ev);
        assert_eq!(out.evidence(), &expected);
        assert!(
            evidence_rank(out.evidence())
                <= evidence_rank(&in_ev).min(evidence_rank(&card_ev))
        );
    }
}

#[test]
fn enclosure_soundness() {
    let mut rng = PhiloxRng::new(b"bd050-map-enclosure-v1");
    let from = mass_measurand("scale-green-v1", BasisTag::Green);
    let to = mass_measurand("scale-dry-v1", BasisTag::OvenDry);

    for i in 0..300u32 {
        let blk = rng.next_block();
        let increasing = (blk[0] & 1) == 0;
        let knots = 3 + (blk[1] % 5) as usize;
        let mut xs = Vec::with_capacity(knots);
        let mut ys = Vec::with_capacity(knots);
        let mut cur_x: i128 = 0;
        let mut cur_y: i128 = if increasing { 0 } else { 5000 };
        for k in 0..knots {
            let b = rng.next_block();
            if k > 0 {
                cur_x += i128::from((b[0] % 20) + 1);
                let dy = i128::from(b[1] % 40);
                if increasing {
                    cur_y += dy;
                } else {
                    cur_y -= dy;
                }
            }
            xs.push(cur_x);
            ys.push(cur_y);
        }
        let max_x = *xs.last().unwrap();
        let rows: Vec<(ExactQty, ExactQty)> = xs
            .iter()
            .zip(ys.iter())
            .map(|(&x, &y)| (eq(x, 0, MeasUnit(1)), eq(y, 0, MeasUnit(1))))
            .collect();
        let vbox = ValidityBox::new(vec![(
            AxisKey::Measurand(from.clone()),
            AxisBound::Range {
                lo: eq(0, 0, MeasUnit(1)),
                hi: eq(max_x, 0, MeasUnit(1)),
            },
        )])
        .unwrap();
        let card = ConversionCard::new(
            CardId::new(format!("CARD-MONO-{i}")).unwrap(),
            from.clone(),
            to.clone(),
            card_support(),
            CardForm::Table(rows),
            Some(DistSpec::Uniform { lo: 0.0, hi: 1.0 }),
            EvidenceClass::Derived,
            vbox.clone(),
            prop_doc_ref("doc-mono", 0x44),
        )
        .unwrap();

        let b2 = rng.next_block();
        let a = i128::from(b2[0]) % (max_x + 1);
        let b = i128::from(b2[1]) % (max_x + 1);
        let (x_lo, x_hi) = if a <= b { (a, b) } else { (b, a) };

        let iv_claim = base_claim(
            from.clone(),
            Representation::Interval(
                ClaimInterval::new(
                    IntervalEnds::Closed {
                        lo: eq(x_lo, 0, MeasUnit(1)),
                        hi: eq(x_hi, 0, MeasUnit(1)),
                    },
                    IntervalKind::Enclosure,
                    None,
                    interval_meta(),
                    MeasUnit(1),
                )
                .unwrap(),
            ),
            vbox.clone(),
            EvidenceClass::Measured,
        );
        let iv_out = map(&iv_claim, &card).unwrap();
        let (out_lo, out_hi) = match iv_out.repr {
            Representation::Interval(ci) => match ci.ends() {
                IntervalEnds::Closed { lo, hi } => (lo, hi),
                _ => unreachable!(),
            },
            _ => unreachable!(),
        };

        // Check endpoint images and several interior sample points lie inside [out_lo, out_hi].
        let samples = [x_lo, (x_lo + x_hi) / 2, x_hi];
        for &sx in &samples {
            let pt_claim = base_claim(
                from.clone(),
                Representation::Projected {
                    value: eq(sx, 0, MeasUnit(1)),
                    policy: ProjectionPolicyId(d(0x99)),
                },
                vbox.clone(),
                EvidenceClass::Measured,
            );
            let pt_out = map(&pt_claim, &card).unwrap();
            let y = match pt_out.repr {
                Representation::Projected { value, .. } => value,
                _ => unreachable!(),
            };
            assert_ne!(
                compare_decimal(y, out_lo),
                Ordering::Less,
                "point image {y:?} below enclosure lower {out_lo:?}"
            );
            assert_ne!(
                compare_decimal(y, out_hi),
                Ordering::Greater,
                "point image {y:?} above enclosure upper {out_hi:?}"
            );
        }
    }
}

#[test]
fn map_determinism() {
    let mut rng = PhiloxRng::new(b"bd050-map-det-v1");
    let from = mass_measurand("scale-green-v1", BasisTag::Green);
    let to = mass_measurand("scale-dry-v1", BasisTag::OvenDry);
    let vbox = ValidityBox::new(vec![(
        AxisKey::Measurand(from.clone()),
        AxisBound::Range {
            lo: eq(0, 0, MeasUnit(1)),
            hi: eq(1000, 0, MeasUnit(1)),
        },
    )])
    .unwrap();

    for i in 0..100u32 {
        let blk = rng.next_block();
        let val = i128::from(blk[0] % 500);
        let factor = i128::from((blk[1] % 90) + 10);
        let claim = base_claim(
            from.clone(),
            Representation::Projected {
                value: eq(val, 0, MeasUnit(1)),
                policy: ProjectionPolicyId(d(0x99)),
            },
            vbox.clone(),
            pick_evidence(blk[2]),
        );
        let card = ConversionCard::new(
            CardId::new(format!("CARD-DET-{i}")).unwrap(),
            from.clone(),
            to.clone(),
            card_support(),
            CardForm::Constant(eq(factor, 2, MeasUnit(21))),
            Some(DistSpec::Uniform { lo: 0.1, hi: 0.99 }),
            pick_evidence(blk[3]),
            vbox.clone(),
            prop_doc_ref("doc-det", 0x55),
        )
        .unwrap();

        let out1 = map(&claim, &card).unwrap();
        let out2 = map(&claim, &card).unwrap();
        assert_eq!(out1.id, out2.id);
        assert_eq!(
            crate::claim::codec::encode_v2_body(&out1).unwrap(),
            crate::claim::codec::encode_v2_body(&out2).unwrap()
        );
    }
}
