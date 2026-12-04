//! BD-045 E2E probe: pure stdin/stdout NDJSON processor for `ClaimAssessment`,
//! nine-state derivation and precedence, NL-1 colour composition, calibration
//! meet, hand-entered score 232 refusal, FMT-ASSESS-1 digest determinism, and
//! `ClaimCard::render` (INV-CX-1: zero `std::{fs,net,env,time}`, zero calls to
//! capability-gated `::verified` constructors).
#![forbid(unsafe_code)]

use std::collections::BTreeSet;
use std::io::{self, BufRead, Write};

use fforest_claim::claim::assess::{
    AssessAt, AssessEvidence, StateFacts, assess,
};
use fforest_claim::claim::calibration::{
    self, CalibrationFlag, NotCalibReason, flag_from_unverified_score,
};
use fforest_claim::claim::card::ClaimCard;
use fforest_claim::claim::color::{self, TransformColor};
use fforest_claim::claim::interval::{
    ClaimInterval, IntervalEnds, IntervalKind, IntervalMetadata, IntervalScope,
};
use fforest_claim::claim::representation::Representation;
use fforest_claim::claim::state::AbsenceClass;
use fforest_claim::claim::support::{
    Additivity, CoarseSupport, ExtBy, FuzzedPoint, SpatialSupport, Support, TemporalSupport,
};
use fforest_claim::claim::{Claim, ClaimDraft, EpistemicStatus, ProvenanceNode, TransformCap};
use fforest_claim::measurand::MeasurandFamily;
use fforest_claim::uu::UuTerm;
use fforest_core::authz::{Label, LabelTier};
use fforest_core::canonical::{self, Value, obj};
use fforest_core::data_contract::RowState;
use fforest_core::ids::{
    Anchor, BaselineId, CELL_CLAIM, CalibRecordId, CodeClassId, CodeId, Digest32, EstimatorId,
    Fips, ForecastId, LandbaseId, MethodEditionId, PolicyDigest, Principal, StandId, SubjectRef,
    TenantId, VintageSplitId, WorldKind,
};
use fforest_core::kernelctl::DeterminismClass;
use fforest_core::refusal::{REF_105, Refusal};
use fforest_core::sha256::sha256;
use fforest_core::time::{
    ForestTime, RecordRef, TemporalStamp, TimeBounds, TimeEvidence, TimeInterval, TimeSource,
};
use fforest_core::units::{
    AxisBound, AxisKey, BasisSet, BasisTag, Color, DistSpec, ExactQty, FlipBound, FlipMargin,
    Interval, MeasUnit, MeasurandId, QtySpec, QuantityKind, ValidityBox,
};

fn base_draft(unit: MeasUnit) -> ClaimDraft {
    let transform = Digest32([0x42; 32]);
    let prep = ProvenanceNode::from_edges(vec![], transform, vec![], vec![]).unwrap();
    let (provenance, provenance_spill) = prep.into_parts();
    let bases: BasisSet = [BasisTag::Solid, BasisTag::InsideBark].into_iter().collect();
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
    let iv = ClaimInterval::new(
        IntervalEnds::Closed {
            lo: ExactQty::new(1180, 0, unit),
            hi: ExactQty::new(1240, 0, unit),
        },
        IntervalKind::Enclosure,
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
    ClaimDraft {
        world: WorldKind::Real {
            tenant: TenantId::new("syn-north").unwrap(),
        },
        subject: SubjectRef(Digest32([0x10; 32])),
        measurand: MeasurandId::new(
            QuantityKind::Volume,
            MethodEditionId::new("fia.v1").unwrap(),
            bases.clone(),
        )
        .unwrap(),
        family: MeasurandFamily::World,
        qty: QtySpec {
            unit,
            bases,
            scale: Some(0),
        },
        support: Support {
            landbase: Some(LandbaseId(Digest32([0xA1; 32]))),
            space: SpatialSupport::Stand(StandId::new("stand-S").unwrap()),
            time: TemporalSupport::Instant(t0),
            cluster: None,
        },
        additivity: Additivity::Extensive { by: ExtBy::Volume },
        repr: Representation::Interval(iv),
        epistemic: EpistemicStatus::KnownKnown,
        absence: None,
        uu: None,
        validity: ValidityBox::new(vec![]).unwrap(),
        provenance,
        provenance_spill,
        confidentiality: Label::public(),
        origin: Principal::Baseline {
            id: BaselineId::new("base-1").unwrap(),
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
    }
}

fn default_at() -> AssessAt {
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
            ]);
        }
    };
    let step = req.get("step").and_then(Value::as_str).unwrap_or("unknown");
    let op = req.get("op").and_then(Value::as_str).unwrap_or("");

    match op {
        "assess_state" => {
            let unit = MeasUnit(11);
            let mut draft = base_draft(unit);
            let mut facts = neutral_facts();
            let at = default_at();

            if let Some(r) = req.get("rows").and_then(Value::as_str) {
                facts.rows = match r {
                    "Redacted" => RowState::Redacted,
                    "NotObservable" => RowState::NotObservable,
                    _ => RowState::Emitted,
                };
            }
            if let Some(a) = req.get("applicable").and_then(Value::as_bool) {
                facts.applicable = a;
            }
            if let Some(offset) = req.get("expires_offset_us").and_then(Value::as_int) {
                facts.expires = Some(ForestTime::from_micros(
                    at.as_of.as_micros() + (offset as i64),
                ));
            }
            if req.get("landbase_superseded").and_then(Value::as_bool) == Some(true) {
                facts.landbase = Some(LandbaseId(Digest32([0xA2; 32])));
            }
            if req.get("source_revised").and_then(Value::as_bool) == Some(true) {
                facts.source_revised = true;
            }
            if req.get("conflicted").and_then(Value::as_bool) == Some(true) {
                facts.conflicted = true;
            }
            if req.get("straddles").and_then(Value::as_bool) == Some(true) {
                facts.straddles = true;
            }
            if req.get("mnpi").and_then(Value::as_bool) == Some(true) {
                draft.confidentiality.tier = LabelTier::Mnpi;
            }
            if req.get("fuzzed").and_then(Value::as_bool) == Some(true) {
                let fp = FuzzedPoint::new(
                    CoarseSupport::County(Fips::new("48001").unwrap()),
                    None,
                    1_609,
                    0,
                )
                .unwrap();
                draft.support.space = SpatialSupport::FuzzedPoint(fp);
            }
            if req.get("unbounded_flip").and_then(Value::as_bool) == Some(true) {
                draft.uu = Some(UuTerm::FlipMargin(FlipMargin::new(
                    Digest32([0x77; 32]),
                    ExactQty::new(10, 0, unit),
                    FlipBound::Unbounded,
                )));
            }
            if let Some(abs) = req.get("absence").and_then(Value::as_str) {
                draft.absence = match abs {
                    "A0" => Some(AbsenceClass::A0),
                    "A1" => Some(AbsenceClass::A1),
                    "A2" => Some(AbsenceClass::A2),
                    "A3" => Some(AbsenceClass::A3),
                    "A4" => Some(AbsenceClass::A4),
                    _ => None,
                };
            }
            if let Some(rk) = req.get("repr").and_then(Value::as_str) {
                match rk {
                    "closed_normal" => {
                        draft.repr =
                            Representation::Closed(DistSpec::Normal { mu: 10.0, sd: 2.0 });
                    }
                    "partial_id" => {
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
                        draft.repr = Representation::Interval(iv);
                    }
                    "refused" => {
                        draft.repr =
                            Representation::Refused(Refusal::at(REF_105, "probe.refused").unwrap());
                    }
                    _ => {}
                }
            }
            let cap = TransformCap::assertion(draft.provenance.transform());
            let claim = Claim::new(draft, &[], cap).unwrap();
            let a1 = assess(
                &claim,
                at.clone(),
                &[],
                &AssessEvidence {
                    calibration: &[],
                    acts: &[],
                    facts: &facts,
                },
            )
            .unwrap();
            let a2 = assess(
                &claim,
                at,
                &[],
                &AssessEvidence {
                    calibration: &[],
                    acts: &[],
                    facts: &facts,
                },
            )
            .unwrap();
            let deterministic = a1.p8_bytes() == a2.p8_bytes() && a1.digest() == a2.digest();
            let digest_matches = a1.digest() == Digest32::derive("FMT-ASSESS-1", &a1.p8_bytes());
            let card = ClaimCard::render(&claim, &a1);
            let card_has_range = card.range().is_some();
            obj([
                ("card_has_range", Value::Bool(card_has_range)),
                ("deterministic", Value::Bool(deterministic)),
                ("digest", Value::str(a1.digest().to_hex())),
                ("digest_matches", Value::Bool(digest_matches)),
                ("input_sha256", Value::str(in_sha)),
                ("ok", Value::Bool(deterministic && digest_matches)),
                ("state", Value::str(a1.state().as_str())),
                ("step", Value::str(step)),
            ])
        }
        "compose_color" => {
            let mode = req.get("mode").and_then(Value::as_str).unwrap_or("");
            let dbh = AxisKey::Measurand(
                MeasurandId::new(
                    QuantityKind::Length,
                    MethodEditionId::new("dbh.v1").unwrap(),
                    BasisSet::new(),
                )
                .unwrap(),
            );
            let sp = AxisKey::Code(CodeClassId::new("species").unwrap());
            let enc = |lo, hi| {
                Interval::new_exact(
                    ExactQty::new(lo, 0, MeasUnit(11)),
                    ExactQty::new(hi, 0, MeasUnit(11)),
                )
                .unwrap()
            };
            let vbox = |lo, hi| {
                ValidityBox::new(vec![(
                    dbh.clone(),
                    AxisBound::Range {
                        lo: ExactQty::new(lo, 0, MeasUnit(6)),
                        hi: ExactQty::new(hi, 0, MeasUnit(6)),
                    },
                )])
                .unwrap()
            };
            let t = TransformColor {
                estimator: None,
                certified_enclosure: Some(enc(10, 21)),
            };
            let out = match mode {
                "verified_verified" => color::compose(
                    &Color::Verified { enclosure: enc(2, 3) },
                    &Color::Verified { enclosure: enc(5, 7) },
                    &t,
                ),
                "validated_overlap" => {
                    let mut axes = vbox(20, 40).axes().to_vec();
                    axes.push((
                        sp,
                        AxisBound::Codes(BTreeSet::from([
                            CodeId::new("a").unwrap(),
                            CodeId::new("b").unwrap(),
                        ])),
                    ));
                    color::compose(
                        &Color::Validated {
                            regime: vbox(10, 30),
                            dataset: Digest32([1; 32]),
                        },
                        &Color::Validated {
                            regime: ValidityBox::new(axes).unwrap(),
                            dataset: Digest32([2; 32]),
                        },
                        &t,
                    )
                }
                "validated_disjoint" => color::compose(
                    &Color::Validated {
                        regime: vbox(10, 20),
                        dataset: Digest32([1; 32]),
                    },
                    &Color::Validated {
                        regime: vbox(30, 40),
                        dataset: Digest32([2; 32]),
                    },
                    &t,
                ),
                "estimated_absorbs" => color::compose(
                    &Color::Verified { enclosure: enc(1, 2) },
                    &Color::Estimated {
                        estimator: EstimatorId::new("leaf").unwrap(),
                        dispersion: Some(DistSpec::Normal { mu: 1.0, sd: 0.5 }),
                    },
                    &t,
                ),
                _ => {
                    return obj([
                        ("code", Value::Int(110)),
                        ("input_sha256", Value::str(in_sha)),
                        ("ok", Value::Bool(false)),
                        ("step", Value::str(step)),
                    ]);
                }
            };
            let tag = match &out {
                Color::Verified { .. } => "Verified",
                Color::Validated { .. } => "Validated",
                Color::Estimated { .. } => "Estimated",
            };
            let bounded = match &out {
                Color::Estimated { dispersion, .. } => dispersion.is_some(),
                _ => true,
            };
            obj([
                ("bounded", Value::Bool(bounded)),
                ("color", Value::str(tag)),
                ("input_sha256", Value::str(in_sha)),
                ("ok", Value::Bool(true)),
                ("rank", Value::Int(i128::from(color::rank(&out)))),
                ("step", Value::str(step)),
            ])
        }
        "calibration_meet" => {
            let mode = req.get("mode").and_then(Value::as_str).unwrap_or("");
            let r = |n: u8| CalibRecordId(Digest32([n; 32]));
            let out = match mode {
                "shared_within_tolerance" => {
                    let a = [
                        CalibrationFlag::WithinTolerance(r(1)),
                        CalibrationFlag::ProspectivelyEvaluated(r(4)),
                    ];
                    let b = [CalibrationFlag::WithinTolerance(r(2))];
                    calibration::meet(&[&a, &b])
                }
                "alarm_absorbs" => {
                    let a = [
                        CalibrationFlag::WithinTolerance(r(1)),
                        CalibrationFlag::DriftAlarm(r(2)),
                    ];
                    let b = [CalibrationFlag::NotCalibratable {
                        reason: NotCalibReason::UniqueEvent,
                    }];
                    calibration::meet(&[&a, &b])
                }
                "not_calibratable_absorbs" => {
                    let a = [CalibrationFlag::WithinTolerance(r(1))];
                    let b = [CalibrationFlag::NotCalibratable {
                        reason: NotCalibReason::NeverObserved,
                    }];
                    calibration::meet(&[&a, &b])
                }
                "hindcast_vs_prospective" => {
                    let a = [CalibrationFlag::HindcastOnly {
                        split: VintageSplitId(Digest32([1; 32])),
                    }];
                    let b = [CalibrationFlag::ProspectivelyEvaluated(r(2))];
                    calibration::meet(&[&a, &b])
                }
                "skill_shared" => {
                    let a = [CalibrationFlag::SkillDemonstrated {
                        record: r(1),
                        baseline: ForecastId(Digest32([7; 32])),
                    }];
                    let b = [CalibrationFlag::SkillDemonstrated {
                        record: r(2),
                        baseline: ForecastId(Digest32([8; 32])),
                    }];
                    calibration::meet(&[&a, &b])
                }
                "empty_uncalibrated" => calibration::meet(&[]),
                _ => vec![],
            };
            let tags: Vec<Value> = out
                .iter()
                .map(|f| {
                    Value::str(match f {
                        CalibrationFlag::ProspectivelyEvaluated(_) => "ProspectivelyEvaluated",
                        CalibrationFlag::NoDetectedDrift(_) => "NoDetectedDrift",
                        CalibrationFlag::WithinTolerance(_) => "WithinTolerance",
                        CalibrationFlag::SkillDemonstrated { .. } => "SkillDemonstrated",
                        CalibrationFlag::Uncalibrated => "Uncalibrated",
                        CalibrationFlag::DriftAlarm(_) => "DriftAlarm",
                        CalibrationFlag::HindcastOnly { .. } => "HindcastOnly",
                        CalibrationFlag::NotCalibratable { .. } => "NotCalibratable",
                    })
                })
                .collect();
            obj([
                ("count", Value::Int(tags.len() as i128)),
                ("flags", Value::Array(tags)),
                ("input_sha256", Value::str(in_sha)),
                ("ok", Value::Bool(true)),
                ("step", Value::str(step)),
            ])
        }
        "hand_entered_232" => {
            let err = flag_from_unverified_score("probe.hand_entered").unwrap_err();
            obj([
                ("code", Value::Int(i128::from(err.code().0))),
                ("exit", Value::Int(i128::from(err.exit().0))),
                ("input_sha256", Value::str(in_sha)),
                ("ok", Value::Bool(false)),
                ("step", Value::str(step)),
            ])
        }
        _ => obj([
            ("code", Value::Int(110)),
            ("exit", Value::Int(2)),
            ("input_sha256", Value::str(in_sha)),
            ("ok", Value::Bool(false)),
            ("step", Value::str(step)),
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
mod assessment_e2e_harness {
    use super::*;

    #[test]
    fn assessment_probe_all_scenarios() {
        let scenarios = include_str!("../tests/fixtures/assessment/scenarios.ndjson");
        for line in scenarios.lines() {
            let trimmed = line.trim();
            if trimmed.is_empty() {
                continue;
            }
            let resp = handle(trimmed);
            let bytes = canonical::encode(&resp).unwrap();
            println!("ASSESS_RESP:{}", std::str::from_utf8(&bytes).unwrap());
        }
    }
}
