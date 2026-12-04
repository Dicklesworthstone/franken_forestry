//! BD-047 E2E probe: pure stdin/stdout NDJSON processor for `AbsenceClass` A0-A4,
//! FMT-SURVEYLIK-1, exact Bayes updates, repeat joint laws, occupancy transitions,
//! partial-unit splitting, default expiry, and G-ABS 122 (INV-CX-1: zero `std::fs`).
#![forbid(unsafe_code)]

use std::collections::BTreeMap;
use std::io::{self, BufRead, Write};

use fforest_claim::absence::{
    ClearanceFacts, ClearancePolicy, Coverage, DIMENSIONLESS_UNIT, EffortFacts, JointLaw,
    JointLawRow, ObservationModel, SurveyLikelihood, SurveyObservation, a4_occupancy_interval,
    classify, classify_partial_unit, clearance, clearance_survey, decode_clearance_policy,
    default_expiry, posterior_after_negative, posterior_repeats, present_occupancy_interval,
    propagate, surveylik,
};
use fforest_claim::claim::assess::{AssessAt, AssessEvidence, StateFacts, assess};
use fforest_claim::claim::card::ClaimCard;
use fforest_claim::claim::interval::{IntervalEnds, IntervalKind, IntervalMetadata, IntervalScope};
use fforest_claim::claim::provenance::ProvenanceNode;
use fforest_claim::claim::representation::Representation;
use fforest_claim::claim::state::{AbsenceClass, KnowledgeState};
use fforest_claim::claim::support::{
    Additivity, ExtBy, SpatialSupport, Support, SupportAtoms, TemporalSupport,
};
use fforest_claim::claim::{Claim, ClaimDraft, EpistemicStatus, TransformCap};
use fforest_claim::measurand::MeasurandFamily;
use fforest_core::authz::Label;
use fforest_core::canonical::{self, Value, obj};
use fforest_core::data_contract::RowState;
use fforest_core::ids::{
    Anchor, BaselineId, CELL_CLAIM, CellId, ClaimId, Digest32, LandbaseId, MethodEditionId,
    PolicyDigest, Principal, RegionId, StandId, SubjectRef, TenantId, TileId, UnitId, WorldKind,
};
use fforest_core::kernelctl::DeterminismClass;
use fforest_core::sha256::sha256;
use fforest_core::time::{
    CivilDate, DayOfYear, ForestTime, GrowthCalendar, RecordRef, TemporalStamp, TimeBounds,
    TimeEvidence, TimeInterval, TimeSource,
};
use fforest_core::units::{
    BasisSet, DecayLaw, ExactQty, Interval, Known, MeasurandId, QtySpec, QuantityKind, Ratio,
    UnknownWhy, ValidityBox,
};

fn val_i128(v: &Value, key: &str) -> i128 {
    match v.get(key) {
        Some(Value::Int(n)) => *n,
        other => panic!("expected Int for {key}, got {other:?}"),
    }
}

fn d(n: u8) -> Digest32 {
    Digest32([n; 32])
}

fn date_time(y: i32, mo: u8, day: u8) -> ForestTime {
    ForestTime::from_civil(CivilDate::new(y, mo, day).unwrap(), 0).unwrap()
}

fn parse_ratio(s: &str) -> Ratio {
    let (n, d) = s.split_once('/').unwrap();
    Ratio::new(n.parse::<i64>().unwrap(), d.parse::<i64>().unwrap()).unwrap()
}

fn sample_meta() -> IntervalMetadata {
    IntervalMetadata {
        target: d(0x41),
        population: d(0x42),
        horizon: TimeInterval::new(date_time(2025, 6, 1), date_time(2025, 7, 15)).unwrap(),
        conditioning: d(0x43),
        method: d(0x44),
        scope: IntervalScope::Marginal,
    }
}

fn build_absence_claim(cell_idx: u16, cls: AbsenceClass) -> Claim {
    let lb = LandbaseId(d(0x10));
    let cell = CellId {
        tile: TileId { y: 0, x: 0 },
        row: cell_idx / 16,
        col: cell_idx % 16,
    };
    let support = Support::new(
        Some(lb),
        SpatialSupport::Cell(cell),
        TemporalSupport::Instant(date_time(2025, 7, 15)),
        None,
    )
    .unwrap();
    let measurand = MeasurandId::new(
        QuantityKind::Dimensionless,
        MethodEditionId("spb.survey.v1".into()),
        BasisSet::default(),
    )
    .unwrap();
    let qty = QtySpec {
        unit: DIMENSIONLESS_UNIT,
        scale: Some(0),
        bases: BasisSet::default(),
    };
    let t0 = date_time(2025, 7, 1);
    let t1 = date_time(2025, 7, 15);
    let tb = TimeBounds::new(
        t1,
        t1,
        TimeEvidence {
            source: TimeSource::Publisher,
            receipt: None,
        },
    )
    .unwrap();
    let prep = ProvenanceNode::from_edges(vec![], d(0x30), vec![], vec![]).unwrap();
    let (provenance, provenance_spill) = prep.into_parts();
    let draft = ClaimDraft {
        world: WorldKind::Real {
            tenant: TenantId::new("pine-co").unwrap(),
        },
        subject: SubjectRef(d(0x01)),
        measurand,
        family: MeasurandFamily::World,
        qty,
        support,
        additivity: Additivity::Extensive { by: ExtBy::Area },
        repr: Representation::Interval(a4_occupancy_interval(sample_meta()).unwrap()),
        epistemic: EpistemicStatus::KnownKnown,
        absence: Some(cls),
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
        supersedes: Option::<ClaimId>::None,
    };
    let cap = TransformCap::assertion(d(0x30));
    Claim::new(draft, &[], cap).unwrap()
}

fn assess_claim(claim: &Claim, as_of: ForestTime, expires: Option<ForestTime>) -> KnowledgeState {
    let at = AssessAt {
        as_of,
        anchor: Anchor::new(vec![]).unwrap(),
        policy: PolicyDigest(d(0x99)),
    };
    let facts = StateFacts {
        rows: RowState::Emitted,
        applicable: true,
        expires,
        landbase: None,
        source_revised: false,
        conflicted: false,
        straddles: false,
    };
    let assessment = assess(
        claim,
        at,
        &[],
        &AssessEvidence {
            calibration: &[],
            acts: &[],
            facts: &facts,
        },
    )
    .unwrap();
    let card = ClaimCard::render(claim, &assessment);
    assert_eq!(card.state(), assessment.state());
    assessment.state()
}

struct StaticAtoms {
    landbase: LandbaseId,
    rows: BTreeMap<String, Vec<(CellId, u16, u32)>>,
}

impl StaticAtoms {
    fn key(space: &SpatialSupport) -> String {
        match space {
            SpatialSupport::Unit(u) => format!("unit:{}", u.0),
            SpatialSupport::Stand(s) => format!("stand:{}", s.0),
            _ => "other".into(),
        }
    }
}

impl SupportAtoms for StaticAtoms {
    fn atoms(
        &self,
        landbase: LandbaseId,
        unit: &SpatialSupport,
        _at: &TemporalSupport,
    ) -> Known<Vec<(CellId, u16, u32)>> {
        if landbase != self.landbase {
            return Known::Unknown(UnknownWhy::NoEvidence);
        }
        match self.rows.get(&Self::key(unit)) {
            Some(v) => Known::Is(v.clone()),
            None => Known::Is(vec![]),
        }
    }
}

fn cell(col: u16) -> CellId {
    CellId {
        tile: TileId { y: 0, x: 0 },
        row: 0,
        col,
    }
}

fn handle_line(raw: &str) -> Value {
    let in_sha = sha256(raw.as_bytes()).to_hex();
    let v: Value = canonical::from_bytes(raw.as_bytes()).expect("valid case JSON");
    let step = v.get("step").and_then(Value::as_str).unwrap().to_string();
    let kind = v.get("kind").and_then(Value::as_str).unwrap();

    match kind {
        "planted_a0" => {
            let idx = u16::try_from(val_i128(&v, "cell_idx")).unwrap();
            let qn = val_i128(&v, "q_num") as i64;
            let qd = val_i128(&v, "q_den") as i64;
            let ef = EffortFacts {
                in_extent: false,
                in_season: true,
                effort_recorded: true,
                q_detect: Some(Ratio::new(qn, qd).unwrap()),
                observation: SurveyObservation::NoDetection,
            };
            let cls = classify(&ef).unwrap();
            let claim = build_absence_claim(idx, cls);
            let state = assess_claim(&claim, date_time(2025, 8, 1), None);
            let policy = ClearancePolicy::with_default_q_min(
                Ratio::new(4, 5).unwrap(),
                DecayLaw::StepAfterSeasons(1),
            )
            .unwrap();
            let cf = ClearanceFacts {
                observed: TimeInterval::new(date_time(2025, 7, 1), date_time(2025, 7, 15)).unwrap(),
                clearance_expires: date_time(2026, 3, 1),
                extent_and_season_match: false,
                observation: SurveyObservation::NoDetection,
                coverage: Coverage::new(100, 100).unwrap(),
            };
            let cl_code = clearance(
                &cf,
                &ObservationModel::new(Ratio::new(qn, qd).unwrap(), Ratio::ZERO, None).unwrap(),
                &policy,
                date_time(2025, 8, 1),
            )
            .unwrap_err()
            .to_refusal()
            .code()
            .0;
            let ok = cls == AbsenceClass::A0
                && state == KnowledgeState::NotObservable
                && cl_code == 122;
            obj([
                ("class", Value::str("A0")),
                ("clearance_code", Value::Int(i128::from(cl_code))),
                ("input_sha256", Value::str(in_sha)),
                ("ok", Value::Bool(ok)),
                ("state", Value::str(state.as_str())),
                ("step", Value::str(step)),
            ])
        }
        "planted_a1" => {
            let idx = u16::try_from(val_i128(&v, "cell_idx")).unwrap();
            let q_mode = v.get("q_mode").and_then(Value::as_str).unwrap();
            let q_detect = match q_mode {
                "none" => None,
                "zero" => Some(Ratio::ZERO),
                _ => unreachable!(),
            };
            let ef = EffortFacts {
                in_extent: true,
                in_season: true,
                effort_recorded: true,
                q_detect,
                observation: SurveyObservation::NoDetection,
            };
            let cls = classify(&ef).unwrap();
            let claim = build_absence_claim(100 + idx, cls);
            let state = assess_claim(&claim, date_time(2025, 8, 1), None);
            let model = ObservationModel::new(Ratio::ZERO, Ratio::ZERO, None).unwrap();
            let post_code = posterior_after_negative(Ratio::new(1, 2).unwrap(), &model)
                .unwrap_err()
                .to_refusal()
                .code()
                .0;
            let policy = ClearancePolicy::with_default_q_min(
                Ratio::new(4, 5).unwrap(),
                DecayLaw::StepAfterSeasons(1),
            )
            .unwrap();
            let cf = ClearanceFacts {
                observed: TimeInterval::new(date_time(2025, 7, 1), date_time(2025, 7, 15)).unwrap(),
                clearance_expires: date_time(2026, 3, 1),
                extent_and_season_match: true,
                observation: SurveyObservation::NoDetection,
                coverage: Coverage::new(100, 100).unwrap(),
            };
            let cl_code = clearance(&cf, &model, &policy, date_time(2025, 8, 1))
                .unwrap_err()
                .to_refusal()
                .code()
                .0;
            let ok = cls == AbsenceClass::A1
                && state == KnowledgeState::NotObservable
                && post_code == 122
                && cl_code == 122;
            obj([
                ("class", Value::str("A1")),
                ("clearance_code", Value::Int(i128::from(cl_code))),
                ("input_sha256", Value::str(in_sha)),
                ("ok", Value::Bool(ok)),
                ("state", Value::str(state.as_str())),
                ("step", Value::str(step)),
            ])
        }
        "posterior" => {
            let prior = parse_ratio(v.get("prior").and_then(Value::as_str).unwrap());
            let q = parse_ratio(v.get("q").and_then(Value::as_str).unwrap());
            let f = parse_ratio(v.get("f").and_then(Value::as_str).unwrap());
            let expect = parse_ratio(v.get("expect").and_then(Value::as_str).unwrap());
            let got = posterior_after_negative(prior, &ObservationModel::new(q, f, None).unwrap())
                .unwrap();
            obj([
                ("input_sha256", Value::str(in_sha)),
                ("ok", Value::Bool(got == expect)),
                ("ratio", Value::str(got.to_string())),
                ("step", Value::str(step)),
            ])
        }
        "propagate" => {
            let p = parse_ratio(v.get("p").and_then(Value::as_str).unwrap());
            let eps = parse_ratio(v.get("eps").and_then(Value::as_str).unwrap());
            let gam = parse_ratio(v.get("gam").and_then(Value::as_str).unwrap());
            let expect = parse_ratio(v.get("expect").and_then(Value::as_str).unwrap());
            let got = propagate(p, eps, gam).unwrap();
            obj([
                ("input_sha256", Value::str(in_sha)),
                ("ok", Value::Bool(got == expect)),
                ("ratio", Value::str(got.to_string())),
                ("step", Value::str(step)),
            ])
        }
        "continuity" => {
            let q = parse_ratio(v.get("q").and_then(Value::as_str).unwrap());
            let expect_post = parse_ratio(v.get("expect_post").and_then(Value::as_str).unwrap());
            let expect_clear = v.get("expect_clear").and_then(Value::as_bool).unwrap();
            let model = ObservationModel::new(q, Ratio::ZERO, None).unwrap();
            let got_post = posterior_after_negative(Ratio::new(1, 2).unwrap(), &model).unwrap();
            let policy = ClearancePolicy::with_default_q_min(
                Ratio::new(4, 5).unwrap(),
                DecayLaw::StepAfterSeasons(1),
            )
            .unwrap();
            let cf = ClearanceFacts {
                observed: TimeInterval::new(date_time(2025, 7, 1), date_time(2025, 7, 15)).unwrap(),
                clearance_expires: date_time(2026, 3, 1),
                extent_and_season_match: true,
                observation: SurveyObservation::NoDetection,
                coverage: Coverage::new(100, 100).unwrap(),
            };
            let cl = clearance(&cf, &model, &policy, date_time(2025, 8, 1));
            match (expect_clear, cl) {
                (true, Ok(_)) => obj([
                    ("input_sha256", Value::str(in_sha)),
                    ("ok", Value::Bool(got_post == expect_post)),
                    ("ratio", Value::str(got_post.to_string())),
                    ("step", Value::str(step)),
                ]),
                (false, Err(e)) => {
                    let rf = e.to_refusal();
                    obj([
                        ("code", Value::Int(i128::from(rf.code().0))),
                        ("exit", Value::Int(i128::from(rf.exit().0))),
                        ("input_sha256", Value::str(in_sha)),
                        ("ok", Value::Bool(got_post == expect_post && rf.code().0 == 122 && rf.exit().0 == 3)),
                        ("ratio", Value::str(got_post.to_string())),
                        ("step", Value::str(step)),
                    ])
                }
                _ => obj([
                    ("input_sha256", Value::str(in_sha)),
                    ("ok", Value::Bool(false)),
                    ("step", Value::str(step)),
                ]),
            }
        }
        "repeats" => {
            let mode = v.get("mode").and_then(Value::as_str).unwrap();
            let g1 = d(0x71);
            let g2 = d(0x72);
            let m_ind = ObservationModel::new(Ratio::new(2, 5).unwrap(), Ratio::ZERO, None).unwrap();
            let m_g1 = ObservationModel::new(Ratio::new(2, 5).unwrap(), Ratio::ZERO, Some(g1)).unwrap();
            let m_g2 = ObservationModel::new(Ratio::new(2, 5).unwrap(), Ratio::ZERO, Some(g2)).unwrap();
            let m_g1_q = ObservationModel::new(Ratio::new(1, 2).unwrap(), Ratio::ZERO, Some(g1)).unwrap();
            let m_g1_f = ObservationModel::new(Ratio::new(2, 5).unwrap(), Ratio::new(1, 10).unwrap(), Some(g1)).unwrap();
            let res = match mode {
                "two_indep" => posterior_repeats(Ratio::new(1, 2).unwrap(), &[m_ind.clone(), m_ind], &[]),
                "corr_perfect" => posterior_repeats(
                    Ratio::new(1, 2).unwrap(),
                    &[m_g1.clone(), m_g1],
                    &[JointLawRow { group: g1, law: JointLaw::PerfectDependence }],
                ),
                "corr_indep" => posterior_repeats(
                    Ratio::new(1, 2).unwrap(),
                    &[m_g1.clone(), m_g1],
                    &[JointLawRow { group: g1, law: JointLaw::Independent }],
                ),
                "corr_unregistered" => posterior_repeats(Ratio::new(1, 2).unwrap(), &[m_g1.clone(), m_g1], &[]),
                "corr_mixed_q" => posterior_repeats(
                    Ratio::new(1, 2).unwrap(),
                    &[m_g1, m_g1_q],
                    &[JointLawRow { group: g1, law: JointLaw::PerfectDependence }],
                ),
                "corr_mixed_f" => posterior_repeats(
                    Ratio::new(1, 2).unwrap(),
                    &[m_g1, m_g1_f],
                    &[JointLawRow { group: g1, law: JointLaw::Independent }],
                ),
                "corr_keyed" => posterior_repeats(
                    Ratio::new(1, 2).unwrap(),
                    &[m_g1.clone(), m_g1, m_g2.clone(), m_g2],
                    &[
                        JointLawRow { group: g1, law: JointLaw::PerfectDependence },
                        JointLawRow { group: g2, law: JointLaw::Independent },
                    ],
                ),
                _ => unreachable!(),
            };
            match res {
                Ok(got) => {
                    let expect = parse_ratio(v.get("expect").and_then(Value::as_str).unwrap());
                    obj([
                        ("input_sha256", Value::str(in_sha)),
                        ("ok", Value::Bool(got == expect)),
                        ("ratio", Value::str(got.to_string())),
                        ("step", Value::str(step)),
                    ])
                }
                Err(e) => {
                    let rf = e.to_refusal();
                    obj([
                        ("code", Value::Int(i128::from(rf.code().0))),
                        ("exit", Value::Int(i128::from(rf.exit().0))),
                        ("input_sha256", Value::str(in_sha)),
                        ("ok", Value::Bool(false)),
                        ("step", Value::str(step)),
                    ])
                }
            }
        }
        "partial_unit_split" => {
            let lb = LandbaseId(d(0x55));
            let unit = Support::new(Some(lb), SpatialSupport::Unit(UnitId(1)), TemporalSupport::Atemporal, None).unwrap();
            let surveyed = Support::new(Some(lb), SpatialSupport::Stand(StandId("part-s".into())), TemporalSupport::Atemporal, None).unwrap();
            let remainder = Support::new(Some(lb), SpatialSupport::Stand(StandId("part-r".into())), TemporalSupport::Atemporal, None).unwrap();
            let mut rows = BTreeMap::new();
            rows.insert("unit:1".into(), vec![(cell(0), 0, 120_000_000), (cell(1), 0, 80_000_000)]);
            rows.insert("stand:part-s".into(), vec![(cell(0), 0, 120_000_000)]);
            rows.insert("stand:part-r".into(), vec![(cell(1), 0, 80_000_000)]);
            let atoms = StaticAtoms { landbase: lb, rows };
            let ef = EffortFacts {
                in_extent: true,
                in_season: true,
                effort_recorded: true,
                q_detect: Some(Ratio::new(3, 5).unwrap()),
                observation: SurveyObservation::NoDetection,
            };
            let parts = classify_partial_unit(&ef, &surveyed, &unit, &remainder, &atoms).unwrap();
            let ok = parts.len() == 2
                && parts[0].1 == AbsenceClass::A2
                && parts[0].2 == 120_000_000
                && parts[1].1 == AbsenceClass::A0
                && parts[1].2 == 80_000_000;
            obj([
                ("input_sha256", Value::str(in_sha)),
                ("ok", Value::Bool(ok)),
                ("step", Value::str(step)),
            ])
        }
        "a4_partial_id" => {
            let iv = a4_occupancy_interval(sample_meta()).unwrap();
            let ok = iv.kind() == IntervalKind::PartialIdentification
                && iv.level().is_none()
                && iv.ends()
                    == IntervalEnds::Closed {
                        lo: ExactQty::new(0, 0, DIMENSIONLESS_UNIT),
                        hi: ExactQty::new(1, 0, DIMENSIONLESS_UNIT),
                    };
            obj([
                ("input_sha256", Value::str(in_sha)),
                ("ok", Value::Bool(ok)),
                ("step", Value::str(step)),
            ])
        }
        "no_transition_bounds" => {
            let post = posterior_after_negative(
                Ratio::new(1, 2).unwrap(),
                &ObservationModel::new(Ratio::new(2, 5).unwrap(), Ratio::ZERO, None).unwrap(),
            )
            .unwrap();
            let iv = present_occupancy_interval(post, None, sample_meta()).unwrap();
            let ok = post == Ratio::new(3, 8).unwrap()
                && iv.kind() == IntervalKind::PartialIdentification
                && iv.level().is_none()
                && iv.ends()
                    == IntervalEnds::Closed {
                        lo: ExactQty::new(0, 0, DIMENSIONLESS_UNIT),
                        hi: ExactQty::new(1, 0, DIMENSIONLESS_UNIT),
                    };
            obj([
                ("input_sha256", Value::str(in_sha)),
                ("ok", Value::Bool(ok)),
                ("step", Value::str(step)),
            ])
        }
        "default_expiry" => {
            let cal = GrowthCalendar::new(DayOfYear::new(3, 1).unwrap(), RegionId("us-se".into())).unwrap();
            let obs1 = TimeInterval::new(date_time(2025, 7, 1), date_time(2025, 7, 15)).unwrap();
            let obs2 = TimeInterval::new(date_time(2026, 2, 1), date_time(2026, 3, 1)).unwrap();
            let ok = default_expiry(&obs1, &cal).unwrap() == date_time(2026, 3, 1)
                && default_expiry(&obs2, &cal).unwrap() == date_time(2027, 3, 1);
            obj([
                ("input_sha256", Value::str(in_sha)),
                ("ok", Value::Bool(ok)),
                ("step", Value::str(step)),
            ])
        }
        "expiry_keeps_likelihood" => {
            let model = ObservationModel::new(Ratio::new(3, 5).unwrap(), Ratio::ZERO, None).unwrap();
            let observed = TimeInterval::new(date_time(2025, 7, 1), date_time(2025, 7, 15)).unwrap();
            let expires = date_time(2026, 3, 1);
            let lb = LandbaseId(d(0x10));
            let fp = Support::new(
                Some(lb),
                SpatialSupport::Stand(StandId("stand-beetle-01".into())),
                TemporalSupport::Instant(date_time(2025, 7, 15)),
                None,
            )
            .unwrap();
            let survey = SurveyLikelihood::new(observed, fp.clone(), d(0x21), model.digest().unwrap(), None, expires).unwrap();
            let bytes0 = surveylik::encode(&survey);
            let dig0 = surveylik::digest(&survey);
            let post0 = posterior_after_negative(Ratio::new(1, 2).unwrap(), &model).unwrap();
            let mut rows = BTreeMap::new();
            rows.insert("stand:stand-beetle-01".into(), vec![(cell(0), 0, 100_000_000)]);
            let atoms = StaticAtoms { landbase: lb, rows };
            let policy = ClearancePolicy::with_default_q_min(Ratio::new(4, 5).unwrap(), DecayLaw::StepAfterSeasons(1)).unwrap();
            let before_ok = clearance_survey(&survey, &model, &policy, &fp, date_time(2025, 9, 1), true, SurveyObservation::NoDetection, &atoms).is_ok();
            let after_err = clearance_survey(&survey, &model, &policy, &fp, expires, true, SurveyObservation::NoDetection, &atoms).unwrap_err();
            let claim = build_absence_claim(201, AbsenceClass::A2);
            let st_expired = assess_claim(&claim, expires, Some(expires));
            let ok = before_ok
                && after_err.code().0 == 122
                && after_err.exit().0 == 3
                && surveylik::encode(&survey) == bytes0
                && surveylik::digest(&survey) == dig0
                && posterior_after_negative(Ratio::new(1, 2).unwrap(), &model).unwrap() == post0
                && st_expired == KnowledgeState::Stale;
            obj([
                ("input_sha256", Value::str(in_sha)),
                ("ok", Value::Bool(ok)),
                ("step", Value::str(step)),
            ])
        }
        "overflow_122" => {
            let p1 = 10_000_000_007_u64;
            let p2 = 10_000_000_019_u64;
            let prior = Ratio::from_parts(1, p1).unwrap();
            let m_ov = ObservationModel::new(Ratio::from_parts(1, p2).unwrap(), Ratio::ZERO, None).unwrap();
            let rf = posterior_after_negative(prior, &m_ov).unwrap_err().to_refusal();
            let m_red = ObservationModel::new(Ratio::from_parts(1, p2).unwrap(), Ratio::from_parts(1, p2).unwrap(), None).unwrap();
            let red_ok = posterior_after_negative(prior, &m_red).unwrap() == prior;
            let ok = rf.code().0 == 122 && rf.exit().0 == 3 && rf.fix_hint().contains("over-precise") && red_ok;
            obj([
                ("code", Value::Int(i128::from(rf.code().0))),
                ("exit", Value::Int(i128::from(rf.exit().0))),
                ("input_sha256", Value::str(in_sha)),
                ("ok", Value::Bool(ok)),
                ("step", Value::str(step)),
            ])
        }
        "clearance" => {
            let mode = v.get("mode").and_then(Value::as_str).unwrap();
            let policy = ClearancePolicy::with_default_q_min(Ratio::new(4, 5).unwrap(), DecayLaw::StepAfterSeasons(1)).unwrap();
            let obs = TimeInterval::new(date_time(2025, 7, 1), date_time(2025, 7, 15)).unwrap();
            let exp = date_time(2026, 3, 1);
            let at = date_time(2025, 8, 1);
            let mut cf = ClearanceFacts {
                observed: obs,
                clearance_expires: exp,
                extent_and_season_match: true,
                observation: SurveyObservation::NoDetection,
                coverage: Coverage::new(100, 100).unwrap(),
            };
            let res = match mode {
                "low_q" => clearance(&cf, &ObservationModel::new(Ratio::new(3, 10).unwrap(), Ratio::ZERO, None).unwrap(), &policy, at).map_err(|e| e.to_refusal()),
                "cov_79" => {
                    cf.coverage = Coverage::new(79, 100).unwrap();
                    clearance(&cf, &ObservationModel::new(Ratio::new(3, 5).unwrap(), Ratio::ZERO, None).unwrap(), &policy, at).map_err(|e| e.to_refusal())
                }
                "cov_80" => {
                    cf.coverage = Coverage::new(80, 100).unwrap();
                    clearance(&cf, &ObservationModel::new(Ratio::new(3, 5).unwrap(), Ratio::ZERO, None).unwrap(), &policy, at).map_err(|e| e.to_refusal())
                }
                "outside_extent" | "outside_season" => {
                    cf.extent_and_season_match = false;
                    clearance(&cf, &ObservationModel::new(Ratio::new(4, 5).unwrap(), Ratio::ZERO, None).unwrap(), &policy, at).map_err(|e| e.to_refusal())
                }
                "correlated" => clearance(&cf, &ObservationModel::new(Ratio::new(4, 5).unwrap(), Ratio::ZERO, Some(d(0x71))).unwrap(), &policy, at).map_err(|e| e.to_refusal()),
                "positive" => {
                    cf.observation = SurveyObservation::SubThresholdDetection;
                    clearance(&cf, &ObservationModel::new(Ratio::new(4, 5).unwrap(), Ratio::ZERO, None).unwrap(), &policy, at).map_err(|e| e.to_refusal())
                }
                "not_complete" => clearance(&cf, &ObservationModel::new(Ratio::new(4, 5).unwrap(), Ratio::ZERO, None).unwrap(), &policy, date_time(2025, 7, 10)).map_err(|e| e.to_refusal()),
                "impossible" => clearance(&cf, &ObservationModel::new(Ratio::ONE, Ratio::ONE, None).unwrap(), &policy, at).map_err(|e| e.to_refusal()),
                "digest_mismatch" => {
                    let lb = LandbaseId(d(0x10));
                    let fp = Support::new(Some(lb), SpatialSupport::Stand(StandId("s".into())), TemporalSupport::Atemporal, None).unwrap();
                    let s = SurveyLikelihood::new(obs, fp.clone(), d(0x21), d(0xff), None, exp).unwrap();
                    let mut rows = BTreeMap::new();
                    rows.insert("stand:s".into(), vec![(cell(0), 0, 100)]);
                    let atoms = StaticAtoms { landbase: lb, rows };
                    clearance_survey(&s, &ObservationModel::new(Ratio::new(4, 5).unwrap(), Ratio::ZERO, None).unwrap(), &policy, &fp, at, true, SurveyObservation::NoDetection, &atoms)
                }
                _ => unreachable!(),
            };
            match res {
                Ok(_) => obj([
                    ("input_sha256", Value::str(in_sha)),
                    ("ok", Value::Bool(true)),
                    ("step", Value::str(step)),
                ]),
                Err(rf) => obj([
                    ("code", Value::Int(i128::from(rf.code().0))),
                    ("exit", Value::Int(i128::from(rf.exit().0))),
                    ("input_sha256", Value::str(in_sha)),
                    ("ok", Value::Bool(false)),
                    ("step", Value::str(step)),
                ]),
            }
        }
        "codec_218" => {
            let mode = v.get("mode").and_then(Value::as_str).unwrap();
            let (code, exit) = match mode {
                "missing_min_cov" => {
                    let rf = decode_clearance_policy(br#"{"decay":{"StepAfterSeasons":1},"q_min":"1/2"}"#).unwrap_err();
                    (rf.code().0, rf.exit().0)
                }
                "noncanonical_ratio" => {
                    let rf = decode_clearance_policy(br#"{"decay":{"StepAfterSeasons":1},"min_coverage":"4/5","q_min":"2/4"}"#).unwrap_err();
                    (rf.code().0, rf.exit().0)
                }
                _ => unreachable!(),
            };
            obj([
                ("code", Value::Int(i128::from(code))),
                ("exit", Value::Int(i128::from(exit))),
                ("input_sha256", Value::str(in_sha)),
                ("ok", Value::Bool(false)),
                ("step", Value::str(step)),
            ])
        }
        "surveylik_roundtrip" => {
            let obs = TimeInterval::new(date_time(2025, 7, 1), date_time(2025, 7, 15)).unwrap();
            let cal = GrowthCalendar::new(DayOfYear::new(3, 1).unwrap(), RegionId("us-se".into())).unwrap();
            let exp = default_expiry(&obs, &cal).unwrap();
            let fp = Support::new(
                Some(LandbaseId(d(0x10))),
                SpatialSupport::Stand(StandId("stand-beetle-01".into())),
                TemporalSupport::Instant(date_time(2025, 7, 15)),
                None,
            )
            .unwrap();
            let model = ObservationModel::new(Ratio::new(2, 5).unwrap(), Ratio::ZERO, None).unwrap();
            let s = SurveyLikelihood::new(obs, fp, d(0x21), model.digest().unwrap(), None, exp).unwrap();
            let b1 = surveylik::encode(&s);
            let dec = surveylik::decode(&b1).unwrap();
            let b2 = surveylik::encode(&dec);
            let ok = dec == s && b1 == b2 && surveylik::digest(&s) == Digest32::derive("FMT-SURVEYLIK-1", &b1);
            obj([
                ("digest", Value::str(surveylik::digest(&s).to_hex())),
                ("input_sha256", Value::str(in_sha)),
                ("ok", Value::Bool(ok)),
                ("step", Value::str(step)),
            ])
        }
        other => panic!("unknown case kind: {other}"),
    }
}

fn main() {
    let stdin = io::stdin();
    let mut stdout = io::stdout().lock();
    for line in stdin.lock().lines() {
        let line = line.expect("stdin line");
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let resp = handle_line(trimmed);
        let bytes = canonical::to_bytes(&resp).expect("canonical response");
        stdout.write_all(&bytes).expect("write");
        stdout.write_all(b"\n").expect("newline");
    }
}

#[cfg(test)]
mod absence_e2e_harness {
    use super::*;

    #[test]
    fn absence_probe_all_cases() {
        let cases = include_str!("../tests/fixtures/absence/cases.ndjson");
        let mut count = 0usize;
        for line in cases.lines() {
            let trimmed = line.trim();
            if trimmed.is_empty() {
                continue;
            }
            let resp = handle_line(trimmed);
            let bytes = canonical::to_bytes(&resp).expect("canonical response");
            println!("ABSENCE_RESP:{}", std::str::from_utf8(&bytes).unwrap());
            count += 1;
        }
        assert_eq!(count, 234, "expected all 234 BD-047 absence E2E cases");
    }
}
