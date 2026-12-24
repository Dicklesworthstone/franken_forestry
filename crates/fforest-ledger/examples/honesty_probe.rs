//! §10.7 `BD-286` end-to-end honesty-loop E2E probe invoked by `e2e/wp08_honesty_loop.sh`.

use fforest_claim::claim::assess::StateFacts;
use fforest_claim::claim::interval::IntervalEnds;
use fforest_claim::claim::provenance::ProvenanceNode;
use fforest_claim::claim::representation::Representation;
use fforest_claim::claim::support::{Additivity, SpatialSupport, Support, TemporalSupport};
use fforest_claim::claim::{Claim, ClaimDraft, EpistemicStatus, TransformCap};
use fforest_claim::measurand::MeasurandFamily;
use fforest_core::authz::Label;
use fforest_core::data_contract::{LicenceTier, OutcomeVintageRule, RowState};
use fforest_core::ids::{
    Anchor, BaselineId, CELL_CLAIM, ClaimId, Digest32, ForecastId, ForecastRef, LaneId,
    MethodEditionId, PersonId, PolicyDigest, Principal, QuestionId, RegionId, ResolverId, RoleId,
    SessionId, Sha256, SnapshotId, SubjectRef, TenantId, Url, WorldKind,
};
use fforest_core::kernelctl::DeterminismClass;
use fforest_core::snapshot::DocRef;
use fforest_core::time::{Days, ForestTime, RecordRef, TemporalStamp, TimeBounds, TimeEvidence, TimeInterval, TimeSource};
use fforest_core::units::{
    BasisSet, DistSpec, EvidenceClass, ExactQty, FamilyKind, Interval, MeasUnit, MeasurandId,
    QtySpec, QuantityKind, Ratio, ValidityBox,
};
use fforest_ledger::forecast_registry::FcstRegistry;
use fforest_ledger::forecast_registry::honesty::{
    HonestyLoopRequest, SuspensionContext, commit_certificate, is_validated_color, run_honesty_loop,
};
use fforest_ledger::forecast_registry::settle::commit_settlement;
use fforest_ledger::ledger::store::{StorageModel, StoreOptions};
use fforest_verify::forecast::calcert::{
    CertDesign, CertInputs, CertOutcome, MetricObservation, MissingnessRule, cal_cert_scope,
};
use fforest_verify::forecast::honesty::{
    CrossingView, CumulativeLoss, DiscoveryWeight, EValue, Exclusion, LearningRate, SignDesign,
    SignEFactor, discovery_weight, exclusion, lint_skill_wording_text, render_skill, weights,
};
use fforest_verify::forecast::investigation::{AlarmCandidate, MonitorKey};
use fforest_verify::forecast::settle::{
    MonitorSet, SlotInput, SlotState, StudyView, settle_unit,
};
use fforest_verify::forecast::{
    CorrectionTag, ForecasterIdentity, MetricStatistic, SegmentKey, StudyPurpose, StudyRecord,
    TestRegime, UpdateDesign,
};
use fforest_verify::monitors::forestry::{
    MonitorKind, NullBasis, NullContract, PairwiseRace, ProofAdmission,
};
use fforest_verify::monitors::seqpit::UpdateUnit;
use fforest_verify::scores::{LossSpan, RaceEstimand, ScoringRule, SlotWeights, Span};
use std::collections::BTreeSet;
use std::path::PathBuf;

fn writable_opts() -> StoreOptions {
    let evidence = Digest32::derive("BD-286/probe/storage", b"ext4-or-apfs");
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
        program: "honesty-probe".into(),
        model: "m1".into(),
        version: "1".into(),
        session: SessionId::new("s-286").expect("s"),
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

fn study(s: &SegmentKey, purpose: StudyPurpose) -> StudyRecord {
    StudyRecord {
        version: 1,
        lane: s.lane.clone(),
        calendar: vec![ts_days(90), ts_days(180)],
        roster: vec![
            (ts_days(90), QuestionId(Digest32([1; 32]))),
            (ts_days(180), QuestionId(Digest32([2; 32]))),
        ],
        design: UpdateDesign::QuarterMerge,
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
        regime: TestRegime::FixedN,
        clusters: vec![("c1".into(), 2)],
        hindcast_weight: Ratio::new(1, 2).expect("half"),
        tolerances: vec![],
        power: None,
        purpose,
    }
}

fn make_claim(s: &SegmentKey, scope: Digest32) -> Claim {
    let transform = Digest32::derive("BD-286/probe-claim", b"v1");
    let docs = vec![DocRef::ReferenceOnly {
        locator: Url::parse("urn:fforest:claim:probe286").expect("u"),
        sha256: Sha256([0x33; 32]),
        licence: LicenceTier::T1PublicDomain,
    }];
    let (prov, prov_spill) = ProvenanceNode::from_edges(vec![], transform, vec![], docs).expect("p").into_parts();
    Claim::new(
        ClaimDraft {
            world: real_world(),
            subject: SubjectRef(scope),
            measurand: s.estimand.clone(),
            family: MeasurandFamily::World,
            qty: QtySpec {
                unit: MeasUnit(0),
                bases: s.estimand.bases.clone(),
                scale: Some(2),
            },
            support: Support {
                landbase: None,
                space: SpatialSupport::Region(s.region.clone()),
                time: TemporalSupport::Span(Interval::new(ts_days(365), ts_days(455)).expect("iv")),
                cluster: None,
            },
            additivity: Additivity::NonAdditive { rule: None },
            repr: Representation::Closed(DistSpec::Normal { mu: 25.0, sd: 2.0 }),
            epistemic: EpistemicStatus::KnownKnown,
            absence: None,
            uu: None,
            validity: ValidityBox::new(vec![]).expect("vb"),
            provenance: prov,
            provenance_spill: prov_spill,
            confidentiality: Label::public(),
            origin: human(),
            forecast: Some(ForecastRef(scope)),
            time: TemporalStamp {
                valid: Interval::new(ts_days(365), ts_days(455)).expect("iv"),
                collected: None,
                available: bounds(360, 360),
                recorded: RecordRef { cell: CELL_CLAIM, seq: 1, at: bounds(360, 360) },
                vintage: None,
            },
            determinism: DeterminismClass::Exact,
            supersedes: None,
        },
        &[],
        TransformCap::leaf(transform, EvidenceClass::ModelledUncalibrated, false),
    )
    .expect("claim")
}

fn facts() -> StateFacts {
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

fn mk_scratch(tag: &str) -> PathBuf {
    let base = std::env::current_dir()
        .map(|d| d.join("target/wp08-tests"))
        .unwrap_or_else(|_| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/wp08-tests"));
    let p = base.join(format!("ff-honesty-probe-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&p);
    std::fs::create_dir_all(&p).expect("mkdir");
    p
}

fn main() {
    let step = std::env::args().nth(1).unwrap_or_default();
    let s = seg();

    match step.as_str() {
        "weights_and_hindcast" => {
            let half = Ratio::new(1, 2).expect("half");
            let w = weights(
                &[half, half],
                &[CumulativeLoss(2.0), CumulativeLoss(0.0)],
                LearningRate(1.0),
            )
            .expect("w");
            let w_long = weights(
                &[half, half],
                &[CumulativeLoss(50_000.0), CumulativeLoss(0.0)],
                LearningRate(1.0),
            )
            .expect("wl");
            let w_hc = discovery_weight(DiscoveryWeight(w[0]), half).expect("hc");
            println!(
                "{{\"w0\":{:.6},\"hindcast_lowers\":{},\"never_zero\":{}}}",
                w[0],
                w_hc < w[0] && w_hc > 0.0,
                w_long[0] > 0.0
            );
        }
        "sign_skip_248" => {
            let err = SignEFactor::new(SignDesign::UnconditionalExplicit {
                factors: [
                    Ratio::new(1, 10).expect("1/10"),
                    Ratio::new(19, 10).expect("19/10"),
                    Ratio::ONE,
                ],
                p0: [
                    Ratio::ZERO,
                    Ratio::new(2, 5).expect("2/5"),
                    Ratio::new(3, 5).expect("3/5"),
                ],
            })
            .expect_err("248");
            let ref248 = err.to_refusal();
            let conf = match exclusion(false, EValue(200.0), 1, 8) {
                Exclusion::Ambiguity { .. } => "Ambiguity",
                _ => "Other",
            };
            println!(
                "{{\"code\":{},\"exit\":{},\"expectation\":\"{}\",\"confounded\":\"{conf}\"}}",
                ref248.code().0,
                ref248.exit().0,
                err.expectation
            );
        }
        "skill_wording_226" => {
            let cv = CrossingView {
                procedure: "proc-v1".into(),
                lane: s.lane,
                baseline: BaselineId::new("bl-persist").expect("bl"),
                e_value: 125.0,
                threshold: 100.0,
                registered_null: "FMT-NULL-1:H0".into(),
                bound_estimand: RaceEstimand::WeightedSlotNormalized,
                update_units: 24,
                resolutions: 144,
                observed_delta: 0.495_495,
                crossed: true,
            };
            let raw_err = render_skill(&cv, RaceEstimand::WeightedRawScore).expect_err("226");
            let other_err = lint_skill_wording_text("report", "Model beats baseline").expect_err("226");
            let norm_ok = render_skill(&cv, RaceEstimand::WeightedSlotNormalized).is_ok();
            println!(
                "{{\"raw_refused\":{},\"other_refused\":{},\"normalized_ok\":{norm_ok}}}",
                raw_err.code().0,
                other_err.code().0
            );
        }
        "validated_color_scope" | "authority_evidence_loop" => {
            let dir = mk_scratch(&step);
            let mut reg = FcstRegistry::open(&dir, real_world(), writable_opts()).expect("open");
            let st = study(&s, StudyPurpose::Calibration);
            let h0 = reg.expected_head().expect("h0");
            let (st_id, _) = reg.commit_study(&st, human(), h0).expect("study");

            // Commit one settlement receipt (BD-285)
            let c = NullContract {
                monitor: MonitorKind::Race,
                basis: NullBasis::ConditionalMoments,
                order_and_scope: Digest32([0x10; 32]),
                filtration: Digest32([0x11; 32]),
                predictable_bets: Digest32([0x12; 32]),
                moment_or_exchangeability: Digest32([0x13; 32]),
                missingness: Digest32([0x14; 32]),
                randomization: Digest32([0x15; 32]),
                dependence: Digest32([0x16; 32]),
                validity_review: Some(DocRef::ReferenceOnly {
                    locator: Url::parse("urn:fforest:review:probe286").expect("u"),
                    sha256: Sha256([0x77; 32]),
                    licence: LicenceTier::T1PublicDomain,
                }),
                alpha: Some(Ratio::new(1, 40).expect("a")),
            };
            let adm = ProofAdmission::ReviewedConditionalMoments { contract: c.digest().expect("d") };
            let race = PairwiseRace::new(c, RaceEstimand::WeightedRawScore, adm).expect("r");
            let mut mons = MonitorSet::new(MonitorKey { segment: s.clone(), monitor: MonitorKind::Race, epoch: 0 }, race);
            let view = StudyView {
                record: st,
                record_digest: Digest32([0x90; 32]),
                segment: s.clone(),
                slots: vec![],
                null: Digest32([0x91; 32]),
                null_basis: NullBasis::ConditionalMoments,
                width: Some(100.0),
            };
            let r0 = settle_unit(
                &view,
                &UpdateUnit { ordinal: 0, cut: ts_days(90), snapshots: vec![SnapshotId(Digest32([1; 32]))] },
                &[SlotInput {
                    forecast: ForecastId(Digest32([1; 32])),
                    state: SlotState::Resolved { resolution: ClaimId(Digest32([1; 32])) },
                    base_loss: Some(Ratio::new(4, 5).expect("4/5")),
                    cand_loss: Some(Ratio::new(1, 5).expect("1/5")),
                    span: Ratio::new(5, 1).expect("5"),
                    weight: Ratio::ONE,
                    coverage_obs: None,
                    pit: None,
                }],
                &mut mons,
                &[],
            )
            .expect("r0");
            let h1 = reg.expected_head().expect("h1");
            commit_settlement(&mut reg, &r0, &[], None, Some(agent()), h1).expect("csettle");

            // Commit a verified FMT-CALCERT-1 certificate (BD-283)
            let band = |lo: i128, hi: i128| IntervalEnds::Closed {
                lo: ExactQty::new(lo, 2, MeasUnit(0)),
                hi: ExactQty::new(hi, 2, MeasUnit(0)),
            };
            let cin = CertInputs {
                study: st_id,
                purpose: StudyPurpose::Calibration,
                regime: TestRegime::FixedN,
                segment: s.clone(),
                anchor: Anchor::new(vec![]).expect("a"),
                population: Digest32([0x22; 32]),
                period: TimeInterval::new(ts_days(0), ts_days(365)).expect("p"),
                horizon: TimeInterval::new(ts_days(365), ts_days(455)).expect("h"),
                alpha: Ratio::new(1, 20).expect("a"),
                design: CertDesign::HoeffdingFixedN { looks_allocated: None },
                missingness_rule: MissingnessRule::WorstCaseBounds,
                bounded_domain: true,
                repeated_looks: 1,
                observations: vec![
                    MetricObservation {
                        statistic: MetricStatistic::Coverage { level: Ratio::new(4, 5).expect("4/5") },
                        acceptable: band(75, 85),
                        total_units: 2000,
                        missing_units: 20,
                        resolved_sum: 1584.0,
                        target: Digest32([0xA1; 32]),
                        conditioning: Digest32([0xB1; 32]),
                    },
                    MetricObservation {
                        statistic: MetricStatistic::NormalizedWidth,
                        acceptable: band(10, 40),
                        total_units: 2000,
                        missing_units: 20,
                        resolved_sum: 495.0,
                        target: Digest32([0xA2; 32]),
                        conditioning: Digest32([0xB2; 32]),
                    },
                ],
            };
            let h2 = reg.expected_head().expect("h2");
            let (out, meta) = commit_certificate(&mut reg, &cin, &[], human(), h2).expect("ccert");
            let CertOutcome::Issued(cert) = out else {
                eprintln!("expected Issued");
                std::process::exit(1);
            };
            let (_, cdig) = meta.expect("meta");
            let scope = cal_cert_scope(&cert).expect("sc").digest();
            let good: BTreeSet<Digest32> = [cdig].into_iter().collect();
            let f = facts();
            let half = Ratio::new(1, 2).expect("half");
            let claim_ok = make_claim(&s, scope);

            let reg_p = agent();
            if step == "validated_color_scope" {
                let r_ok = run_honesty_loop(
                    &reg,
                    &HonestyLoopRequest {
                        study_id: st_id,
                        segment: &s,
                        claim: &claim_ok,
                        claim_scope: scope,
                        as_of: ts_days(400),
                        policy: PolicyDigest(Digest32([0xEE; 32])),
                        facts: &f,
                        member_prior_weights: &[half, half],
                        member_cum_losses: &[2.0, 0.0],
                        eta: 1.0,
                        hindcast_only: false,
                        causal_identified: true,
                        sign_e: 25.0,
                        sign_k: 1,
                        sign_informative: 5,
                        crossing_view: None,
                        alarm_settlement: Digest32([0x33; 32]),
                        alarm_registrar: &reg_p,
                        alarm_candidates: &[],
                        suspension: &SuspensionContext::default(),
                        expected_cert_digests: Some(&good),
                    },
                )
                .expect("ok");
                let claim_bad = make_claim(&s, Digest32([0xDE; 32]));
                let r_bad = run_honesty_loop(
                    &reg,
                    &HonestyLoopRequest {
                        study_id: st_id,
                        segment: &s,
                        claim: &claim_bad,
                        claim_scope: Digest32([0xDE; 32]),
                        as_of: ts_days(400),
                        policy: PolicyDigest(Digest32([0xEE; 32])),
                        facts: &f,
                        member_prior_weights: &[half, half],
                        member_cum_losses: &[2.0, 0.0],
                        eta: 1.0,
                        hindcast_only: false,
                        causal_identified: true,
                        sign_e: 25.0,
                        sign_k: 1,
                        sign_informative: 5,
                        crossing_view: None,
                        alarm_settlement: Digest32([0x33; 32]),
                        alarm_registrar: &reg_p,
                        alarm_candidates: &[],
                        suspension: &SuspensionContext::default(),
                        expected_cert_digests: Some(&good),
                    },
                )
                .expect("bad");
                let r_susp = run_honesty_loop(
                    &reg,
                    &HonestyLoopRequest {
                        study_id: st_id,
                        segment: &s,
                        claim: &claim_ok,
                        claim_scope: scope,
                        as_of: ts_days(400),
                        policy: PolicyDigest(Digest32([0xEE; 32])),
                        facts: &f,
                        member_prior_weights: &[half, half],
                        member_cum_losses: &[2.0, 0.0],
                        eta: 1.0,
                        hindcast_only: false,
                        causal_identified: true,
                        sign_e: 25.0,
                        sign_k: 1,
                        sign_informative: 5,
                        crossing_view: None,
                        alarm_settlement: Digest32([0x33; 32]),
                        alarm_registrar: &reg_p,
                        alarm_candidates: &[],
                        suspension: &SuspensionContext {
                            investigations: None,
                            certifying_alarm_active: true,
                            diagnostic_alarm_active: false,
                        },
                        expected_cert_digests: Some(&good),
                    },
                )
                .expect("susp");
                println!(
                    "{{\"matched_validated\":{},\"mismatched_validated\":{},\"suspended_validated\":{}}}",
                    is_validated_color(&r_ok.assessment),
                    is_validated_color(&r_bad.assessment),
                    is_validated_color(&r_susp.assessment)
                );
            } else {
                let r_loop = run_honesty_loop(
                    &reg,
                    &HonestyLoopRequest {
                        study_id: st_id,
                        segment: &s,
                        claim: &claim_ok,
                        claim_scope: scope,
                        as_of: ts_days(400),
                        policy: PolicyDigest(Digest32([0xEE; 32])),
                        facts: &f,
                        member_prior_weights: &[half, half],
                        member_cum_losses: &[2.0, 0.0],
                        eta: 1.0,
                        hindcast_only: false,
                        causal_identified: true,
                        sign_e: 25.0,
                        sign_k: 1,
                        sign_informative: 5,
                        crossing_view: None,
                        alarm_settlement: Digest32([0x33; 32]),
                        alarm_registrar: &reg_p,
                        alarm_candidates: &[AlarmCandidate {
                            key: MonitorKey { segment: s.clone(), monitor: MonitorKind::Coverage, epoch: 0 },
                            basis: NullBasis::ConditionalMoments,
                            e: 110.0,
                            threshold: 100.0,
                        }],
                        suspension: &SuspensionContext::default(),
                        expected_cert_digests: Some(&good),
                    },
                )
                .expect("loop");
                println!(
                    "{{\"settled_units\":{},\"active_certs\":{},\"alarms_scanned\":{}}}",
                    r_loop.authority.settled_units,
                    r_loop.authority.active_certificates.len(),
                    r_loop.new_alarms.len()
                );
            }
        }
        "validation_only_181" => {
            let dir = mk_scratch("vo181");
            let mut reg = FcstRegistry::open(&dir, real_world(), writable_opts()).expect("open");
            let st = study(&s, StudyPurpose::ValidationOnly);
            let h0 = reg.expected_head().expect("h0");
            let (st_id, _) = reg.commit_study(&st, human(), h0).expect("study");
            let claim = make_claim(&s, Digest32([0x55; 32]));
            let f = facts();
            let half = Ratio::new(1, 2).expect("half");
            let reg_p = agent();
            let err = run_honesty_loop(
                &reg,
                &HonestyLoopRequest {
                    study_id: st_id,
                    segment: &s,
                    claim: &claim,
                    claim_scope: Digest32([0x55; 32]),
                    as_of: ts_days(400),
                    policy: PolicyDigest(Digest32([0xEE; 32])),
                    facts: &f,
                    member_prior_weights: &[half, half],
                    member_cum_losses: &[2.0, 0.0],
                    eta: 1.0,
                    hindcast_only: false,
                    causal_identified: true,
                    sign_e: 25.0,
                    sign_k: 1,
                    sign_informative: 5,
                    crossing_view: None,
                    alarm_settlement: Digest32([0x33; 32]),
                    alarm_registrar: &reg_p,
                    alarm_candidates: &[],
                    suspension: &SuspensionContext::default(),
                    expected_cert_digests: None,
                },
            )
            .expect_err("181");
            println!(
                "{{\"exit\":{},\"ref181\":{}}}",
                err.exit().0,
                err.where_().as_str().contains("ref181")
            );
        }
        other => {
            eprintln!("unknown honesty_probe step `{other}`");
            std::process::exit(2);
        }
    }
}
