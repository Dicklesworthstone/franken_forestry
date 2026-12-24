//! §10.6 `BD-285` cohort settlement E2E probe invoked by `e2e/wp08_settlement.sh`.

use fforest_claim::claim::support::{SpatialSupport, Support, TemporalSupport};
use fforest_core::canonical::{self, Canonical, Value};
use fforest_core::data_contract::{LicenceTier, OutcomeVintageRule};
use fforest_core::ids::{
    BaselineId, ClaimId, Digest32, FamilyDigest, ForecastId, HostId, LaneId, MethodEditionId,
    PersonId, Principal, QuestionId, RegionId, ReleaseId, ResolverId, RoleId, SessionId, Sha256,
    SnapshotId, SourceId, StudyId, TruthCommitment, Url, WorldId, WorldKind,
};
use fforest_core::refusal::{REF_218, REF_219, REF_226, REF_229, REF_231};
use fforest_core::snapshot::DocRef;
use fforest_core::time::{Days, ForestTime, TimeBounds, TimeEvidence, TimeSource};
use fforest_core::units::{BasisSet, FamilyKind, Interval, MeasurandId, QuantityKind, Ratio};
use fforest_ledger::forecast_registry::FcstRegistry;
use fforest_ledger::forecast_registry::settle::{
    ExecutionManifestCheck, ScoreLaneRequest, ScoreMode, commit_settlement, list_settlements,
    refold_epoch, score_lane,
};
use fforest_ledger::ledger::store::{StorageModel, StoreOptions};
use fforest_verify::forecast::investigation::MonitorKey;
use fforest_verify::forecast::record::V1AuthorSegmentBody;
use fforest_verify::forecast::resolution::SnapshotView;
use fforest_verify::forecast::settle::{
    DecodedSettlement, LegacySettlementReceipt, MonitorSet, PriorRaceX, QuestionSnapshotLink,
    SettlementReceipt, SlotInput, SlotState, StudyView, check_settlement_pool, decode,
    encode_v1_preserved, partition, roster_digest, settle_unit,
};
use fforest_verify::forecast::{
    CorrectionTag, ForecasterIdentity, SegmentKey, StudyPurpose, StudyRecord, TestRegime,
    UpdateDesign, execution_manifest_digest,
};
use fforest_verify::monitors::forestry::{
    MonitorKind, NullBasis, NullContract, PairwiseRace, ProofAdmission,
};
use fforest_verify::monitors::seqpit::UpdateUnit;
use fforest_verify::scores::{LossSpan, RaceEstimand, ScoringRule, SlotWeights, Span};
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

fn writable_opts() -> StoreOptions {
    let evidence = Digest32::derive("BD-285/probe/storage", b"ext4-or-apfs");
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

fn sim_world() -> WorldKind {
    WorldKind::Sim {
        world: WorldId(Digest32([0x85; 32])),
        truth: TruthCommitment::new(
            FamilyDigest(Digest32([0x86; 32])),
            Digest32([0x87; 32]),
            Vec::new(),
            HostId::new("settle-probe-sealer").expect("host"),
        )
        .expect("truth"),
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
    .expect("bounds")
}

fn qid(b: u8) -> QuestionId {
    QuestionId(Digest32([b; 32]))
}

fn fid(b: u8) -> ForecastId {
    ForecastId(Digest32([b; 32]))
}

fn cid(b: u8) -> ClaimId {
    ClaimId(Digest32([b; 32]))
}

fn sid(b: u8) -> SnapshotId {
    SnapshotId(Digest32([b; 32]))
}

fn human() -> Principal {
    Principal::Human {
        person: PersonId::new("alice").expect("person"),
        role: RoleId::new("forecaster").expect("role"),
    }
}

fn agent() -> Principal {
    Principal::Agent {
        program: "settle-probe".into(),
        model: "m1".into(),
        version: "1".into(),
        session: SessionId::new("s-285").expect("sess"),
    }
}

fn fc() -> ForecasterIdentity {
    ForecasterIdentity::new(
        Digest32([1; 32]),
        Digest32([2; 32]),
        Digest32([3; 32]),
        Digest32([4; 32]),
        Digest32([5; 32]),
        Digest32([6; 32]),
    )
}

fn seg(f: &ForecasterIdentity) -> SegmentKey {
    SegmentKey::for_forecaster(
        FamilyKind::World,
        MeasurandId::new(
            QuantityKind::Price,
            MethodEditionId::new("ttpt-v1").expect("med"),
            BasisSet::new(),
        )
        .expect("meas"),
        LaneId::new("auction.wa_dnr").expect("lane"),
        RegionId::new("us-pnw").expect("reg"),
        Days(90),
        f,
        CorrectionTag::Raw,
    )
}

fn study(design: UpdateDesign, scoring: ScoringRule, domain: Option<Interval<f64>>) -> StudyRecord {
    let s = seg(&fc());
    StudyRecord {
        version: 1,
        lane: s.lane.clone(),
        calendar: vec![ts_days(90), ts_days(180), ts_days(270)],
        roster: vec![(ts_days(90), qid(1)), (ts_days(180), qid(2)), (ts_days(270), qid(3))],
        design,
        estimand: s.estimand,
        support: Support {
            landbase: None,
            space: SpatialSupport::Region(s.region.clone()),
            time: TemporalSupport::Span(Interval::new(ts_days(0), ts_days(365)).expect("iv")),
            cluster: None,
        },
        family: FamilyKind::World,
        region: s.region,
        horizon: Days(90),
        resolver: ResolverId::new("wa-dnr-v1").expect("res"),
        vintage: OutcomeVintageRule::FirstPublicationHashed,
        scoring,
        domain,
        regime: TestRegime::AnytimeValid,
        clusters: vec![("c1".into(), 4)],
        hindcast_weight: Ratio::new(1, 2).expect("half"),
        tolerances: vec![],
        power: None,
        purpose: StudyPurpose::Calibration,
    }
}

fn snap(q: u8, s: u8, lo_d: i64, hi_d: i64) -> QuestionSnapshotLink {
    QuestionSnapshotLink {
        question: qid(q),
        snapshot: SnapshotView {
            id: sid(s),
            source: SourceId::new("wa-dnr").expect("src"),
            release: ReleaseId::new(format!("r-{s}")).expect("rel"),
            sha256: Sha256([s; 32]),
            published: bounds(lo_d, hi_d),
        },
    }
}

fn fresh_mons(s: &SegmentKey, estimand: RaceEstimand, epoch: u32) -> MonitorSet {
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
            locator: Url::parse("urn:fforest:review:probe285").expect("url"),
            sha256: Sha256([0x77; 32]),
            licence: LicenceTier::T1PublicDomain,
        }),
        alpha: Some(Ratio::new(1, 40).expect("a")),
    };
    let adm = ProofAdmission::ReviewedConditionalMoments {
        contract: c.digest().expect("dig"),
    };
    let race = PairwiseRace::new(c, estimand, adm).expect("race");
    MonitorSet::new(
        MonitorKey {
            segment: s.clone(),
            monitor: MonitorKind::Race,
            epoch,
        },
        race,
    )
}

fn mk_scratch(tag: &str) -> PathBuf {
    let base = std::env::current_dir()
        .map(|d| d.join("target/wp08-tests"))
        .unwrap_or_else(|_| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/wp08-tests"));
    let p = base.join(format!("ff-settle-probe-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&p);
    std::fs::create_dir_all(&p).expect("mkdir");
    p
}

fn main() {
    let step = std::env::args().nth(1).unwrap_or_default();
    let f = fc();
    let s = seg(&f);
    let const_one = ScoringRule::Crps {
        span: Span::Constant(LossSpan::from_ratio(Ratio::ONE).expect("1")),
        weights: SlotWeights::Equal,
    };

    match step.as_str() {
        "quarter_merge" => {
            let mut st = study(UpdateDesign::QuarterMerge, const_one, Some(Interval::new(0.0, 10.0).expect("iv")));
            let (q1, q2, q3) = (20_089i64, 20_179i64, 20_270i64);
            st.calendar = vec![ts_days(q2), ts_days(q3), ts_days(q3 + 92)];
            st.roster = (0..9u8)
                .map(|i| {
                    let c = match i / 3 {
                        0 => ts_days(q2),
                        1 => ts_days(q3),
                        _ => ts_days(q3 + 92),
                    };
                    (c, qid(i + 1))
                })
                .collect();
            let snaps: Vec<_> = (0..9u8)
                .map(|i| {
                    let base = match i / 3 {
                        0 => q1 + 5 + i64::from(i),
                        1 => q2 + 5 + i64::from(i),
                        _ => q3 + 5 + i64::from(i),
                    };
                    snap(i + 1, i + 1, base, base + 1)
                })
                .collect();
            let view = StudyView {
                record: st,
                record_digest: Digest32([1; 32]),
                segment: s.clone(),
                slots: vec![],
                null: Digest32([2; 32]),
                null_basis: NullBasis::ConditionalMoments,
                width: Some(10.0),
            };
            let order = partition(&view, &snaps).expect("partition");
            let mut mons = fresh_mons(&s, RaceEstimand::WeightedRawScore, 0);
            let r0 = settle_unit(
                &view,
                &order.units[0],
                &[SlotInput {
                    forecast: fid(1),
                    state: SlotState::Resolved { resolution: cid(1) },
                    base_loss: Some(Ratio::new(4, 5).expect("4/5")),
                    cand_loss: Some(Ratio::new(1, 5).expect("1/5")),
                    span: Ratio::ONE,
                    weight: Ratio::ONE,
                    coverage_obs: None,
                    pit: None,
                }],
                &mut mons,
                &[],
            )
            .expect("settle");
            let dir = mk_scratch("qm");
            let mut reg = FcstRegistry::open(&dir, sim_world(), writable_opts()).expect("open");
            let wmap = BTreeMap::new();
            let dry = score_lane(
                &mut reg,
                &ScoreLaneRequest {
                    lane: &view.record.lane,
                    receipt: &r0,
                    audits: &[],
                    manifest: None,
                    mode: ScoreMode::DryRun,
                    caller: &agent(),
                    wording_by_slot: &wmap,
                },
            )
            .expect("dry");
            let dry_v = canonical::decode(&dry).expect("dec");
            let cdig = Digest32::from_value(dry_v.get("confirm_digest").expect("cd")).expect("dig");
            let conf = score_lane(
                &mut reg,
                &ScoreLaneRequest {
                    lane: &view.record.lane,
                    receipt: &r0,
                    audits: &[],
                    manifest: None,
                    mode: ScoreMode::Confirm(cdig),
                    caller: &human(),
                    wording_by_slot: &wmap,
                },
            )
            .expect("conf");
            let conf_v = canonical::decode(&conf).expect("dec");
            let ok = conf_v.get("committed") == Some(&Value::Bool(true));
            println!("{{\"units\":{},\"confirmed\":{ok}}}", order.units.len());
        }
        "sub_quarter_slice" => {
            let mut st = study(UpdateDesign::SubQuarterSlice { m_b: 2 }, const_one, Some(Interval::new(0.0, 10.0).expect("iv")));
            st.calendar = vec![ts_days(200)];
            st.roster = (1..=7u8).map(|i| (ts_days(200), qid(i))).collect();
            let snaps: Vec<_> = (1..=7u8).map(|i| snap(i, i, 10 + i64::from(i), 11 + i64::from(i))).collect();
            let view = StudyView {
                record: st,
                record_digest: Digest32([1; 32]),
                segment: s,
                slots: vec![],
                null: Digest32([2; 32]),
                null_basis: NullBasis::Diagnostic,
                width: Some(10.0),
            };
            let order = partition(&view, &snaps).expect("partition");
            let e226 = view.require_gate_admissible().expect_err("226");
            assert_eq!(e226.code(), REF_226);
            println!(
                "{{\"units\":{},\"tail_len\":{},\"diagnostic_gate_code\":{}}}",
                order.units.len(),
                order.units[3].snapshots.len(),
                e226.code().0
            );
        }
        "fixed_episode_sim" => {
            let mut st = study(UpdateDesign::FixedEpisodePeriods, const_one, None);
            st.calendar = vec![ts_days(30), ts_days(60), ts_days(90), ts_days(120)];
            st.roster = (1..=4u8).map(|i| (ts_days(30 * i64::from(i)), qid(i))).collect();
            let snaps: Vec<_> = (1..=4u8).map(|i| snap(i, i, 30 * i64::from(i) - 5, 30 * i64::from(i) - 1)).collect();
            let view = StudyView {
                record: st,
                record_digest: Digest32([1; 32]),
                segment: s,
                slots: vec![],
                null: Digest32([2; 32]),
                null_basis: NullBasis::ConditionalMoments,
                width: None,
            };
            let order = partition(&view, &snaps).expect("partition");
            println!("{{\"units\":{},\"sim\":true}}", order.units.len());
        }
        "race_missing_kat" => {
            let st = study(UpdateDesign::QuarterMerge, const_one, None);
            let view = StudyView {
                record: st,
                record_digest: Digest32([1; 32]),
                segment: s.clone(),
                slots: vec![],
                null: Digest32([2; 32]),
                null_basis: NullBasis::ConditionalMoments,
                width: None,
            };
            let mut mons = fresh_mons(&s, RaceEstimand::WeightedRawScore, 0);
            let rec = settle_unit(
                &view,
                &UpdateUnit { ordinal: 0, cut: ts_days(90), snapshots: vec![sid(1)] },
                &[
                    SlotInput { forecast: fid(1), state: SlotState::Resolved { resolution: cid(1) }, base_loss: Some(Ratio::new(2, 10).expect("2/10")), cand_loss: Some(Ratio::ZERO), span: Ratio::ONE, weight: Ratio::ONE, coverage_obs: None, pit: None },
                    SlotInput { forecast: fid(2), state: SlotState::Resolved { resolution: cid(2) }, base_loss: Some(Ratio::new(1, 10).expect("1/10")), cand_loss: Some(Ratio::ZERO), span: Ratio::ONE, weight: Ratio::ONE, coverage_obs: None, pit: None },
                    SlotInput { forecast: fid(3), state: SlotState::Resolved { resolution: cid(3) }, base_loss: Some(Ratio::ZERO), cand_loss: Some(Ratio::new(1, 10).expect("1/10")), span: Ratio::ONE, weight: Ratio::ONE, coverage_obs: None, pit: None },
                    SlotInput { forecast: fid(4), state: SlotState::Missing, base_loss: None, cand_loss: None, span: Ratio::ONE, weight: Ratio::ONE, coverage_obs: None, pit: None },
                ],
                &mut mons,
                &[],
            )
            .expect("kat");
            println!("{{\"d_mean\":{},\"x\":{},\"lambda\":{},\"log_e\":{}}}", rec.d_mean, rec.x, rec.lambda, rec.log_e);
        }
        "replay_idempotent" | "changed_evidence_219" | "refold_mismatch_219" => {
            let st = study(UpdateDesign::QuarterMerge, const_one, None);
            let view = StudyView {
                record: st,
                record_digest: Digest32([1; 32]),
                segment: s.clone(),
                slots: vec![],
                null: Digest32([2; 32]),
                null_basis: NullBasis::ConditionalMoments,
                width: None,
            };
            let mut mons = fresh_mons(&s, RaceEstimand::WeightedRawScore, 0);
            let s0 = vec![SlotInput {
                forecast: fid(1),
                state: SlotState::Resolved { resolution: cid(1) },
                base_loss: Some(Ratio::new(4, 5).expect("4/5")),
                cand_loss: Some(Ratio::new(1, 5).expect("1/5")),
                span: Ratio::ONE,
                weight: Ratio::ONE,
                coverage_obs: None,
                pit: None,
            }];
            let r0 = settle_unit(&view, &UpdateUnit { ordinal: 0, cut: ts_days(90), snapshots: vec![sid(1)] }, &s0, &mut mons, &[]).expect("r0");
            let dir = mk_scratch(&step);
            let mut reg = FcstRegistry::open(&dir, sim_world(), writable_opts()).expect("open");
            let h0 = reg.expected_head().expect("h0");
            let d0 = commit_settlement(&mut reg, &r0, &[], None, Some(agent()), h0).expect("c0");
            let h1 = reg.expected_head().expect("h1");
            if step == "replay_idempotent" {
                let d1 = commit_settlement(&mut reg, &r0, &[], None, Some(agent()), h1).expect("c0b");
                let h2 = reg.expected_head().expect("h2");
                println!("{{\"same_digest\":{},\"seq_delta\":{}}}", d0 == d1, h2.seq - h1.seq);
            } else if step == "changed_evidence_219" {
                let mut mod_r = r0;
                mod_r.unit.snapshots = vec![sid(9)];
                let err = commit_settlement(&mut reg, &mod_r, &[], None, Some(agent()), h1).expect_err("219");
                assert_eq!(err.code(), REF_219);
                println!("{{\"code\":{},\"exit\":{}}}", err.code().0, err.exit().0);
            } else {
                let s1 = vec![SlotInput {
                    forecast: fid(2),
                    state: SlotState::Resolved { resolution: cid(2) },
                    base_loss: Some(Ratio::new(4, 5).expect("4/5")),
                    cand_loss: Some(Ratio::new(1, 5).expect("1/5")),
                    span: Ratio::ONE,
                    weight: Ratio::ONE,
                    coverage_obs: None,
                    pit: None,
                }];
                let mut r1 = settle_unit(&view, &UpdateUnit { ordinal: 1, cut: ts_days(180), snapshots: vec![sid(2)] }, &s1, &mut mons, &[PriorRaceX(r0.x)]).expect("r1");
                r1.monitors[0].1 += 0.5;
                commit_settlement(&mut reg, &r1, &[], None, Some(agent()), h1).expect("c1");
                let mut map = BTreeMap::new();
                map.insert(0, s0);
                map.insert(1, s1);
                let err = refold_epoch(&reg, &view, 0, fresh_mons(&s, RaceEstimand::WeightedRawScore, 0), &map).expect_err("219");
                assert_eq!(err.code(), REF_219);
                assert_eq!(list_settlements(&reg).expect("list").len(), 2);
                println!("{{\"code\":{},\"exit\":{}}}", err.code().0, err.exit().0);
            }
        }
        "span_breach_231" => {
            let st = study(UpdateDesign::QuarterMerge, const_one, None);
            let view = StudyView {
                record: st,
                record_digest: Digest32([1; 32]),
                segment: s.clone(),
                slots: vec![],
                null: Digest32([2; 32]),
                null_basis: NullBasis::ConditionalMoments,
                width: None,
            };
            let mut mons = fresh_mons(&s, RaceEstimand::WeightedRawScore, 0);
            let err = settle_unit(
                &view,
                &UpdateUnit { ordinal: 0, cut: ts_days(90), snapshots: vec![sid(1)] },
                &[SlotInput {
                    forecast: fid(1),
                    state: SlotState::Resolved { resolution: cid(1) },
                    base_loss: Some(Ratio::new(1001, 1000).expect("1.001")),
                    cand_loss: Some(Ratio::ZERO),
                    span: Ratio::ONE,
                    weight: Ratio::ONE,
                    coverage_obs: None,
                    pit: None,
                }],
                &mut mons,
                &[],
            )
            .expect_err("231");
            assert_eq!(err.code(), REF_231);
            println!("{{\"code\":{},\"exit\":{}}}", err.code().0, err.exit().0);
        }
        "empty_unit_218" => {
            let mut st = study(UpdateDesign::FixedEpisodePeriods, const_one, None);
            st.calendar = vec![ts_days(30), ts_days(60)];
            st.roster = vec![(ts_days(30), qid(1))];
            let view = StudyView {
                record: st,
                record_digest: Digest32([1; 32]),
                segment: s,
                slots: vec![],
                null: Digest32([2; 32]),
                null_basis: NullBasis::ConditionalMoments,
                width: None,
            };
            let err = partition(&view, &[snap(1, 1, 10, 15)]).expect_err("218");
            assert_eq!(err.code(), REF_218);
            println!("{{\"code\":{},\"exit\":{}}}", err.code().0, err.exit().0);
        }
        "manifest_mismatch_229" => {
            let st = study(UpdateDesign::QuarterMerge, const_one, None);
            let view = StudyView {
                record: st,
                record_digest: Digest32([1; 32]),
                segment: s.clone(),
                slots: vec![],
                null: Digest32([2; 32]),
                null_basis: NullBasis::ConditionalMoments,
                width: None,
            };
            let mut mons = fresh_mons(&s, RaceEstimand::WeightedRawScore, 0);
            let r0 = settle_unit(
                &view,
                &UpdateUnit { ordinal: 0, cut: ts_days(90), snapshots: vec![sid(1)] },
                &[SlotInput {
                    forecast: fid(1),
                    state: SlotState::Resolved { resolution: cid(1) },
                    base_loss: Some(Ratio::ONE),
                    cand_loss: Some(Ratio::ZERO),
                    span: Ratio::ONE,
                    weight: Ratio::ONE,
                    coverage_obs: None,
                    pit: None,
                }],
                &mut mons,
                &[],
            )
            .expect("r0");
            let dir = mk_scratch("m229");
            let mut reg = FcstRegistry::open(&dir, sim_world(), writable_opts()).expect("open");
            let h0 = reg.expected_head().expect("h0");
            let empty = BTreeSet::new();
            let m = br#"{"forecaster":"a","info_set":"b","session":"s"}"#;
            let _ = execution_manifest_digest(m).expect("dig");
            let chk = ExecutionManifestCheck {
                forecaster: &f,
                manifest_p8: m,
                admitted_manifests: &empty,
            };
            let err = commit_settlement(&mut reg, &r0, &[], Some(&chk), Some(agent()), h0).expect_err("229");
            assert_eq!(err.code(), REF_229);
            println!("{{\"code\":{},\"exit\":{}}}", err.code().0, err.exit().0);
        }
        "decode_v1" => {
            let v1_seg = V1AuthorSegmentBody {
                family: FamilyKind::World,
                estimand: s.estimand.clone(),
                lane: s.lane.clone(),
                region: s.region.clone(),
                horizon: Days(90),
                author: Principal::Baseline { id: BaselineId::new("legacy-v1").expect("bl") },
                correction: CorrectionTag::Raw,
            };
            let leg = v1_seg.to_legacy_segment().expect("leg");
            let v1 = LegacySettlementReceipt {
                version: 1,
                study: StudyId(Digest32([0x41; 32])),
                lane: s.lane.clone(),
                legacy_segment: leg,
                raw_v1_segment: v1_seg,
                unit: UpdateUnit { ordinal: 0, cut: ts_days(90), snapshots: vec![sid(1)] },
                roster: roster_digest(&[fid(1)]),
                slots: vec![(fid(1), SlotState::Resolved { resolution: cid(1) })],
                missing: 0,
                d_mean: 0.25,
                x: 0.625,
                lambda: 0.0,
                log_e: 0.0,
                monitors: vec![],
            };
            let bytes = encode_v1_preserved(&v1).expect("enc");
            let dec_v1 = decode(&bytes).expect("dec");
            let rt = match &dec_v1 {
                DecodedSettlement::V1(r) => encode_v1_preserved(r).expect("re") == bytes,
                DecodedSettlement::V2(_) => false,
            };
            let dec_v2 = DecodedSettlement::V2(SettlementReceipt {
                version: 2,
                study: StudyId(Digest32([0x41; 32])),
                lane: s.lane.clone(),
                segment: s,
                unit: UpdateUnit { ordinal: 0, cut: ts_days(90), snapshots: vec![sid(1)] },
                roster: roster_digest(&[fid(1)]),
                slots: vec![(fid(1), SlotState::Resolved { resolution: cid(1) })],
                missing: 0,
                d_mean: 0.25,
                x: 0.625,
                lambda: 0.0,
                log_e: 0.0,
                monitors: vec![],
            });
            let pe = check_settlement_pool(&[(Digest32([1; 32]), &dec_v1), (Digest32([2; 32]), &dec_v2)]).expect_err("229");
            println!("{{\"version\":1,\"pool_code\":{},\"roundtrip\":{rt}}}", pe.code().0);
        }
        other => {
            eprintln!("unknown settlement_probe step `{other}`");
            std::process::exit(2);
        }
    }
}
