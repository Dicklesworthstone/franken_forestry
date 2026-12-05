//! BD-051 E2E probe for §7.5 claim-read guards (G-EXEC, G-AOA, G-WORLD, G-DISC,
//! 104/210/211/212/213/215/216/234/236) and the six M0 `claim *` library reads
//! (pure stdin/stdout NDJSON processor + `#[test]` harness, zero `std::fs`/`env`).

use std::collections::BTreeMap;
use std::io::{self, BufRead, Write};

use fforest_claim::absence::{ObservationModel, SurveyLikelihood};
use fforest_claim::claim::assess::{AssessAt, AssessEvidence, StateFacts, assess};
use fforest_claim::claim::codec::{self, DecodedClaim};
use fforest_claim::claim::guard::{Grade, disclosure, render_with_grade};
use fforest_claim::claim::interval::{
    ClaimInterval, IntervalEnds, IntervalKind, IntervalMetadata, IntervalScope,
};
use fforest_claim::claim::provenance::ProvenanceNode;
use fforest_claim::claim::representation::Representation;
use fforest_claim::claim::state::{AbsenceClass, KnowledgeState};
use fforest_claim::claim::support::{
    Additivity, CoarseSupport, ExtBy, FuzzedPoint, GridSpec, SpatialSupport, Support, SupportAtoms,
    SupportOp, TemporalSupport, WeightKind,
};
use fforest_claim::claim::{Claim, ClaimDraft, EpistemicStatus, TransformCap};
use fforest_claim::guards::read::{
    AoaSource, AoaVerdict, ClaimUse, ConflictVerdict, JointErrorLaw, NORMAL_Z_95, Rendered,
    SourceSelection, check_aoa, check_independence, check_world, gaussian_false_conflict_rate,
    joint_difference, render_value, require_number,
};
use fforest_claim::measurand::MeasurandFamily;
use fforest_claim::read::{
    View, claim_absence_json, claim_refclass_list_json, claim_refclass_show_json, claim_show_json,
    claim_support_check_json, claim_support_show_json, parse_view_flag,
};
use fforest_claim::uu::RefClassRegistry;
use fforest_core::authz::{Label, LabelTier};
use fforest_core::canonical::{self, Value, obj};
use fforest_core::data_contract::RowState;
use fforest_core::ids::{
    AgentId, Anchor, AoaId, BaselineId, CELL_CLAIM, CellId, ClusterId, Digest32, FamilyDigest,
    Fips, GridId, HostId, LandbaseId, MethodEditionId, PolicyDigest, Principal, ProjectionPolicyId,
    RefClassId, StandId, SubjectRef, TenantId, TileId, TruthCommitment, WorldId, WorldKind,
};
use fforest_core::kernelctl::DeterminismClass;
use fforest_core::refusal::Refusal;
use fforest_core::sha256;
use fforest_core::time::{
    ForestTime, RecordRef, TemporalStamp, TimeBounds, TimeEvidence, TimeInterval, TimeSource,
};
use fforest_core::units::{
    BasisSet, BasisTag, DistSpec, EvidenceClass, ExactQty, Interval, Known, MeasUnit, MeasurandId,
    QtySpec, QuantityKind, Ratio, RuleEditionId, ValidityBox,
};

const VALID_REFCLASS_TOML: &[u8] = include_bytes!("../../../tests/fixtures/uu/refclass_valid.toml");

fn d(b: u8) -> Digest32 {
    Digest32([b; 32])
}

fn t0() -> ForestTime {
    ForestTime::from_micros(1_700_000_000_000_000)
}

fn t1() -> ForestTime {
    ForestTime::from_micros(1_700_086_400_000_000)
}

fn t2() -> ForestTime {
    ForestTime::from_micros(1_700_172_800_000_000)
}

fn real_a() -> WorldKind {
    WorldKind::Real {
        tenant: TenantId::new("a").unwrap(),
    }
}

fn sim_w1() -> WorldKind {
    WorldKind::Sim {
        world: WorldId(d(1)),
        truth: TruthCommitment::new(
            FamilyDigest(d(2)),
            d(3),
            vec![],
            HostId::new("sealer-1").unwrap(),
        )
        .unwrap(),
    }
}

fn clean_facts() -> StateFacts {
    StateFacts {
        rows: RowState::Emitted,
        applicable: true,
        expires: None,
        landbase: Some(LandbaseId(d(0x20))),
        source_revised: false,
        conflicted: false,
        straddles: false,
    }
}

fn at_now() -> AssessAt {
    AssessAt {
        as_of: t0(),
        anchor: Anchor::new(vec![]).unwrap(),
        policy: PolicyDigest(d(0x90)),
    }
}

/// Build an Assertion claim, then decode an FMT-CLAIM-2 wire fixture with
/// requested `EvidenceClass` and `enclosure_certified` using public `codec::decode`
/// (zero capability-gated constructors).
#[allow(clippy::too_many_arguments)]
fn wire_claim(
    world: WorldKind,
    kind: QuantityKind,
    unit: MeasUnit,
    repr: Representation,
    space: SpatialSupport,
    additivity: Additivity,
    absence: Option<AbsenceClass>,
    label: Label,
    evidence_override: Option<(EvidenceClass, bool)>,
) -> Claim {
    let mut bases = BasisSet::new();
    if kind == QuantityKind::Mass {
        bases.insert(BasisTag::OvenDry);
    }
    let meas = MeasurandId {
        kind,
        method: MethodEditionId::new("probe-read-v1").unwrap(),
        bases: bases.clone(),
    };
    let tf_marker = [0x5A_u8; 32];
    let tf = Digest32(tf_marker);
    let prov = ProvenanceNode::from_edges(vec![], tf, vec![], vec![]).unwrap();
    let (node, spill) = prov.into_parts();
    let tb = TimeBounds::new(
        t0(),
        t0(),
        TimeEvidence {
            source: TimeSource::Publisher,
            receipt: None,
        },
    )
    .unwrap();
    let draft = ClaimDraft {
        world,
        subject: SubjectRef(d(0x10)),
        measurand: meas,
        family: MeasurandFamily::World,
        qty: QtySpec {
            unit,
            bases,
            scale: Some(0),
        },
        support: Support {
            landbase: Some(LandbaseId(d(0x20))),
            space,
            time: TemporalSupport::Instant(t0()),
            cluster: Some(ClusterId::new("cl-probe").unwrap()),
        },
        additivity,
        repr,
        epistemic: EpistemicStatus::KnownKnown,
        absence,
        uu: None,
        validity: ValidityBox::new(vec![]).unwrap(),
        provenance: node,
        provenance_spill: spill,
        confidentiality: label,
        origin: Principal::Baseline {
            id: BaselineId::new("claim-read-probe").unwrap(),
        },
        forecast: None,
        time: TemporalStamp {
            valid: Interval::new(t0(), t1()).unwrap(),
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
    let base = Claim::new(draft, &[], TransformCap::assertion(tf)).unwrap();
    let Some((ev, enc)) = evidence_override else {
        return base;
    };

    // Locate the unique 32-byte provenance.transform marker in FMT-CLAIM-2 bytes:
    // Layout right before `transform`:
    //   evidence(1 byte = 7 Assertion), enclosure_certified(1 byte = 0),
    //   absence(1 or 2 bytes), uu(1 byte = 0), validity(4 bytes = 0),
    //   edges(4 bytes = 0), cas_edges(1 byte = 0), transform(32 bytes).
    let wire = codec::encode_v2(&base).unwrap();
    let abs_len = if absence.is_some() { 2 } else { 1 };
    let tf_pos = wire
        .windows(32)
        .position(|w| w == tf_marker)
        .expect("unique transform marker");
    let enc_pos = tf_pos - (1 + 4 + 4 + 1 + abs_len + 1);
    let ev_pos = enc_pos - 1;
    assert_eq!(wire[ev_pos], 7, "expected Assertion tag");
    assert_eq!(wire[enc_pos], 0, "expected enclosure_certified=false");

    let mut patched = Vec::with_capacity(wire.len() + 32);
    patched.extend_from_slice(&wire[..ev_pos]);
    match ev {
        EvidenceClass::Measured => patched.push(0),
        EvidenceClass::Derived => patched.push(1),
        EvidenceClass::ModelledCalibrated => patched.push(2),
        EvidenceClass::ModelledUncalibrated => patched.push(3),
        EvidenceClass::Transferred { aoa } => {
            patched.push(4);
            patched.extend_from_slice(&aoa.0.0);
        }
        EvidenceClass::Elicited => patched.push(5),
        EvidenceClass::Assumed => patched.push(6),
        EvidenceClass::Assertion => patched.push(7),
    }
    patched.push(u8::from(enc));
    patched.extend_from_slice(&wire[enc_pos + 1..]);

    let DecodedClaim::V2(decoded) = codec::decode(&patched).unwrap() else {
        panic!("expected v2 decoded claim");
    };
    decoded
}

struct OutsideAoa;
impl AoaSource for OutsideAoa {
    fn verdict(&self, _aoa: AoaId) -> AoaVerdict {
        AoaVerdict::Outside
    }
}

struct EmptyAtoms;
impl SupportAtoms for EmptyAtoms {
    fn atoms(
        &self,
        _landbase: LandbaseId,
        _unit: &SpatialSupport,
        _at: &TemporalSupport,
    ) -> Known<Vec<(CellId, u16, u32)>> {
        Known::Is(vec![])
    }
}

fn value_has_number(v: &Value) -> bool {
    match v {
        Value::Int(_) | Value::BigInt(_) | Value::BigUInt(_) | Value::Float(_) => true,
        Value::Array(items) => items.iter().any(value_has_number),
        Value::Object(entries) => entries.iter().any(|(_, x)| value_has_number(x)),
        _ => false,
    }
}

fn handle(line: &str) -> Value {
    let in_sha = sha256::sha256(line.as_bytes()).to_hex();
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
        .and_then(Value::as_str)
        .unwrap_or("unknown");

    match fixture {
        "claim_known" => {
            let iv = ClaimInterval::new(
                IntervalEnds::Closed {
                    lo: ExactQty::new(970, 0, MeasUnit(11)),
                    hi: ExactQty::new(1_030, 0, MeasUnit(11)),
                },
                IntervalKind::Enclosure,
                None,
                IntervalMetadata {
                    target: d(1),
                    population: d(2),
                    horizon: TimeInterval::new(t0(), t1()).unwrap(),
                    conditioning: d(3),
                    method: d(4),
                    scope: IntervalScope::Marginal,
                },
                MeasUnit(11),
            )
            .unwrap();
            let claim = wire_claim(
                real_a(),
                QuantityKind::Mass,
                MeasUnit(11),
                Representation::Interval(iv),
                SpatialSupport::Stand(StandId::new("stand-1").unwrap()),
                Additivity::Extensive { by: ExtBy::Area },
                None,
                Label::public(),
                Some((EvidenceClass::Measured, true)),
            );
            let assessment = assess(
                &claim,
                at_now(),
                &[],
                &AssessEvidence {
                    facts: &clean_facts(),
                    calibration: &[],
                    acts: &[],
                },
            )
            .unwrap();
            let card_bytes =
                claim_show_json(&claim, &assessment, &real_a(), Some(t0()), View::Card, None)
                    .unwrap();
            let full_bytes =
                claim_show_json(&claim, &assessment, &real_a(), Some(t0()), View::Full, None)
                    .unwrap();
            let card_v = canonical::from_bytes::<Value>(&card_bytes).unwrap();
            let full_v = canonical::from_bytes::<Value>(&full_bytes).unwrap();
            let alias_ok = parse_view_flag(None, true).unwrap() == View::Card;

            // Exercise claim refclass list/show, claim support show, claim absence, and reconciliation KAT.
            let reg = RefClassRegistry::load(VALID_REFCLASS_TOML).unwrap();
            let rc_list = claim_refclass_list_json(&reg).unwrap();
            let rc_miss = claim_refclass_show_json(&reg, &RefClassId::new("rc-none").unwrap())
                .unwrap_err();
            let sup_show = claim_support_show_json(&claim, &real_a()).unwrap();
            let obs = ObservationModel::new(Ratio::new(4, 5).unwrap(), Ratio::ZERO, None).unwrap();
            let survey = SurveyLikelihood::new(
                TimeInterval::new(t0(), t1()).unwrap(),
                claim.support.clone(),
                d(0x55),
                obs.digest().unwrap(),
                None,
                t2(),
            )
            .unwrap();
            let c_a2 = wire_claim(
                real_a(),
                QuantityKind::Mass,
                MeasUnit(11),
                Representation::Projected {
                    value: ExactQty::new(0, 0, MeasUnit(11)),
                    policy: ProjectionPolicyId(d(0x31)),
                },
                SpatialSupport::Stand(StandId::new("stand-1").unwrap()),
                Additivity::Extensive { by: ExtBy::Area },
                Some(AbsenceClass::A2),
                Label::public(),
                Some((EvidenceClass::Measured, false)),
            );
            let a_a2 = assess(
                &c_a2,
                at_now(),
                &[],
                &AssessEvidence {
                    facts: &clean_facts(),
                    calibration: &[],
                    acts: &[],
                },
            )
            .unwrap();
            let abs_bytes = claim_absence_json(
                &c_a2,
                &a_a2,
                &real_a(),
                &AgentId::new("spb-beetle").unwrap(),
                Some(&survey),
                Some(&obs),
            )
            .unwrap();

            // ADR-CLAIM-09 70t/50t/0.6% KAT & ADR-CLAIM-05 236 check
            let sigma_a = 30.0 / NORMAL_Z_95;
            let sigma_b = 40.0 / NORMAL_Z_95;
            let law70 = JointErrorLaw::JointGaussian {
                sigma_a,
                sigma_b,
                cov_ab: 0.0,
                z_alpha: NORMAL_Z_95,
            };
            let p70 = gaussian_false_conflict_rate(ExactQty::new(70, 0, MeasUnit(1)), &law70)
                .unwrap();
            let b71 = wire_claim(
                real_a(),
                QuantityKind::Mass,
                MeasUnit(11),
                Representation::Interval(
                    ClaimInterval::new(
                        IntervalEnds::Closed {
                            lo: ExactQty::new(1_031, 0, MeasUnit(11)),
                            hi: ExactQty::new(1_111, 0, MeasUnit(11)),
                        },
                        IntervalKind::Enclosure,
                        None,
                        IntervalMetadata {
                            target: d(1),
                            population: d(2),
                            horizon: TimeInterval::new(t0(), t1()).unwrap(),
                            conditioning: d(3),
                            method: d(4),
                            scope: IntervalScope::Marginal,
                        },
                        MeasUnit(11),
                    )
                    .unwrap(),
                ),
                SpatialSupport::Stand(StandId::new("stand-1").unwrap()),
                Additivity::Extensive { by: ExtBy::Area },
                None,
                Label::public(),
                Some((EvidenceClass::Measured, true)),
            );
            let r215 = match joint_difference(&claim, &b71, &JointErrorLaw::EnclosureOnly).unwrap()
            {
                ConflictVerdict::Conflict(r) => r,
                other => panic!("expected 215 conflict, got {other:?}"),
            };
            let r236 = check_independence(
                &claim,
                &claim,
                &BTreeMap::new(),
                &SourceSelection::RegisteredRule {
                    rule: RuleEditionId("indep.v1".into()),
                },
                None,
                None,
            )
            .unwrap_err();
            let r104 = Refusal::non_identifiable("check_cruise").unwrap();
            let r210 = Refusal::domain_range_edge("moisture", "0", "0.95").unwrap();
            let r213 = Refusal::calibration_required("pine_se", 3).unwrap();

            let passed = card_v.get("state").and_then(Value::as_str) == Some("Known")
                && full_v.get("assessment_digest").and_then(Value::as_str)
                    == Some(assessment.digest().to_hex().as_str())
                && alias_ok
                && !rc_list.is_empty()
                && rc_miss.code().0 == 110
                && !sup_show.is_empty()
                && !abs_bytes.is_empty()
                && (p70 - 0.00607).abs() < 0.0005
                && r215.code().0 == 215
                && r236.code().0 == 236
                && r104.code().0 == 104
                && r104.fix_hint().contains("check_cruise")
                && r210.code().0 == 210
                && r210.fix_hint().contains("[0, 0.95]")
                && r213.code().0 == 213
                && r213.fix_hint().contains("pine_se");

            obj([
                ("exit", Value::Int(0)),
                ("input_sha256", Value::str(in_sha)),
                ("ok", Value::Bool(passed)),
                ("state", Value::str("Known")),
                ("step", Value::str(fixture)),
            ])
        }
        "claim_redacted" => {
            let claim = wire_claim(
                real_a(),
                QuantityKind::Mass,
                MeasUnit(11),
                Representation::Projected {
                    value: ExactQty::new(500, 0, MeasUnit(11)),
                    policy: ProjectionPolicyId(d(0x31)),
                },
                SpatialSupport::Stand(StandId::new("stand-1").unwrap()),
                Additivity::Extensive { by: ExtBy::Area },
                None,
                {
                    let mut l = Label::public();
                    l.tier = LabelTier::Mnpi;
                    l
                },
                Some((EvidenceClass::Measured, true)),
            );
            let assessment = assess(
                &claim,
                at_now(),
                &[],
                &AssessEvidence {
                    facts: &clean_facts(),
                    calibration: &[],
                    acts: &[],
                },
            )
            .unwrap();
            let rendered = render_value(&claim, &assessment);
            let r_val = rendered.to_value();
            let agg = req
                .get("aggregate")
                .and_then(Value::as_str)
                .unwrap_or("county_published_total");
            let r216 = require_number(&claim, &assessment, "effort", agg, "check_cruise")
                .unwrap_err();
            let show_bytes =
                claim_show_json(&claim, &assessment, &real_a(), None, View::Card, None).unwrap();
            let show_v = canonical::from_bytes::<Value>(&show_bytes).unwrap();
            let passed = rendered == Rendered::State(KnowledgeState::Redacted)
                && !value_has_number(&r_val)
                && show_v.get("state").and_then(Value::as_str) == Some("redacted")
                && !value_has_number(&show_v)
                && r216.code().0 == 216
                && r216.exit().0 == 3
                && r216.fix_hint().contains(agg);
            obj([
                ("code", Value::Int(i128::from(r216.code().0))),
                ("exit", Value::Int(i128::from(r216.exit().0))),
                ("input_sha256", Value::str(in_sha)),
                ("ok", Value::Bool(passed)),
                ("state", Value::str("redacted")),
                ("step", Value::str(fixture)),
            ])
        }
        "claim_not_observable" => {
            let claim = wire_claim(
                real_a(),
                QuantityKind::Dimensionless,
                MeasUnit(21),
                Representation::Projected {
                    value: ExactQty::new(0, 0, MeasUnit(21)),
                    policy: ProjectionPolicyId(d(0x31)),
                },
                SpatialSupport::Stand(StandId::new("stand-1").unwrap()),
                Additivity::Extensive { by: ExtBy::Area },
                Some(AbsenceClass::A0),
                Label::public(),
                Some((EvidenceClass::Measured, false)),
            );
            let assessment = assess(
                &claim,
                at_now(),
                &[],
                &AssessEvidence {
                    facts: &clean_facts(),
                    calibration: &[],
                    acts: &[],
                },
            )
            .unwrap();
            let rendered = render_value(&claim, &assessment);
            let effort = req
                .get("effort")
                .and_then(Value::as_str)
                .unwrap_or("survey_stand_q080");
            let r211 =
                require_number(&claim, &assessment, effort, "county_total", "check_cruise")
                    .unwrap_err();
            let abs_bytes = claim_absence_json(
                &claim,
                &assessment,
                &real_a(),
                &AgentId::new("spb-beetle").unwrap(),
                None,
                None,
            )
            .unwrap();
            let abs_v = canonical::from_bytes::<Value>(&abs_bytes).unwrap();
            let passed = rendered == Rendered::State(KnowledgeState::NotObservable)
                && !value_has_number(&rendered.to_value())
                && abs_v.get("state").and_then(Value::as_str) == Some("not_observable")
                && r211.code().0 == 211
                && r211.exit().0 == 3
                && r211.fix_hint().contains(effort);
            obj([
                ("code", Value::Int(i128::from(r211.code().0))),
                ("exit", Value::Int(i128::from(r211.exit().0))),
                ("input_sha256", Value::str(in_sha)),
                ("ok", Value::Bool(passed)),
                ("state", Value::str("not_observable")),
                ("step", Value::str(fixture)),
            ])
        }
        "claim_transferred_outside" => {
            let claim = wire_claim(
                real_a(),
                QuantityKind::Dimensionless,
                MeasUnit(21),
                Representation::Closed(DistSpec::Bernoulli {
                    p: Ratio::new(3, 10).unwrap(),
                }),
                SpatialSupport::Stand(StandId::new("stand-1").unwrap()),
                Additivity::Extensive { by: ExtBy::Area },
                None,
                Label::public(),
                Some((
                    EvidenceClass::Transferred {
                        aoa: AoaId(d(0x55)),
                    },
                    false,
                )),
            );
            let assessment = assess(
                &claim,
                at_now(),
                &[],
                &AssessEvidence {
                    facts: &clean_facts(),
                    calibration: &[],
                    acts: &[],
                },
            )
            .unwrap();
            let err_none = check_aoa(&claim, None).unwrap_err();
            let err_out =
                claim_show_json(&claim, &assessment, &real_a(), None, View::Card, Some(&OutsideAoa))
                    .unwrap_err();
            let passed = err_none.code().0 == 212
                && err_out.code().0 == 212
                && err_out.exit().0 == 3;
            obj([
                ("code", Value::Int(i128::from(err_out.code().0))),
                ("exit", Value::Int(i128::from(err_out.exit().0))),
                ("input_sha256", Value::str(in_sha)),
                ("ok", Value::Bool(passed)),
                ("step", Value::str(fixture)),
            ])
        }
        "claim_sim_W-1" => {
            let claim = wire_claim(
                sim_w1(),
                QuantityKind::Mass,
                MeasUnit(11),
                Representation::Projected {
                    value: ExactQty::new(100, 0, MeasUnit(11)),
                    policy: ProjectionPolicyId(d(0x31)),
                },
                SpatialSupport::Stand(StandId::new("stand-1").unwrap()),
                Additivity::Extensive { by: ExtBy::Area },
                None,
                Label::public(),
                Some((EvidenceClass::Measured, true)),
            );
            let assessment = assess(
                &claim,
                at_now(),
                &[],
                &AssessEvidence {
                    facts: &clean_facts(),
                    calibration: &[],
                    acts: &[],
                },
            )
            .unwrap();
            let err =
                claim_show_json(&claim, &assessment, &real_a(), None, View::Card, None).unwrap_err();
            // CitedOnly is NOT a G-WORLD join (B3D-FINAL-02).
            let cited_ok = check_world(&claim, &real_a(), ClaimUse::CitedOnly).is_ok();
            let passed = err.code().0 == 114
                && err.exit().0 == 3
                && err.where_().as_str() == "world.kind"
                && cited_ok;
            obj([
                ("code", Value::Int(i128::from(err.code().0))),
                ("exit", Value::Int(i128::from(err.exit().0))),
                ("input_sha256", Value::str(in_sha)),
                ("ok", Value::Bool(passed)),
                ("step", Value::str(fixture)),
                ("where", Value::str(err.where_().as_str())),
            ])
        }
        "claim_assertion_disclosure" => {
            let claim = wire_claim(
                real_a(),
                QuantityKind::Mass,
                MeasUnit(11),
                Representation::Projected {
                    value: ExactQty::new(500, 0, MeasUnit(11)),
                    policy: ProjectionPolicyId(d(0x31)),
                },
                SpatialSupport::Stand(StandId::new("stand-1").unwrap()),
                Additivity::Extensive { by: ExtBy::Area },
                None,
                Label::public(),
                None, // Assertion
            );
            let assessment = assess(
                &claim,
                at_now(),
                &[],
                &AssessEvidence {
                    facts: &clean_facts(),
                    calibration: &[],
                    acts: &[],
                },
            )
            .unwrap();
            let err1 = disclosure(&claim).unwrap_err();
            let err2 = render_with_grade(&claim, &assessment, Grade::Disclosure, &BTreeMap::new())
                .unwrap_err();
            let passed = err1.code().0 == 234
                && err1.exit().0 == 3
                && err2.code().0 == 234
                && err2.exit().0 == 3;
            obj([
                ("code", Value::Int(i128::from(err1.code().0))),
                ("exit", Value::Int(i128::from(err1.exit().0))),
                ("input_sha256", Value::str(in_sha)),
                ("ok", Value::Bool(passed)),
                ("step", Value::str(fixture)),
            ])
        }
        "support_pair_uneven" => {
            let a_int = wire_claim(
                real_a(),
                QuantityKind::Mass,
                MeasUnit(11),
                Representation::Projected {
                    value: ExactQty::new(50, 0, MeasUnit(11)),
                    policy: ProjectionPolicyId(d(0x31)),
                },
                SpatialSupport::Stand(StandId::new("stand-a").unwrap()),
                Additivity::Intensive {
                    weight: WeightKind::Area,
                },
                None,
                Label::public(),
                Some((EvidenceClass::Measured, true)),
            );
            let b_int = wire_claim(
                real_a(),
                QuantityKind::Mass,
                MeasUnit(11),
                Representation::Projected {
                    value: ExactQty::new(60, 0, MeasUnit(11)),
                    policy: ProjectionPolicyId(d(0x31)),
                },
                SpatialSupport::Stand(StandId::new("stand-b").unwrap()),
                Additivity::Intensive {
                    weight: WeightKind::Area,
                },
                None,
                Label::public(),
                Some((EvidenceClass::Measured, true)),
            );
            let sum_bytes = claim_support_check_json(
                &a_int,
                &b_int,
                &real_a(),
                SupportOp::Sum,
                None,
                &EmptyAtoms,
                None,
            )
            .unwrap();
            let sum_v = canonical::from_bytes::<Value>(&sum_bytes).unwrap();

            let grid = GridSpec {
                id: GridId::new("fia-grid-2km").unwrap(),
                side_m: 2_000,
            };
            let fuzzed = FuzzedPoint::new(
                CoarseSupport::County(Fips::new("13001").unwrap()),
                Some(&grid),
                1_600,
                0,
            )
            .unwrap();
            let a_fia = wire_claim(
                real_a(),
                QuantityKind::Mass,
                MeasUnit(11),
                Representation::Projected {
                    value: ExactQty::new(50, 0, MeasUnit(11)),
                    policy: ProjectionPolicyId(d(0x31)),
                },
                SpatialSupport::FuzzedPoint(fuzzed),
                Additivity::Extensive { by: ExtBy::Area },
                None,
                Label::public(),
                Some((EvidenceClass::Measured, true)),
            );
            let b_cell = wire_claim(
                real_a(),
                QuantityKind::Mass,
                MeasUnit(11),
                Representation::Projected {
                    value: ExactQty::new(60, 0, MeasUnit(11)),
                    policy: ProjectionPolicyId(d(0x31)),
                },
                SpatialSupport::Cell(CellId {
                    tile: TileId { x: 0, y: 0 },
                    row: 1,
                    col: 1,
                }),
                Additivity::Extensive { by: ExtBy::Area },
                None,
                Label::public(),
                Some((EvidenceClass::Measured, true)),
            );
            let join_bytes = claim_support_check_json(
                &a_fia,
                &b_cell,
                &real_a(),
                SupportOp::Join,
                None,
                &EmptyAtoms,
                None,
            )
            .unwrap();
            let join_v = canonical::from_bytes::<Value>(&join_bytes).unwrap();

            let passed = sum_v
                .get("refusal")
                .and_then(|r| r.get("code"))
                .and_then(Value::as_str)
                == Some("FFOREST-REF-102")
                && join_v
                    .get("refusal")
                    .and_then(|r| r.get("code"))
                    .and_then(Value::as_str)
                    == Some("FFOREST-REF-120")
                && sum_v.get("persisted") == Some(&Value::Bool(false))
                && join_v.get("persisted") == Some(&Value::Bool(false))
                && sum_v
                    .get("next_actions")
                    .and_then(Value::as_array)
                    .is_some_and(|a| !a.is_empty())
                && join_v
                    .get("next_actions")
                    .and_then(Value::as_array)
                    .is_some_and(|a| !a.is_empty());

            obj([
                ("code_join", Value::Int(120)),
                ("code_sum", Value::Int(102)),
                ("exit", Value::Int(0)),
                ("input_sha256", Value::str(in_sha)),
                ("ok", Value::Bool(passed)),
                ("step", Value::str(fixture)),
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
mod claim_read_e2e_harness {
    use super::*;

    #[test]
    fn claim_read_probe_all_fixtures() {
        let fixtures = [
            include_str!("../../../tests/fixtures/claim_read/claim_known.json"),
            include_str!("../../../tests/fixtures/claim_read/claim_redacted.json"),
            include_str!("../../../tests/fixtures/claim_read/claim_not_observable.json"),
            include_str!("../../../tests/fixtures/claim_read/claim_transferred_outside.json"),
            include_str!("../../../tests/fixtures/claim_read/claim_sim_W-1.json"),
            include_str!("../../../tests/fixtures/claim_read/claim_assertion_disclosure.json"),
            include_str!("../../../tests/fixtures/claim_read/support_pair_uneven.json"),
        ];
        for raw in fixtures {
            let resp = handle(raw.trim());
            let bytes = canonical::encode(&resp).unwrap();
            println!("CLAIM_READ_RESP:{}", std::str::from_utf8(&bytes).unwrap());
            assert_eq!(resp.get("ok"), Some(&Value::Bool(true)));
        }
    }
}
