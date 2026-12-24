//! §10.5 `BD-283` power & `FMT-CALCERT-1` E2E probe invoked by `e2e/wp08_power_calcert.sh`.

use fforest_claim::claim::calibration::CalibrationFlag;
use fforest_claim::claim::interval::IntervalEnds;
use fforest_claim::claim::support::{SpatialSupport, Support, TemporalSupport};
use fforest_claim::claim::assess::CalibEvidenceKind;
use fforest_core::data_contract::OutcomeVintageRule;
use fforest_core::ids::{
    Anchor, Digest32, FamilyDigest, ForecastId, HostId, LaneId, MethodEditionId, PersonId,
    Principal, QuestionId, RegionId, ResolverId, RoleId, SessionId, StudyId, TenantId,
    TruthCommitment, WorldId, WorldKind,
};
use fforest_core::time::{Days, ForestTime, TimeBounds, TimeEvidence, TimeInterval, TimeSource};
use fforest_core::units::{BasisSet, ExactQty, FamilyKind, Interval, MeasUnit, MeasurandId, QuantityKind, Ratio};
use fforest_ledger::forecast_registry::FcstRegistry;
use fforest_ledger::forecast_registry::honesty::{
    ProspectiveCheckRow, SuspensionContext, calibration_evidence, commit_certificate,
    load_verified_certificates, reject_hand_entered_eligibility, reject_hand_entered_flag,
};
use fforest_ledger::forecast_registry::investigation::InvestigationStore;
use fforest_ledger::ledger::store::{StorageModel, StoreOptions};
use fforest_verify::forecast::calcert::{
    CertDesign, CertInputs, CertOutcome, MetricObservation, MissingnessRule, cal_cert_scope,
    evaluate,
};
use fforest_verify::forecast::investigation::{AlarmCandidate, MonitorKey};
use fforest_verify::forecast::power::{
    EffectSize, PowerAdmission, SigLevel, SpanSd, TargetPower, admit_detailed, fixed_n_required,
    gaussian_breach_prob, mde, quarter_only_max_wealth,
};
use fforest_verify::forecast::{
    CorrectionTag, ForecasterIdentity, MetricStatistic, RegistrationRule, SegmentKey, StudyPurpose,
    StudyRecord, TestRegime, UpdateDesign,
};
use fforest_verify::monitors::forestry::{MonitorKind, NullBasis};
use fforest_verify::scores::{LossSpan, ScoringRule, SlotWeights, Span};
use std::collections::BTreeSet;
use std::path::PathBuf;

fn writable_opts() -> StoreOptions {
    let evidence = Digest32::derive("BD-283/probe/storage", b"ext4-or-apfs");
    let storage_model = if cfg!(target_os = "macos") {
        StorageModel::RecordedApfsDarwinAarch64 { evidence }
    } else {
        StorageModel::RecordedExt4LinuxX86_64 { evidence }
    };
    StoreOptions {
        storage_model,
        ..StoreOptions::default()
    }
}

fn real_world() -> WorldKind {
    WorldKind::Real {
        tenant: TenantId::new("public").expect("t"),
    }
}

fn sim_world() -> WorldKind {
    WorldKind::Sim {
        world: WorldId(Digest32([0x83; 32])),
        truth: TruthCommitment::new(
            FamilyDigest(Digest32([0x84; 32])),
            Digest32([0x85; 32]),
            Vec::new(),
            HostId::new("power-probe-sealer").expect("h"),
        )
        .expect("t"),
    }
}

fn ts_days(d: i64) -> ForestTime {
    ForestTime::from_micros(d * 86_400_000_000)
}

fn bounds(lo_d: i64, hi_d: i64) -> TimeBounds {
    TimeBounds::new(
        ts_days(lo_d),
        ts_days(hi_d),
        TimeEvidence {
            source: TimeSource::HostClock,
            receipt: None,
        },
    )
    .expect("b")
}

fn human() -> Principal {
    Principal::Human {
        person: PersonId::new("owner").expect("p"),
        role: RoleId::new("steward").expect("r"),
    }
}

fn agent() -> Principal {
    Principal::Agent {
        program: "power-probe".into(),
        model: "m1".into(),
        version: "1".into(),
        session: SessionId::new("s-283").expect("s"),
    }
}

fn seg() -> SegmentKey {
    let fc = ForecasterIdentity::new(
        Digest32([1; 32]),
        Digest32([2; 32]),
        Digest32([3; 32]),
        Digest32([4; 32]),
        Digest32([5; 32]),
        Digest32([6; 32]),
    );
    SegmentKey::for_forecaster(
        FamilyKind::World,
        MeasurandId::new(
            QuantityKind::Price,
            MethodEditionId::new("ttpt-v1").expect("m"),
            BasisSet::new(),
        )
        .expect("id"),
        LaneId::new("ttpt.pine_saw").expect("l"),
        RegionId::new("us-south").expect("r"),
        Days(90),
        &fc,
        CorrectionTag::Raw,
    )
}

fn band(lo: i128, hi: i128) -> IntervalEnds {
    IntervalEnds::Closed {
        lo: ExactQty::new(lo, 2, MeasUnit(0)),
        hi: ExactQty::new(hi, 2, MeasUnit(0)),
    }
}

fn cov(total: u64, missing: u64, sum: f64) -> MetricObservation {
    MetricObservation {
        statistic: MetricStatistic::Coverage {
            level: Ratio::new(4, 5).expect("4/5"),
        },
        acceptable: band(75, 85),
        total_units: total,
        missing_units: missing,
        resolved_sum: sum,
        target: Digest32([0xA1; 32]),
        conditioning: Digest32([0xB1; 32]),
    }
}

fn wid(total: u64, missing: u64, sum: f64) -> MetricObservation {
    MetricObservation {
        statistic: MetricStatistic::NormalizedWidth,
        acceptable: band(10, 40),
        total_units: total,
        missing_units: missing,
        resolved_sum: sum,
        target: Digest32([0xA2; 32]),
        conditioning: Digest32([0xB2; 32]),
    }
}

fn subg(total: u64, missing: u64, sum: f64) -> MetricObservation {
    MetricObservation {
        statistic: MetricStatistic::SubgroupCoverage {
            level: Ratio::new(4, 5).expect("4/5"),
            subgroup: "coastal-plain".into(),
        },
        acceptable: band(75, 85),
        total_units: total,
        missing_units: missing,
        resolved_sum: sum,
        target: Digest32([0xA3; 32]),
        conditioning: Digest32([0xB3; 32]),
    }
}

fn make_inputs(
    study_id: StudyId,
    s: &SegmentKey,
    regime: TestRegime,
    purpose: StudyPurpose,
    obs: Vec<MetricObservation>,
) -> CertInputs {
    CertInputs {
        study: study_id,
        purpose,
        regime,
        segment: s.clone(),
        anchor: Anchor::new(vec![]).expect("a"),
        population: Digest32([0x22; 32]),
        period: TimeInterval::new(ts_days(0), ts_days(365)).expect("p"),
        horizon: TimeInterval::new(ts_days(365), ts_days(455)).expect("h"),
        alpha: Ratio::new(1, 20).expect("a"),
        design: CertDesign::HoeffdingFixedN {
            looks_allocated: None,
        },
        missingness_rule: MissingnessRule::WorstCaseBounds,
        bounded_domain: true,
        repeated_looks: 1,
        observations: obs,
    }
}

fn outcome_name(o: &CertOutcome) -> &'static str {
    match o {
        CertOutcome::Issued(_) => "Issued",
        CertOutcome::NotWithinTolerance { .. } => "NotWithinTolerance",
        CertOutcome::Pending { .. } => "Pending",
    }
}

fn mk_scratch(tag: &str) -> PathBuf {
    let base = std::env::current_dir()
        .map(|d| d.join("target/wp08-tests"))
        .unwrap_or_else(|_| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/wp08-tests"));
    let p = base.join(format!("ff-power-probe-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&p);
    std::fs::create_dir_all(&p).expect("mkdir");
    p
}

fn study_rec(s: &SegmentKey, regime: TestRegime, purpose: StudyPurpose) -> StudyRecord {
    StudyRecord {
        version: 1,
        lane: s.lane.clone(),
        calendar: vec![ts_days(90), ts_days(180)],
        roster: vec![
            (ts_days(90), QuestionId(Digest32([1; 32]))),
            (ts_days(180), QuestionId(Digest32([2; 32]))),
        ],
        design: UpdateDesign::SubQuarterSlice { m_b: 2 },
        estimand: s.estimand.clone(),
        support: Support {
            landbase: None,
            space: SpatialSupport::Region(s.region.clone()),
            time: TemporalSupport::Span(Interval::new(ts_days(0), ts_days(365)).expect("iv")),
            cluster: None,
        },
        family: FamilyKind::World,
        region: s.region.clone(),
        horizon: Days(90),
        resolver: ResolverId::new("ttpt-v1").expect("res"),
        vintage: OutcomeVintageRule::FirstPublicationHashed,
        scoring: ScoringRule::Crps {
            span: Span::Constant(LossSpan::from_ratio(Ratio::new(5, 1).expect("5")).expect("s")),
            weights: SlotWeights::Equal,
        },
        domain: Some(Interval::new(0.0, 100.0).expect("d")),
        regime,
        clusters: vec![("c1".into(), 2)],
        hindcast_weight: Ratio::new(1, 2).expect("half"),
        tolerances: vec![],
        power: None,
        purpose,
    }
}

fn main() {
    let step = std::env::args().nth(1).unwrap_or_default();
    let s = seg();
    let sid = StudyId(Digest32([0x11; 32]));

    match step.as_str() {
        "power_kats" => {
            let n02 = fixed_n_required(EffectSize(0.2), SigLevel(0.05), TargetPower(0.80)).expect("n");
            let m100 = mde(100, SigLevel(0.05), TargetPower(0.80)).expect("mde");
            let q8 = quarter_only_max_wealth(8);
            let br = gaussian_breach_prob(SpanSd(3.0), EffectSize(0.2), 400).expect("br");
            println!("{{\"fixed_n_02\":{n02},\"mde_100\":{m100:.6},\"q8_wealth\":{q8:.6},\"breach_400\":{br:.6}}}");
        }
        "short_lane_226" => {
            let err = admit_detailed(&PowerAdmission {
                raw_n: 300,
                n_req: Some(546),
                n_eff: 600.0,
                last_cut: ForestTime::from_micros(1_767_225_600_000_000),
                rate_per_year: Ratio::new(290, 1).expect("r"),
            })
            .expect_err("226");
            println!(
                "{{\"code\":{},\"exit\":{},\"what\":\"{}\",\"fix_hint\":\"{}\"}}",
                err.refusal.code().0,
                err.refusal.exit().0,
                err.what,
                err.fix_hint
            );
        }
        "hand_set_232" => {
            let dir = mk_scratch("232");
            let mut reg = FcstRegistry::open(&dir, real_world(), writable_opts()).expect("open");
            let st = study_rec(&s, TestRegime::FixedN, StudyPurpose::Calibration);
            let h0 = reg.expected_head().expect("h0");
            let (st_id, _) = reg.commit_study(&st, human(), h0).expect("study");
            let inp = make_inputs(st_id, &s, TestRegime::FixedN, StudyPurpose::Calibration, vec![cov(2000, 20, 1584.0), wid(2000, 20, 495.0)]);
            let h1 = reg.expected_head().expect("h1");
            commit_certificate(&mut reg, &inp, &[], human(), h1).expect("commit");
            let wrong: BTreeSet<Digest32> = [Digest32([0x99; 32])].into_iter().collect();
            let tc = load_verified_certificates(&reg, &s, Some(&wrong)).expect_err("232");
            println!(
                "{{\"flag_code\":{},\"elig_code\":{},\"tampered_code\":{}}}",
                reject_hand_entered_flag(&CalibrationFlag::Uncalibrated).code().0,
                reject_hand_entered_eligibility(true).code().0,
                tc.code().0
            );
        }
        "anytime_fixed_n_230" => {
            let mut inp = make_inputs(sid, &s, TestRegime::AnytimeValid, StudyPurpose::Calibration, vec![cov(2000, 20, 1584.0), wid(2000, 20, 495.0)]);
            inp.repeated_looks = 4;
            let e230 = evaluate(&inp).expect_err("230");
            inp.design = CertDesign::HoeffdingFixedN { looks_allocated: Some(4) };
            let ok = matches!(evaluate(&inp).expect("alloc"), CertOutcome::Issued(_));
            println!("{{\"code\":{},\"exit\":{},\"allocated_ok\":{ok}}}", e230.code().0, e230.exit().0);
        }
        "validation_only_181" => {
            let inp = make_inputs(sid, &s, TestRegime::FixedN, StudyPurpose::ValidationOnly, vec![]);
            let err = evaluate(&inp).expect_err("181");
            println!(
                "{{\"exit\":{},\"ref181\":{}}}",
                err.exit().0,
                err.where_().as_str().contains("ref181")
            );
        }
        "five_cert_fixtures" => {
            let pos = evaluate(&make_inputs(sid, &s, TestRegime::FixedN, StudyPurpose::Calibration, vec![cov(2000, 20, 1584.0), wid(2000, 20, 495.0)])).expect("pos");
            let und = evaluate(&make_inputs(sid, &s, TestRegime::FixedN, StudyPurpose::Calibration, vec![cov(2000, 20, 1148.0), wid(2000, 20, 495.0)])).expect("und");
            let qui = evaluate(&make_inputs(sid, &s, TestRegime::FixedN, StudyPurpose::Calibration, vec![cov(24, 0, 19.0), wid(24, 0, 6.0)])).expect("qui");
            let mut oc = cov(2000, 0, 1940.0);
            oc.acceptable = band(75, 100);
            let ovr = evaluate(&make_inputs(sid, &s, TestRegime::FixedN, StudyPurpose::Calibration, vec![oc, wid(2000, 0, 1500.0)])).expect("ovr");
            let sub = evaluate(&make_inputs(sid, &s, TestRegime::FixedN, StudyPurpose::Calibration, vec![cov(2000, 20, 1584.0), subg(2000, 20, 1100.0)])).expect("sub");
            println!(
                "{{\"positive\":\"{}\",\"under\":\"{}\",\"quiet\":\"{}\",\"over\":\"{}\",\"subgroup\":\"{}\"}}",
                outcome_name(&pos),
                outcome_name(&und),
                outcome_name(&qui),
                outcome_name(&ovr),
                outcome_name(&sub)
            );
        }
        "suspension" => {
            let dir = mk_scratch("susp");
            let mut reg = FcstRegistry::open(&dir, real_world(), writable_opts()).expect("open");
            let st = study_rec(&s, TestRegime::FixedN, StudyPurpose::Calibration);
            let h0 = reg.expected_head().expect("h0");
            let (st_id, _) = reg.commit_study(&st, human(), h0).expect("study");
            let inp = make_inputs(st_id, &s, TestRegime::FixedN, StudyPurpose::Calibration, vec![cov(2000, 20, 1584.0), wid(2000, 20, 495.0)]);
            let pr = ProspectiveCheckRow {
                forecast_id: ForecastId(Digest32([1; 32])),
                world: real_world(),
                rule: RegistrationRule::Strict,
                window: Interval::new(ts_days(100), ts_days(200)).expect("iv"),
                receipt_at: bounds(10, 20),
                outcome_available: bounds(250, 260),
            };
            let h1 = reg.expected_head().expect("h1");
            let (out, meta) = commit_certificate(&mut reg, &inp, &[pr], human(), h1).expect("commit");
            let CertOutcome::Issued(cert) = out else {
                eprintln!("expected Issued");
                std::process::exit(1);
            };
            let (_, cdig) = meta.expect("meta");
            let scope = cal_cert_scope(&cert).expect("scope").digest();
            let good: BTreeSet<Digest32> = [cdig].into_iter().collect();

            let count_wt = |ev: &[fforest_claim::claim::assess::CalibrationEvidence]| {
                ev.iter().filter(|e| e.kind() == CalibEvidenceKind::WithinToleranceCert).count()
            };
            let active = count_wt(&calibration_evidence(&reg, &s, scope, ts_days(400), &SuspensionContext::default(), Some(&good)).expect("act"));
            let diag = count_wt(&calibration_evidence(&reg, &s, scope, ts_days(400), &SuspensionContext { investigations: None, certifying_alarm_active: false, diagnostic_alarm_active: true }, Some(&good)).expect("diag"));
            let alarm = count_wt(&calibration_evidence(&reg, &s, scope, ts_days(400), &SuspensionContext { investigations: None, certifying_alarm_active: true, diagnostic_alarm_active: false }, Some(&good)).expect("alarm"));

            let inv_dir = mk_scratch("susp_inv");
            let mut inv = InvestigationStore::open(&inv_dir, sim_world(), writable_opts()).expect("inv");
            let ih = inv.fcst_expected_head().expect("ih");
            inv.commit_alarms(Digest32([0x44; 32]), &[AlarmCandidate { key: MonitorKey { segment: s.clone(), monitor: MonitorKind::Coverage, epoch: 0 }, basis: NullBasis::ConditionalMoments, e: 120.0, threshold: 100.0 }], &agent(), ih, ts_days(400)).expect("ca");
            let open_case = count_wt(&calibration_evidence(&reg, &s, scope, ts_days(400), &SuspensionContext { investigations: Some(&inv), certifying_alarm_active: false, diagnostic_alarm_active: false }, Some(&good)).expect("oc"));
            let expired = count_wt(&calibration_evidence(&reg, &s, scope, ts_days(455), &SuspensionContext::default(), Some(&good)).expect("exp"));
            println!("{{\"active\":{active},\"diagnostic_keeps\":{diag},\"alarm_suspends\":{alarm},\"open_case_suspends\":{open_case},\"expired\":{expired}}}");
        }
        other => {
            eprintln!("unknown power_probe step `{other}`");
            std::process::exit(2);
        }
    }
}
