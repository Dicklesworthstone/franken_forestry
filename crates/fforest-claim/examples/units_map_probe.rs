//! BD-050 E2E probe for the `units map` verb (`units_map_json` and
//! `units_map_request_json`) over the nine fixtures in `tests/fixtures/units/`
//! (INV-CX-1 clean: zero `std::{fs,env,net,time}`, zero capability-gated calls).
#![forbid(unsafe_code)]

use std::collections::BTreeSet;
use std::io::{self, BufRead, Write};

use fforest_claim::claim::interval::{
    ClaimInterval, IntervalEnds, IntervalKind, IntervalMetadata, IntervalScope,
};
use fforest_claim::claim::map::{MapRequest, units_map_json, units_map_request_json};
use fforest_claim::claim::provenance::ProvenanceNode;
use fforest_claim::claim::representation::Representation;
use fforest_claim::claim::support::{Additivity, ExtBy, SpatialSupport, Support, TemporalSupport};
use fforest_claim::claim::{Claim, ClaimDraft, EpistemicStatus, TransformCap};
use fforest_claim::measurand::MeasurandFamily;
use fforest_core::authz::Label;
use fforest_core::canonical::{self, Value, obj};
use fforest_core::data_contract::LicenceTier;
use fforest_core::ids::{
    BaselineId, CELL_CLAIM, CardId, CodeClassId, CodeId, Digest32, LandbaseId, MethodEditionId,
    Principal, ProjectionPolicyId, RegionId, Sha256, StandId, SubjectRef, TenantId, Url, WorldKind,
};
use fforest_core::kernelctl::DeterminismClass;
use fforest_core::sha256::sha256;
use fforest_core::snapshot::DocRef;
use fforest_core::time::{
    ForestTime, RecordRef, SeasonMask, TemporalStamp, TimeBounds, TimeEvidence, TimeInterval,
    TimeSource,
};
use fforest_core::units::{
    AxisBound, AxisKey, BasisSet, BasisTag, CardForm, CardSupport, ConversionCard, DistSpec,
    EvidenceClass, ExactQty, Interval, MeasUnit, MeasurandId, MemCardBook, QtySpec, QuantityKind,
    ValidityBox,
};

fn d(b: u8) -> Digest32 {
    Digest32([b; 32])
}

fn fixed_time() -> ForestTime {
    ForestTime::from_micros(1_700_000_000_000_000)
}

fn eq(m: i128, s: u8, u: MeasUnit) -> ExactQty {
    ExactQty::new(m, s, u)
}

fn doc(tag: &str, byte: u8) -> DocRef {
    DocRef::ReferenceOnly {
        sha256: Sha256([byte; 32]),
        locator: Url::parse(&format!("urn:test:{tag}")).unwrap(),
        licence: LicenceTier::T1PublicDomain,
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

fn range_ax(m: &MeasurandId, lo: ExactQty, hi: ExactQty) -> (AxisKey, AxisBound) {
    (AxisKey::Measurand(m.clone()), AxisBound::Range { lo, hi })
}

fn code_ax(cls: &str, code: &str) -> (AxisKey, AxisBound) {
    let mut set = BTreeSet::new();
    set.insert(CodeId::new(code).unwrap());
    (
        AxisKey::Code(CodeClassId::new(cls).unwrap()),
        AxisBound::Codes(set),
    )
}

fn meas(kind: QuantityKind, method: &str, basis: BasisTag) -> MeasurandId {
    let mut bases = BasisSet::new();
    bases.insert(basis);
    MeasurandId {
        kind,
        method: MethodEditionId::new(method).unwrap(),
        bases,
    }
}

fn make_claim(
    measurand: MeasurandId,
    unit: MeasUnit,
    repr: Representation,
    validity: ValidityBox,
) -> Claim {
    let t0 = fixed_time();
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
    let tf = d(0x10);
    let prov = ProvenanceNode::from_edges(vec![], tf, vec![], vec![])
        .unwrap()
        .into_parts()
        .0;
    let draft = ClaimDraft {
        world: WorldKind::Real {
            tenant: TenantId::new("ten-units-map").unwrap(),
        },
        subject: SubjectRef(d(0x10)),
        measurand: measurand.clone(),
        family: MeasurandFamily::World,
        qty: QtySpec {
            unit,
            bases: measurand.bases,
            scale: Some(2),
        },
        support: Support {
            landbase: Some(LandbaseId(d(0x21))),
            space: SpatialSupport::Stand(StandId::new("ST-MAP").unwrap()),
            time: TemporalSupport::Instant(t0),
            cluster: None,
        },
        additivity: Additivity::Extensive { by: ExtBy::Mass },
        repr,
        epistemic: EpistemicStatus::KnownKnown,
        absence: None,
        uu: None,
        validity,
        provenance: prov,
        provenance_spill: None,
        confidentiality: Label::public(),
        origin: Principal::Baseline {
            id: BaselineId::new("units-map-probe").unwrap(),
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
    Claim::new(draft, &[], TransformCap::assertion(tf)).unwrap()
}

fn closed_iv(lo: ExactQty, hi: ExactQty, unit: MeasUnit) -> Representation {
    Representation::Interval(
        ClaimInterval::new(
            IntervalEnds::Closed { lo, hi },
            IntervalKind::Enclosure,
            None,
            IntervalMetadata {
                target: d(1),
                population: d(2),
                horizon: TimeInterval::new(
                    fixed_time(),
                    ForestTime::from_micros(1_700_086_400_000_000),
                )
                .unwrap(),
                conditioning: d(3),
                method: d(4),
                scope: IntervalScope::Marginal,
            },
            unit,
        )
        .unwrap(),
    )
}

fn build_test_cardbook() -> MemCardBook {
    let mut book = MemCardBook::new();

    // 1. Moisture card
    let m_wet = meas(QuantityKind::Dimensionless, "mc-wet-v1", BasisTag::WetBasis);
    let m_dry = meas(QuantityKind::Dimensionless, "mc-dry-v1", BasisTag::DryBasis);
    let m_box = ValidityBox::new(vec![range_ax(
        &m_wet,
        eq(0, 2, MeasUnit(21)),
        eq(95, 2, MeasUnit(21)),
    )])
    .unwrap();
    book.insert(
        ConversionCard::new(
            CardId::new("CARD-MOISTURE-WET-DRY").unwrap(),
            m_wet,
            m_dry,
            card_support(),
            CardForm::Constant(eq(1, 0, MeasUnit(21))),
            Some(DistSpec::Dirac {
                at: eq(1, 0, MeasUnit(21)),
                basis: d(0x61),
            }),
            EvidenceClass::Measured,
            m_box,
            doc("moisture-84", 0x61),
        )
        .unwrap(),
    );

    // 2. Affine card: y = -2q + 5
    let g_in = meas(QuantityKind::Mass, "scale-in-v1", BasisTag::Green);
    let d_out = meas(QuantityKind::Mass, "scale-out-v1", BasisTag::OvenDry);
    let a_box = ValidityBox::new(vec![range_ax(
        &g_in,
        eq(0, 0, MeasUnit(1)),
        eq(20, 0, MeasUnit(1)),
    )])
    .unwrap();
    book.insert(
        ConversionCard::new(
            CardId::new("CARD-AFFINE-NEG2-PLUS5").unwrap(),
            g_in.clone(),
            d_out,
            card_support(),
            CardForm::Table(vec![
                (eq(0, 0, MeasUnit(1)), eq(5, 0, MeasUnit(1))),
                (eq(20, 0, MeasUnit(1)), eq(-35, 0, MeasUnit(1))),
            ]),
            Some(DistSpec::Uniform { lo: 0.0, hi: 0.0 }),
            EvidenceClass::Derived,
            a_box.clone(),
            doc("affine-84", 0x62),
        )
        .unwrap(),
    );

    // 3. Squared table card: [(9,81), (10,100), (11,121)]
    let d_sq = meas(QuantityKind::Mass, "scale-sq-v1", BasisTag::OvenDry);
    let sq_box = ValidityBox::new(vec![range_ax(
        &g_in,
        eq(9, 0, MeasUnit(1)),
        eq(11, 0, MeasUnit(1)),
    )])
    .unwrap();
    book.insert(
        ConversionCard::new(
            CardId::new("CARD-SQUARED-TABLE").unwrap(),
            g_in.clone(),
            d_sq,
            card_support(),
            CardForm::Table(vec![
                (eq(9, 0, MeasUnit(1)), eq(81, 0, MeasUnit(1))),
                (eq(10, 0, MeasUnit(1)), eq(100, 0, MeasUnit(1))),
                (eq(11, 0, MeasUnit(1)), eq(121, 0, MeasUnit(1))),
            ]),
            Some(DistSpec::Uniform { lo: 0.0, hi: 0.0 }),
            EvidenceClass::Derived,
            sq_box,
            doc("squared-84", 0x63),
        )
        .unwrap(),
    );

    // 4. Interior knot card: [(0,0), (10,130), (20,120)]
    let d_pk = meas(QuantityKind::Mass, "scale-peak-v1", BasisTag::OvenDry);
    book.insert(
        ConversionCard::new(
            CardId::new("CARD-INTERIOR-KNOT").unwrap(),
            g_in.clone(),
            d_pk,
            card_support(),
            CardForm::Table(vec![
                (eq(0, 0, MeasUnit(1)), eq(0, 0, MeasUnit(1))),
                (eq(10, 0, MeasUnit(1)), eq(130, 0, MeasUnit(1))),
                (eq(20, 0, MeasUnit(1)), eq(120, 0, MeasUnit(1))),
            ]),
            Some(DistSpec::Uniform { lo: 0.0, hi: 0.0 }),
            EvidenceClass::Derived,
            a_box,
            doc("interior-knot", 0x64),
        )
        .unwrap(),
    );

    // 5. Loblolly unstated uncertainty card
    let l_in = meas(QuantityKind::Mass, "loblolly-green-v1", BasisTag::Green);
    let l_out = meas(QuantityKind::Mass, "loblolly-dry-v1", BasisTag::OvenDry);
    let l_box = ValidityBox::new(vec![range_ax(
        &l_in,
        eq(0, 0, MeasUnit(1)),
        eq(100, 0, MeasUnit(1)),
    )])
    .unwrap();
    book.insert(
        ConversionCard::new(
            CardId::new("CARD-LOBLOLLY-UNSTATED").unwrap(),
            l_in,
            l_out,
            card_support(),
            CardForm::Constant(eq(5, 1, MeasUnit(21))),
            None,
            EvidenceClass::Measured,
            l_box,
            doc("loblolly-81", 0x65),
        )
        .unwrap(),
    );

    // 6. Axis check card (requires species_group=pine)
    let ax_box = ValidityBox::new(vec![
        range_ax(&g_in, eq(0, 0, MeasUnit(1)), eq(100, 0, MeasUnit(1))),
        code_ax("species_group", "pine"),
    ])
    .unwrap();
    book.insert(
        ConversionCard::new(
            CardId::new("CARD-AXIS-CHECK").unwrap(),
            g_in,
            meas(QuantityKind::Mass, "scale-axis-v1", BasisTag::OvenDry),
            card_support(),
            CardForm::Constant(eq(5, 1, MeasUnit(21))),
            Some(DistSpec::Uniform { lo: 0.4, hi: 0.6 }),
            EvidenceClass::Derived,
            ax_box,
            doc("axis-check", 0x66),
        )
        .unwrap(),
    );

    book
}

fn handle(line: &str) -> Value {
    let in_sha = sha256(line.as_bytes()).to_hex();
    let req = match canonical::decode(line.as_bytes()) {
        Ok(v) => v,
        Err(_) => {
            return obj([
                ("code", Value::Int(218)),
                ("exit", Value::Int(8)),
                ("input_sha256", Value::str(in_sha)),
                ("ok", Value::Bool(false)),
                ("step", Value::str("decode")),
            ]);
        }
    };
    let fixture = req
        .get("fixture")
        .or_else(|| req.get("kind"))
        .and_then(Value::as_str)
        .unwrap_or("unknown");
    let book = build_test_cardbook();

    match fixture {
        "claim_wet_045_055" | "card_moisture_fixture" => {
            let m_wet = meas(QuantityKind::Dimensionless, "mc-wet-v1", BasisTag::WetBasis);
            let m_box = ValidityBox::new(vec![range_ax(
                &m_wet,
                eq(0, 2, MeasUnit(21)),
                eq(95, 2, MeasUnit(21)),
            )])
            .unwrap();
            let claim = make_claim(
                m_wet,
                MeasUnit(21),
                closed_iv(eq(45, 2, MeasUnit(21)), eq(55, 2, MeasUnit(21)), MeasUnit(21)),
                m_box,
            );
            let cid = CardId::new("CARD-MOISTURE-WET-DRY").unwrap();
            let bytes = units_map_json(&claim, &cid, &book, true).unwrap();
            let val: Value = canonical::from_bytes(&bytes).unwrap();
            let exact = val.get("exact_rational_bounds").unwrap();
            let lo_ok = exact.get("lo") == Some(&Value::str("9/11"));
            let hi_ok = exact.get("hi") == Some(&Value::str("11/9"));
            let unpersisted = val.get("persisted") == Some(&Value::Bool(false));
            obj([
                ("input_sha256", Value::str(in_sha)),
                ("ok", Value::Bool(lo_ok && hi_ok && unpersisted)),
                ("step", Value::str(fixture)),
            ])
        }
        "card_affine" => {
            let g_in = meas(QuantityKind::Mass, "scale-in-v1", BasisTag::Green);
            let vbox = ValidityBox::new(vec![range_ax(
                &g_in,
                eq(0, 0, MeasUnit(1)),
                eq(20, 0, MeasUnit(1)),
            )])
            .unwrap();
            let claim = make_claim(
                g_in,
                MeasUnit(1),
                closed_iv(eq(9, 0, MeasUnit(1)), eq(11, 0, MeasUnit(1)), MeasUnit(1)),
                vbox,
            );
            let cid = CardId::new("CARD-AFFINE-NEG2-PLUS5").unwrap();
            let bytes = units_map_json(&claim, &cid, &book, false).unwrap();
            let val: Value = canonical::from_bytes(&bytes).unwrap();
            let exact = val.get("exact_rational_bounds").unwrap();
            let passed = exact.get("lo") == Some(&Value::str("-17/1"))
                && exact.get("hi") == Some(&Value::str("-13/1"));
            obj([
                ("input_sha256", Value::str(in_sha)),
                ("ok", Value::Bool(passed)),
                ("step", Value::str(fixture)),
            ])
        }
        "card_squared_table" => {
            let g_in = meas(QuantityKind::Mass, "scale-in-v1", BasisTag::Green);
            let vbox = ValidityBox::new(vec![range_ax(
                &g_in,
                eq(9, 0, MeasUnit(1)),
                eq(11, 0, MeasUnit(1)),
            )])
            .unwrap();
            let claim = make_claim(
                g_in,
                MeasUnit(1),
                closed_iv(eq(9, 0, MeasUnit(1)), eq(11, 0, MeasUnit(1)), MeasUnit(1)),
                vbox,
            );
            let cid = CardId::new("CARD-SQUARED-TABLE").unwrap();
            let bytes = units_map_json(&claim, &cid, &book, true).unwrap();
            let val: Value = canonical::from_bytes(&bytes).unwrap();
            let exact = val.get("exact_rational_bounds").unwrap();
            let passed = exact.get("lo") == Some(&Value::str("81/1"))
                && exact.get("hi") == Some(&Value::str("121/1"));
            obj([
                ("input_sha256", Value::str(in_sha)),
                ("ok", Value::Bool(passed)),
                ("step", Value::str(fixture)),
            ])
        }
        "card_interior_knot" => {
            let g_in = meas(QuantityKind::Mass, "scale-in-v1", BasisTag::Green);
            let vbox = ValidityBox::new(vec![range_ax(
                &g_in,
                eq(0, 0, MeasUnit(1)),
                eq(20, 0, MeasUnit(1)),
            )])
            .unwrap();
            let claim = make_claim(
                g_in,
                MeasUnit(1),
                closed_iv(eq(5, 0, MeasUnit(1)), eq(15, 0, MeasUnit(1)), MeasUnit(1)),
                vbox,
            );
            let cid = CardId::new("CARD-INTERIOR-KNOT").unwrap();
            let bytes = units_map_json(&claim, &cid, &book, true).unwrap();
            let val: Value = canonical::from_bytes(&bytes).unwrap();
            let exact = val.get("exact_rational_bounds").unwrap();
            let passed = exact.get("lo") == Some(&Value::str("65/1"))
                && exact.get("hi") == Some(&Value::str("130/1"));
            obj([
                ("input_sha256", Value::str(in_sha)),
                ("ok", Value::Bool(passed)),
                ("step", Value::str(fixture)),
            ])
        }
        "card_loblolly_unstated" => {
            let l_in = meas(QuantityKind::Mass, "loblolly-green-v1", BasisTag::Green);
            let vbox = ValidityBox::new(vec![range_ax(
                &l_in,
                eq(0, 0, MeasUnit(1)),
                eq(100, 0, MeasUnit(1)),
            )])
            .unwrap();
            let claim = make_claim(
                l_in,
                MeasUnit(1),
                Representation::Projected {
                    value: eq(20, 0, MeasUnit(1)),
                    policy: ProjectionPolicyId(d(0x99)),
                },
                vbox,
            );
            let cid = CardId::new("CARD-LOBLOLLY-UNSTATED").unwrap();
            let bytes = units_map_json(&claim, &cid, &book, true).unwrap();
            let val: Value = canonical::from_bytes(&bytes).unwrap();
            let is_est = val
                .get("assessment")
                .and_then(|a| a.get("color"))
                .and_then(|c| c.get("Estimated"))
                .is_some();
            obj([
                ("input_sha256", Value::str(in_sha)),
                ("ok", Value::Bool(is_est)),
                ("step", Value::str(fixture)),
            ])
        }
        "cardbook_test" => {
            let g_in = meas(QuantityKind::Mass, "scale-in-v1", BasisTag::Green);
            let vbox = ValidityBox::new(vec![range_ax(
                &g_in,
                eq(0, 0, MeasUnit(1)),
                eq(20, 0, MeasUnit(1)),
            )])
            .unwrap();
            let claim = make_claim(
                g_in,
                MeasUnit(1),
                Representation::Projected {
                    value: eq(10, 0, MeasUnit(1)),
                    policy: ProjectionPolicyId(d(0x99)),
                },
                vbox,
            );
            let missing = CardId::new("CARD-UNREGISTERED-404").unwrap();
            let err = units_map_json(&claim, &missing, &book, true).unwrap_err();
            let passed = err.code().0 == 109 && err.exit().0 == 3;
            obj([
                ("code", Value::Int(i128::from(err.code().0))),
                ("exit", Value::Int(i128::from(err.exit().0))),
                ("input_sha256", Value::str(in_sha)),
                ("ok", Value::Bool(passed)),
                ("step", Value::str(fixture)),
            ])
        }
        "claim_out_of_box" => {
            let g_in = meas(QuantityKind::Mass, "scale-in-v1", BasisTag::Green);
            let bad_box = ValidityBox::new(vec![
                range_ax(&g_in, eq(0, 0, MeasUnit(1)), eq(50, 0, MeasUnit(1))),
                code_ax("species_group", "oak"),
            ])
            .unwrap();
            let claim = make_claim(
                g_in,
                MeasUnit(1),
                Representation::Projected {
                    value: eq(10, 0, MeasUnit(1)),
                    policy: ProjectionPolicyId(d(0x99)),
                },
                bad_box,
            );
            let cid = CardId::new("CARD-AXIS-CHECK").unwrap();
            let err = units_map_json(&claim, &cid, &book, true).unwrap_err();
            let passed = err.code().0 == 210 && err.where_().as_str() == "domain.species_group";
            obj([
                ("code", Value::Int(i128::from(err.code().0))),
                ("input_sha256", Value::str(in_sha)),
                ("ok", Value::Bool(passed)),
                ("step", Value::str(fixture)),
                ("where", Value::str(err.where_().as_str())),
            ])
        }
        "request_typed_factor" | "raw_factor" => {
            let g_in = meas(QuantityKind::Mass, "scale-in-v1", BasisTag::Green);
            let vbox = ValidityBox::new(vec![range_ax(
                &g_in,
                eq(0, 0, MeasUnit(1)),
                eq(20, 0, MeasUnit(1)),
            )])
            .unwrap();
            let claim = make_claim(
                g_in,
                MeasUnit(1),
                Representation::Projected {
                    value: eq(10, 0, MeasUnit(1)),
                    policy: ProjectionPolicyId(d(0x99)),
                },
                vbox,
            );
            let err = units_map_request_json(
                &claim,
                &MapRequest::RawFactor(eq(5, 1, MeasUnit(21))),
                &book,
                true,
            )
            .unwrap_err();
            let passed = err.code().0 == 109 && err.exit().0 == 3;
            obj([
                ("code", Value::Int(i128::from(err.code().0))),
                ("exit", Value::Int(i128::from(err.exit().0))),
                ("input_sha256", Value::str(in_sha)),
                ("ok", Value::Bool(passed)),
                ("step", Value::str("request_typed_factor")),
            ])
        }
        _ => obj([
            ("code", Value::Int(110)),
            ("exit", Value::Int(2)),
            ("input_sha256", Value::str(in_sha)),
            ("ok", Value::Bool(false)),
            ("step", Value::str(fixture)),
        ]),
    }
}

fn main() {
    let stdin = io::stdin();
    let stdout = io::stdout();
    let mut out = io::BufWriter::new(stdout.lock());
    for line in stdin.lock().lines() {
        let line = line.expect("stdin");
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let resp = handle(trimmed);
        let bytes = canonical::encode(&resp).expect("canonical response");
        out.write_all(&bytes).unwrap();
        out.write_all(b"\n").unwrap();
    }
    out.flush().unwrap();
}

#[cfg(test)]
mod units_map_e2e_harness {
    use super::*;

    #[test]
    fn units_map_probe_all_fixtures() {
        let fixtures = [
            include_str!("../../../tests/fixtures/units/claim_wet_045_055.json"),
            include_str!("../../../tests/fixtures/units/card_moisture_fixture.json"),
            include_str!("../../../tests/fixtures/units/card_affine.json"),
            include_str!("../../../tests/fixtures/units/card_squared_table.json"),
            include_str!("../../../tests/fixtures/units/card_interior_knot.json"),
            include_str!("../../../tests/fixtures/units/card_loblolly_unstated.json"),
            include_str!("../../../tests/fixtures/units/cardbook_test.json"),
            include_str!("../../../tests/fixtures/units/claim_out_of_box.json"),
            include_str!("../../../tests/fixtures/units/request_typed_factor.json"),
        ];
        for raw in fixtures {
            let resp = handle(raw.trim());
            let bytes = canonical::encode(&resp).unwrap();
            println!("UNITS_MAP_RESP:{}", std::str::from_utf8(&bytes).unwrap());
            assert_eq!(resp.get("ok"), Some(&Value::Bool(true)));
        }
    }
}
