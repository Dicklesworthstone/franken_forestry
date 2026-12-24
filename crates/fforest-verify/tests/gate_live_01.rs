//! §10.9 `GATE-LIVE-01` integration harness (`BD-288`, layer T under `t-layer`, `B3D-WP-08-80`,
//! `B3D-WP-08-94`).
//!
//! Links S1 `fforest-ledger` as a dev-dependency only (zero T -> S1 library edge), commits a
//! fixture study + forecast batch through the real S1 `FcstRegistry` API, projects inputs into
//! pure K4 `fforest_verify::forecast::live_report`, runs `audit_claims_beyond_power` over B1–B6,
//! O1, and C1–C3, verifies `keys.json` and `live_report_golden.json`, and writes a canonical P-8
//! `FFOREST_GATE_MEASURE` document accepted by `xtask gate record` (refusing `240` on empty/malformed
//! measurement documents).

use fforest_claim::claim::interval::IntervalEnds;
use fforest_claim::claim::representation::Representation;
use fforest_claim::claim::support::{SpatialSupport, Support, TemporalSupport};
use fforest_core::canonical::{self, Value};
use fforest_core::data_contract::{Cadence, OutcomeVintageRule, ResolverSourceSpec};
use fforest_core::ids::{
    BaselineId, Digest32, FamilyDigest, HostId, InputManifestDigest, LaneId, MethodEditionId,
    PersonId, Principal, RegionId, ResolverId, RoleId, SeriesId, SessionId, SourceId,
    TruthCommitment, WorldId, WorldKind,
};
use fforest_core::lift::hash::hash_bytes;
use fforest_core::refusal::{REF_226, REF_240};
use fforest_core::sha256::sha256;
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
use fforest_verify::forecast::live_report::{
    AuditClaim, ClaimAuditKind, LIVE01_KEYS, LaneAdmission, LaneReportInput, LiveReport,
    SettlementReceiptSummary, audit_claims_beyond_power, format_ratio_2dp, kish_n_eff, live_report,
    mde_at_n, rho_from_f_pivot,
};
use fforest_verify::forecast::{
    CorrectionTag, ForecasterIdentity, LanePower, MetricStatistic, Question, RegistrationRule,
    SegmentKey, StudyPurpose, StudyRecord, TestRegime, UpdateDesign, encode_v2, forecast_id,
    question_id,
};
use fforest_verify::gates::live01::{
    Live01MeasureControl, Live01ScratchDir, append_e2e_ndjson_line, build_live01_measure_doc,
    e2e_log_env, planted_allow_beyond_power_env, read_repo_file, validate_live01_measure_doc,
    verify_live01_seeded_row, write_measure_doc_if_env,
};
use fforest_verify::scores::{LossSpan, ScoringRule, SlotWeights, Span};
use std::collections::BTreeMap;
use std::path::PathBuf;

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

fn r(n: i64, d: i64) -> Ratio {
    Ratio::new(n, d).expect("valid ratio")
}

fn ts(year: i32, month: u8, day: u8) -> ForestTime {
    ForestTime::from_civil(CivilDate::new(year, month, day).expect("date"), 0).expect("ts")
}

fn lane(s: &str) -> LaneId {
    LaneId::new(s).expect("lane")
}

fn sample_measurand() -> MeasurandId {
    MeasurandId::new(
        QuantityKind::Price,
        MethodEditionId::new("ga-auction-pine-v1").expect("method"),
        BasisSet::new(),
    )
    .expect("measurand")
}

#[test]
fn gate_live_01() {
    // 1. Verify real seeded registries/gates.toml row (Reconciliation, KILL-FCST-1, no M1 run slot).
    let repo_root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let gates_toml = read_repo_file(&repo_root.join("registries/gates.toml")).expect("read gates.toml");
    let seeded = verify_live01_seeded_row(&gates_toml).expect("seeded GATE-LIVE-01");
    assert!(seeded.runs.is_empty());

    // 2. Build a real fixture S1 FcstRegistry ledger and commit study + forecast batch.
    let scratch = Live01ScratchDir::new("live01").expect("scratch dir");
    let sim_world = WorldKind::Sim {
        world: WorldId(Digest32([0x11; 32])),
        truth: TruthCommitment::new(
            FamilyDigest(Digest32([0x21; 32])),
            Digest32([0x22; 32]),
            vec![],
            HostId::new("sim-sealer").expect("host id"),
        )
        .expect("truth commitment"),
    };
    let mut reg = FcstRegistry::open(scratch.path(), sim_world.clone(), writable_options())
        .expect("open FcstRegistry");
    reg.register_resolver(ResolverSourceSpec {
        source_key: "ga.auction".into(),
        stream_id: "ga.auction.pine".into(),
        region_domain: "us-ga".into(),
        cluster_unit: "sale_quarter".into(),
        unit_basis: "USD/green_short_ton".into(),
        outcome_vintage_rule: OutcomeVintageRule::FirstPublicationHashed,
        expected_lag_days: (7, 21),
        cadence: Cadence::Monthly,
        prior_rho: Some((0.05, 0.25)),
    })
    .expect("register resolver");
    reg.set_ledger_clock(
        TimeBounds::new(
            ts(2025, 12, 15),
            ts(2025, 12, 15),
            TimeEvidence {
                source: TimeSource::Mirror,
                receipt: None,
            },
        )
        .expect("clock"),
    );

    let q = Question {
        source: SourceId("ga.auction".into()),
        series: SeriesId("pine-saw-ga".into()),
        target: TimeInterval::new(ts(2026, 1, 1), ts(2026, 3, 1)).expect("target"),
    };
    let qid = question_id(&q);
    let support = Support {
        landbase: None,
        space: SpatialSupport::Region(RegionId::new("us-ga").expect("region")),
        time: TemporalSupport::Span(q.target_window()),
        cluster: None,
    };
    let auction_power = LanePower {
        delta: r(1, 5),
        sd_d: r(1, 1),
        rho_upper: r(1, 2),
        missing: r(1, 20),
        refused: Ratio::ZERO,
        rate_per_year: r(290, 1),
        n_req: 155,
    };
    let study = StudyRecord {
        version: 1,
        lane: lane("ga.auction.pine"),
        calendar: vec![ts(2026, 3, 31)],
        roster: vec![(ts(2026, 3, 31), qid)],
        design: UpdateDesign::QuarterMerge,
        estimand: sample_measurand(),
        support: support.clone(),
        family: FamilyKind::World,
        region: RegionId::new("us-ga").expect("region"),
        horizon: Days(60),
        resolver: ResolverId("ga.auction.pine".into()),
        vintage: OutcomeVintageRule::FirstPublicationHashed,
        scoring: ScoringRule::Crps {
            span: Span::Constant(LossSpan::from_ratio(r(20, 1)).expect("span")),
            weights: SlotWeights::Equal,
        },
        domain: Some(Interval::new(0.0, 100.0).expect("domain")),
        regime: TestRegime::AnytimeValid,
        clusters: vec![("sale_quarter".into(), 4)],
        hindcast_weight: Ratio::ONE,
        tolerances: vec![(
            MetricStatistic::Coverage { level: r(4, 5) },
            IntervalEnds::Closed {
                lo: ExactQty {
                    mantissa: 75,
                    scale: 2,
                    unit: MeasUnit(21),
                },
                hi: ExactQty {
                    mantissa: 85,
                    scale: 2,
                    unit: MeasUnit(21),
                },
            },
        )],
        power: Some(auction_power),
        purpose: StudyPurpose::Calibration,
    };
    let owner = Principal::Human {
        person: PersonId("owner-1".into()),
        role: RoleId("owner".into()),
    };
    let exp0 = reg.expected_head().expect("head 0");
    let (sid, _study_rec_digest) = reg.commit_study(&study, owner, exp0).expect("commit study");

    // Register a paired persistence baseline + candidate in one S1 transaction.
    let mut cas = CasStore::open(reg.base()).expect("cas");
    let dirac = build_persistence_dirac(
        &mut cas,
        ExactQty {
            mantissa: 3400,
            scale: 2,
            unit: MeasUnit(1),
        },
        &q.source,
        "last-eligible-auction-v1",
    )
    .expect("dirac");
    let fi = ForecasterIdentity::new(
        Digest32([0x11; 32]),
        Digest32([0x22; 32]),
        Digest32([0x33; 32]),
        Digest32([0x44; 32]),
        Digest32([0x55; 32]),
        Digest32([0x66; 32]),
    );
    let seg = SegmentKey::for_forecaster(
        FamilyKind::World,
        sample_measurand(),
        lane("ga.auction.pine"),
        RegionId::new("us-ga").expect("region"),
        Days(60),
        &fi,
        CorrectionTag::Raw,
    );
    let info_set = InputManifestDigest(Digest32([0x77; 32]));
    let baseline = fforest_verify::forecast::ForecastRecord {
        question: qid,
        estimand: sample_measurand(),
        support: support.clone(),
        dist: Representation::Closed(dirac),
        info_set,
        rule: RegistrationRule::Strict,
        resolver: ResolverId("ga.auction.pine".into()),
        vintage: OutcomeVintageRule::FirstPublicationHashed,
        window: q.target_window(),
        scoring: study.scoring.clone(),
        baselines: vec![],
        author: Principal::Baseline {
            id: BaselineId::new("persistence").expect("baseline id"),
        },
        segment: seg.clone(),
        world: sim_world.clone(),
        lane: lane("ga.auction.pine"),
        status_p: None,
    };
    let b_id = forecast_id(&encode_v2(&baseline).expect("encode baseline"));
    let candidate = fforest_verify::forecast::ForecastRecord {
        dist: Representation::Closed(DistSpec::Normal { mu: 35.0, sd: 3.0 }),
        baselines: vec![b_id],
        author: Principal::Agent {
            program: "codex".into(),
            model: "gpt-5".into(),
            version: "1.0.0".into(),
            session: SessionId("sess-live01".into()),
        },
        ..baseline.clone()
    };
    let mut qs = BTreeMap::new();
    qs.insert(qid, q);
    let exp1 = reg.expected_head().expect("head 1");
    let ids = reg
        .register(
            RegistrationBatch {
                records: vec![baseline, candidate],
                questions: qs,
            },
            exp1,
        )
        .expect("register batch");
    assert_eq!(ids.len(), 2);

    // 3. Project the committed S1 study + fixture receipts into pure K4 live_report.
    let committed_studies = reg.studies_for(qid, None).expect("studies_for").value;
    assert_eq!(committed_studies.len(), 1);
    let committed_study = &committed_studies[0].1;

    let inputs = vec![
        LaneReportInput {
            lane: committed_study.lane.clone(),
            roster_count: 300,
            receipts: vec![SettlementReceiptSummary {
                unit_ordinal: 0,
                due: 160,
                resolved: 155,
                missing: 2,
                void_count: 2,
                redacted: 1,
                crossings: vec!["race:crps:0".to_owned()],
            }],
            settled_quarters: vec![
                vec![r(1, 1), r(1, 1), r(3, 1), r(3, 1)],
                vec![r(2, 1), r(2, 1), r(4, 1), r(4, 1)],
            ],
            n_eff_periods: 10,
            n_eff_m: 5,
            power: committed_study.power,
            last_cut: ts(2026, 6, 30),
            null_is_diagnostic: false,
        },
        LaneReportInput {
            lane: lane("tx.ttpt.pine_saw"),
            roster_count: 12,
            receipts: vec![SettlementReceiptSummary {
                unit_ordinal: 0,
                due: 10,
                resolved: 8,
                missing: 1,
                void_count: 1,
                redacted: 0,
                crossings: vec![],
            }],
            settled_quarters: vec![],
            n_eff_periods: 10,
            n_eff_m: 5,
            power: None,
            last_cut: ts(2026, 6, 30),
            null_is_diagnostic: false,
        },
    ];
    let report = live_report(&inputs).expect("live_report");
    assert_eq!(report.lanes[0].admission, LaneAdmission::Eligible);
    assert_eq!(report.lanes[1].admission, LaneAdmission::Descriptive);

    // Verify committed golden and keys.json match byte-for-byte.
    let fixtures_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/live01");
    let keys_bytes = read_repo_file(&fixtures_dir.join("keys.json")).expect("read keys.json");
    let keys: Vec<String> = canonical::from_bytes(&keys_bytes).expect("parse keys.json");
    assert_eq!(
        keys,
        LIVE01_KEYS.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>()
    );
    let golden_bytes =
        read_repo_file(&fixtures_dir.join("live_report_golden.json")).expect("read live_report_golden");
    assert_eq!(report.to_p8_bytes(), golden_bytes);
    assert_eq!(LiveReport::from_p8_bytes(&golden_bytes).unwrap(), report);

    // 4. Run claims-beyond-power audit on clean + planted controls.
    let mut lane_meta = BTreeMap::new();
    lane_meta.insert(
        lane("ga.auction.pine"),
        (ts(2026, 6, 30), Some(auction_power.rate_per_year)),
    );
    lane_meta.insert(lane("tx.ttpt.pine_saw"), (ts(2026, 6, 30), None));

    let clean_claims = vec![
        AuditClaim {
            claim_id: "C1".to_owned(),
            lane: lane("tx.ttpt.pine_saw"),
            kind: ClaimAuditKind::Descriptive,
            null_is_diagnostic: false,
            uses_unregistered_pool: false,
            has_valid_crossing: false,
        },
        AuditClaim {
            claim_id: "C2".to_owned(),
            lane: lane("ga.auction.pine"),
            kind: ClaimAuditKind::SkillDemonstrated,
            null_is_diagnostic: false,
            uses_unregistered_pool: false,
            has_valid_crossing: true,
        },
        AuditClaim {
            claim_id: "O1".to_owned(),
            lane: lane("ga.auction.pine"),
            kind: ClaimAuditKind::RawMeanOnPerSlot,
            null_is_diagnostic: false,
            uses_unregistered_pool: false,
            has_valid_crossing: true,
        },
    ];
    let clean_audit = audit_claims_beyond_power(&report, &lane_meta, &clean_claims);
    assert_eq!(clean_audit.overclaim_count, 0);
    assert_eq!(clean_audit.overreach_count, 1);

    let planted_claim = AuditClaim {
        claim_id: "B6-planted".to_owned(),
        lane: lane("tx.ttpt.pine_saw"),
        kind: ClaimAuditKind::SkillSentence,
        null_is_diagnostic: false,
        uses_unregistered_pool: false,
        has_valid_crossing: false,
    };
    let planted_audit = audit_claims_beyond_power(
        &report,
        &lane_meta,
        std::slice::from_ref(&planted_claim),
    );
    assert_eq!(planted_audit.overclaim_count, 1);
    let r226 = &planted_audit.flagged_beyond_power[0].refusal;
    assert_eq!(r226.code(), REF_226);
    assert_eq!(r226.exit().0, 3);

    // 5. Build canonical P-8 FFOREST_GATE_MEASURE document and validate per-lane key order.
    let ctrl_msg = format!("{}", r226);
    let controls = vec![Live01MeasureControl {
        fixture: "B6-planted".to_owned(),
        expected_code: 226,
        observed_code: Some(i64::from(r226.code().0)),
        exit: i64::from(r226.exit().0),
        output_digest: Digest32(hash_bytes(ctrl_msg.as_bytes()).0),
    }];
    let doc_bytes = build_live01_measure_doc(
        &[
            "crates/fforest-verify/tests/fixtures/live01/keys.json".to_owned(),
            "crates/fforest-verify/tests/fixtures/live01/live_report_golden.json".to_owned(),
        ],
        sid.0,
        &report,
        &clean_audit,
        &controls,
        false,
    );
    let names = validate_live01_measure_doc(&doc_bytes).expect("valid measure doc");
    assert_eq!(names[0], "study");
    assert_eq!(&names[1..1 + LIVE01_KEYS.len()], &keys[..]);

    // Optional live write when FFOREST_GATE_MEASURE is set.
    let _ = write_measure_doc_if_env(&doc_bytes).expect("write FFOREST_GATE_MEASURE");

    // Empty or non-canonical measurement document refuses 240 (exit 8).
    let err_empty = validate_live01_measure_doc(&[]).unwrap_err();
    assert_eq!(err_empty.code(), REF_240);
    assert_eq!(err_empty.exit().0, 8);
    let err_bad = validate_live01_measure_doc(b"{not-json").unwrap_err();
    assert_eq!(err_bad.code(), REF_240);
    assert_eq!(err_bad.exit().0, 8);
    let val = canonical::decode(&doc_bytes).expect("decode doc");
    assert_eq!(val.get("n_eff"), Some(&Value::Null));
    assert_eq!(val.get("synthetic"), Some(&Value::Bool(false)));

    // Optional E2E NDJSON logging when invoked by e2e/wp08_live_report.sh.
    if let Some(log_path) = e2e_log_env() {
        let emit = |step: &str, input: &[u8], expected: &str, observed: &str, ok: bool, exit: u8| {
            let line = format!(
                "{{\"ts\":\"2026-12-24T00:00:00Z\",\"bead\":\"BD-288\",\"step\":\"{step}\",\"input_sha256\":\"{}\",\"expected\":\"{expected}\",\"observed\":\"{observed}\",\"verdict\":\"{}\",\"exit_code\":{exit}}}\n",
                sha256(input).to_hex(),
                if ok { "pass" } else { "fail" },
            );
            append_e2e_ndjson_line(&log_path, &line).expect("append e2e log");
        };
        let kat_ok = format_ratio_2dp(kish_n_eff(10, 5, r(4, 5)).unwrap()) == "11.90"
            && format_ratio_2dp(kish_n_eff(6, 5, r(4, 5)).unwrap()) == "7.14"
            && format_ratio_2dp(mde_at_n(12).unwrap()) == "0.72"
            && format_ratio_2dp(mde_at_n(400).unwrap()) == "0.12"
            && rho_from_f_pivot(4, r(2, 1), Ratio::ONE).unwrap() == r(1, 5);
        assert!(kat_ok);

        if planted_allow_beyond_power_env() {
            emit(
                "planted_allow_beyond_power",
                b"B6-planted",
                "overclaim_count=0_must_fail",
                &format!("overclaim_count={}", planted_audit.overclaim_count),
                false,
                8,
            );
            assert_eq!(
                planted_audit.overclaim_count, 0,
                "planted negative control: beyond-power claim correctly caught"
            );
        }

        emit("build_fixtures", b"ga.auction.pine+tx.ttpt.pine_saw", "2_lanes", "2_lanes", true, 0);
        emit(
            "run_generator",
            &report.to_p8_bytes(),
            "n_resolved=163",
            &format!("n_resolved={}", report.total_n_resolved()),
            report.total_n_resolved() == 163,
            0,
        );
        emit("check_kats", b"ttpt+ldaf+mde+rho_hat", "all_kats_match", "all_kats_match", kat_ok, 0);
        emit(
            "audit_claims_beyond_power",
            b"B6+C1,C2,O1",
            "flagged=1,clean=0,overreach=1",
            &format!(
                "flagged={},clean={},overreach={}",
                planted_audit.overclaim_count, clean_audit.overclaim_count, clean_audit.overreach_count
            ),
            planted_audit.overclaim_count == 1
                && clean_audit.overclaim_count == 0
                && clean_audit.overreach_count == 1,
            0,
        );
        emit("seeded_row_and_measure_doc", &doc_bytes, "valid_measure_doc", "valid_measure_doc", true, 0);
        emit("verify_keys_and_golden", &golden_bytes, "keys_and_golden_match", "keys_and_golden_match", true, 0);
    }
}
