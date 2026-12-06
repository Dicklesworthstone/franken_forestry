#![forbid(unsafe_code)]
//! BD-281 E2E probe (`e2e/wp08_resolution.sh`): exercises ADR-FCST-03 `Resolution`
//! (`FMT-RESOLVE-1`), GA FIA restatement (`270`), `G-DATA-OBS` (`256`), `FinalRevisionAtHorizon`,
//! unpinned `258`, and `Void` handling (`Withdrawn` / `NotObservable`).

use fforest_claim::claim::codec::{DecodedClaim, decode_with_table};
use fforest_claim::claim::representation::Representation;
use fforest_claim::claim::support::{SpatialSupport, Support, TemporalSupport};
use fforest_core::data_contract::{
    Cadence, EvidenceMethod, OutcomeVintageRule, OutcomeProductRecord, ResolverSourceSpec, RowState,
};
use fforest_core::ids::{
    BaselineId, Digest32, EvalId, InputManifestDigest, LaneId, MethodEditionId, PersonId,
    Principal, RegionId, ReleaseId, ResolverId, RoleId, SeriesId, SessionId, SnapshotId, SourceId,
};
use fforest_core::refusal::Refusal;
use fforest_core::sha256::sha256;
use fforest_core::snapshot::Snapshot;
use fforest_core::time::{
    CivilDate, Days, ForestTime, TimeBounds, TimeEvidence, TimeInterval, TimeSource, VintageRef,
};
use fforest_core::units::{
    BasisSet, DistSpec, ExactQty, FamilyKind, MeasUnit, MeasurandId, QuantityKind, Ratio,
};
use fforest_ledger::cas::CasStore;
use fforest_ledger::forecast_registry::resolve::{
    SnapshotOutcomeRow, SnapshotPayload, auction_status_table, resolve,
};
use fforest_ledger::forecast_registry::snapshot_import::{
    StagedSnapshotBundle, WitnessOutage, import_snapshot,
};
use fforest_ledger::forecast_registry::{FcstRegistry, RegistrationBatch};
use fforest_ledger::ledger::store::{CellJournal, StorageModel, StoreOptions};
use fforest_verify::forecast::{
    CorrectionTag, ForecastRecord, ForecasterIdentity, Question, RegistrationRule, ResolutionKind,
    SegmentKey, encode_v2, forecast_id, public_real_world, question_id,
};
use fforest_verify::scores::{
    AuctionStatus, LossSpan, PriceNorm, ScoringRule, SlotWeights, Span, StatusSet,
};
use std::collections::BTreeMap;
use std::path::Path;

const EXT4_EVIDENCE: Digest32 = Digest32([0xE4; 32]);

fn d(b: u8) -> Digest32 {
    Digest32([b; 32])
}

fn ts(y: i32, m: u8, day: u8) -> ForestTime {
    ForestTime::from_civil(CivilDate::new(y, m, day).unwrap(), 0).unwrap()
}

fn bounds(t: ForestTime, source: TimeSource) -> TimeBounds {
    TimeBounds::new(t, t, TimeEvidence { source, receipt: None }).unwrap()
}

fn human_mirror() -> Principal {
    Principal::Human {
        person: PersonId("mirror-ops".into()),
        role: RoleId("fforest-mirror".into()),
    }
}

fn agent_author() -> Principal {
    Principal::Agent {
        program: "codex".into(),
        model: "gpt-5".into(),
        version: "1.0.0".into(),
        session: SessionId("sess-bd281".into()),
    }
}

fn opts() -> StoreOptions {
    StoreOptions {
        storage_model: StorageModel::RecordedExt4LinuxX86_64 {
            evidence: EXT4_EVIDENCE,
        },
        ..StoreOptions::default()
    }
}

fn open_reg(dir: &Path, rule: OutcomeVintageRule) -> FcstRegistry {
    let _ = std::fs::remove_dir_all(dir);
    std::fs::create_dir_all(dir).unwrap();
    let mut reg = FcstRegistry::open(dir, public_real_world(), opts()).unwrap();
    reg.set_ledger_clock(bounds(ts(2022, 6, 1), TimeSource::HostClock));
    reg.register_resolver(ResolverSourceSpec {
        source_key: "usfs.fia".into(),
        stream_id: "ga.fia.plot_grm".into(),
        region_domain: "us-ga".into(),
        cluster_unit: "county_panel".into(),
        unit_basis: "ft3/acre/yr".into(),
        outcome_vintage_rule: rule,
        expected_lag_days: (204, 432),
        cadence: Cadence::Annual,
        prior_rho: None,
    })
    .unwrap();
    reg
}

fn ga_question(series: &str) -> Question {
    Question {
        source: SourceId("usfs.fia".into()),
        series: SeriesId(series.into()),
        target: TimeInterval::new(ts(2022, 1, 1), ts(2023, 1, 1)).unwrap(),
    }
}

fn fia_measurand() -> MeasurandId {
    MeasurandId::new(
        QuantityKind::Volume,
        MethodEditionId::new("fia-grm-v1").unwrap(),
        BasisSet::new(),
    )
    .unwrap()
}

fn register_ga_forecast(
    reg: &mut FcstRegistry,
    q: &Question,
    vintage: OutcomeVintageRule,
    scoring: ScoringRule,
    status_p: Option<Vec<(AuctionStatus, Ratio)>>,
) {
    let fi = ForecasterIdentity::new(d(1), d(2), d(3), d(4), d(5), d(6));
    let m = fia_measurand();
    let b = ForecastRecord {
        question: question_id(q),
        estimand: m.clone(),
        support: Support {
            landbase: None,
            space: SpatialSupport::Region(RegionId::new("us-ga").unwrap()),
            time: TemporalSupport::Span(q.target_window()),
            cluster: None,
        },
        dist: Representation::Closed(DistSpec::Normal { mu: 100.0, sd: 10.0 }),
        info_set: InputManifestDigest(d(0x55)),
        rule: RegistrationRule::Availability,
        resolver: ResolverId("ga.fia.plot_grm".into()),
        vintage,
        window: q.target_window(),
        scoring,
        baselines: vec![],
        author: Principal::Baseline {
            id: BaselineId::new("persistence").unwrap(),
        },
        segment: SegmentKey::for_forecaster(
            FamilyKind::World,
            m,
            LaneId::new("ga.fia.plot_grm").unwrap(),
            RegionId::new("us-ga").unwrap(),
            Days(365),
            &fi,
            CorrectionTag::Raw,
        ),
        world: public_real_world(),
        lane: LaneId::new("ga.fia.plot_grm").unwrap(),
        status_p,
    };
    let bid = forecast_id(&encode_v2(&b).unwrap());
    let mut c = b.clone();
    c.author = agent_author();
    c.baselines = vec![bid];
    let h = reg.expected_head().unwrap();
    reg.register(
        RegistrationBatch {
            records: vec![b, c],
            questions: BTreeMap::new(),
        },
        h,
    )
    .unwrap();
}

fn make_snap(release: &str, published: ForestTime, blob: Vec<u8>) -> (StagedSnapshotBundle, SnapshotId) {
    let src = SourceId("usfs.fia".into());
    let snap = Snapshot::new(
        src.clone(),
        VintageRef {
            source: src,
            tag: format!("{release}-{}", published.as_micros()),
        },
        ReleaseId(release.into()),
        bounds(published, TimeSource::Publisher),
        sha256(&blob),
        published,
        sha256(b"terms-v1"),
        human_mirror(),
    )
    .unwrap();
    let sid = snap.id();
    (
        StagedSnapshotBundle {
            snapshot_bytes: snap.p8_bytes(),
            publisher_blob: blob,
            mirror_receipt: None,
        },
        sid,
    )
}

fn scalar_blob(
    q: &Question,
    val: i128,
    method: EvidenceMethod,
    origin: Principal,
    row_state: RowState,
) -> Vec<u8> {
    SnapshotPayload {
        rows: vec![SnapshotOutcomeRow {
            series: q.series.clone(),
            valid: q.target,
            product: OutcomeProductRecord {
                product_id: "ga-fia-grm".into(),
                source_key: "usfs.fia".into(),
                method,
                measurand: fia_measurand(),
                evalid: Some(EvalId("GA-2023".into())),
            },
            row_state,
            value: Some(ExactQty {
                mantissa: val,
                scale: 0,
                unit: MeasUnit(1),
            }),
            auction_status: None,
            auction_price: None,
            origin,
        }],
    }
    .p8_bytes()
    .unwrap()
}

fn default_crps() -> ScoringRule {
    ScoringRule::Crps {
        span: Span::Constant(LossSpan::from_ratio(Ratio::new(50, 1).unwrap()).unwrap()),
        weights: SlotWeights::Equal,
    }
}

fn exit_refusal(r: Refusal) -> ! {
    eprintln!("{}: {:?}", r.code(), r.where_());
    std::process::exit(i32::from(r.exit().0));
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() != 3 {
        eprintln!("usage: resolution_probe <step> <scratch_dir>");
        std::process::exit(2);
    }
    let step = args[1].as_str();
    let dir = Path::new(&args[2]).join(step);

    match step {
        "import_snapshots" => {
            let mut reg = open_reg(&dir, OutcomeVintageRule::FirstPublicationHashed);
            let q = ga_question("ga-pine-grm");
            for (day, val) in [
                (ts(2023, 5, 19), 102),
                (ts(2023, 11, 3), 99),
                (ts(2025, 2, 12), 95),
            ] {
                let blob = scalar_blob(
                    &q,
                    val,
                    EvidenceMethod::DesignBasedEstimate,
                    human_mirror(),
                    RowState::Emitted,
                );
                let (b, sid) = make_snap("GA-2023", day, blob);
                let h = reg.expected_head().unwrap();
                import_snapshot(&mut reg, &b, sid, h, &WitnessOutage).unwrap();
            }
            println!("imported=3");
        }
        "resolve_first" => {
            let mut reg = open_reg(&dir, OutcomeVintageRule::FirstPublicationHashed);
            let q = ga_question("ga-pine-grm");
            register_ga_forecast(
                &mut reg,
                &q,
                OutcomeVintageRule::FirstPublicationHashed,
                default_crps(),
                None,
            );
            let pub0 = ts(2023, 5, 19);
            let blob = scalar_blob(
                &q,
                102,
                EvidenceMethod::DesignBasedEstimate,
                human_mirror(),
                RowState::Emitted,
            );
            let (b0, sid0) = make_snap("GA-2023", pub0, blob);
            let h0 = reg.expected_head().unwrap();
            import_snapshot(&mut reg, &b0, sid0, h0, &WitnessOutage).unwrap();
            let h1 = reg.expected_head().unwrap();
            let rep = resolve(&mut reg, &q, h1).unwrap();
            assert_eq!(rep.scored.kind, ResolutionKind::First);
            assert_eq!(rep.scored.snapshot, sid0);
            println!("resolved_first={}", rep.record.to_hex());
        }
        "restated_1_2" => {
            let mut reg = open_reg(&dir, OutcomeVintageRule::FirstPublicationHashed);
            let q = ga_question("ga-pine-grm");
            register_ga_forecast(
                &mut reg,
                &q,
                OutcomeVintageRule::FirstPublicationHashed,
                default_crps(),
                None,
            );
            let (b0, sid0) = make_snap(
                "GA-2023",
                ts(2023, 5, 19),
                scalar_blob(
                    &q,
                    102,
                    EvidenceMethod::DesignBasedEstimate,
                    human_mirror(),
                    RowState::Emitted,
                ),
            );
            let h = reg.expected_head().unwrap();
            import_snapshot(&mut reg, &b0, sid0, h, &WitnessOutage).unwrap();
            let h = reg.expected_head().unwrap();
            resolve(&mut reg, &q, h).unwrap();

            for (day, val) in [(ts(2023, 11, 3), 99), (ts(2025, 2, 12), 95)] {
                let (b, sid) = make_snap(
                    "GA-2023",
                    day,
                    scalar_blob(
                        &q,
                        val,
                        EvidenceMethod::DesignBasedEstimate,
                        human_mirror(),
                        RowState::Emitted,
                    ),
                );
                let h = reg.expected_head().unwrap();
                import_snapshot(&mut reg, &b, sid, h, &WitnessOutage).unwrap();
            }
            let h = reg.expected_head().unwrap();
            match resolve(&mut reg, &q, h) {
                Ok(_) => std::process::exit(1),
                Err(r) => exit_refusal(r),
            }
        }
        "agent_outcome_256" => {
            let mut reg = open_reg(&dir, OutcomeVintageRule::FirstPublicationHashed);
            let q = ga_question("ga-agent");
            register_ga_forecast(
                &mut reg,
                &q,
                OutcomeVintageRule::FirstPublicationHashed,
                default_crps(),
                None,
            );
            let (b, sid) = make_snap(
                "GA-AGENT",
                ts(2023, 5, 19),
                scalar_blob(
                    &q,
                    102,
                    EvidenceMethod::ModelBasedEstimate,
                    agent_author(),
                    RowState::Emitted,
                ),
            );
            let h = reg.expected_head().unwrap();
            import_snapshot(&mut reg, &b, sid, h, &WitnessOutage).unwrap();
            let h = reg.expected_head().unwrap();
            match resolve(&mut reg, &q, h) {
                Ok(_) => std::process::exit(1),
                Err(r) => exit_refusal(r),
            }
        }
        "final_revision_at_horizon" => {
            let lag_rule = OutcomeVintageRule::FinalRevisionAtHorizon { lag_days: 30 };
            let mut reg = open_reg(&dir, lag_rule);
            let q = ga_question("ga-lag");
            register_ga_forecast(&mut reg, &q, lag_rule, default_crps(), None);
            let t0 = ts(2023, 5, 19);
            let t20 = t0.checked_add_days(20).unwrap();
            let (b0, s0) = make_snap(
                "GA-LAG",
                t0,
                scalar_blob(
                    &q,
                    100,
                    EvidenceMethod::DesignBasedEstimate,
                    human_mirror(),
                    RowState::Emitted,
                ),
            );
            let (b1, s1) = make_snap(
                "GA-LAG",
                t20,
                scalar_blob(
                    &q,
                    105,
                    EvidenceMethod::DesignBasedEstimate,
                    human_mirror(),
                    RowState::Emitted,
                ),
            );
            for (b, s) in [(b0, s0), (b1, s1)] {
                let h = reg.expected_head().unwrap();
                import_snapshot(&mut reg, &b, s, h, &WitnessOutage).unwrap();
            }
            let h = reg.expected_head().unwrap();
            let rep = resolve(&mut reg, &q, h).unwrap();
            assert_eq!(rep.scored.snapshot, s1);
            let claim_journal = CellJournal::open(
                reg.base(),
                fforest_core::ids::CELL_CLAIM,
                public_real_world(),
                opts(),
            )
            .unwrap();
            let recs = claim_journal.records().unwrap();
            let cas = CasStore::open(reg.base()).unwrap();
            let raw = cas.get(recs[0].body, 16 * 1024 * 1024).unwrap();
            let DecodedClaim::V2(claim) = decode_with_table(&raw, &auction_status_table()).unwrap()
            else {
                panic!("expected v2 claim");
            };
            assert_eq!(claim.time.available.lo, t0);
            println!("final_revision_at_horizon=ok");
        }
        "unpinned_258" => {
            let mut reg = open_reg(&dir, OutcomeVintageRule::FirstPublicationHashed);
            let q = ga_question("ga-unpinned");
            register_ga_forecast(
                &mut reg,
                &q,
                OutcomeVintageRule::FirstPublicationHashed,
                default_crps(),
                None,
            );
            let h = reg.expected_head().unwrap();
            match resolve(&mut reg, &q, h) {
                Ok(_) => std::process::exit(1),
                Err(r) => exit_refusal(r),
            }
        }
        "void_outcomes" => {
            let mut reg = open_reg(&dir, OutcomeVintageRule::FirstPublicationHashed);
            // 1. NotObservable -> Void
            let q_nobs = ga_question("ga-nobs");
            register_ga_forecast(
                &mut reg,
                &q_nobs,
                OutcomeVintageRule::FirstPublicationHashed,
                default_crps(),
                None,
            );
            let (b_n, s_n) = make_snap(
                "GA-NOBS",
                ts(2023, 5, 19),
                scalar_blob(
                    &q_nobs,
                    0,
                    EvidenceMethod::DesignBasedEstimate,
                    human_mirror(),
                    RowState::NotObservable,
                ),
            );
            let h = reg.expected_head().unwrap();
            import_snapshot(&mut reg, &b_n, s_n, h, &WitnessOutage).unwrap();
            let h = reg.expected_head().unwrap();
            let rep_n = resolve(&mut reg, &q_nobs, h).unwrap();
            assert_eq!(rep_n.scored.kind, ResolutionKind::Void);
            assert!(rep_n.scored.conditional.is_none());

            // 2. Auction Withdrawn outside StatusSet -> Void
            let q_auc = ga_question("ga-auc-withdrawn");
            let sp = vec![
                (AuctionStatus::AwardPriced, Ratio::new(1, 2).unwrap()),
                (AuctionStatus::NoAward, Ratio::new(1, 2).unwrap()),
            ];
            let auc_rule = ScoringRule::AuctionOutcome {
                statuses: StatusSet::new(vec![AuctionStatus::AwardPriced, AuctionStatus::NoAward])
                    .unwrap(),
                norm: PriceNorm::UpsetRate,
                w: Ratio::ONE,
                span: Span::Constant(LossSpan::from_ratio(Ratio::new(2, 1).unwrap()).unwrap()),
                weights: SlotWeights::Equal,
            };
            register_ga_forecast(
                &mut reg,
                &q_auc,
                OutcomeVintageRule::FirstPublicationHashed,
                auc_rule,
                Some(sp),
            );
            let auc_blob = SnapshotPayload {
                rows: vec![SnapshotOutcomeRow {
                    series: q_auc.series.clone(),
                    valid: q_auc.target,
                    product: OutcomeProductRecord {
                        product_id: "ga-auc".into(),
                        source_key: "usfs.fia".into(),
                        method: EvidenceMethod::AdministrativeReport,
                        measurand: fia_measurand(),
                        evalid: None,
                    },
                    row_state: RowState::Emitted,
                    value: None,
                    auction_status: Some(AuctionStatus::Withdrawn),
                    auction_price: None,
                    origin: human_mirror(),
                }],
            }
            .p8_bytes()
            .unwrap();
            let (b_a, s_a) = make_snap("GA-AUC", ts(2023, 5, 19), auc_blob);
            let h = reg.expected_head().unwrap();
            import_snapshot(&mut reg, &b_a, s_a, h, &WitnessOutage).unwrap();
            let h = reg.expected_head().unwrap();
            let rep_a = resolve(&mut reg, &q_auc, h).unwrap();
            assert_eq!(rep_a.scored.kind, ResolutionKind::Void);
            assert!(rep_a.scored.conditional.is_none());
            println!("void_outcomes=ok");
        }
        other => {
            eprintln!("unknown step: {other}");
            std::process::exit(2);
        }
    }
}
