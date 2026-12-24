#![cfg(feature = "t-layer")]
//! §10.9 `KILL-CAL-1` S1-linked integration drill (`BD-295`, layer T under `t-layer`,
//! `B3D-WP-06b-01`, `B3D-WP-08-83`, `B3D-WP-08-84`, `B3D-WP-08-86`, `B3D-WP-08-94`,
//! `B3D-WP-07b-102`).
//!
//! Links S1 `fforest-ledger` as a dev-dependency only (zero T -> S1 library edge), commits real
//! `FMT-STUDY-1` studies to `CELL-FCST`, stores per-lane kind-Null `CalCampaignResult` objects
//! in real `CasStore`, runs `run_kill_cal1_drill`, and verifies deterministic §36.1 decision-entry
//! and unarmed-kill `KillAssessment` exports.

use fforest_claim::claim::support::{SpatialSupport, Support, TemporalSupport};
use fforest_core::data_contract::OutcomeVintageRule;
use fforest_core::evidence_outcome::EvidenceOutcome;
use fforest_core::ids::{
    Digest32, FamilyDigest, LandbaseId, LaneId, PersonId, Principal, QuestionId, RegionId,
    ResolverId, RoleId, WorldId, WorldKind,
};
use fforest_core::refusal::{REF_218, Refusal};
use fforest_core::time::{CivilDate, Days, ForestTime};
use fforest_core::units::{FamilyKind, Interval, MeasurandId, Ratio};
use fforest_ledger::cas::CasStore;
use fforest_ledger::forecast_registry::FcstRegistry;
use fforest_ledger::ledger::store::{StorageModel, StoreOptions};
use fforest_verify::forecast::cal::{
    CalCampaignKind, CalCampaignResult, CalRunPlan, CalWorldRow, calibration_suite_digests,
};
use fforest_verify::forecast::study::{StudyPurpose, StudyRecord, TestRegime, UpdateDesign};
use fforest_verify::gates::GateScratchDir;
use fforest_verify::gates::cal_plan::PlanCasStore;
use fforest_verify::gates::kill_cal1::{
    KillCal1DrillRequest, KillCal1ExportMeta, KillCal1LaneSpec, export_kill_cal1_artifacts,
    run_kill_cal1_drill,
};
use fforest_verify::gates::live01::Live01ScratchDir;
use fforest_verify::scores::{LossSpan, ScoringRule, SlotWeights, Span};
use std::collections::BTreeMap;

struct LedgerCasAdapter(CasStore);

impl PlanCasStore for LedgerCasAdapter {
    fn put_bytes(&mut self, bytes: &[u8]) -> Result<Digest32, Refusal> {
        self.0
            .put_bytes(bytes)
            .map(|s| s.root)
            .map_err(|_| Refusal::at(REF_218, "kill_cal1_drill.cas_put").expect("218"))
    }
    fn get_bytes(&self, root: Digest32, limit: u64) -> Result<Vec<u8>, Refusal> {
        self.0
            .get(root, limit)
            .map_err(|_| Refusal::at(REF_218, "kill_cal1_drill.cas_get").expect("218"))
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

fn make_study(lane_name: &str, seed_byte: u8) -> StudyRecord {
    let mut roster = Vec::new();
    for i in 0..24u8 {
        let mut b = [seed_byte; 32];
        b[0] = i;
        roster.push((ts_days(100 + i64::from(i) * 30), QuestionId(Digest32(b))));
    }
    let calendar: Vec<ForestTime> = (0..24i64).map(|i| ts_days(100 + i * 30)).collect();
    StudyRecord {
        version: 1,
        lane: LaneId::new(lane_name).expect("lane"),
        calendar,
        roster,
        design: UpdateDesign::FixedEpisodePeriods,
        estimand: MeasurandId::new(
            fforest_core::units::QuantityKind::Volume,
            fforest_core::ids::MethodEditionId::new("pine.sawtimber.stumpage").expect("m"),
            fforest_core::units::BasisSet::new(),
        )
        .expect("meas"),
        support: Support {
            landbase: None,
            space: SpatialSupport::Region(RegionId::new("tx-east").expect("reg")),
            time: TemporalSupport::Span(Interval::new(ts_days(100), ts_days(820)).expect("iv")),
            cluster: None,
        },
        family: FamilyKind::World,
        region: RegionId::new("tx-east").expect("reg"),
        horizon: Days(60),
        resolver: ResolverId::new(lane_name).expect("res"),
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

fn make_null_obj(plan: &CalRunPlan, worlds: u32, alarmed: u32) -> CalCampaignResult {
    let mut rows = Vec::with_capacity(worlds as usize);
    for w in 0..worlds {
        let mut b = [0u8; 32];
        b[0..4].copy_from_slice(&w.to_le_bytes());
        b[4] = 0x95;
        rows.push(CalWorldRow {
            world: WorldId(Digest32(b)),
            challenge: None,
            j: None,
            stack: vec![(5.0, 15.0, true); 48],
            foil: vec![],
            realized: vec![10.0; 48],
            pit: vec![if w < alarmed { 0.99 } else { 0.5 }; 48],
            true_width: vec![10.0; 48],
            missing: vec![false; 48],
            first_alarm: vec![],
        });
    }
    CalCampaignResult {
        plan: plan.digest(),
        kind: CalCampaignKind::Null,
        transcript: Digest32([0x77; 32]),
        rows,
        stated: vec![],
    }
}

#[test]
fn kill_cal1_drill_end_to_end_s1_studies_and_cas() {
    let scratch = Live01ScratchDir::new("kill_cal1_drill").expect("scratch");
    let world = WorldKind::Sim {
        world: WorldId(Digest32([0x95; 32])),
        truth: fforest_core::ids::TruthCommitment::new(
            FamilyDigest(Digest32([0x96; 32])),
            Digest32([0x97; 32]),
            vec![],
            fforest_core::ids::HostId::new("sim-kill-cal1").expect("host"),
        )
        .expect("truth"),
    };
    let mut reg = FcstRegistry::open(scratch.path(), world, writable_options()).expect("open");
    reg.set_fixture_clock(ts_days(10), ts_days(10)).expect("clk");
    let human = Principal::Human {
        person: PersonId::new("alice").expect("p"),
        role: RoleId::new("owner").expect("r"),
    };

    // Commit two real FMT-STUDY-1 studies to CELL-FCST.
    let s_ttpt = make_study("tx.ttpt.stumpage", 0x11);
    let h0 = reg.expected_head().expect("h0");
    let (_, ttpt_rec_d) = reg.commit_study(&s_ttpt, human.clone(), h0).expect("ttpt");

    let s_ppi = make_study("us.bls.wpu0811", 0x22);
    let h1 = reg.expected_head().expect("h1");
    let (_, ppi_rec_d) = reg.commit_study(&s_ppi, human.clone(), h1).expect("ppi");

    let lb = LandbaseId(Digest32([0x11; 32]));
    let fam = FamilyDigest(Digest32([0x22; 32]));
    let mem = Digest32([0x33; 32]);
    let suite = calibration_suite_digests(lb, fam, mem);
    let plan = CalRunPlan::design_v1(lb, fam, mem, suite);

    let mut cas = LedgerCasAdapter(CasStore::open(scratch.path()).expect("cas"));
    let obj_ttpt = make_null_obj(&plan, 100, 84); // fired!
    let obj_ppi = make_null_obj(&plan, 100, 25); // quiet!
    let d_ttpt = obj_ttpt.digest().expect("d1");
    let d_ppi = obj_ppi.digest().expect("d2");
    let r_ttpt = cas.put_bytes(&obj_ttpt.p8_bytes().expect("p8")).expect("put1");
    let r_ppi = cas.put_bytes(&obj_ppi.p8_bytes().expect("p8")).expect("put2");

    let mut lane_map = BTreeMap::new();
    lane_map.insert(ttpt_rec_d, (r_ttpt, d_ttpt));
    lane_map.insert(ppi_rec_d, (r_ppi, d_ppi));

    let specs = [
        KillCal1LaneSpec {
            lane: s_ttpt.lane.clone(),
            study_digest: ttpt_rec_d,
            section_10_4_uses_monitor_or_gate: true,
            is_fia: false,
            study_exists_at_drill: true,
            has_frozen_calendar: true,
            has_frozen_missingness: true,
            full_block_roster_sizes: vec![2; 24],
        },
        KillCal1LaneSpec {
            lane: s_ppi.lane.clone(),
            study_digest: ppi_rec_d,
            section_10_4_uses_monitor_or_gate: true,
            is_fia: false,
            study_exists_at_drill: true,
            has_frozen_calendar: true,
            has_frozen_missingness: true,
            full_block_roster_sizes: vec![2; 24],
        },
    ];
    let req = KillCal1DrillRequest {
        plan: &plan,
        cal02_record_id: Digest32([0x10; 32]),
        cal02_expected_null_digest: Digest32([0x20; 32]),
        actual_null_digest: Digest32([0x20; 32]),
        suite_digests: suite,
        replay_argv: vec![
            "cargo".into(),
            "test".into(),
            "--locked".into(),
            "-p".into(),
            "fforest-verify".into(),
            "--release".into(),
            "--features".into(),
            "t-layer".into(),
            "--test".into(),
            "kill_cal1_drill".into(),
        ],
        lanes: &specs,
        lane_objects_in_cal02_doc: &lane_map,
    };

    let rep = run_kill_cal1_drill(&cas, &req).expect("drill");
    assert_eq!(rep.lanes.len(), 2);
    assert!(rep.lanes[0].fired);
    assert_eq!(rep.lanes[0].outcome, EvidenceOutcome::ConfirmedHarmful);
    assert!(!rep.lanes[1].fired);
    assert_eq!(rep.lanes[1].outcome, EvidenceOutcome::ConfirmedUseful);
    assert_eq!(rep.overall_outcome, EvidenceOutcome::ConfirmedHarmful);

    let out_dir = GateScratchDir::new("kill_cal1_int_export").expect("out");
    let meta = KillCal1ExportMeta {
        decision_id: "DEC-KILL-CAL-1-M1-INT".to_owned(),
        slug: "kill-cal-1-m1-int".to_owned(),
        date: CivilDate::new(2026, 12, 24).expect("d"),
        author: human,
        supersedes: None,
        measurement_doc_digest: Digest32([0x77; 32]),
    };
    let exported = export_kill_cal1_artifacts(out_dir.path(), &rep, &meta).expect("export");
    assert!(exported.decision_path.exists());
    assert!(exported.assessment_path.exists());
    assert!(exported.artifact_path.exists());
}
