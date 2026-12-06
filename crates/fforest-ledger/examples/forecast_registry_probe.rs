#![forbid(unsafe_code)]
//! BD-277 E2E probe (`e2e/wp08_forecast_record.sh`): exercises `FMT-FCST-1/2`, `FMT-STUDY-1`,
//! and `fforest_ledger::forecast_registry` (`FcstRegistry`).

use fforest_claim::claim::interval::IntervalEnds;
use fforest_claim::claim::representation::Representation;
use fforest_claim::claim::support::{SpatialSupport, Support, TemporalSupport};
use fforest_core::data_contract::{
    Cadence, OutcomeVintageRule, ResolverSourceSpec,
};
use fforest_core::ids::{
    BaselineId, Digest32, InputManifestDigest, LaneId, MethodEditionId, ModelId, PersonId,
    Principal, ProjectionPolicyId, QuestionId, RegionId, ResolverId, RoleId, SemVer, SeriesId,
    SessionId, SourceId,
};
use fforest_core::refusal::Refusal;
use fforest_core::time::{
    CivilDate, Days, ForestTime, TimeBounds, TimeEvidence, TimeInterval, TimeSource,
};
use fforest_core::units::{
    BasisSet, DistSpec, ExactQty, FamilyKind, Interval, MeasUnit, MeasurandId, QuantityKind, Ratio,
};
use fforest_ledger::cas::CasStore;
use fforest_ledger::forecast_registry::baselines::build_persistence_dirac;
use fforest_ledger::forecast_registry::{FcstRegistry, RegistrationBatch};
use fforest_ledger::ledger::store::{StorageModel, StoreOptions};
use fforest_verify::forecast::{
    CorrectionTag, ForecastRecord, ForecastRecordSansWorld, ForecasterIdentity, MetricStatistic,
    Question, RegistrationRule, SegmentKey, StudyPurpose, StudyRecord, TestRegime, UpdateDesign,
    decode_v2, decode_without_world, encode_v2, encode_without_world, forecast_id,
    public_real_world, question_id,
};
use fforest_verify::scores::{LossSpan, ScoringRule, SlotWeights, Span};
use std::collections::BTreeMap;
use std::path::Path;

const EXT4_EVIDENCE: Digest32 = Digest32([0xE4; 32]);

fn d(b: u8) -> Digest32 {
    Digest32([b; 32])
}

fn ts(y: i32, m: u8, day: u8) -> ForestTime {
    ForestTime::from_civil(CivilDate::new(y, m, day).unwrap(), 0).unwrap()
}

fn bounds(t: ForestTime) -> TimeBounds {
    TimeBounds::new(
        t,
        t,
        TimeEvidence {
            source: TimeSource::HostClock,
            receipt: None,
        },
    )
    .unwrap()
}

fn open_reg(dir: &Path) -> FcstRegistry {
    let _ = std::fs::remove_dir_all(dir);
    std::fs::create_dir_all(dir).unwrap();
    let opts = StoreOptions {
        storage_model: StorageModel::RecordedExt4LinuxX86_64 {
            evidence: EXT4_EVIDENCE,
        },
        ..StoreOptions::default()
    };
    let mut reg = FcstRegistry::open(dir, public_real_world(), opts).unwrap();
    reg.set_ledger_clock(bounds(ts(2025, 12, 1)));
    reg.register_resolver(ResolverSourceSpec {
        source_key: "tx.tfs.ttpt".into(),
        stream_id: "tx.ttpt.pine_saw".into(),
        region_domain: "tx-east".into(),
        cluster_unit: "release_epoch".into(),
        unit_basis: "USD/green_short_ton".into(),
        outcome_vintage_rule: OutcomeVintageRule::FirstPublicationHashed,
        expected_lag_days: (46, 72),
        cadence: Cadence::Bimonthly,
        prior_rho: Some((0.05, 0.25)),
    })
    .unwrap();
    reg
}

fn sample_measurand() -> MeasurandId {
    MeasurandId::new(
        QuantityKind::Price,
        MethodEditionId::new("ttpt-pine-saw-v1").unwrap(),
        BasisSet::new(),
    )
    .unwrap()
}

fn sample_question(tag: &str) -> Question {
    Question {
        source: SourceId("tx.tfs.ttpt".into()),
        series: SeriesId(format!("pine-saw-{tag}")),
        target: TimeInterval::new(ts(2026, 1, 1), ts(2026, 3, 1)).unwrap(),
    }
}

fn sample_study(qids: Vec<QuestionId>) -> StudyRecord {
    let cal: Vec<ForestTime> = qids
        .iter()
        .enumerate()
        .map(|(i, _)| ts(2026, (i as u8) + 1, 15))
        .collect();
    let roster: Vec<(ForestTime, QuestionId)> = cal.iter().copied().zip(qids).collect();
    StudyRecord {
        version: 1,
        lane: LaneId::new("tx.ttpt.pine_saw").unwrap(),
        calendar: cal,
        roster,
        design: UpdateDesign::QuarterMerge,
        estimand: sample_measurand(),
        support: Support {
            landbase: None,
            space: SpatialSupport::Region(RegionId::new("tx-east").unwrap()),
            time: TemporalSupport::Atemporal,
            cluster: None,
        },
        family: FamilyKind::World,
        region: RegionId::new("tx-east").unwrap(),
        horizon: Days(60),
        resolver: ResolverId("tx.ttpt.pine_saw".into()),
        vintage: OutcomeVintageRule::FirstPublicationHashed,
        scoring: ScoringRule::Crps {
            span: Span::Constant(LossSpan::from_ratio(Ratio::new(20, 1).unwrap()).unwrap()),
            weights: SlotWeights::Equal,
        },
        domain: Some(Interval::new(0.0, 100.0).unwrap()),
        regime: TestRegime::AnytimeValid,
        clusters: vec![("release_epoch".into(), 2)],
        hindcast_weight: Ratio::ONE,
        tolerances: vec![(
            MetricStatistic::Coverage {
                level: Ratio::new(95, 100).unwrap(),
            },
            IntervalEnds::Closed {
                lo: ExactQty {
                    mantissa: 90,
                    scale: 2,
                    unit: MeasUnit(21),
                },
                hi: ExactQty {
                    mantissa: 100,
                    scale: 2,
                    unit: MeasUnit(21),
                },
            },
        )],
        power: None,
        purpose: StudyPurpose::Calibration,
    }
}

fn make_record(
    q: &Question,
    author: Principal,
    dist: Representation,
    baselines: Vec<fforest_core::ids::ForecastId>,
) -> ForecastRecord {
    let fi = ForecasterIdentity::new(d(1), d(2), d(3), d(4), d(5), d(6));
    ForecastRecord {
        question: question_id(q),
        estimand: sample_measurand(),
        support: Support {
            landbase: None,
            space: SpatialSupport::Region(RegionId::new("tx-east").unwrap()),
            time: TemporalSupport::Span(q.target_window()),
            cluster: None,
        },
        dist,
        info_set: InputManifestDigest(d(0x22)),
        rule: RegistrationRule::Strict,
        resolver: ResolverId("tx.ttpt.pine_saw".into()),
        vintage: OutcomeVintageRule::FirstPublicationHashed,
        window: q.target_window(),
        scoring: ScoringRule::Crps {
            span: Span::Constant(LossSpan::from_ratio(Ratio::new(20, 1).unwrap()).unwrap()),
            weights: SlotWeights::Equal,
        },
        baselines,
        author,
        segment: SegmentKey::for_forecaster(
            FamilyKind::World,
            sample_measurand(),
            LaneId::new("tx.ttpt.pine_saw").unwrap(),
            RegionId::new("tx-east").unwrap(),
            Days(60),
            &fi,
            CorrectionTag::Raw,
        ),
        world: public_real_world(),
        lane: LaneId::new("tx.ttpt.pine_saw").unwrap(),
        status_p: None,
    }
}

fn human_owner() -> Principal {
    Principal::Human {
        person: PersonId("owner-1".into()),
        role: RoleId("owner".into()),
    }
}

fn agent_author() -> Principal {
    Principal::Agent {
        program: "codex".into(),
        model: "gpt-5".into(),
        version: "1.0.0".into(),
        session: SessionId("sess-bd277".into()),
    }
}

fn model_author() -> Principal {
    Principal::Model {
        id: ModelId("ttpt-v1".into()),
        version: SemVer {
            major: 1,
            minor: 0,
            patch: 0,
        },
    }
}

fn exit_refusal(r: Refusal) -> ! {
    eprintln!("{}: {:?}", r.code(), r.where_());
    std::process::exit(i32::from(r.exit().0));
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() != 3 {
        eprintln!("usage: forecast_registry_probe <step> <scratch_dir>");
        std::process::exit(2);
    }
    let step = args[1].as_str();
    let dir = Path::new(&args[2]).join(step);

    match step {
        "encode_golden" => {
            let q = sample_question("golden");
            let rec = make_record(
                &q,
                Principal::Baseline {
                    id: BaselineId::new("persistence").unwrap(),
                },
                Representation::Closed(DistSpec::Normal { mu: 32.5, sd: 4.0 }),
                vec![],
            );
            let b1 = encode_v2(&rec).unwrap();
            let b2 = encode_v2(&decode_v2(&b1).unwrap()).unwrap();
            assert_eq!(b1, b2);
            println!("digest={}", forecast_id(&b1).0.to_hex());
        }
        "bootchain_goldens" => {
            let q = sample_question("sans");
            let rec = make_record(
                &q,
                Principal::Baseline {
                    id: BaselineId::new("persistence").unwrap(),
                },
                Representation::Closed(DistSpec::Normal { mu: 32.5, sd: 4.0 }),
                vec![],
            );
            let sans = ForecastRecordSansWorld {
                question: rec.question,
                estimand: rec.estimand,
                support: rec.support,
                dist: rec.dist,
                info_set: rec.info_set,
                rule: rec.rule,
                resolver: rec.resolver,
                vintage: rec.vintage,
                window: rec.window,
                scoring: rec.scoring,
                baselines: rec.baselines.into_iter().map(|b| b.0).collect(),
                author: rec.author,
                segment: rec.segment,
                lane: rec.lane,
                status_p: rec.status_p,
            };
            let b1 = encode_without_world(&sans).unwrap();
            let b2 = encode_without_world(&decode_without_world(&b1).unwrap()).unwrap();
            assert_eq!(b1, b2);
            println!("sans_world_bytes={} (BD-116 external oracle pending WP-03)", b1.len());
        }
        "study_commit" => {
            let mut reg = open_reg(&dir);
            let q = sample_question("s1");
            let study = sample_study(vec![question_id(&q)]);
            let h = reg.expected_head().unwrap();
            let (sid, dig) = reg.commit_study(&study, human_owner(), h).unwrap();
            println!("study={} rec={}", sid.0.to_hex(), dig.to_hex());
        }
        "study_agent" => {
            let mut reg = open_reg(&dir);
            let q = sample_question("s1");
            let study = sample_study(vec![question_id(&q)]);
            let h = reg.expected_head().unwrap();
            match reg.commit_study(&study, agent_author(), h) {
                Ok(_) => std::process::exit(1),
                Err(r) => exit_refusal(r),
            }
        }
        "register_batch" => {
            let mut reg = open_reg(&dir);
            let q = sample_question("batch");
            let mut cas = CasStore::open(reg.base()).unwrap();
            let p_dirac = build_persistence_dirac(
                &mut cas,
                ExactQty {
                    mantissa: 32,
                    scale: 0,
                    unit: MeasUnit(1),
                },
                &q.source,
                "carry",
            )
            .unwrap();
            let b = make_record(
                &q,
                Principal::Baseline {
                    id: BaselineId::new("persistence").unwrap(),
                },
                Representation::Closed(p_dirac),
                vec![],
            );
            let bid = forecast_id(&encode_v2(&b).unwrap());
            let c1 = make_record(
                &q,
                agent_author(),
                Representation::Closed(DistSpec::Normal { mu: 33.0, sd: 3.0 }),
                vec![bid],
            );
            let c2 = make_record(
                &q,
                model_author(),
                Representation::Closed(DistSpec::Normal { mu: 34.0, sd: 2.5 }),
                vec![bid],
            );
            let mut questions = BTreeMap::new();
            questions.insert(question_id(&q), q);
            let h = reg.expected_head().unwrap();
            let ids = reg
                .register(
                    RegistrationBatch {
                        records: vec![b, c1, c2],
                        questions,
                    },
                    h,
                )
                .unwrap();
            assert_eq!(ids.len(), 3);
            println!("registered={}", ids.len());
        }
        "register_again" => {
            let mut reg = open_reg(&dir);
            let q = sample_question("idem");
            let b = make_record(
                &q,
                Principal::Baseline {
                    id: BaselineId::new("persistence").unwrap(),
                },
                Representation::Closed(DistSpec::Normal { mu: 32.0, sd: 4.0 }),
                vec![],
            );
            let bid = forecast_id(&encode_v2(&b).unwrap());
            let c = make_record(
                &q,
                agent_author(),
                Representation::Closed(DistSpec::Normal { mu: 33.0, sd: 3.0 }),
                vec![bid],
            );
            let mut questions = BTreeMap::new();
            questions.insert(question_id(&q), q);
            let batch = RegistrationBatch {
                records: vec![b, c],
                questions,
            };
            let h0 = reg.expected_head().unwrap();
            let ids1 = reg.register(batch.clone(), h0).unwrap();
            let h1 = reg.expected_head().unwrap();
            let ids2 = reg.register(batch, h1).unwrap();
            assert_eq!(ids1, ids2);
            assert_eq!(reg.expected_head().unwrap(), h1);
            println!("idempotent_ids={}", ids2.len());
        }
        "register_unrostered" => {
            let mut reg = open_reg(&dir);
            let q1 = sample_question("r1");
            let q2 = sample_question("r2");
            let study = sample_study(vec![question_id(&q1)]);
            let h = reg.expected_head().unwrap();
            let (_sid, _) = reg.commit_study(&study, human_owner(), h).unwrap();
            match reg.fill_from_study(
                &q2,
                Representation::Closed(DistSpec::Normal { mu: 32.0, sd: 4.0 }),
                RegistrationRule::Strict,
                vec![],
                Principal::Baseline {
                    id: BaselineId::new("persistence").unwrap(),
                },
                d(0x99),
                InputManifestDigest(d(0x22)),
                None,
            ) {
                Ok(_) => std::process::exit(1),
                Err(r) => exit_refusal(r),
            }
        }
        "amend" => {
            let mut reg = open_reg(&dir);
            let q = sample_question("amend");
            let b = make_record(
                &q,
                Principal::Baseline {
                    id: BaselineId::new("persistence").unwrap(),
                },
                Representation::Closed(DistSpec::Normal { mu: 32.0, sd: 4.0 }),
                vec![],
            );
            let mut questions = BTreeMap::new();
            questions.insert(question_id(&q), q);
            let h = reg.expected_head().unwrap();
            let ids = reg
                .register(
                    RegistrationBatch {
                        records: vec![b.clone()],
                        questions,
                    },
                    h,
                )
                .unwrap();
            let mut edited = b;
            edited.dist = Representation::Closed(DistSpec::Normal { mu: 40.0, sd: 4.0 });
            let edited_bytes = encode_v2(&edited).unwrap();
            let h2 = reg.expected_head().unwrap();
            match reg.amend_forecast(ids[0], &edited_bytes, h2) {
                Ok(_) => std::process::exit(1),
                Err(r) => exit_refusal(r),
            }
        }
        "projected" => {
            let mut reg = open_reg(&dir);
            let q = sample_question("proj");
            let b = make_record(
                &q,
                Principal::Baseline {
                    id: BaselineId::new("persistence").unwrap(),
                },
                Representation::Projected {
                    value: ExactQty {
                        mantissa: 32,
                        scale: 0,
                        unit: MeasUnit(1),
                    },
                    policy: ProjectionPolicyId(d(0x11)),
                },
                vec![],
            );
            let mut questions = BTreeMap::new();
            questions.insert(question_id(&q), q);
            let h = reg.expected_head().unwrap();
            match reg.register(
                RegistrationBatch {
                    records: vec![b],
                    questions,
                },
                h,
            ) {
                Ok(_) => std::process::exit(1),
                Err(r) => exit_refusal(r),
            }
        }
        "zero_scale" => {
            let mut reg = open_reg(&dir);
            let q = sample_question("zscale");
            let b = make_record(
                &q,
                Principal::Baseline {
                    id: BaselineId::new("persistence").unwrap(),
                },
                Representation::Closed(DistSpec::Normal { mu: 32.0, sd: 0.0 }),
                vec![],
            );
            let mut questions = BTreeMap::new();
            questions.insert(question_id(&q), q);
            let h = reg.expected_head().unwrap();
            match reg.register(
                RegistrationBatch {
                    records: vec![b],
                    questions,
                },
                h,
            ) {
                Ok(_) => std::process::exit(1),
                Err(r) => exit_refusal(r),
            }
        }
        "dirac" => {
            let mut reg = open_reg(&dir);
            let q = sample_question("dirac");
            let mut cas = CasStore::open(reg.base()).unwrap();
            let dirac = build_persistence_dirac(
                &mut cas,
                ExactQty {
                    mantissa: 32,
                    scale: 0,
                    unit: MeasUnit(1),
                },
                &q.source,
                "carry",
            )
            .unwrap();
            let b = make_record(
                &q,
                Principal::Baseline {
                    id: BaselineId::new("persistence").unwrap(),
                },
                Representation::Closed(dirac),
                vec![],
            );
            let mut questions = BTreeMap::new();
            questions.insert(question_id(&q), q);
            let h = reg.expected_head().unwrap();
            let ids = reg
                .register(
                    RegistrationBatch {
                        records: vec![b],
                        questions,
                    },
                    h,
                )
                .unwrap();
            println!("dirac_id={}", ids[0].0.to_hex());
        }
        other => {
            eprintln!("unknown step: {other}");
            std::process::exit(2);
        }
    }
}
