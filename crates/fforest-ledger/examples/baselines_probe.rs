#![forbid(unsafe_code)]
//! BD-279 E2E probe (`e2e/wp08_baselines.sh`): exercises ADR-FCST-01 / INV-FCST-4
//! same-transaction baselines, Dirac/Reference baselines, crash atomicity, and `paired_difference`.

use fforest_claim::claim::representation::Representation;
use fforest_claim::claim::support::{SpatialSupport, Support, TemporalSupport};
use fforest_core::data_contract::{Cadence, OutcomeVintageRule, ResolverSourceSpec};
use fforest_core::ids::{
    BaselineId, Digest32, InputManifestDigest, InstitutionId, LaneId, MethodEditionId, ModelId,
    Principal, RegionId, ResolverId, SemVer, SeriesId, SessionId, SourceId,
};
use fforest_core::refusal::Refusal;
use fforest_core::time::{
    CivilDate, Days, ForestTime, TimeBounds, TimeEvidence, TimeInterval, TimeSource,
};
use fforest_core::units::{
    BasisSet, DistSpec, ExactQty, FamilyKind, MeasUnit, MeasurandId, QuantityKind, Ratio,
};
use fforest_ledger::cas::CasStore;
use fforest_ledger::forecast_registry::baselines::{
    build_persistence_dirac, build_seasonal_naive_dirac, store_reference_basis,
};
use fforest_ledger::forecast_registry::{FcstRegistry, RegistrationBatch};
use fforest_ledger::ledger::store::{CommitPoint, StorageModel, StoreOptions};
use fforest_verify::forecast::{
    CorrectionTag, ForecastRecord, ForecasterIdentity, PairingObservation, Question,
    RegistrationRule, SegmentKey, encode_v2, forecast_id, paired_difference, public_real_world,
    question_id,
};
use fforest_verify::scores::{LossSpan, ScoreOutcome, ScoringRule, SlotWeights, Span};
use std::collections::BTreeMap;
use std::io;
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
        prior_rho: None,
    })
    .unwrap();
    reg
}

fn sample_q(tag: &str) -> Question {
    Question {
        source: SourceId("tx.tfs.ttpt".into()),
        series: SeriesId(format!("pine-saw-{tag}")),
        target: TimeInterval::new(ts(2026, 1, 1), ts(2026, 3, 1)).unwrap(),
    }
}

fn make_rec(
    q: &Question,
    author: Principal,
    dist: Representation,
    baselines: Vec<fforest_core::ids::ForecastId>,
) -> ForecastRecord {
    let m = MeasurandId::new(
        QuantityKind::Price,
        MethodEditionId::new("ttpt-pine-saw-v1").unwrap(),
        BasisSet::new(),
    )
    .unwrap();
    let fi = ForecasterIdentity::new(d(1), d(2), d(3), d(4), d(5), d(6));
    ForecastRecord {
        question: question_id(q),
        estimand: m.clone(),
        support: Support {
            landbase: None,
            space: SpatialSupport::Region(RegionId::new("tx-east").unwrap()),
            time: TemporalSupport::Span(q.target_window()),
            cluster: None,
        },
        dist,
        info_set: InputManifestDigest(d(0x33)),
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
            m,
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

fn agent_author() -> Principal {
    Principal::Agent {
        program: "codex".into(),
        model: "gpt-5".into(),
        version: "1.0.0".into(),
        session: SessionId("sess-bd279".into()),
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
        eprintln!("usage: baselines_probe <step> <scratch_dir>");
        std::process::exit(2);
    }
    let step = args[1].as_str();
    let dir = Path::new(&args[2]).join(step);

    match step {
        "missing" => {
            let mut reg = open_reg(&dir);
            let q = sample_q("missing");
            let c = make_rec(
                &q,
                agent_author(),
                Representation::Closed(DistSpec::Normal { mu: 32.0, sd: 4.0 }),
                vec![],
            );
            let mut questions = BTreeMap::new();
            questions.insert(question_id(&q), q);
            let h = reg.expected_head().unwrap();
            match reg.register(
                RegistrationBatch {
                    records: vec![c],
                    questions,
                },
                h,
            ) {
                Ok(_) => std::process::exit(1),
                Err(r) => exit_refusal(r),
            }
        }
        "persistence_dirac" => {
            let mut reg = open_reg(&dir);
            let q = sample_q("pers");
            let mut cas = CasStore::open(reg.base()).unwrap();
            let dirac = build_persistence_dirac(
                &mut cas,
                ExactQty {
                    mantissa: 32,
                    scale: 0,
                    unit: MeasUnit(1),
                },
                &q.source,
                "last-pub",
            )
            .unwrap();
            let b = make_rec(
                &q,
                Principal::Baseline {
                    id: BaselineId::new("persistence").unwrap(),
                },
                Representation::Closed(dirac),
                vec![],
            );
            let bid = forecast_id(&encode_v2(&b).unwrap());
            let c = make_rec(
                &q,
                agent_author(),
                Representation::Closed(DistSpec::Normal { mu: 33.0, sd: 3.0 }),
                vec![bid],
            );
            let mut questions = BTreeMap::new();
            questions.insert(question_id(&q), q);
            let h = reg.expected_head().unwrap();
            let ids = reg
                .register(
                    RegistrationBatch {
                        records: vec![b, c],
                        questions,
                    },
                    h,
                )
                .unwrap();
            assert_eq!(ids.len(), 2);
            println!("persistence_dirac=ok");
        }
        "reference_upset" => {
            let mut reg = open_reg(&dir);
            let q = sample_q("upset");
            let mut cas = CasStore::open(reg.base()).unwrap();
            let basis = store_reference_basis(&mut cas, "bc.bcts", "upset-lot-01").unwrap();
            let b = make_rec(
                &q,
                Principal::Reference {
                    institution: InstitutionId::new("bc.bcts").unwrap(),
                    series: SeriesId::new("upset").unwrap(),
                },
                Representation::Closed(DistSpec::Dirac {
                    at: ExactQty {
                        mantissa: 45,
                        scale: 0,
                        unit: MeasUnit(1),
                    },
                    basis,
                }),
                vec![],
            );
            let bid = forecast_id(&encode_v2(&b).unwrap());
            let c = make_rec(
                &q,
                model_author(),
                Representation::Closed(DistSpec::Normal { mu: 47.0, sd: 5.0 }),
                vec![bid],
            );
            let mut questions = BTreeMap::new();
            questions.insert(question_id(&q), q);
            let h = reg.expected_head().unwrap();
            let ids = reg
                .register(
                    RegistrationBatch {
                        records: vec![b, c],
                        questions,
                    },
                    h,
                )
                .unwrap();
            assert_eq!(ids.len(), 2);
            println!("reference_upset=ok");
        }
        "seasonal_naive" => {
            let mut reg = open_reg(&dir);
            let q = sample_q("seasonal");
            let mut cas = CasStore::open(reg.base()).unwrap();
            let dirac = build_seasonal_naive_dirac(
                &mut cas,
                ExactQty {
                    mantissa: 31,
                    scale: 0,
                    unit: MeasUnit(1),
                },
                &q.source,
                Cadence::Bimonthly,
                "2025-01",
            )
            .unwrap();
            let b = make_rec(
                &q,
                Principal::Baseline {
                    id: BaselineId::new("seasonal-naive").unwrap(),
                },
                Representation::Closed(dirac),
                vec![],
            );
            let bid = forecast_id(&encode_v2(&b).unwrap());
            let c = make_rec(
                &q,
                agent_author(),
                Representation::Closed(DistSpec::Normal { mu: 32.0, sd: 3.0 }),
                vec![bid],
            );
            let mut questions = BTreeMap::new();
            questions.insert(question_id(&q), q);
            let h = reg.expected_head().unwrap();
            let ids = reg
                .register(
                    RegistrationBatch {
                        records: vec![b, c],
                        questions,
                    },
                    h,
                )
                .unwrap();
            assert_eq!(ids.len(), 2);
            println!("seasonal_naive=ok");
        }
        "non_pairable" => {
            let mut reg = open_reg(&dir);
            let q1 = sample_q("q1");
            let q2 = sample_q("q2");
            let b = make_rec(
                &q1,
                Principal::Baseline {
                    id: BaselineId::new("persistence").unwrap(),
                },
                Representation::Closed(DistSpec::Normal { mu: 32.0, sd: 4.0 }),
                vec![],
            );
            let bid = forecast_id(&encode_v2(&b).unwrap());
            let c = make_rec(
                &q2,
                agent_author(),
                Representation::Closed(DistSpec::Normal { mu: 33.0, sd: 3.0 }),
                vec![bid],
            );
            let mut questions = BTreeMap::new();
            questions.insert(question_id(&q1), q1);
            questions.insert(question_id(&q2), q2);
            let h = reg.expected_head().unwrap();
            match reg.register(
                RegistrationBatch {
                    records: vec![b, c],
                    questions,
                },
                h,
            ) {
                Ok(_) => std::process::exit(1),
                Err(r) => exit_refusal(r),
            }
        }
        "crash_points" => {
            for (idx, fail_at) in [
                CommitPoint::CasDurable,
                CommitPoint::FrameAppended,
                CommitPoint::SegmentDirectorySynced,
                CommitPoint::TemporaryHeadSynced,
            ]
            .into_iter()
            .enumerate()
            {
                let sub = dir.join(format!("cp-{idx}"));
                let mut reg = open_reg(&sub);
                let q = sample_q("cp");
                let b = make_rec(
                    &q,
                    Principal::Baseline {
                        id: BaselineId::new("persistence").unwrap(),
                    },
                    Representation::Closed(DistSpec::Normal { mu: 32.0, sd: 4.0 }),
                    vec![],
                );
                let bid = forecast_id(&encode_v2(&b).unwrap());
                let c = make_rec(
                    &q,
                    agent_author(),
                    Representation::Closed(DistSpec::Normal { mu: 33.0, sd: 3.0 }),
                    vec![bid],
                );
                let mut questions = BTreeMap::new();
                questions.insert(question_id(&q), q);
                let h0 = reg.expected_head().unwrap();
                let res = reg.register_observed(
                    RegistrationBatch {
                        records: vec![b, c],
                        questions,
                    },
                    h0,
                    |pt| {
                        if pt == fail_at {
                            Err(io::Error::other("injected crash"))
                        } else {
                            Ok(())
                        }
                    },
                );
                assert!(res.is_err());
                // Re-open/recover via build_index and check head stayed at h0.
                let mut j = fforest_ledger::ledger::store::CellJournal::open(
                    reg.base(),
                    fforest_core::ids::CELL_FCST,
                    public_real_world(),
                    StoreOptions {
                        storage_model: StorageModel::RecordedExt4LinuxX86_64 {
                            evidence: EXT4_EVIDENCE,
                        },
                        ..StoreOptions::default()
                    },
                )
                .unwrap();
                j.recover().unwrap();
                assert_eq!(reg.expected_head().unwrap(), h0);
            }
            println!("crash_points=all_or_none");
        }
        "paired_d" => {
            let q = sample_q("pair");
            let cand = make_rec(
                &q,
                model_author(),
                Representation::Closed(DistSpec::Dirac {
                    at: ExactQty {
                        mantissa: 11,
                        scale: 0,
                        unit: MeasUnit(1),
                    },
                    basis: d(0x41),
                }),
                vec![],
            );
            let base = make_rec(
                &q,
                Principal::Baseline {
                    id: BaselineId::new("persistence").unwrap(),
                },
                Representation::Closed(DistSpec::Dirac {
                    at: ExactQty {
                        mantissa: 13,
                        scale: 0,
                        unit: MeasUnit(1),
                    },
                    basis: d(0x42),
                }),
                vec![],
            );
            let obs = PairingObservation::Scalar(ExactQty {
                mantissa: 10,
                scale: 0,
                unit: MeasUnit(1),
            });
            let ScoreOutcome::Scored(delta) =
                paired_difference(&cand, &base, &obs, |_| None).unwrap()
            else {
                panic!("expected Scored");
            };
            assert!(delta.is_finite() && (delta - 2.0).abs() < 1e-12);
            println!("paired_d={delta}");
        }
        other => {
            eprintln!("unknown step: {other}");
            std::process::exit(2);
        }
    }
}
