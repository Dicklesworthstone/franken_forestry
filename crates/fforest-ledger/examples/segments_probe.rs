//! BD-280 E2E probe for `e2e/wp08_segments.sh` (INV-FCST-5, ADR-LEDGER-05, G-FCST-2).
//!
//! Subcommands (each operates on a scratch ledger root supplied via `--dir <path>`):
//!   ten_sessions        -> exit 0 (1 segment, 10 distinct principals)
//!   query_one_session   -> exit 0 (exact principal s3 returns only s3's record)
//!   change_prompt       -> exit 0 (new segment, certificate_applies == false)
//!   pool_two_procedures -> exit 3 (FFOREST-REF-229)
//!   pool_raw_corrected  -> exit 3 (FFOREST-REF-229)
//!   pool_v1_record      -> exit 3 (FFOREST-REF-229)
//!   manifest_mismatch   -> exit 3 (FFOREST-REF-229)
//!   unregistered_score  -> exit 3 (FFOREST-REF-221)

use fforest_claim::claim::representation::Representation;
use fforest_claim::claim::support::{SpatialSupport, Support, TemporalSupport};
use fforest_core::data_contract::OutcomeVintageRule;
use fforest_core::ids::{
    BaselineId, CELL_FCST, ClaimId, Digest32, ForecastId, InputManifestDigest, LaneId, PersonId,
    Principal, QuestionId, RegionId, ResolverId, RoleId, SeriesId, SessionId, SourceId, WorldId,
    WorldKind,
};
use fforest_core::refusal::Refusal;
use fforest_core::time::{Days, ForestTime, TimeInterval};
use fforest_core::units::{DistSpec, FamilyKind, MeasurandId, Ratio};
use fforest_ledger::cas::CasStore;
use fforest_ledger::forecast_registry::segments::{
    OutputRef, mint_prospective_for_output, pool_ledger_records, register_forecaster,
    register_verified_batch, require_registered,
};
use fforest_ledger::forecast_registry::{FcstRegistry, RegistrationBatch};
use fforest_ledger::ledger::store::{CellJournal, StorageModel, StoreOptions};
use fforest_ledger::ledger::{LedgerRecord, RecordKind};
use fforest_ledger::principal::{ExecutionPrincipalIndex, query_by_principal, query_by_segment};
use fforest_ledger::projection::{Projection, ProjectionLimits, ProjectionSource};
use fforest_verify::forecast::pool::{
    ExecutionManifest, PoolMember, PoolingRuleDoc, certificate_applies, pool,
};
use fforest_verify::forecast::record::{
    ForecastRecordV1, Question, RegistrationRule, V1AuthorSegmentBody, encode_v1, question_id,
};
use fforest_verify::forecast::study::{StudyPurpose, StudyRecord, TestRegime, UpdateDesign};
use fforest_verify::forecast::{CorrectionTag, ForecasterIdentity, SegmentKey};
use fforest_verify::scores::{LossSpan, ScoringRule, SlotWeights, Span};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

fn sim_world() -> WorldKind {
    WorldKind::Sim {
        world: WorldId(Digest32([0x51; 32])),
        truth: fforest_core::ids::TruthCommitment::new(
            fforest_core::ids::FamilyDigest(Digest32([0x52; 32])),
            Digest32([0x53; 32]),
            vec![],
            fforest_core::ids::HostId::new("sim-segments").expect("host"),
        )
        .expect("truth"),
    }
}

fn writable_options() -> StoreOptions {
    #[cfg(target_os = "macos")]
    let storage_model = StorageModel::RecordedApfsDarwinAarch64 {
        evidence: Digest32([0xA5; 32]),
    };
    #[cfg(not(target_os = "macos"))]
    let storage_model = StorageModel::RecordedExt4LinuxX86_64 {
        evidence: Digest32([0xE4; 32]),
    };
    StoreOptions {
        storage_model,
        ..StoreOptions::default()
    }
}

fn ts_days(d: i64) -> ForestTime {
    ForestTime::from_micros(d * 86_400_000_000)
}

fn human() -> Principal {
    Principal::Human {
        person: PersonId::new("alice").expect("person"),
        role: RoleId::new("owner").expect("role"),
    }
}

fn agent_session(s: &str) -> Principal {
    Principal::Agent {
        program: "p".into(),
        model: "m".into(),
        version: "1".into(),
        session: SessionId::new(s).expect("session"),
    }
}

fn baseline_author() -> Principal {
    Principal::Baseline {
        id: BaselineId::new("persistence").expect("baseline"),
    }
}

fn sample_question(i: u8) -> Question {
    Question {
        source: SourceId::new("ttpt").expect("source"),
        series: SeriesId::new(format!("tx.pine.saw.{i}")).expect("series"),
        target: TimeInterval::new(ts_days(100 + i64::from(i)), ts_days(160 + i64::from(i)))
            .expect("iv"),
    }
}

fn sample_support(q: &Question) -> Support {
    Support {
        landbase: None,
        space: SpatialSupport::Region(RegionId::new("tx-east").expect("reg")),
        time: TemporalSupport::Span(q.target_window()),
        cluster: None,
    }
}

fn sample_rule(slots: Vec<Digest32>) -> PoolingRuleDoc {
    PoolingRuleDoc {
        executions: vec!["agent:p:m:1:*".into()],
        slots,
        null: Digest32([0xaa; 32]),
    }
}

fn sample_identity(rule: &PoolingRuleDoc, prompt_byte: u8) -> ForecasterIdentity {
    ForecasterIdentity::new(
        Digest32([0x11; 32]),
        Digest32([prompt_byte; 32]),
        Digest32([0x33; 32]),
        Digest32([0x44; 32]),
        Digest32([0x55; 32]),
        rule.digest().expect("rule digest"),
    )
}

fn sample_measurand() -> MeasurandId {
    MeasurandId::new(
        fforest_core::units::QuantityKind::Volume,
        fforest_core::ids::MethodEditionId::new("pine.sawtimber.stumpage").expect("m"),
        fforest_core::units::BasisSet::new(),
    )
    .expect("meas")
}

fn sample_study(questions: &[Question]) -> StudyRecord {
    let mut roster: Vec<(ForestTime, QuestionId)> = questions
        .iter()
        .map(|q| (q.target.end(), question_id(q)))
        .collect();
    roster.sort();
    StudyRecord {
        version: 1,
        lane: LaneId::new("tx.ttpt.stumpage").expect("lane"),
        calendar: vec![ts_days(160), ts_days(220)],
        roster,
        design: UpdateDesign::FixedEpisodePeriods,
        estimand: sample_measurand(),
        support: sample_support(&questions[0]),
        family: FamilyKind::World,
        region: RegionId::new("tx-east").expect("reg"),
        horizon: Days(60),
        resolver: ResolverId::new("tx.ttpt.stumpage").expect("res"),
        vintage: OutcomeVintageRule::FirstPublicationHashed,
        scoring: ScoringRule::Brier {
            span: Span::Constant(
                LossSpan::from_ratio(Ratio::new(3, 4).expect("3/4")).expect("span"),
            ),
            weights: SlotWeights::Equal,
        },
        domain: None,
        regime: TestRegime::AnytimeValid,
        clusters: vec![],
        hindcast_weight: Ratio::ONE,
        tolerances: vec![],
        power: None,
        purpose: StudyPurpose::Calibration,
    }
}

fn make_pair_batch(
    reg: &FcstRegistry,
    q: &Question,
    author: Principal,
    procedure: Digest32,
    correction: CorrectionTag,
    info_set: InputManifestDigest,
) -> RegistrationBatch {
    let base_rec = reg
        .fill_from_study_with_correction(
            q,
            Representation::Closed(DistSpec::Bernoulli {
                p: Ratio::new(1, 2).expect("1/2"),
            }),
            RegistrationRule::Strict,
            vec![],
            baseline_author(),
            procedure,
            correction,
            info_set,
            None,
        )
        .expect("base rec");
    let base_bytes = fforest_verify::forecast::encode_v2(&base_rec).expect("enc");
    let base_id = fforest_verify::forecast::forecast_id(&base_bytes);

    let cand_rec = reg
        .fill_from_study_with_correction(
            q,
            Representation::Closed(DistSpec::Bernoulli {
                p: Ratio::new(7, 10).expect("p"),
            }),
            RegistrationRule::Strict,
            vec![base_id],
            author,
            procedure,
            correction,
            info_set,
            None,
        )
        .expect("cand rec");
    let mut questions = BTreeMap::new();
    questions.insert(question_id(q), q.clone());
    RegistrationBatch {
        records: vec![base_rec, cand_rec],
        questions,
    }
}

type TenSessionSetup = (
    FcstRegistry,
    ForecasterIdentity,
    PoolingRuleDoc,
    Vec<u64>,
    BTreeMap<u64, Digest32>,
    SegmentKey,
);

fn setup_ten_sessions(dir: &Path) -> Result<TenSessionSetup, Refusal> {
    let _ = std::fs::remove_dir_all(dir);
    std::fs::create_dir_all(dir).expect("mkdir");
    let mut reg = FcstRegistry::open(dir, sim_world(), writable_options())?;
    reg.set_fixture_clock(ts_days(10), ts_days(10))?;

    let questions: Vec<Question> = (0u8..10).map(sample_question).collect();
    let slots: Vec<Digest32> = questions.iter().map(|q| question_id(q).0).collect();
    let rule = sample_rule(slots);
    let id = sample_identity(&rule, 0x22);
    let study = sample_study(&questions);
    let h0 = reg.expected_head()?;
    reg.commit_study(&study, human(), h0)?;
    let h1 = reg.expected_head()?;
    register_forecaster(&mut reg, &id, &rule, human(), h1)?;

    let mut cand_seqs = Vec::new();
    let mut manifests = BTreeMap::new();
    let mut seg = None;
    for (i, q) in questions.iter().enumerate() {
        let s = format!("s{i}");
        let info = InputManifestDigest(Digest32([0x60 + i as u8; 32]));
        let batch = make_pair_batch(&reg, q, agent_session(&s), id.id(), CorrectionTag::Raw, info);
        seg = Some(batch.records[1].segment.clone());
        let manifest = ExecutionManifest {
            session: SessionId::new(&s).expect("s"),
            forecaster: id.id(),
            info_set: info,
        };
        let h = reg.expected_head()?;
        let (_, mdig) = register_verified_batch(&mut reg, batch, &id, &rule, &manifest, h)?;
        let cseq = h.seq + 2;
        cand_seqs.push(cseq);
        manifests.insert(cseq, mdig);
    }
    Ok((reg, id, rule, cand_seqs, manifests, seg.expect("seg")))
}

fn emit_refusal(err: &Refusal) -> ExitCode {
    println!(
        "{{\"ok\":false,\"refusal\":\"{}\",\"exit\":{},\"where\":\"{}\",\"fix_hint\":\"{}\"}}",
        err.code(),
        err.exit().0,
        err.where_().as_str(),
        err.fix_hint()
    );
    ExitCode::from(err.exit().0)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
    let step = args.get(1).map(String::as_str).unwrap_or("");
    let dir = args
        .iter()
        .position(|a| a == "--dir")
        .and_then(|i| args.get(i + 1))
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/e2e/wp08_segments_scratch")
        });

    match step {
        "ten_sessions" => match setup_ten_sessions(&dir) {
            Ok((reg, id, _, seqs, manifests, _)) => match pool_ledger_records(&reg, &seqs, &manifests)
            {
                Ok(p) => {
                    println!(
                        "{{\"ok\":true,\"step\":\"ten_sessions\",\"procedure\":\"{}\",\"members\":{},\"principals\":{}}}",
                        id.id().to_hex(),
                        p.members().len(),
                        p.distinct_authors().len()
                    );
                    ExitCode::SUCCESS
                }
                Err(e) => emit_refusal(&e),
            },
            Err(e) => emit_refusal(&e),
        },
        "query_one_session" => match setup_ten_sessions(&dir) {
            Ok((_, _, _, seqs, _, seg)) => {
                let journal =
                    CellJournal::open(&dir, CELL_FCST, sim_world(), StoreOptions::default())
                        .expect("journal");
                let anchor = journal.anchor().expect("anchor");
                let source =
                    ProjectionSource::open(&dir, sim_world(), ProjectionLimits::default())
                        .expect("src");
                let idx =
                    Projection::<ExecutionPrincipalIndex>::build(&source, &anchor).expect("build");
                let target = agent_session("s3");
                let got = query_by_principal(&idx, &target);
                let att = query_by_segment(&idx, &seg);
                if got.value.len() == 1 && got.value[0].seq == seqs[3] && att.value.principals.len() >= 10
                {
                    println!(
                        "{{\"ok\":true,\"step\":\"query_one_session\",\"session\":\"s3\",\"seq\":{},\"segment_principals\":{}}}",
                        got.value[0].seq,
                        att.value.principals.len()
                    );
                    ExitCode::SUCCESS
                } else {
                    eprintln!("unexpected query_one_session result");
                    ExitCode::from(8)
                }
            }
            Err(e) => emit_refusal(&e),
        },
        "change_prompt" => {
            let rule = sample_rule(vec![Digest32([0xbb; 32])]);
            let old_id = sample_identity(&rule, 0x22);
            let new_id = sample_identity(&rule, 0x23);
            let old_seg = SegmentKey::for_forecaster(
                FamilyKind::World,
                sample_measurand(),
                LaneId::new("tx.ttpt.stumpage").expect("lane"),
                RegionId::new("tx-east").expect("reg"),
                Days(60),
                &old_id,
                CorrectionTag::Raw,
            );
            let new_seg = SegmentKey::for_forecaster(
                FamilyKind::World,
                sample_measurand(),
                LaneId::new("tx.ttpt.stumpage").expect("lane"),
                RegionId::new("tx-east").expect("reg"),
                Days(60),
                &new_id,
                CorrectionTag::Raw,
            );
            let inherited = certificate_applies(&old_seg, &new_seg);
            if old_seg != new_seg && !inherited {
                println!(
                    "{{\"ok\":true,\"step\":\"change_prompt\",\"old_procedure\":\"{}\",\"new_procedure\":\"{}\",\"certificate_applies\":false}}",
                    old_id.id().to_hex(),
                    new_id.id().to_hex()
                );
                ExitCode::SUCCESS
            } else {
                ExitCode::from(8)
            }
        }
        "pool_two_procedures" => {
            let rule = sample_rule(vec![Digest32([0xbb; 32])]);
            let id1 = sample_identity(&rule, 0x22);
            let id2 = sample_identity(&rule, 0x23);
            let seg1 = SegmentKey::for_forecaster(
                FamilyKind::World,
                sample_measurand(),
                LaneId::new("tx.ttpt.stumpage").expect("lane"),
                RegionId::new("tx-east").expect("reg"),
                Days(60),
                &id1,
                CorrectionTag::Raw,
            );
            let seg2 = SegmentKey::for_forecaster(
                FamilyKind::World,
                sample_measurand(),
                LaneId::new("tx.ttpt.stumpage").expect("lane"),
                RegionId::new("tx-east").expect("reg"),
                Days(60),
                &id2,
                CorrectionTag::Raw,
            );
            match pool(&[
                PoolMember {
                    forecast: ForecastId(Digest32([1; 32])),
                    segment: seg1,
                    author: agent_session("s0"),
                    manifest: Digest32([0x71; 32]),
                },
                PoolMember {
                    forecast: ForecastId(Digest32([2; 32])),
                    segment: seg2,
                    author: agent_session("s1"),
                    manifest: Digest32([0x72; 32]),
                },
            ]) {
                Ok(_) => ExitCode::from(8),
                Err(e) => emit_refusal(&e),
            }
        }
        "pool_raw_corrected" => {
            let rule = sample_rule(vec![Digest32([0xbb; 32])]);
            let id = sample_identity(&rule, 0x22);
            let raw_seg = SegmentKey::for_forecaster(
                FamilyKind::World,
                sample_measurand(),
                LaneId::new("tx.ttpt.stumpage").expect("lane"),
                RegionId::new("tx-east").expect("reg"),
                Days(60),
                &id,
                CorrectionTag::Raw,
            );
            let corr_seg = SegmentKey::for_forecaster(
                FamilyKind::World,
                sample_measurand(),
                LaneId::new("tx.ttpt.stumpage").expect("lane"),
                RegionId::new("tx-east").expect("reg"),
                Days(60),
                &id,
                CorrectionTag::Corrected {
                    correction: ClaimId(Digest32([0xc1; 32])),
                },
            );
            match pool(&[
                PoolMember {
                    forecast: ForecastId(Digest32([1; 32])),
                    segment: raw_seg,
                    author: agent_session("s0"),
                    manifest: Digest32([0x71; 32]),
                },
                PoolMember {
                    forecast: ForecastId(Digest32([2; 32])),
                    segment: corr_seg,
                    author: agent_session("s1"),
                    manifest: Digest32([0x72; 32]),
                },
            ]) {
                Ok(_) => ExitCode::from(8),
                Err(e) => emit_refusal(&e),
            }
        }
        "pool_v1_record" => {
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).expect("mkdir");
            let mut reg = FcstRegistry::open(&dir, sim_world(), writable_options()).expect("open");
            reg.set_fixture_clock(ts_days(10), ts_days(10)).expect("clk");
            let q = sample_question(0);
            let v1 = ForecastRecordV1 {
                question: question_id(&q),
                estimand: sample_measurand(),
                support: sample_support(&q),
                dist: Representation::Closed(DistSpec::Bernoulli {
                    p: Ratio::new(7, 10).expect("p"),
                }),
                info_set: InputManifestDigest(Digest32([0x55; 32])),
                rule: RegistrationRule::Strict,
                resolver: ResolverId::new("tx.ttpt.stumpage").expect("res"),
                vintage: OutcomeVintageRule::FirstPublicationHashed,
                window: q.target_window(),
                scoring: ScoringRule::Brier {
                    span: Span::Constant(LossSpan::from_ratio(Ratio::new(3, 4).expect("3/4")).expect("span")),
                    weights: SlotWeights::Equal,
                },
                baselines: vec![],
                author: agent_session("legacy0"),
                segment: V1AuthorSegmentBody {
                    family: FamilyKind::World,
                    estimand: sample_measurand(),
                    lane: LaneId::new("tx.ttpt.stumpage").expect("lane"),
                    region: RegionId::new("tx-east").expect("reg"),
                    horizon: Days(60),
                    author: agent_session("legacy0"),
                    correction: CorrectionTag::Raw,
                },
                world: sim_world(),
                lane: LaneId::new("tx.ttpt.stumpage").expect("lane"),
                status_p: None,
            };
            let bytes = encode_v1(&v1).expect("v1");
            let mut cas = CasStore::open(&dir).expect("cas");
            let root = cas.put_bytes(&bytes).expect("put").root;
            let h = reg.expected_head().expect("h");
            let mut j = CellJournal::open(&dir, CELL_FCST, sim_world(), writable_options())
                .expect("j");
            let anchor = j.anchor().expect("a");
            j.append(
                h,
                &anchor,
                &[LedgerRecord {
                    cell: CELL_FCST,
                    epoch: h.epoch,
                    seq: h.seq + 1,
                    prev: h.digest,
                    body: root,
                    cites: vec![],
                    kind: RecordKind::Registration,
                    author: Some(agent_session("legacy0")),
                    recorded: reg.ledger_clock(),
                }],
                |_| Ok(()),
            )
            .expect("append");
            let mut manifests = BTreeMap::new();
            manifests.insert(h.seq + 1, Digest32([0x42; 32]));
            match pool_ledger_records(&reg, &[h.seq + 1], &manifests) {
                Ok(_) => ExitCode::from(8),
                Err(e) => emit_refusal(&e),
            }
        }
        "manifest_mismatch" => match setup_ten_sessions(&dir) {
            Ok((mut reg, id, rule, _, _, _)) => {
                let q = sample_question(0);
                let info = InputManifestDigest(Digest32([0x60; 32]));
                let batch = make_pair_batch(&reg, &q, agent_session("s0"), id.id(), CorrectionTag::Raw, info);
                let bad_manifest = ExecutionManifest {
                    session: SessionId::new("s9").expect("s9"),
                    forecaster: id.id(),
                    info_set: info,
                };
                let h = reg.expected_head().expect("h");
                match register_verified_batch(&mut reg, batch, &id, &rule, &bad_manifest, h) {
                    Ok(_) => ExitCode::from(8),
                    Err(e) => emit_refusal(&e),
                }
            }
            Err(e) => emit_refusal(&e),
        },
        "unregistered_score" => {
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).expect("mkdir");
            let reg = FcstRegistry::open(&dir, sim_world(), StoreOptions::default()).expect("open");
            let out = OutputRef::RawQuestion(QuestionId(Digest32([0xfe; 32])));
            let _ = require_registered(&reg, &out);
            match mint_prospective_for_output(&reg, &out, Digest32([0x77; 32]), None) {
                Ok(_) => ExitCode::from(8),
                Err(e) => emit_refusal(&e),
            }
        }
        _ => {
            eprintln!("unknown step: {step}");
            ExitCode::from(2)
        }
    }
}
