//! Unit tests for `fforest_claim::absence` (BD-047; ADR-CLAIM-03, NL-11, G-ABS 122).

use super::*;
use crate::claim::assess::{AssessAt, AssessEvidence, StateFacts, assess};
use crate::claim::card::ClaimCard;
use crate::claim::interval::{IntervalEnds, IntervalKind, IntervalMetadata, IntervalScope};
use crate::claim::state::KnowledgeState;
use crate::claim::support::{SpatialSupport, Support, SupportAtoms, TemporalSupport};
use crate::claim::{Claim, EvidenceClass, TransformCap, tests::sample_draft};
use fforest_core::data_contract::RowState;
use fforest_core::ids::{
    Anchor, CellId, Digest32, LandbaseId, PolicyDigest, RegionId, StandId, TileId, UnitId,
};
use fforest_core::time::{CivilDate, DayOfYear, ForestTime, GrowthCalendar, TimeInterval};
use fforest_core::units::{DecayLaw, ExactQty, Interval, Known, Ratio};

fn r(n: i64, d: i64) -> Ratio {
    Ratio::new(n, d).unwrap()
}

fn m(q: Ratio) -> ObservationModel {
    ObservationModel::new(q, Ratio::ZERO, None).unwrap()
}

fn d(n: u8) -> Digest32 {
    Digest32([n; 32])
}

fn date_time(y: i32, mo: u8, day: u8) -> ForestTime {
    ForestTime::from_civil(CivilDate::new(y, mo, day).unwrap(), 0).unwrap()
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

fn fixture_observation_model() -> ObservationModel {
    ObservationModel::new(r(2, 5), Ratio::ZERO, None).unwrap()
}

fn fixture_transition_model() -> OccupancyTransition {
    OccupancyTransition {
        colonization: Interval::new(r(1, 20), r(1, 5)).unwrap(),
        extinction: Interval::new(Ratio::ZERO, r(1, 10)).unwrap(),
    }
}

fn fixture_surveylik_ground_beetle() -> SurveyLikelihood {
    let observed = TimeInterval::new(date_time(2025, 7, 1), date_time(2025, 7, 15)).unwrap();
    let cal = GrowthCalendar::new(DayOfYear::new(3, 1).unwrap(), RegionId("us-se".into())).unwrap();
    let expires = default_expiry(&observed, &cal).unwrap();
    let footprint = Support::new(
        Some(LandbaseId(d(0x10))),
        SpatialSupport::Stand(StandId("stand-beetle-01".into())),
        TemporalSupport::Instant(date_time(2025, 7, 15)),
        None,
    )
    .unwrap();
    SurveyLikelihood::new(
        observed,
        footprint,
        d(0x21),
        fixture_observation_model().digest().unwrap(),
        Some(fixture_transition_model().digest().unwrap()),
        expires,
    )
    .unwrap()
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
            return Known::Unknown(fforest_core::units::UnknownWhy::NoEvidence);
        }
        match self.rows.get(&Self::key(unit)) {
            Some(v) => Known::Is(v.clone()),
            None => Known::Is(vec![]),
        }
    }
}

fn make_cell(x: i32, y: i32, row: u16, col: u16) -> CellId {
    CellId {
        tile: TileId { y, x },
        row,
        col,
    }
}

fn base_at(as_of: ForestTime) -> AssessAt {
    AssessAt {
        as_of,
        anchor: Anchor::new(vec![]).unwrap(),
        policy: PolicyDigest(d(0x99)),
    }
}

fn neutral_facts(expires: Option<ForestTime>) -> StateFacts {
    StateFacts {
        rows: RowState::Emitted,
        applicable: true,
        expires,
        landbase: None,
        source_revised: false,
        conflicted: false,
        straddles: false,
    }
}

// ---------- Existing baseline tests ----------

#[test]
fn known_answers_are_exact_not_rounded() {
    assert_eq!(
        posterior_after_negative(r(1, 2), &m(r(2, 5))).unwrap(),
        r(3, 8)
    );
    let past = posterior_after_negative(r(3, 10), &m(r(4, 5))).unwrap();
    assert_eq!(past, r(3, 38));
    assert_eq!(propagate(past, Ratio::ZERO, r(1, 5)).unwrap(), r(5, 19));
    assert_eq!(
        present_occupancy(past, None).unwrap().into_endpoints(),
        (Ratio::ZERO, Ratio::ONE)
    );
}

#[test]
fn repeat_visits_need_the_declared_joint_law() {
    let group = Digest32([1; 32]);
    let mut a = m(r(2, 5));
    a.correlated_group = Some(group);
    let visits = [a.clone(), a];
    assert_eq!(
        posterior_repeats(r(1, 2), &visits, &[]),
        Err(AbsenceError::JointLawMissing { group })
    );
    assert_eq!(
        posterior_repeats(
            r(1, 2),
            &visits,
            &[JointLawRow {
                group,
                law: JointLaw::PerfectDependence
            }]
        )
        .unwrap(),
        r(3, 8)
    );
    assert_eq!(
        posterior_repeats(
            r(1, 2),
            &visits,
            &[JointLawRow {
                group,
                law: JointLaw::Independent
            }]
        )
        .unwrap(),
        r(9, 34)
    );
    let mut bad = visits.clone();
    bad[1].f = r(1, 10);
    assert!(matches!(
        posterior_repeats(
            r(1, 2),
            &bad,
            &[JointLawRow {
                group,
                law: JointLaw::Independent
            }]
        ),
        Err(AbsenceError::InconsistentGroup { .. })
    ));
}

#[test]
fn impossible_observations_and_uninformative_surveys_are_not_zero() {
    assert_eq!(
        posterior_after_negative(Ratio::ONE, &m(Ratio::ONE)),
        Err(AbsenceError::ImpossibleObservation)
    );
    assert_eq!(
        posterior_after_negative(r(1, 2), &m(Ratio::ZERO)),
        Err(AbsenceError::UninformativeSensitivity)
    );
    assert_eq!(
        posterior_after_negative(r(1, 2), &m(Ratio::ONE)).unwrap(),
        Ratio::ZERO
    );
    assert!(ObservationModel::new(r(3, 2), Ratio::ZERO, None).is_err());
}

#[test]
fn exact_odds_cancel_before_bounded_storage() {
    let model = ObservationModel::new(r(1, i64::MAX), r(1, i64::MAX), None).unwrap();
    assert_eq!(posterior_after_negative(r(1, 2), &model).unwrap(), r(1, 2));
    for a in 0..=5 {
        for q in 1..=5 {
            for f in 0..=5 {
                let pn = a * (5 - q);
                let an = (5 - a) * (5 - f);
                let got = posterior_after_negative(
                    r(a, 5),
                    &ObservationModel::new(r(q, 5), r(f, 5), None).unwrap(),
                );
                if pn + an == 0 {
                    assert_eq!(got, Err(AbsenceError::ImpossibleObservation));
                } else {
                    assert_eq!(got.unwrap(), r(pn, pn + an));
                }
            }
        }
    }
}

#[test]
fn transition_bounds_enclose_every_parameter_corner() {
    let t = OccupancyTransition {
        colonization: Interval::new(r(1, 10), r(2, 5)).unwrap(),
        extinction: Interval::new(r(1, 20), r(1, 4)).unwrap(),
    };
    let bounds = present_occupancy(r(3, 8), Some(&t)).unwrap();
    for e in [*t.extinction.lo(), *t.extinction.hi()] {
        for c in [*t.colonization.lo(), *t.colonization.hi()] {
            assert!(bounds.contains(&propagate(r(3, 8), e, c).unwrap()));
        }
    }
    assert_ne!(t.digest().unwrap(), m(r(3, 8)).digest().unwrap());
    assert_eq!(
        propagate(Ratio::from_parts(1, u64::MAX).unwrap(), r(1, 2), r(1, 2)).unwrap(),
        r(1, 2)
    );
}

#[test]
fn clearance_refuses_future_positive_impossible_and_uncovered_surveys() {
    let policy =
        ClearancePolicy::with_default_q_min(Ratio::ZERO, DecayLaw::StepAfterSeasons(1)).unwrap();
    let mut facts = ClearanceFacts {
        observed: TimeInterval::new(ForestTime::from_micros(1), ForestTime::from_micros(2))
            .unwrap(),
        clearance_expires: ForestTime::from_micros(10),
        extent_and_season_match: true,
        observation: SurveyObservation::NoDetection,
        coverage: Coverage::new(1, 1).unwrap(),
    };
    assert_eq!(
        clearance(&facts, &m(r(4, 5)), &policy, ForestTime::from_micros(1)),
        Err(AbsenceError::SurveyNotComplete)
    );
    facts.observation = SurveyObservation::SubThresholdDetection;
    assert_eq!(
        clearance(&facts, &m(r(4, 5)), &policy, ForestTime::from_micros(2)),
        Err(AbsenceError::PositiveDetection)
    );
    facts.observation = SurveyObservation::NoDetection;
    let impossible = ObservationModel::new(Ratio::ONE, Ratio::ONE, None).unwrap();
    assert_eq!(
        clearance(&facts, &impossible, &policy, ForestTime::from_micros(2)),
        Err(AbsenceError::ImpossibleObservation)
    );
    facts.coverage = Coverage::new(0, 1).unwrap();
    assert_eq!(
        clearance(&facts, &m(r(4, 5)), &policy, ForestTime::from_micros(2)),
        Err(AbsenceError::InsufficientCoverage)
    );
}

#[test]
fn observation_codec_is_strict_and_binding() {
    let first = m(r(2, 5));
    let bytes = canonical::to_bytes(&first).unwrap();
    assert_eq!(
        canonical::from_bytes::<ObservationModel>(&bytes).unwrap(),
        first
    );
    assert_ne!(first.digest().unwrap(), m(r(3, 5)).digest().unwrap());
    assert!(
        canonical::from_bytes::<ObservationModel>(
            br#"{"correlated_group":null,"f":"0/1","q":"2/4"}"#
        )
        .is_err()
    );
    let invalid = ObservationModel {
        q: r(2, 1),
        f: Ratio::ZERO,
        correlated_group: None,
    };
    assert!(canonical::to_bytes(&invalid).is_err());
}

#[test]
fn low_sensitivity_informs_belief_but_never_clears() {
    let model = m(r(2, 5));
    let past = posterior_after_negative(r(1, 2), &model).unwrap();
    let policy =
        ClearancePolicy::with_default_q_min(Ratio::ONE, DecayLaw::StepAfterSeasons(1)).unwrap();
    let mut facts = ClearanceFacts {
        observed: TimeInterval::new(ForestTime::from_micros(1), ForestTime::from_micros(2))
            .unwrap(),
        clearance_expires: ForestTime::from_micros(10),
        extent_and_season_match: true,
        observation: SurveyObservation::NoDetection,
        coverage: Coverage::new(1, 1).unwrap(),
    };
    assert_eq!(
        clearance(&facts, &model, &policy, ForestTime::from_micros(3)),
        Err(AbsenceError::InsufficientSensitivity)
    );
    assert!(clearance(&facts, &m(r(1, 2)), &policy, ForestTime::from_micros(3)).is_ok());
    assert_eq!(
        clearance(&facts, &m(r(1, 2)), &policy, ForestTime::from_micros(10)),
        Err(AbsenceError::Expired)
    );
    assert_eq!(past, r(3, 8));
    facts.coverage = Coverage::new(9, 10).unwrap();
    assert_eq!(
        clearance(&facts, &m(r(1, 2)), &policy, ForestTime::from_micros(3)),
        Err(AbsenceError::InsufficientCoverage)
    );
}

#[test]
fn classify_missing_effort_and_unknown_sensitivity_conservatively() {
    let mut f = EffortFacts {
        in_extent: false,
        in_season: true,
        effort_recorded: true,
        q_detect: Some(r(4, 5)),
        observation: SurveyObservation::NoDetection,
    };
    assert_eq!(classify(&f).unwrap(), AbsenceClass::A0);
    f.in_extent = true;
    f.q_detect = None;
    assert_eq!(classify(&f).unwrap(), AbsenceClass::A1);
    f.q_detect = Some(r(4, 5));
    assert_eq!(classify(&f).unwrap(), AbsenceClass::A2);
    f.effort_recorded = false;
    assert_eq!(classify(&f).unwrap(), AbsenceClass::A4);
    f.effort_recorded = true;
    f.observation = SurveyObservation::SubThresholdDetection;
    assert_eq!(classify(&f).unwrap(), AbsenceClass::A3);
}

// ---------- BD-047 Named Specification Tests ----------

#[test]
fn classify_a0_outside_extent() {
    let f = EffortFacts {
        in_extent: false,
        in_season: true,
        effort_recorded: true,
        q_detect: Some(r(4, 5)),
        observation: SurveyObservation::NoDetection,
    };
    assert_eq!(classify(&f).unwrap(), AbsenceClass::A0);
}

#[test]
fn classify_a1_q_none_or_zero() {
    let f_none = EffortFacts {
        in_extent: true,
        in_season: true,
        effort_recorded: true,
        q_detect: None,
        observation: SurveyObservation::NoDetection,
    };
    assert_eq!(classify(&f_none).unwrap(), AbsenceClass::A1);
    let f_zero = EffortFacts {
        q_detect: Some(Ratio::ZERO),
        ..f_none
    };
    assert_eq!(classify(&f_zero).unwrap(), AbsenceClass::A1);
}

#[test]
fn classify_a2_known_q_inside_extent_season() {
    let f = EffortFacts {
        in_extent: true,
        in_season: true,
        effort_recorded: true,
        q_detect: Some(r(2, 5)),
        observation: SurveyObservation::NoDetection,
    };
    assert_eq!(classify(&f).unwrap(), AbsenceClass::A2);
}

#[test]
fn classify_a3_sub_threshold_positive() {
    let f = EffortFacts {
        in_extent: true,
        in_season: true,
        effort_recorded: true,
        q_detect: Some(r(4, 5)),
        observation: SurveyObservation::SubThresholdDetection,
    };
    assert_eq!(classify(&f).unwrap(), AbsenceClass::A3);
}

#[test]
fn classify_a4_unrecorded_effort() {
    let f = EffortFacts {
        in_extent: true,
        in_season: true,
        effort_recorded: false,
        q_detect: None,
        observation: SurveyObservation::NoDetection,
    };
    assert_eq!(classify(&f).unwrap(), AbsenceClass::A4);
}

#[test]
fn partial_unit_negative_splits_support() {
    // 2 ha unit = 200_000_000 cm² split into 1.2 ha surveyed (120_000_000 cm²) + 0.8 ha unsurveyed (80_000_000 cm²).
    let lb = LandbaseId(d(0x55));
    let unit = Support::new(
        Some(lb),
        SpatialSupport::Unit(UnitId(1)),
        TemporalSupport::Atemporal,
        None,
    )
    .unwrap();
    let surveyed = Support::new(
        Some(lb),
        SpatialSupport::Stand(StandId("part-surveyed".into())),
        TemporalSupport::Atemporal,
        None,
    )
    .unwrap();
    let remainder = Support::new(
        Some(lb),
        SpatialSupport::Stand(StandId("part-remainder".into())),
        TemporalSupport::Atemporal,
        None,
    )
    .unwrap();

    let c0 = make_cell(0, 0, 0, 0);
    let c1 = make_cell(0, 0, 0, 1);
    let mut rows = BTreeMap::new();
    // 1.2 ha = 120_000_000 cm², 0.8 ha = 80_000_000 cm², total = 200_000_000 cm².
    rows.insert(
        "unit:1".into(),
        vec![(c0, 0, 120_000_000), (c1, 0, 80_000_000)],
    );
    rows.insert("stand:part-surveyed".into(), vec![(c0, 0, 120_000_000)]);
    rows.insert("stand:part-remainder".into(), vec![(c1, 0, 80_000_000)]);
    let atoms = StaticAtoms { landbase: lb, rows };

    let facts = EffortFacts {
        in_extent: true,
        in_season: true,
        effort_recorded: true,
        q_detect: Some(r(3, 5)),
        observation: SurveyObservation::NoDetection,
    };
    let parts = classify_partial_unit(&facts, &surveyed, &unit, &remainder, &atoms).unwrap();
    assert_eq!(parts.len(), 2);
    assert_eq!(parts[0], (surveyed, AbsenceClass::A2, 120_000_000));
    assert_eq!(parts[1], (remainder, AbsenceClass::A0, 80_000_000));
}

#[test]
fn a0_a1_render_not_observable() {
    for cls in [AbsenceClass::A0, AbsenceClass::A1] {
        let mut draft = sample_draft(DIMENSIONLESS_UNIT);
        draft.absence = Some(cls);
        let cap = TransformCap::derived(draft.provenance.transform(), EvidenceClass::Measured, true);
        let claim = Claim::new(draft, &[], cap).unwrap();
        let assessment = assess(
            &claim,
            base_at(date_time(2025, 8, 1)),
            &[],
            &AssessEvidence {
                calibration: &[],
                acts: &[],
                facts: &neutral_facts(None),
            },
        )
        .unwrap();
        assert_eq!(assessment.state(), KnowledgeState::NotObservable);
        let card = ClaimCard::render(&claim, &assessment);
        assert_eq!(card.state(), KnowledgeState::NotObservable);
    }
}

#[test]
fn a4_yields_partial_identification() {
    let iv = a4_occupancy_interval(sample_meta()).unwrap();
    assert_eq!(iv.kind(), IntervalKind::PartialIdentification);
    assert_eq!(iv.level(), None);
    assert_eq!(
        iv.ends(),
        IntervalEnds::Closed {
            lo: ExactQty::new(0, 0, DIMENSIONLESS_UNIT),
            hi: ExactQty::new(1, 0, DIMENSIONLESS_UNIT),
        }
    );
    let repr = a4_occupancy_representation(sample_meta()).unwrap();
    assert!(matches!(repr, Representation::Interval(ref inner) if inner == &iv));
}

#[test]
fn kat_prior_half_q_two_fifths_is_3_8() {
    assert_eq!(
        posterior_after_negative(r(1, 2), &m(r(2, 5))).unwrap(),
        r(3, 8)
    );
}

#[test]
fn kat_prior_three_tenths_q_four_fifths_is_3_38() {
    assert_eq!(
        posterior_after_negative(r(3, 10), &m(r(4, 5))).unwrap(),
        r(3, 38)
    );
}

#[test]
fn kat_colonization_one_fifth_is_5_19() {
    let past = posterior_after_negative(r(3, 10), &m(r(4, 5))).unwrap();
    assert_eq!(past, r(3, 38));
    assert_eq!(propagate(past, Ratio::ZERO, r(1, 5)).unwrap(), r(5, 19));
}

#[test]
fn kat_two_independent_repeats_is_9_34() {
    let visits = [m(r(2, 5)), m(r(2, 5))];
    assert_eq!(posterior_repeats(r(1, 2), &visits, &[]).unwrap(), r(9, 34));
}

#[test]
fn false_positive_rate_enters_absent_likelihood() {
    // prior 1/2, q = 2/5, f = 1/10 -> 0.3 / (0.3 + 0.45) = 2/5.
    let model = ObservationModel::new(r(2, 5), r(1, 10), None).unwrap();
    assert_eq!(posterior_after_negative(r(1, 2), &model).unwrap(), r(2, 5));
}

#[test]
fn extinction_enters_transition() {
    assert_eq!(propagate(r(3, 8), r(1, 2), Ratio::ZERO).unwrap(), r(3, 16));
}

#[test]
fn correlated_repeats_use_joint() {
    let group = d(0x71);
    let visit = ObservationModel::new(r(2, 5), Ratio::ZERO, Some(group)).unwrap();
    let visits = [visit.clone(), visit.clone()];
    assert_eq!(
        posterior_repeats(
            r(1, 2),
            &visits,
            &[JointLawRow {
                group,
                law: JointLaw::PerfectDependence
            }]
        )
        .unwrap(),
        r(3, 8)
    );
    assert_eq!(
        posterior_repeats(
            r(1, 2),
            &visits,
            &[JointLawRow {
                group,
                law: JointLaw::Independent
            }]
        )
        .unwrap(),
        r(9, 34)
    );
    let err = posterior_repeats(r(1, 2), &visits, &[]).unwrap_err();
    assert_eq!(err.code().0, 122);
    let ref_err = err.to_refusal();
    assert_eq!(ref_err.code().0, 122);
    assert_eq!(ref_err.exit().0, 3);

    // Clearance for the same correlated group refuses 122 too.
    let policy =
        ClearancePolicy::with_default_q_min(r(4, 5), DecayLaw::StepAfterSeasons(1)).unwrap();
    let facts = ClearanceFacts {
        observed: TimeInterval::new(date_time(2025, 7, 1), date_time(2025, 7, 15)).unwrap(),
        clearance_expires: date_time(2026, 3, 1),
        extent_and_season_match: true,
        observation: SurveyObservation::NoDetection,
        coverage: Coverage::new(100, 100).unwrap(),
    };
    let cl_err = clearance(&facts, &visit, &policy, date_time(2025, 8, 1))
        .unwrap_err()
        .to_refusal();
    assert_eq!(cl_err.code().0, 122);
    assert_eq!(cl_err.exit().0, 3);
}

#[test]
fn joint_rows_keyed_by_group() {
    let g1 = d(0x81);
    let g2 = d(0x82);
    let v1 = ObservationModel::new(r(2, 5), Ratio::ZERO, Some(g1)).unwrap();
    let v2 = ObservationModel::new(r(2, 5), Ratio::ZERO, Some(g2)).unwrap();
    let visits = [v1.clone(), v1, v2.clone(), v2];
    let rows = [
        JointLawRow {
            group: g1,
            law: JointLaw::PerfectDependence,
        },
        JointLawRow {
            group: g2,
            law: JointLaw::Independent,
        },
    ];
    // g1 contributes one factor of (3/5), g2 contributes two factors of (3/5)^2 -> total (3/5)^3 = 27/125.
    // Posterior from prior 1/2: (27/125) / (27/125 + 1) = 27 / 152.
    assert_eq!(posterior_repeats(r(1, 2), &visits, &rows).unwrap(), r(27, 152));
    // Supplying only g2 leaves g1 refusing 122.
    let err = posterior_repeats(r(1, 2), &visits, &rows[1..]).unwrap_err();
    assert_eq!(err, AbsenceError::JointLawMissing { group: g1 });
    assert_eq!(err.to_refusal().code().0, 122);
}

#[test]
fn correlated_group_mixed_q_or_f_refuses_122() {
    let g = d(0x83);
    let v_base = ObservationModel::new(r(2, 5), Ratio::ZERO, Some(g)).unwrap();
    let v_diff_q = ObservationModel::new(r(1, 2), Ratio::ZERO, Some(g)).unwrap();
    let v_diff_f = ObservationModel::new(r(2, 5), r(1, 10), Some(g)).unwrap();
    for law in [JointLaw::PerfectDependence, JointLaw::Independent] {
        let row = [JointLawRow { group: g, law }];
        let err_q = posterior_repeats(r(1, 2), &[v_base.clone(), v_diff_q.clone()], &row)
            .unwrap_err()
            .to_refusal();
        assert_eq!(err_q.code().0, 122);
        assert_eq!(err_q.exit().0, 3);
        let err_f = posterior_repeats(r(1, 2), &[v_base.clone(), v_diff_f.clone()], &row)
            .unwrap_err()
            .to_refusal();
        assert_eq!(err_f.code().0, 122);
        assert_eq!(err_f.exit().0, 3);
    }
    assert_eq!(
        posterior_repeats(
            r(1, 2),
            &[v_base.clone(), v_base],
            &[JointLawRow {
                group: g,
                law: JointLaw::PerfectDependence
            }]
        )
        .unwrap(),
        r(3, 8)
    );
}

#[test]
fn overflow_refuses_122() {
    // Reduced posterior denominator (p1*p2 - 1)/2 ~ 5e19 > u64::MAX (~1.844e19).
    let p1 = 10_000_000_007_u64;
    let p2 = 10_000_000_019_u64;
    let prior = Ratio::from_parts(1, p1).unwrap();
    let model = ObservationModel::new(Ratio::from_parts(1, p2).unwrap(), Ratio::ZERO, None).unwrap();
    let err = posterior_after_negative(prior, &model).unwrap_err();
    assert_eq!(err, AbsenceError::ArithmeticOverflow);
    let refusal = err.to_refusal();
    assert_eq!(refusal.code().0, 122);
    assert_eq!(refusal.exit().0, 3);
    assert!(refusal.fix_hint().contains("over-precise"));

    // Same raw denominator size, gcd-reducible (q == f cancels cleanly) -> exact answer.
    let reducible = ObservationModel::new(
        Ratio::from_parts(1, p2).unwrap(),
        Ratio::from_parts(1, p2).unwrap(),
        None,
    )
    .unwrap();
    assert_eq!(posterior_after_negative(prior, &reducible).unwrap(), prior);
}

#[test]
fn continuity_at_q_min() {
    let p49 = posterior_after_negative(r(1, 2), &m(r(49, 100))).unwrap();
    let p50 = posterior_after_negative(r(1, 2), &m(r(1, 2))).unwrap();
    let p51 = posterior_after_negative(r(1, 2), &m(r(51, 100))).unwrap();
    assert_eq!(p49, r(51, 151));
    assert_eq!(p50, r(1, 3));
    assert_eq!(p51, r(49, 149));
    assert!(p49 > p50 && p50 > p51);

    let policy =
        ClearancePolicy::with_default_q_min(r(4, 5), DecayLaw::StepAfterSeasons(1)).unwrap();
    assert_eq!(policy.q_min, r(1, 2));
    let facts = ClearanceFacts {
        observed: TimeInterval::new(date_time(2025, 7, 1), date_time(2025, 7, 15)).unwrap(),
        clearance_expires: date_time(2026, 3, 1),
        extent_and_season_match: true,
        observation: SurveyObservation::NoDetection,
        coverage: Coverage::new(100, 100).unwrap(),
    };
    let at = date_time(2025, 8, 1);
    assert_eq!(
        clearance(&facts, &m(r(49, 100)), &policy, at)
            .unwrap_err()
            .to_refusal()
            .code()
            .0,
        122
    );
    assert!(clearance(&facts, &m(r(1, 2)), &policy, at).is_ok());
    assert!(clearance(&facts, &m(r(51, 100)), &policy, at).is_ok());
}

#[test]
fn clearance_policy_requires_min_coverage() {
    let policy =
        ClearancePolicy::with_default_q_min(r(4, 5), DecayLaw::StepAfterSeasons(1)).unwrap();
    assert_eq!(policy.q_min, r(1, 2));
    let bytes = canonical::to_bytes(&policy).unwrap();
    assert_eq!(decode_clearance_policy(&bytes).unwrap(), policy);

    let missing_cov = br#"{"decay":{"StepAfterSeasons":1},"q_min":"1/2"}"#;
    let err = decode_clearance_policy(missing_cov).unwrap_err();
    assert_eq!(err.code().0, 218);
    assert_eq!(err.exit().0, 8);
}

#[test]
fn low_q_informs_belief_but_fails_clearance_122() {
    let model = m(r(3, 10));
    let post = posterior_after_negative(r(1, 2), &model).unwrap();
    assert_eq!(post, r(7, 17));
    let policy =
        ClearancePolicy::with_default_q_min(r(4, 5), DecayLaw::StepAfterSeasons(1)).unwrap();
    let facts = ClearanceFacts {
        observed: TimeInterval::new(date_time(2025, 7, 1), date_time(2025, 7, 15)).unwrap(),
        clearance_expires: date_time(2026, 3, 1),
        extent_and_season_match: true,
        observation: SurveyObservation::NoDetection,
        coverage: Coverage::new(100, 100).unwrap(),
    };
    let err = clearance(&facts, &model, &policy, date_time(2025, 8, 1))
        .unwrap_err()
        .to_refusal();
    assert_eq!(err.code().0, 122);
    assert_eq!(err.exit().0, 3);
}

#[test]
fn outside_extent_or_season_no_update_and_122() {
    let f_out_extent = EffortFacts {
        in_extent: false,
        in_season: true,
        effort_recorded: true,
        q_detect: Some(r(4, 5)),
        observation: SurveyObservation::NoDetection,
    };
    assert_eq!(classify(&f_out_extent).unwrap(), AbsenceClass::A0);
    let f_out_season = EffortFacts {
        in_extent: true,
        in_season: false,
        effort_recorded: true,
        q_detect: Some(r(4, 5)),
        observation: SurveyObservation::NoDetection,
    };
    assert_eq!(classify(&f_out_season).unwrap(), AbsenceClass::A1);

    let policy =
        ClearancePolicy::with_default_q_min(r(4, 5), DecayLaw::StepAfterSeasons(1)).unwrap();
    let facts = ClearanceFacts {
        observed: TimeInterval::new(date_time(2025, 7, 1), date_time(2025, 7, 15)).unwrap(),
        clearance_expires: date_time(2026, 3, 1),
        extent_and_season_match: false,
        observation: SurveyObservation::NoDetection,
        coverage: Coverage::new(100, 100).unwrap(),
    };
    let err = clearance(&facts, &m(r(4, 5)), &policy, date_time(2025, 8, 1))
        .unwrap_err()
        .to_refusal();
    assert_eq!(err.code().0, 122);
    assert_eq!(err.exit().0, 3);
}

#[test]
fn coverage_below_min_122() {
    let policy =
        ClearancePolicy::with_default_q_min(r(4, 5), DecayLaw::StepAfterSeasons(1)).unwrap();
    let mut facts = ClearanceFacts {
        observed: TimeInterval::new(date_time(2025, 7, 1), date_time(2025, 7, 15)).unwrap(),
        clearance_expires: date_time(2026, 3, 1),
        extent_and_season_match: true,
        observation: SurveyObservation::NoDetection,
        coverage: Coverage::new(79, 100).unwrap(),
    };
    let err = clearance(&facts, &m(r(3, 5)), &policy, date_time(2025, 8, 1))
        .unwrap_err()
        .to_refusal();
    assert_eq!(err.code().0, 122);
    assert_eq!(err.exit().0, 3);
    facts.coverage = Coverage::new(80, 100).unwrap();
    assert!(clearance(&facts, &m(r(3, 5)), &policy, date_time(2025, 8, 1)).is_ok());
}

#[test]
fn expired_clearance_122_keeps_likelihood() {
    let model = ObservationModel::new(r(3, 5), Ratio::ZERO, None).unwrap();
    let observed = TimeInterval::new(date_time(2025, 7, 1), date_time(2025, 7, 15)).unwrap();
    let expires = date_time(2026, 3, 1);
    let lb = LandbaseId(d(0x10));
    let footprint = Support::new(
        Some(lb),
        SpatialSupport::Stand(StandId("stand-beetle-01".into())),
        TemporalSupport::Instant(date_time(2025, 7, 15)),
        None,
    )
    .unwrap();
    let survey = SurveyLikelihood::new(
        observed,
        footprint.clone(),
        d(0x21),
        model.digest().unwrap(),
        None,
        expires,
    )
    .unwrap();
    let bytes_before = surveylik::encode(&survey);
    let digest_before = surveylik::digest(&survey);
    let posterior_before = posterior_after_negative(r(1, 2), &model).unwrap();

    let mut rows = BTreeMap::new();
    rows.insert(
        "stand:stand-beetle-01".into(),
        vec![(make_cell(0, 0, 0, 0), 0, 100_000_000)],
    );
    let atoms = StaticAtoms { landbase: lb, rows };
    let policy =
        ClearancePolicy::with_default_q_min(r(4, 5), DecayLaw::StepAfterSeasons(1)).unwrap();

    // Before expiry: clears.
    assert!(
        clearance_survey(
            &survey,
            &model,
            &policy,
            &footprint,
            date_time(2025, 9, 1),
            true,
            SurveyObservation::NoDetection,
            &atoms,
        )
        .is_ok()
    );
    // At/after expiry: refuses 122 while SurveyLikelihood bytes, digest, and posterior are untouched.
    let err = clearance_survey(
        &survey,
        &model,
        &policy,
        &footprint,
        expires,
        true,
        SurveyObservation::NoDetection,
        &atoms,
    )
    .unwrap_err();
    assert_eq!(err.code().0, 122);
    assert_eq!(err.exit().0, 3);
    assert_eq!(surveylik::encode(&survey), bytes_before);
    assert_eq!(surveylik::digest(&survey), digest_before);
    assert_eq!(
        posterior_after_negative(r(1, 2), &model).unwrap(),
        posterior_before
    );

    // Assessment at expiry shows Stale.
    let mut draft = sample_draft(DIMENSIONLESS_UNIT);
    draft.absence = Some(AbsenceClass::A2);
    let cap = TransformCap::derived(draft.provenance.transform(), EvidenceClass::Derived, false);
    let claim = Claim::new(draft, &[], cap).unwrap();
    let assessment = assess(
        &claim,
        base_at(expires),
        &[],
        &AssessEvidence {
            calibration: &[],
            acts: &[],
            facts: &neutral_facts(Some(expires)),
        },
    )
    .unwrap();
    assert_eq!(assessment.state(), KnowledgeState::Stale);
}

#[test]
fn no_transition_model_reports_bounds() {
    let post = posterior_after_negative(r(1, 2), &m(r(2, 5))).unwrap();
    assert_eq!(post, r(3, 8));
    let iv = present_occupancy_interval(post, None, sample_meta()).unwrap();
    assert_eq!(iv.kind(), IntervalKind::PartialIdentification);
    assert_eq!(iv.level(), None);
    assert_eq!(
        iv.ends(),
        IntervalEnds::Closed {
            lo: ExactQty::new(0, 0, DIMENSIONLESS_UNIT),
            hi: ExactQty::new(1, 0, DIMENSIONLESS_UNIT),
        }
    );
}

#[test]
fn default_expiry_next_year_boundary() {
    let cal = GrowthCalendar::new(DayOfYear::new(3, 1).unwrap(), RegionId("us-se".into())).unwrap();
    let obs1 = TimeInterval::new(date_time(2025, 7, 1), date_time(2025, 7, 15)).unwrap();
    assert_eq!(default_expiry(&obs1, &cal).unwrap(), date_time(2026, 3, 1));
    // Exactly on 2026-03-01 -> strictly after -> 2027-03-01.
    let obs2 = TimeInterval::new(date_time(2026, 2, 1), date_time(2026, 3, 1)).unwrap();
    assert_eq!(default_expiry(&obs2, &cal).unwrap(), date_time(2027, 3, 1));
}

#[test]
fn fmt_surveylik_1_round_trip() {
    let s = fixture_surveylik_ground_beetle();
    let bytes = surveylik::encode(&s);
    let decoded = surveylik::decode(&bytes).unwrap();
    assert_eq!(decoded, s);
    assert_eq!(surveylik::encode(&decoded), bytes);
    assert_eq!(
        surveylik::digest(&s),
        Digest32::derive("FMT-SURVEYLIK-1", &bytes)
    );
}

#[test]
fn noncanonical_ratio_refuses_218() {
    let good = br#"{"correlated_group":null,"f":"0/1","q":"1/2"}"#;
    assert_eq!(
        canonical::from_bytes::<ObservationModel>(good).unwrap(),
        ObservationModel::new(r(1, 2), Ratio::ZERO, None).unwrap()
    );
    let bad = br#"{"correlated_group":null,"f":"0/1","q":"2/4"}"#;
    let err = canonical::from_bytes::<ObservationModel>(bad).unwrap_err();
    assert_eq!(err.code(), 218);

    let bad_pol = br#"{"decay":{"StepAfterSeasons":1},"min_coverage":"4/5","q_min":"2/4"}"#;
    let perr = decode_clearance_policy(bad_pol).unwrap_err();
    assert_eq!(perr.code().0, 218);
    assert_eq!(perr.exit().0, 8);
}

#[test]
fn model_digests_golden() {
    let obs = fixture_observation_model();
    let tr = fixture_transition_model();
    let obs_bytes = canonical::to_bytes(&obs).unwrap();
    let tr_bytes = canonical::to_bytes(&tr).unwrap();
    let obs_d = obs.digest().unwrap();
    let tr_d = tr.digest().unwrap();
    assert_eq!(
        obs_d,
        Digest32::derive("FMT-SURVEYLIK-1/observation", &obs_bytes)
    );
    assert_eq!(
        tr_d,
        Digest32::derive("FMT-SURVEYLIK-1/transition", &tr_bytes)
    );
    // Swapping the two contexts changes both digests.
    assert_ne!(
        obs_d,
        Digest32::derive("FMT-SURVEYLIK-1/transition", &obs_bytes)
    );
    assert_ne!(
        tr_d,
        Digest32::derive("FMT-SURVEYLIK-1/observation", &tr_bytes)
    );
    let committed = include_str!("../../../../tests/golden/absence/model_digests.txt");
    assert!(committed.contains(&format!("observation {}\n", obs_d.to_hex())));
    assert!(committed.contains(&format!("transition {}\n", tr_d.to_hex())));
}

#[test]
fn absence_goldens_roundtrip_and_sha256sums() {
    use fforest_core::sha256::sha256;

    let survey = fixture_surveylik_ground_beetle();
    let survey_bytes = surveylik::encode(&survey);
    let obs = fixture_observation_model();
    let tr = fixture_transition_model();
    let digests_txt = format!(
        "observation {}\ntransition {}\nsurveylik {}\n",
        obs.digest().unwrap().to_hex(),
        tr.digest().unwrap().to_hex(),
        surveylik::digest(&survey).to_hex(),
    )
    .into_bytes();

    let cases: [(&str, Vec<u8>, &[u8]); 2] = [
        (
            "model_digests.txt",
            digests_txt,
            include_bytes!("../../../../tests/golden/absence/model_digests.txt"),
        ),
        (
            "surveylik_ground_beetle.json",
            survey_bytes,
            include_bytes!("../../../../tests/golden/absence/surveylik_ground_beetle.json"),
        ),
    ];

    // Round-trip the frozen FMT-SURVEYLIK-1 golden.
    assert_eq!(surveylik::decode(cases[1].2).unwrap(), survey);

    let mut expected_sums = String::new();
    for (name, actual, frozen) in cases {
        assert_eq!(actual.as_slice(), frozen, "golden mismatch for {name}");
        expected_sums.push_str(&format!("{}  {name}\n", sha256(frozen).to_hex()));
    }
    let committed_sums = include_str!("../../../../tests/golden/absence/SHA256SUMS");
    assert_eq!(committed_sums, expected_sums);
}
