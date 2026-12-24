//! §10.9 Layer-T `KILL-CAL-1` control-replay drill, §36.1 decision-entry & unarmed-kill
//! `KillAssessment` exporter, and BD-270 / BD-276 integration (`BD-295`, `t-layer` feature,
//! `B3D-WP-06b-01`, `B3D-WP-08-83`, `B3D-WP-08-84`, `B3D-WP-08-86`, `B3D-WP-08-94`,
//! `B3D-WP-07b-102`).
//!
//! Pure Layer T library: zero `fforest-ledger` dependency (`B3D-WP-08-94`); consumes S0 types,
//! `CalCampaignResult` P-8 bytes, and [`PlanCasStore`].

use crate::forecast::cal::{CalCampaignResult, CalRunPlan};
use crate::forecast::cal_eval::{KillCal1LaneInput, KillCal1LaneOutcome, kill_cal1_count};
use crate::forecast::investigation::AlarmCandidate;
use crate::gates::cal_plan::PlanCasStore;
use crate::gates::validate_decision_entry;
use crate::monitors::{MonitorKind, NullBasis};
use fforest_core::canonical::{self, Canonical, Value, obj};
use fforest_core::evidence_outcome::{
    EvidenceOutcome, KILL_ASSESSMENT_DOMAIN, KillAssessment, SUPPORT_DOMAIN,
};
use fforest_core::ids::{Digest32, KillId, LaneId, Principal};
use fforest_core::lift::hash::hash_bytes;
use fforest_core::refusal::{REF_218, REF_240, Refusal};
use fforest_core::time::CivilDate;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

/// Unarmed kill id in §37 (no `registries/gates.toml` row per `B3D-WP-06b-01`).
pub const KILL_CAL_1_ID: &str = "KILL-CAL-1";
/// Plan bead id required in decision entry `bead` (`B3D-WP-00-15`).
pub const BD_295_PLAN_ID: &str = "BD-295";
/// Standard replay shape length: first 24 frozen `UpdateUnit`s (`B3D-WP-08-86`).
pub const KILL_CAL1_FIRST_UNITS: usize = 24;

fn r218(loc: &str) -> Refusal {
    Refusal::at(REF_218, loc).expect("owned refusal 218")
}

fn r240(loc: &str) -> Refusal {
    Refusal::at(REF_240, loc).expect("owned refusal 240")
}

/// Candidate real forecast lane metadata read from a committed `StudyRecord` (`B3D-WP-08-86`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KillCal1LaneSpec {
    pub lane: LaneId,
    pub study_digest: Digest32,
    /// True iff this lane's §10.4 permitted use includes a calibration monitor or a gate.
    pub section_10_4_uses_monitor_or_gate: bool,
    /// True iff this is an FIA lane (chosen only when its M1 study exists).
    pub is_fia: bool,
    pub study_exists_at_drill: bool,
    /// True iff the study has a frozen update calendar and registration-time missingness pattern.
    pub has_frozen_calendar: bool,
    pub has_frozen_missingness: bool,
    /// Full frozen per-block due-roster sizes; replay slices the first 24 frozen `UpdateUnit`s.
    pub full_block_roster_sizes: Vec<usize>,
}

impl KillCal1LaneSpec {
    /// Extract the lane's replay shape: its first 24 frozen `UpdateUnit`s (`B3D-WP-08-86`).
    pub fn first_24_roster_sizes(&self) -> Vec<usize> {
        self.full_block_roster_sizes
            .iter()
            .copied()
            .take(KILL_CAL1_FIRST_UNITS)
            .collect()
    }
}

/// Choose lanes eligible for `KILL-CAL-1` (`B3D-WP-08-86`): every lane with a committed
/// `StudyRecord` at the drill whose §10.4 use includes a monitor or a gate (FIA included iff
/// its study exists at M1).
pub fn select_kill_cal1_lanes(specs: &[KillCal1LaneSpec]) -> Vec<&KillCal1LaneSpec> {
    specs
        .iter()
        .filter(|s| s.study_exists_at_drill && s.section_10_4_uses_monitor_or_gate)
        .collect()
}

/// Complete `KILL-CAL-1` drill report across all chosen real lanes (`BD-295`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KillCal1DrillReport {
    pub cal02_record_id: Digest32,
    pub null_result_digest: Digest32,
    pub replay_argv: Vec<String>,
    pub suite_digests: [Digest32; 3],
    pub lanes: Vec<KillCal1LaneOutcome>,
    /// Overall `EvidenceOutcome` rolled up across lanes (worst-case severity:
    /// `InvalidMechanism` > `ConfirmedHarmful` > `BlockedByData` > `ConfirmedUseful`).
    pub overall_outcome: EvidenceOutcome,
}

impl KillCal1DrillReport {
    /// Return every `(study_digest, object_digest)` pair bound in `KillAssessment.support`
    /// (`B3D-WP-07b-102`).
    pub fn lane_object_pairs(&self) -> Vec<(Digest32, Digest32)> {
        self.lanes
            .iter()
            .filter_map(|l| l.object_digest.map(|od| (l.study_digest, od)))
            .collect()
    }
}

/// Inputs binding one `KILL-CAL-1` drill execution (`BD-295`).
#[derive(Clone, Debug)]
pub struct KillCal1DrillRequest<'a> {
    pub plan: &'a CalRunPlan,
    pub cal02_record_id: Digest32,
    /// Null `CalCampaignResult` digest listed in the `GATE-CAL-02` record's `inputs`.
    pub cal02_expected_null_digest: Digest32,
    /// Actual digest of the retained `GATE-CAL-02` null `CalCampaignResult` in CAS.
    pub actual_null_digest: Digest32,
    /// Suite `FMT-NULL-1` digests used by the drill (must equal `plan.suite()`).
    pub suite_digests: [Digest32; 3],
    /// Exact evaluating replay argv recorded in the decision entry's `outcome`.
    pub replay_argv: Vec<String>,
    /// Chosen real lanes.
    pub lanes: &'a [KillCal1LaneSpec],
    /// Map from `study_digest` to `(cas_root, expected_object_digest)` listed in BD-261's
    /// `GATE-CAL-02` measurement document (`B3D-WP-07b-102`).
    pub lane_objects_in_cal02_doc: &'a BTreeMap<Digest32, (Digest32, Digest32)>,
}

/// Execute the `KILL-CAL-1` control-replay drill over CAS-stored per-lane Null objects (`BD-295`).
///
/// Refuses `FFOREST-REF-218` (exit 8) if:
/// - `actual_null_digest != cal02_expected_null_digest`,
/// - `suite_digests` differs from `plan.suite()`,
/// - a listed per-lane CAS root cannot be resolved in `store`,
/// - any per-lane Null row carries a non-empty `foil` (`B3D-WP-07b-102`).
pub fn run_kill_cal1_drill<S: PlanCasStore>(
    store: &S,
    req: &KillCal1DrillRequest<'_>,
) -> Result<KillCal1DrillReport, Refusal> {
    if req.actual_null_digest != req.cal02_expected_null_digest {
        return Err(r218("gates.kill_cal1.null_set_digest_mismatch"));
    }
    if req.plan.suite() != req.suite_digests.as_slice() {
        return Err(r218("gates.kill_cal1.suite_mismatch"));
    }

    let chosen = select_kill_cal1_lanes(req.lanes);
    let mut outcomes = Vec::with_capacity(chosen.len());

    for spec in chosen {
        let roster_24 = spec.first_24_roster_sizes();
        let (expected_obj, loaded_result) = if !spec.has_frozen_calendar || !spec.has_frozen_missingness {
            (None, None)
        } else if let Some(&(cas_root, expected_dig)) =
            req.lane_objects_in_cal02_doc.get(&spec.study_digest)
        {
            let raw = store.get_bytes(cas_root, 64 * 1024 * 1024)?;
            let decoded = CalCampaignResult::decode(&raw)?;
            // B3D-WP-07b-102: refuse 218 on load if any Null row has non-empty foil.
            for row in &decoded.rows {
                if !row.foil.is_empty() {
                    return Err(r218("gates.kill_cal1.null_row_foil_nonempty"));
                }
            }
            (Some(expected_dig), Some(decoded))
        } else {
            return Err(r218("gates.kill_cal1.lane_object_missing"));
        };

        let lane_in = KillCal1LaneInput {
            lane: spec.lane.clone(),
            study_digest: spec.study_digest,
            expected_object_digest: expected_obj,
            has_frozen_calendar: spec.has_frozen_calendar,
            has_frozen_missingness: spec.has_frozen_missingness,
            per_block_roster_sizes: roster_24,
            result: loaded_result,
        };
        outcomes.push(kill_cal1_count(&lane_in)?);
    }

    let overall_outcome = if outcomes
        .iter()
        .any(|o| o.outcome == EvidenceOutcome::InvalidMechanism)
    {
        EvidenceOutcome::InvalidMechanism
    } else if outcomes
        .iter()
        .any(|o| o.outcome == EvidenceOutcome::ConfirmedHarmful)
    {
        EvidenceOutcome::ConfirmedHarmful
    } else if outcomes
        .iter()
        .any(|o| o.outcome == EvidenceOutcome::BlockedByData)
    {
        EvidenceOutcome::BlockedByData
    } else {
        EvidenceOutcome::ConfirmedUseful
    };

    Ok(KillCal1DrillReport {
        cal02_record_id: req.cal02_record_id,
        null_result_digest: req.actual_null_digest,
        replay_argv: req.replay_argv.clone(),
        suite_digests: req.suite_digests,
        lanes: outcomes,
        overall_outcome,
    })
}

/// Build `BD-276` [`AlarmCandidate`]s for a fired lane: `Coverage` and `SequentialPit` carry
/// `NullBasis::Diagnostic` so `scan_alarms` opens ZERO `InvestigationCase`s while two-sided
/// `Cusum` stays as the sole fast-shift detector (`B3D-WP-08-86`).
pub fn fired_lane_alarm_candidates(
    lane_outcome: &KillCal1LaneOutcome,
    segment: crate::forecast::SegmentKey,
    epoch: u32,
) -> Vec<AlarmCandidate> {
    if !lane_outcome.fired {
        return vec![];
    }
    vec![
        AlarmCandidate {
            key: crate::forecast::investigation::MonitorKey {
                segment: segment.clone(),
                monitor: MonitorKind::Coverage,
                epoch,
            },
            basis: NullBasis::Diagnostic,
            e: 250.0,
            threshold: 200.0,
        },
        AlarmCandidate {
            key: crate::forecast::investigation::MonitorKey {
                segment: segment.clone(),
                monitor: MonitorKind::SequentialPit,
                epoch,
            },
            basis: NullBasis::Diagnostic,
            e: 250.0,
            threshold: 200.0,
        },
        AlarmCandidate {
            key: crate::forecast::investigation::MonitorKey {
                segment,
                monitor: MonitorKind::Cusum,
                epoch,
            },
            basis: NullBasis::Diagnostic,
            e: 250.0,
            threshold: 200.0,
        },
    ]
}

/// Metadata required to write the §36.1 `KILL-CAL-1` decision entry and unarmed `KillAssessment`
/// export (`B3D-WP-06b-01`).
#[derive(Clone, Debug)]
pub struct KillCal1ExportMeta {
    pub decision_id: String,
    pub slug: String,
    pub date: CivilDate,
    pub author: Principal,
    pub supersedes: Option<String>,
    pub measurement_doc_digest: Digest32,
}

/// Paths and digests produced by [`export_kill_cal1_artifacts`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KillCal1ExportPaths {
    pub decision_path: PathBuf,
    pub decision_bytes: Vec<u8>,
    pub decision_digest: Digest32,
    pub assessment_path: PathBuf,
    pub assessment_bytes: Vec<u8>,
    pub assessment_digest: Digest32,
    pub support_bytes: Vec<u8>,
    pub support_digest: Digest32,
    pub artifact_path: PathBuf,
    pub artifact_blake3: Digest32,
    pub close_reason: String,
}

/// Encode the §36.1 `KILL-CAL-1` decision entry with exact 8 sorted fields
/// (`author, bead, date, id, inputs, outcome, subject, supersedes`) and verify through
/// `gates::validate_decision_entry` (`B3D-WP-06b-01`).
pub fn encode_kill_cal1_decision_entry(
    report: &KillCal1DrillReport,
    meta: &KillCal1ExportMeta,
) -> Result<Vec<u8>, Refusal> {
    let mut inputs: Vec<String> = vec![
        report.cal02_record_id.to_hex(),
        report.null_result_digest.to_hex(),
        meta.measurement_doc_digest.to_hex(),
    ];
    for lane in &report.lanes {
        inputs.push(lane.study_digest.to_hex());
        if let Some(od) = lane.object_digest {
            inputs.push(od.to_hex());
        }
    }
    inputs.sort();
    inputs.dedup();

    let lanes_val = Value::Array(
        report
            .lanes
            .iter()
            .map(|l| {
                obj([
                    ("alarmed_worlds", Value::Int(i128::from(l.alarmed_worlds))),
                    ("disposition", Value::str(&l.disposition_note)),
                    ("fallback_cusum_only", Value::Bool(l.fallback_cusum_only)),
                    ("fired", Value::Bool(l.fired)),
                    ("lane", Value::str(l.lane.as_str())),
                    ("outcome", l.outcome.to_value()),
                    ("worlds_replayed", Value::Int(i128::from(l.worlds_replayed))),
                ])
            })
            .collect(),
    );
    let outcome_val = obj([
        ("command", Value::Array(report.replay_argv.iter().map(Value::str).collect())),
        ("lanes", lanes_val),
        ("overall_outcome", report.overall_outcome.to_value()),
    ]);
    let date_str = format!(
        "{:04}-{:02}-{:02}",
        meta.date.year(),
        meta.date.month(),
        meta.date.day()
    );
    let entry = obj([
        ("author", meta.author.to_value()),
        ("bead", Value::str(BD_295_PLAN_ID)),
        ("date", Value::str(date_str)),
        ("id", Value::str(&meta.decision_id)),
        ("inputs", Value::Array(inputs.iter().map(Value::str).collect())),
        ("outcome", outcome_val),
        ("subject", Value::str("KILL-CAL-1 M1")),
        (
            "supersedes",
            meta.supersedes.as_ref().map_or(Value::Null, Value::str),
        ),
    ]);
    let bytes = canonical::encode(&entry).map_err(|_| r218("gates.kill_cal1.entry_encode"))?;
    let _ = validate_decision_entry(&bytes)?;
    Ok(bytes)
}

/// Build the `KillAssessment.support` P-8 evidence object containing `measurements`, `inputs`,
/// and every `(study_digest, object_digest)` pair (`B3D-WP-06b-01`, `B3D-WP-07b-102`).
pub fn encode_kill_cal1_support(
    report: &KillCal1DrillReport,
    measurement_doc_digest: Digest32,
) -> Result<Vec<u8>, Refusal> {
    let lane_pairs = Value::Array(
        report
            .lane_object_pairs()
            .into_iter()
            .map(|(st, obj_d)| Value::Array(vec![st.to_value(), obj_d.to_value()]))
            .collect(),
    );
    let mut inputs: Vec<String> = vec![
        report.cal02_record_id.to_hex(),
        report.null_result_digest.to_hex(),
    ];
    for (st, od) in report.lane_object_pairs() {
        inputs.push(st.to_hex());
        inputs.push(od.to_hex());
    }
    inputs.sort();
    inputs.dedup();
    let val = obj([
        ("inputs", Value::Array(inputs.iter().map(Value::str).collect())),
        ("lane_objects", lane_pairs),
        ("measurements", measurement_doc_digest.to_value()),
    ]);
    canonical::encode(&val).map_err(|_| r218("gates.kill_cal1.support_encode"))
}

/// Export append-only `KILL-CAL-1` artifacts under `root` (`B3D-WP-06b-01`, `B3D-WP-00-15`):
/// 1. `docs/delivery/decisions/<YYYY-MM-DD>-<slug>.json` (refuses `240` if path already exists),
/// 2. `docs/delivery/kills/KILL-CAL-1/<assessment_digest>.json` (refuses `240` if path already exists),
/// 3. `docs/delivery/artifacts/<plain_blake3_of_decision_entry>` for `output=<blake3> command=[...]`.
pub fn export_kill_cal1_artifacts(
    root: &Path,
    report: &KillCal1DrillReport,
    meta: &KillCal1ExportMeta,
) -> Result<KillCal1ExportPaths, Refusal> {
    let decision_bytes = encode_kill_cal1_decision_entry(report, meta)?;
    let decision_digest = Digest32(hash_bytes(&decision_bytes).0);

    let support_bytes = encode_kill_cal1_support(report, meta.measurement_doc_digest)?;
    let support_digest = Digest32::derive(SUPPORT_DOMAIN, &support_bytes);

    let assessment = KillAssessment {
        kill: KillId::new(KILL_CAL_1_ID).expect("valid kill id"),
        outcome: report.overall_outcome,
        support: support_digest,
        material_band: None,
        additional_evidence_cost: None,
        research_option_value: None,
        disposition: decision_digest,
        reentry: None,
    };
    let assessment_bytes =
        canonical::to_bytes(&assessment).map_err(|_| r218("gates.kill_cal1.assessment_p8"))?;
    let assessment_digest = Digest32::derive(KILL_ASSESSMENT_DOMAIN, &assessment_bytes);

    let date_prefix = format!(
        "{:04}-{:02}-{:02}",
        meta.date.year(),
        meta.date.month(),
        meta.date.day()
    );
    let dec_dir = root.join("docs/delivery/decisions");
    let dec_path = dec_dir.join(format!("{date_prefix}-{}.json", meta.slug));
    if dec_path.exists() {
        return Err(r240("gates.kill_cal1.decision_already_exists"));
    }

    let kill_dir = root.join("docs/delivery/kills").join(KILL_CAL_1_ID);
    let kill_path = kill_dir.join(format!("{}.json", assessment_digest.to_hex()));
    if kill_path.exists() {
        return Err(r240("gates.kill_cal1.assessment_already_exists"));
    }

    let art_dir = root.join("docs/delivery/artifacts");
    let art_path = art_dir.join(decision_digest.to_hex());

    fs::create_dir_all(&dec_dir).map_err(|_| r240("gates.kill_cal1.mkdir_decisions"))?;
    fs::create_dir_all(&kill_dir).map_err(|_| r240("gates.kill_cal1.mkdir_kills"))?;
    fs::create_dir_all(&art_dir).map_err(|_| r240("gates.kill_cal1.mkdir_artifacts"))?;

    fs::write(&dec_path, &decision_bytes).map_err(|_| r240("gates.kill_cal1.write_decision"))?;
    fs::write(&kill_path, &assessment_bytes)
        .map_err(|_| r240("gates.kill_cal1.write_assessment"))?;
    fs::write(&art_path, &decision_bytes).map_err(|_| r240("gates.kill_cal1.write_artifact"))?;

    let argv_json = canonical::encode(&Value::Array(
        report.replay_argv.iter().map(Value::str).collect(),
    ))
    .map_err(|_| r218("gates.kill_cal1.argv_json"))?;
    let argv_str = String::from_utf8(argv_json).map_err(|_| r218("gates.kill_cal1.argv_utf8"))?;
    let close_reason = format!("output={} command={argv_str}", decision_digest.to_hex());

    Ok(KillCal1ExportPaths {
        decision_path: dec_path,
        decision_bytes,
        decision_digest,
        assessment_path: kill_path,
        assessment_bytes,
        assessment_digest,
        support_bytes,
        support_digest,
        artifact_path: art_path,
        artifact_blake3: decision_digest,
        close_reason,
    })
}

/// CLI entrypoint for `examples/kill_cal1_drill.rs` (`e2e/wp08_kill_cal1.sh`, Layer T).
pub fn run_kill_cal1_drill_cli() -> i32 {
    use crate::forecast::cal::{CalCampaignKind, CalWorldRow, calibration_suite_digests};
    use crate::gates::GateScratchDir;
    use fforest_core::ids::{FamilyDigest, LandbaseId, PersonId, RoleId, WorldId};

    struct ProbeMemCas(BTreeMap<Digest32, Vec<u8>>);
    impl PlanCasStore for ProbeMemCas {
        fn put_bytes(&mut self, bytes: &[u8]) -> Result<Digest32, Refusal> {
            let root = fforest_core::cas::root(bytes).map_err(|_| r218("kill_cal1_drill.root"))?;
            self.0.insert(root, bytes.to_vec());
            Ok(root)
        }
        fn get_bytes(&self, root: Digest32, _limit: u64) -> Result<Vec<u8>, Refusal> {
            self.0
                .get(&root)
                .cloned()
                .ok_or_else(|| r218("kill_cal1_drill.missing"))
        }
    }

    let make_plan = || {
        let lb = LandbaseId(Digest32([0x11; 32]));
        let fam = FamilyDigest(Digest32([0x22; 32]));
        let mem = Digest32([0x33; 32]);
        let suite = calibration_suite_digests(lb, fam, mem);
        (CalRunPlan::design_v1(lb, fam, mem, suite), suite)
    };
    let make_null_obj = |plan: &CalRunPlan, worlds: u32, alarmed: u32| {
        let mut rows = Vec::with_capacity(worlds as usize);
        for w in 0..worlds {
            let mut b = [0u8; 32];
            b[0..4].copy_from_slice(&w.to_le_bytes());
            b[4] = 0xD5;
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
            transcript: Digest32([0x88; 32]),
            rows,
            stated: vec![],
        }
    };

    let step = std::env::args().nth(1).unwrap_or_default();
    let (plan, suite) = make_plan();
    let mut cas = ProbeMemCas(BTreeMap::new());
    let mut spec = KillCal1LaneSpec {
        lane: LaneId::new("tx.ttpt.stumpage").expect("lane"),
        study_digest: Digest32([0x31; 32]),
        section_10_4_uses_monitor_or_gate: true,
        is_fia: false,
        study_exists_at_drill: true,
        has_frozen_calendar: true,
        has_frozen_missingness: true,
        full_block_roster_sizes: vec![2; 24],
    };

    match step.as_str() {
        "quiet" | "noisy" => {
            let alarmed = if step == "quiet" { 83 } else { 84 };
            let obj = make_null_obj(&plan, 100, alarmed);
            let obj_d = obj.digest().expect("d");
            let root = cas.put_bytes(&obj.p8_bytes().expect("p8")).expect("put");
            let mut map = BTreeMap::new();
            map.insert(spec.study_digest, (root, obj_d));
            let req = KillCal1DrillRequest {
                plan: &plan,
                cal02_record_id: Digest32([0x10; 32]),
                cal02_expected_null_digest: Digest32([0x20; 32]),
                actual_null_digest: Digest32([0x20; 32]),
                suite_digests: suite,
                replay_argv: vec!["kill_cal1_drill".into(), step.clone()],
                lanes: std::slice::from_ref(&spec),
                lane_objects_in_cal02_doc: &map,
            };
            let rep = run_kill_cal1_drill(&cas, &req).expect("drill");
            let scratch = GateScratchDir::new("kc1_probe").expect("scratch");
            let meta = KillCal1ExportMeta {
                decision_id: format!("DEC-KC1-{step}"),
                slug: format!("kc1-{step}"),
                date: CivilDate::new(2026, 12, 24).expect("d"),
                author: Principal::Human {
                    person: PersonId::new("alice").expect("p"),
                    role: RoleId::new("owner").expect("r"),
                },
                supersedes: None,
                measurement_doc_digest: Digest32([0x77; 32]),
            };
            let exp = export_kill_cal1_artifacts(scratch.path(), &rep, &meta).expect("export");
            println!(
                "{{\"ok\":true,\"step\":\"{}\",\"fired\":{},\"outcome\":\"{:?}\",\"fallback_cusum_only\":{},\"assessment\":\"{}\"}}",
                step,
                rep.lanes[0].fired,
                rep.lanes[0].outcome,
                rep.lanes[0].fallback_cusum_only,
                exp.assessment_digest.to_hex()
            );
            0
        }
        "tampered" => {
            let map = BTreeMap::new();
            let req = KillCal1DrillRequest {
                plan: &plan,
                cal02_record_id: Digest32([0x10; 32]),
                cal02_expected_null_digest: Digest32([0x20; 32]),
                actual_null_digest: Digest32([0x21; 32]),
                suite_digests: suite,
                replay_argv: vec!["kill_cal1_drill".into(), "tampered".into()],
                lanes: &[],
                lane_objects_in_cal02_doc: &map,
            };
            match run_kill_cal1_drill(&cas, &req) {
                Ok(_) => 8,
                Err(e) => {
                    println!(
                        "{{\"ok\":false,\"step\":\"tampered\",\"refusal\":\"{}\",\"exit\":{}}}",
                        e.code(),
                        e.exit().0
                    );
                    i32::from(e.exit().0)
                }
            }
        }
        "unreplayable" => {
            spec.has_frozen_missingness = false;
            let map = BTreeMap::new();
            let req = KillCal1DrillRequest {
                plan: &plan,
                cal02_record_id: Digest32([0x10; 32]),
                cal02_expected_null_digest: Digest32([0x20; 32]),
                actual_null_digest: Digest32([0x20; 32]),
                suite_digests: suite,
                replay_argv: vec!["kill_cal1_drill".into(), "unreplayable".into()],
                lanes: std::slice::from_ref(&spec),
                lane_objects_in_cal02_doc: &map,
            };
            let rep = run_kill_cal1_drill(&cas, &req).expect("unreplayable");
            println!(
                "{{\"ok\":true,\"step\":\"unreplayable\",\"outcome\":\"{:?}\"}}",
                rep.lanes[0].outcome
            );
            0
        }
        "digest_mismatch" => {
            let obj = make_null_obj(&plan, 10, 0);
            let root = cas.put_bytes(&obj.p8_bytes().expect("p8")).expect("put");
            let mut map = BTreeMap::new();
            map.insert(spec.study_digest, (root, Digest32([0xee; 32])));
            let req = KillCal1DrillRequest {
                plan: &plan,
                cal02_record_id: Digest32([0x10; 32]),
                cal02_expected_null_digest: Digest32([0x20; 32]),
                actual_null_digest: Digest32([0x20; 32]),
                suite_digests: suite,
                replay_argv: vec!["kill_cal1_drill".into(), "digest_mismatch".into()],
                lanes: std::slice::from_ref(&spec),
                lane_objects_in_cal02_doc: &map,
            };
            let rep = run_kill_cal1_drill(&cas, &req).expect("mismatch");
            println!(
                "{{\"ok\":true,\"step\":\"digest_mismatch\",\"outcome\":\"{:?}\"}}",
                rep.lanes[0].outcome
            );
            0
        }
        _ => {
            eprintln!("unknown step: {step}");
            2
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::forecast::cal::{
        CalCampaignKind, CalWorldRow, calibration_suite_digests,
    };
    use crate::forecast::investigation::scan_alarms;
    use crate::gates::{
        ExportRecordMeta, FallbackStatus, GateEvidence, GateRegistry, GateScratchDir,
        revalidate_kill_export,
    };
    use fforest_core::assurance::GitObjectId;
    use fforest_core::ids::{
        FamilyDigest, GateId, GateRecordId, LandbaseId, Milestone, PersonId, RoleId, WorldId,
    };
    use std::collections::{BTreeMap, BTreeSet};

    struct MemCas(BTreeMap<Digest32, Vec<u8>>);

    impl PlanCasStore for MemCas {
        fn put_bytes(&mut self, bytes: &[u8]) -> Result<Digest32, Refusal> {
            let root = fforest_core::cas::root(bytes).map_err(|_| r218("memcas.root"))?;
            self.0.insert(root, bytes.to_vec());
            Ok(root)
        }
        fn get_bytes(&self, root: Digest32, _limit: u64) -> Result<Vec<u8>, Refusal> {
            self.0
                .get(&root)
                .cloned()
                .ok_or_else(|| r218("memcas.missing"))
        }
    }

    struct MemKillEvidence {
        kill_exports: Vec<(Digest32, String, String, Vec<u8>)>,
        support_by_digest: BTreeMap<Digest32, Vec<u8>>,
        decision_by_digest: BTreeMap<Digest32, Vec<u8>>,
    }

    impl GateEvidence for MemKillEvidence {
        fn record_bytes(
            &self,
            _id: GateRecordId,
        ) -> Result<(Vec<u8>, Option<ExportRecordMeta>), Refusal> {
            Err(r240("unused"))
        }
        fn blob_bytes(&self, _gate: &GateId, _name_hex: &str) -> Result<Vec<u8>, Refusal> {
            Err(r240("unused"))
        }
        fn commit_tree(&self, _commit: &GitObjectId) -> Result<GitObjectId, Refusal> {
            Err(r240("unused"))
        }
        fn gates_toml_at_commit(&self, _commit: &GitObjectId) -> Result<Vec<u8>, Refusal> {
            Err(r240("unused"))
        }
        fn exported_runs_for(
            &self,
            _gate: &GateId,
            _milestone: Milestone,
            _scope: &str,
        ) -> Vec<(u32, GateRecordId)> {
            vec![]
        }
        fn all_record_ids(&self) -> Vec<GateRecordId> {
            vec![]
        }
        fn addenda_for(&self, _gate: &GateId, _prior: GateRecordId) -> Vec<(Digest32, Vec<u8>)> {
            vec![]
        }
        fn kill_exports(&self, _kill: &KillId) -> Vec<(Digest32, String, String, Vec<u8>)> {
            self.kill_exports.clone()
        }
        fn kill_support_bytes(&self, _kill: &KillId, digest: Digest32) -> Result<Vec<u8>, Refusal> {
            self.support_by_digest
                .get(&digest)
                .cloned()
                .ok_or_else(|| r240("kill_support.missing"))
        }
        fn decision_bytes(&self, digest: Digest32) -> Result<Vec<u8>, Refusal> {
            self.decision_by_digest
                .get(&digest)
                .cloned()
                .ok_or_else(|| r240("decision.missing"))
        }
        fn fallback_status(&self, _kill: &KillId, _disposition: Digest32) -> FallbackStatus {
            FallbackStatus::default()
        }
        fn advcase_bytes(&self, _key: &str) -> Result<Vec<u8>, Refusal> {
            Err(r240("unused"))
        }
    }

    fn sample_plan() -> (CalRunPlan, [Digest32; 3]) {
        let lb = LandbaseId(Digest32([0x11; 32]));
        let fam = FamilyDigest(Digest32([0x22; 32]));
        let mem = Digest32([0x33; 32]);
        let suite = calibration_suite_digests(lb, fam, mem);
        (CalRunPlan::design_v1(lb, fam, mem, suite), suite)
    }

    fn human() -> Principal {
        Principal::Human {
            person: PersonId::new("alice").expect("p"),
            role: RoleId::new("owner").expect("r"),
        }
    }

    fn make_null_obj(
        plan: &CalRunPlan,
        worlds: u32,
        alarmed: u32,
        total_slots: usize,
    ) -> CalCampaignResult {
        let mut rows = Vec::with_capacity(worlds as usize);
        for w in 0..worlds {
            let mut b = [0u8; 32];
            b[0..4].copy_from_slice(&w.to_le_bytes());
            b[4] = 0xD5;
            rows.push(CalWorldRow {
                world: WorldId(Digest32(b)),
                challenge: None,
                j: None,
                stack: vec![(5.0, 15.0, true); total_slots],
                foil: vec![],
                realized: vec![10.0; total_slots],
                pit: vec![if w < alarmed { 0.99 } else { 0.5 }; total_slots],
                true_width: vec![10.0; total_slots],
                missing: vec![false; total_slots],
                first_alarm: vec![],
            });
        }
        CalCampaignResult {
            plan: plan.digest(),
            kind: CalCampaignKind::Null,
            transcript: Digest32([0x88; 32]),
            rows,
            stated: vec![],
        }
    }

    fn lane_spec(name: &str, study_byte: u8, blocks: Vec<usize>) -> KillCal1LaneSpec {
        KillCal1LaneSpec {
            lane: LaneId::new(name).expect("lane"),
            study_digest: Digest32([study_byte; 32]),
            section_10_4_uses_monitor_or_gate: true,
            is_fia: false,
            study_exists_at_drill: true,
            has_frozen_calendar: true,
            has_frozen_missingness: true,
            full_block_roster_sizes: blocks,
        }
    }

    fn sample_meta() -> KillCal1ExportMeta {
        KillCal1ExportMeta {
            decision_id: "DEC-KILL-CAL-1-M1".to_owned(),
            slug: "kill-cal-1-m1".to_owned(),
            date: CivilDate::new(2026, 12, 24).expect("date"),
            author: human(),
            supersedes: None,
            measurement_doc_digest: Digest32([0x77; 32]),
        }
    }

    #[test]
    fn kill_cal1_null_set_matches_cal02() {
        let (plan, suite) = sample_plan();
        let cas = MemCas(BTreeMap::new());
        let map = BTreeMap::new();
        let req = KillCal1DrillRequest {
            plan: &plan,
            cal02_record_id: Digest32([0x10; 32]),
            cal02_expected_null_digest: Digest32([0x20; 32]),
            actual_null_digest: Digest32([0x21; 32]),
            suite_digests: suite,
            replay_argv: vec!["cargo".into(), "test".into()],
            lanes: &[],
            lane_objects_in_cal02_doc: &map,
        };
        let err = run_kill_cal1_drill(&cas, &req).expect_err("null set mismatch 218");
        assert_eq!(err.code(), REF_218);
        assert_eq!(err.exit().0, 8);
    }

    #[test]
    fn kill_cal1_deterministic_replay() {
        let (plan, suite) = sample_plan();
        let mut cas = MemCas(BTreeMap::new());
        let spec = lane_spec("tx.ttpt.stumpage", 0x31, vec![2; 24]);
        let obj = make_null_obj(&plan, 100, 10, 48);
        let obj_d = obj.digest().expect("d");
        let root = cas.put_bytes(&obj.p8_bytes().expect("p8")).expect("put");
        let mut map = BTreeMap::new();
        map.insert(spec.study_digest, (root, obj_d));

        let req = KillCal1DrillRequest {
            plan: &plan,
            cal02_record_id: Digest32([0x10; 32]),
            cal02_expected_null_digest: Digest32([0x20; 32]),
            actual_null_digest: Digest32([0x20; 32]),
            suite_digests: suite,
            replay_argv: vec!["cargo".into(), "test".into(), "--test".into(), "kill_cal1_drill".into()],
            lanes: std::slice::from_ref(&spec),
            lane_objects_in_cal02_doc: &map,
        };
        let r1 = run_kill_cal1_drill(&cas, &req).expect("run 1");
        let r2 = run_kill_cal1_drill(&cas, &req).expect("run 2");
        let meta = sample_meta();
        let b1 = encode_kill_cal1_decision_entry(&r1, &meta).expect("e1");
        let b2 = encode_kill_cal1_decision_entry(&r2, &meta).expect("e2");
        assert_eq!(b1, b2);
    }

    #[test]
    fn kill_cal1_entry_reports_command() {
        let (plan, suite) = sample_plan();
        let mut cas = MemCas(BTreeMap::new());
        let spec = lane_spec("tx.ttpt.stumpage", 0x31, vec![2; 24]);
        let obj = make_null_obj(&plan, 100, 12, 48);
        let obj_d = obj.digest().expect("d");
        let root = cas.put_bytes(&obj.p8_bytes().expect("p8")).expect("put");
        let mut map = BTreeMap::new();
        map.insert(spec.study_digest, (root, obj_d));

        let argv = vec![
            "cargo".to_owned(),
            "test".to_owned(),
            "--test".to_owned(),
            "kill_cal1_drill".to_owned(),
        ];
        let req = KillCal1DrillRequest {
            plan: &plan,
            cal02_record_id: Digest32([0x10; 32]),
            cal02_expected_null_digest: Digest32([0x20; 32]),
            actual_null_digest: Digest32([0x20; 32]),
            suite_digests: suite,
            replay_argv: argv,
            lanes: std::slice::from_ref(&spec),
            lane_objects_in_cal02_doc: &map,
        };
        let rep = run_kill_cal1_drill(&cas, &req).expect("drill");
        let bytes = encode_kill_cal1_decision_entry(&rep, &sample_meta()).expect("entry");
        let text = String::from_utf8(bytes).expect("utf8");
        assert!(text.contains("kill_cal1_drill"));
        assert!(text.contains("\"alarmed_worlds\":12"));
    }

    #[test]
    fn kill_cal1_decision_entry_form() {
        let (plan, suite) = sample_plan();
        let mut cas = MemCas(BTreeMap::new());
        let spec = lane_spec("tx.ttpt.stumpage", 0x31, vec![2; 24]);
        let obj = make_null_obj(&plan, 100, 12, 48);
        let obj_d = obj.digest().expect("d");
        let root = cas.put_bytes(&obj.p8_bytes().expect("p8")).expect("put");
        let mut map = BTreeMap::new();
        map.insert(spec.study_digest, (root, obj_d));

        let req = KillCal1DrillRequest {
            plan: &plan,
            cal02_record_id: Digest32([0x10; 32]),
            cal02_expected_null_digest: Digest32([0x20; 32]),
            actual_null_digest: Digest32([0x20; 32]),
            suite_digests: suite,
            replay_argv: vec!["cargo".into(), "test".into()],
            lanes: std::slice::from_ref(&spec),
            lane_objects_in_cal02_doc: &map,
        };
        let rep = run_kill_cal1_drill(&cas, &req).expect("drill");
        let dir = GateScratchDir::new("kc1_entry").expect("scratch");
        let meta = sample_meta();
        let exp = export_kill_cal1_artifacts(dir.path(), &rep, &meta).expect("export");
        assert!(exp
            .decision_path
            .ends_with("docs/delivery/decisions/2026-12-24-kill-cal-1-m1.json"));
        validate_decision_entry(&exp.decision_bytes).expect("valid 8-field entry");
        // Existing entry path is never rewritten.
        assert_eq!(
            export_kill_cal1_artifacts(dir.path(), &rep, &meta)
                .unwrap_err()
                .code(),
            REF_240
        );
    }

    #[test]
    fn kill_cal1_assessment_export() {
        let (plan, suite) = sample_plan();
        let mut cas = MemCas(BTreeMap::new());
        let spec = lane_spec("tx.ttpt.stumpage", 0x31, vec![2; 24]);
        let obj = make_null_obj(&plan, 100, 12, 48);
        let obj_d = obj.digest().expect("d");
        let root = cas.put_bytes(&obj.p8_bytes().expect("p8")).expect("put");
        let mut map = BTreeMap::new();
        map.insert(spec.study_digest, (root, obj_d));

        let req = KillCal1DrillRequest {
            plan: &plan,
            cal02_record_id: Digest32([0x10; 32]),
            cal02_expected_null_digest: Digest32([0x20; 32]),
            actual_null_digest: Digest32([0x20; 32]),
            suite_digests: suite,
            replay_argv: vec!["cargo".into(), "test".into()],
            lanes: std::slice::from_ref(&spec),
            lane_objects_in_cal02_doc: &map,
        };
        let rep = run_kill_cal1_drill(&cas, &req).expect("drill");
        let dir = GateScratchDir::new("kc1_assess").expect("scratch");
        let exp = export_kill_cal1_artifacts(dir.path(), &rep, &sample_meta()).expect("export");
        assert!(exp
            .assessment_path
            .ends_with(format!("docs/delivery/kills/KILL-CAL-1/{}.json", exp.assessment_digest.to_hex())));
        let ka: KillAssessment = canonical::from_bytes(&exp.assessment_bytes).expect("ka");
        assert_eq!(ka.support, exp.support_digest);
        assert_eq!(ka.disposition, exp.decision_digest);
        assert!(ka.material_band.is_none());
        assert!(ka.additional_evidence_cost.is_none());
        assert!(ka.research_option_value.is_none());
    }

    #[test]
    fn kill_cal1_close_reason_output() {
        let (plan, suite) = sample_plan();
        let mut cas = MemCas(BTreeMap::new());
        let spec = lane_spec("tx.ttpt.stumpage", 0x31, vec![2; 24]);
        let obj = make_null_obj(&plan, 100, 5, 48);
        let obj_d = obj.digest().expect("d");
        let root = cas.put_bytes(&obj.p8_bytes().expect("p8")).expect("put");
        let mut map = BTreeMap::new();
        map.insert(spec.study_digest, (root, obj_d));

        let req = KillCal1DrillRequest {
            plan: &plan,
            cal02_record_id: Digest32([0x10; 32]),
            cal02_expected_null_digest: Digest32([0x20; 32]),
            actual_null_digest: Digest32([0x20; 32]),
            suite_digests: suite,
            replay_argv: vec!["cargo".into(), "test".into(), "--test".into(), "kill_cal1_drill".into()],
            lanes: std::slice::from_ref(&spec),
            lane_objects_in_cal02_doc: &map,
        };
        let rep = run_kill_cal1_drill(&cas, &req).expect("drill");
        let dir = GateScratchDir::new("kc1_close").expect("scratch");
        let exp = export_kill_cal1_artifacts(dir.path(), &rep, &sample_meta()).expect("export");
        assert!(exp
            .close_reason
            .starts_with(&format!("output={} command=[", exp.artifact_blake3.to_hex())));
        assert_eq!(fs::read(&exp.artifact_path).expect("read"), exp.decision_bytes);
    }

    #[test]
    fn kill_cal1_kill_assessment_context() {
        let (plan, suite) = sample_plan();
        let mut cas = MemCas(BTreeMap::new());
        let spec = lane_spec("tx.ttpt.stumpage", 0x31, vec![2; 24]);
        let obj = make_null_obj(&plan, 100, 5, 48);
        let obj_d = obj.digest().expect("d");
        let root = cas.put_bytes(&obj.p8_bytes().expect("p8")).expect("put");
        let mut map = BTreeMap::new();
        map.insert(spec.study_digest, (root, obj_d));

        let req = KillCal1DrillRequest {
            plan: &plan,
            cal02_record_id: Digest32([0x10; 32]),
            cal02_expected_null_digest: Digest32([0x20; 32]),
            actual_null_digest: Digest32([0x20; 32]),
            suite_digests: suite,
            replay_argv: vec!["cargo".into(), "test".into()],
            lanes: std::slice::from_ref(&spec),
            lane_objects_in_cal02_doc: &map,
        };
        let rep = run_kill_cal1_drill(&cas, &req).expect("drill");
        let dir = GateScratchDir::new("kc1_ctx").expect("scratch");
        let exp = export_kill_cal1_artifacts(dir.path(), &rep, &sample_meta()).expect("export");
        assert_eq!(
            Digest32::derive(KILL_ASSESSMENT_DOMAIN, &exp.assessment_bytes),
            exp.assessment_digest
        );

        // BD-270 revalidate_kill_export accepts it against an unarmed registry.
        let defs = GateRegistry::from_rows(vec![]).expect("empty defs");
        let kill_id = KillId::new(KILL_CAL_1_ID).expect("kill");
        let mut support_map = BTreeMap::new();
        support_map.insert(exp.support_digest, exp.support_bytes.clone());
        let mut dec_map = BTreeMap::new();
        dec_map.insert(exp.decision_digest, exp.decision_bytes.clone());
        let ev = MemKillEvidence {
            kill_exports: vec![(
                exp.assessment_digest,
                KILL_CAL_1_ID.to_owned(),
                exp.assessment_digest.to_hex(),
                exp.assessment_bytes.clone(),
            )],
            support_by_digest: support_map,
            decision_by_digest: dec_map,
        };
        let verified =
            revalidate_kill_export(&ev, &defs, &kill_id, exp.assessment_digest).expect("BD-270 ok");
        assert_eq!(verified.kill, kill_id);
        assert_eq!(verified.outcome, EvidenceOutcome::ConfirmedUseful);
    }

    #[test]
    fn kill_cal1_fallback_cusum_only() {
        let (plan, suite) = sample_plan();
        let mut cas = MemCas(BTreeMap::new());
        let spec = lane_spec("tx.ttpt.stumpage", 0x31, vec![2; 24]);
        let obj = make_null_obj(&plan, 100, 84, 48);
        let obj_d = obj.digest().expect("d");
        let root = cas.put_bytes(&obj.p8_bytes().expect("p8")).expect("put");
        let mut map = BTreeMap::new();
        map.insert(spec.study_digest, (root, obj_d));

        let req = KillCal1DrillRequest {
            plan: &plan,
            cal02_record_id: Digest32([0x10; 32]),
            cal02_expected_null_digest: Digest32([0x20; 32]),
            actual_null_digest: Digest32([0x20; 32]),
            suite_digests: suite,
            replay_argv: vec!["cargo".into(), "test".into()],
            lanes: std::slice::from_ref(&spec),
            lane_objects_in_cal02_doc: &map,
        };
        let rep = run_kill_cal1_drill(&cas, &req).expect("drill");
        let lane = &rep.lanes[0];
        assert!(lane.fired);
        assert!(lane.fallback_cusum_only);
        assert_eq!(
            lane.diagnostic_monitors,
            vec![MonitorKind::Coverage, MonitorKind::SequentialPit]
        );
        assert!(lane.disposition_note.contains("Diagnostic"));
        assert!(lane.disposition_note.contains("Cusum"));
    }

    #[test]
    fn kill_cal1_unreplayable_lane_reported() {
        let (plan, suite) = sample_plan();
        let cas = MemCas(BTreeMap::new());
        let mut spec = lane_spec("wa.dnr.auction", 0x32, vec![5; 24]);
        spec.has_frozen_missingness = false;
        let map = BTreeMap::new();
        let req = KillCal1DrillRequest {
            plan: &plan,
            cal02_record_id: Digest32([0x10; 32]),
            cal02_expected_null_digest: Digest32([0x20; 32]),
            actual_null_digest: Digest32([0x20; 32]),
            suite_digests: suite,
            replay_argv: vec!["cargo".into(), "test".into()],
            lanes: std::slice::from_ref(&spec),
            lane_objects_in_cal02_doc: &map,
        };
        let rep = run_kill_cal1_drill(&cas, &req).expect("unreplayable reported");
        assert_eq!(rep.lanes.len(), 1);
        assert_eq!(rep.lanes[0].outcome, EvidenceOutcome::BlockedByData);
        assert_eq!(rep.overall_outcome, EvidenceOutcome::BlockedByData);
    }

    #[test]
    fn kill_cal1_lane_choice() {
        let ttpt = lane_spec("tx.ttpt.stumpage", 0x31, vec![2; 24]);
        let mut descriptive = lane_spec("desc.only", 0x32, vec![2; 24]);
        descriptive.section_10_4_uses_monitor_or_gate = false;
        let mut fia_unregistered = lane_spec("ga.fia.plot_status", 0x33, vec![2; 24]);
        fia_unregistered.is_fia = true;
        fia_unregistered.study_exists_at_drill = false;
        let mut fia_registered = lane_spec("al.fia.plot_status", 0x34, vec![2; 24]);
        fia_registered.is_fia = true;
        fia_registered.study_exists_at_drill = true;

        let all = [ttpt, descriptive, fia_unregistered, fia_registered];
        let chosen = select_kill_cal1_lanes(&all);
        let names: Vec<&str> = chosen.iter().map(|s| s.lane.as_str()).collect();
        assert_eq!(names, vec!["tx.ttpt.stumpage", "al.fia.plot_status"]);
    }

    #[test]
    fn kill_cal1_lane_shape_first_24_units() {
        let full: Vec<usize> = (1..=36).collect();
        let spec = lane_spec("tx.ttpt.stumpage", 0x31, full);
        let shape = spec.first_24_roster_sizes();
        assert_eq!(shape.len(), 24);
        assert_eq!(shape[0], 1);
        assert_eq!(shape[23], 24);
    }

    #[test]
    fn kill_cal1_lane_objects_by_digest() {
        let (plan, suite) = sample_plan();
        let mut cas = MemCas(BTreeMap::new());
        let spec = lane_spec("tx.ttpt.stumpage", 0x31, vec![2; 24]);
        let obj = make_null_obj(&plan, 10, 0, 48);
        let obj_d = obj.digest().expect("d");
        let root = cas.put_bytes(&obj.p8_bytes().expect("p8")).expect("put");
        let mut map = BTreeMap::new();
        map.insert(spec.study_digest, (root, obj_d));

        let req = KillCal1DrillRequest {
            plan: &plan,
            cal02_record_id: Digest32([0x10; 32]),
            cal02_expected_null_digest: Digest32([0x20; 32]),
            actual_null_digest: Digest32([0x20; 32]),
            suite_digests: suite,
            replay_argv: vec!["cargo".into(), "test".into()],
            lanes: std::slice::from_ref(&spec),
            lane_objects_in_cal02_doc: &map,
        };
        let rep = run_kill_cal1_drill(&cas, &req).expect("ok");
        assert_eq!(rep.lane_object_pairs(), vec![(spec.study_digest, obj_d)]);
        let sup = encode_kill_cal1_support(&rep, Digest32([0x77; 32])).expect("sup");
        let sup_str = String::from_utf8(sup).expect("utf8");
        assert!(sup_str.contains(&spec.study_digest.to_hex()));
        assert!(sup_str.contains(&obj_d.to_hex()));

        // Unresolvable digest refuses 218.
        let mut bad_map = BTreeMap::new();
        bad_map.insert(spec.study_digest, (Digest32([0xee; 32]), obj_d));
        let bad_req = KillCal1DrillRequest {
            lane_objects_in_cal02_doc: &bad_map,
            ..req
        };
        assert_eq!(run_kill_cal1_drill(&cas, &bad_req).unwrap_err().code(), REF_218);
    }

    #[test]
    fn kill_cal1_null_row_foil_nonempty_218() {
        let (plan, suite) = sample_plan();
        let mut cas = MemCas(BTreeMap::new());
        let spec = lane_spec("tx.ttpt.stumpage", 0x31, vec![2; 24]);
        let mut obj = make_null_obj(&plan, 5, 0, 48);
        obj.rows[0].foil = vec![(5.0, 15.0, true)];
        let obj_d = obj.digest().expect("d");
        let root = cas.put_bytes(&obj.p8_bytes().expect("p8")).expect("put");
        let mut map = BTreeMap::new();
        map.insert(spec.study_digest, (root, obj_d));

        let req = KillCal1DrillRequest {
            plan: &plan,
            cal02_record_id: Digest32([0x10; 32]),
            cal02_expected_null_digest: Digest32([0x20; 32]),
            actual_null_digest: Digest32([0x20; 32]),
            suite_digests: suite,
            replay_argv: vec!["cargo".into(), "test".into()],
            lanes: std::slice::from_ref(&spec),
            lane_objects_in_cal02_doc: &map,
        };
        let err = run_kill_cal1_drill(&cas, &req).expect_err("non-empty foil 218");
        assert_eq!(err.code(), REF_218);
        assert_eq!(err.exit().0, 8);
    }

    #[test]
    fn kill_cal1_suite_matches_cal02() {
        let (plan, suite) = sample_plan();
        let cas = MemCas(BTreeMap::new());
        let map = BTreeMap::new();
        let mut bad_suite = suite;
        bad_suite[0] = Digest32([0xee; 32]);
        let req = KillCal1DrillRequest {
            plan: &plan,
            cal02_record_id: Digest32([0x10; 32]),
            cal02_expected_null_digest: Digest32([0x20; 32]),
            actual_null_digest: Digest32([0x20; 32]),
            suite_digests: bad_suite,
            replay_argv: vec!["cargo".into(), "test".into()],
            lanes: &[],
            lane_objects_in_cal02_doc: &map,
        };
        assert_eq!(run_kill_cal1_drill(&cas, &req).unwrap_err().code(), REF_218);
    }

    #[test]
    fn kill_cal1_outcome_mapping() {
        let (plan, suite) = sample_plan();
        let mut cas = MemCas(BTreeMap::new());
        let s_fired = lane_spec("lane.fired", 0x41, vec![2; 24]);
        let s_quiet = lane_spec("lane.quiet", 0x42, vec![2; 24]);
        let mut s_blocked = lane_spec("lane.blocked", 0x43, vec![2; 24]);
        s_blocked.has_frozen_calendar = false;
        let s_mismatch = lane_spec("lane.mismatch", 0x44, vec![2; 24]);

        let o_fired = make_null_obj(&plan, 100, 84, 48);
        let o_quiet = make_null_obj(&plan, 100, 10, 48);
        let o_mismatch = make_null_obj(&plan, 10, 0, 48);

        let mut map = BTreeMap::new();
        let r1 = cas.put_bytes(&o_fired.p8_bytes().expect("p8")).expect("put");
        map.insert(s_fired.study_digest, (r1, o_fired.digest().expect("d")));
        let r2 = cas.put_bytes(&o_quiet.p8_bytes().expect("p8")).expect("put");
        map.insert(s_quiet.study_digest, (r2, o_quiet.digest().expect("d")));
        let r4 = cas.put_bytes(&o_mismatch.p8_bytes().expect("p8")).expect("put");
        map.insert(s_mismatch.study_digest, (r4, Digest32([0xee; 32])));

        let lanes = [s_fired, s_quiet, s_blocked, s_mismatch];
        let req = KillCal1DrillRequest {
            plan: &plan,
            cal02_record_id: Digest32([0x10; 32]),
            cal02_expected_null_digest: Digest32([0x20; 32]),
            actual_null_digest: Digest32([0x20; 32]),
            suite_digests: suite,
            replay_argv: vec!["cargo".into(), "test".into()],
            lanes: &lanes,
            lane_objects_in_cal02_doc: &map,
        };
        let rep = run_kill_cal1_drill(&cas, &req).expect("drill");
        assert_eq!(rep.lanes[0].outcome, EvidenceOutcome::ConfirmedHarmful);
        assert_eq!(rep.lanes[1].outcome, EvidenceOutcome::ConfirmedUseful);
        assert_eq!(rep.lanes[2].outcome, EvidenceOutcome::BlockedByData);
        assert_eq!(rep.lanes[3].outcome, EvidenceOutcome::InvalidMechanism);
        assert_eq!(rep.overall_outcome, EvidenceOutcome::InvalidMechanism);
    }

    #[test]
    fn kill_cal1_fired_lane_diagnostic_paths() {
        let (plan, suite) = sample_plan();
        let mut cas = MemCas(BTreeMap::new());
        let spec = lane_spec("tx.ttpt.stumpage", 0x31, vec![2; 24]);
        let obj = make_null_obj(&plan, 100, 84, 48);
        let obj_d = obj.digest().expect("d");
        let root = cas.put_bytes(&obj.p8_bytes().expect("p8")).expect("put");
        let mut map = BTreeMap::new();
        map.insert(spec.study_digest, (root, obj_d));

        let req = KillCal1DrillRequest {
            plan: &plan,
            cal02_record_id: Digest32([0x10; 32]),
            cal02_expected_null_digest: Digest32([0x20; 32]),
            actual_null_digest: Digest32([0x20; 32]),
            suite_digests: suite,
            replay_argv: vec!["cargo".into(), "test".into()],
            lanes: std::slice::from_ref(&spec),
            lane_objects_in_cal02_doc: &map,
        };
        let rep = run_kill_cal1_drill(&cas, &req).expect("drill");
        let seg = crate::forecast::SegmentKey {
            family: fforest_core::units::FamilyKind::World,
            estimand: fforest_core::units::MeasurandId::new(
                fforest_core::units::QuantityKind::Volume,
                fforest_core::ids::MethodEditionId::new("pine.sawtimber.stumpage").expect("m"),
                fforest_core::units::BasisSet::new(),
            )
            .expect("meas"),
            lane: LaneId::new("tx.ttpt.stumpage").expect("lane"),
            region: fforest_core::ids::RegionId::new("tx-east").expect("reg"),
            horizon: fforest_core::time::Days(365),
            procedure: Digest32([0x55; 32]),
            correction: crate::forecast::CorrectionTag::Raw,
        };
        let cands = fired_lane_alarm_candidates(&rep.lanes[0], seg, 0);
        assert_eq!(cands.len(), 3);
        // BD-276 scan_alarms opens ZERO cases for Diagnostic paths!
        let opened = scan_alarms(Digest32([0x99; 32]), &cands, &BTreeSet::new(), &human());
        assert!(opened.is_empty());
    }
}
