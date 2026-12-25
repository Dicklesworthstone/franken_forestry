#![forbid(unsafe_code)]
//! `BD-309` E2E probe binary (`doctor_probe`) driving all 7 `e2e/doctor.sh` scenarios against
//! `fforest_cli::doctor::execute_doctor` without mocks or hardcoded verdicts.

use fforest_cli::doctor::{
    ClockAnchorInput, DOCTOR_VOCABULARY, DoctorInputs, DoctorRequest, FaBridgeStatus, KILL_GEO_1,
    McpSidecarStatus, MirrorReceiptStatus, PinsStatus, ProbeErrorKind, RealWorldStatus,
    RegistriesParityInput, SeparationInput, doctor_verb_table, execute_doctor,
    read_kill_assessments_from_ledger, read_open_sub_rider, static_doctor_anchor,
};
use fforest_cli::envelope::{CeilingId, validate};
use fforest_core::canonical;
use fforest_core::evidence_outcome::{EvidenceOutcome, KillAssessment};
use fforest_core::ids::{
    Anchor, BuildDigest, CELL_CLAIM, Digest32, FamilyDigest, HostId, KillId, TruthCommitment,
    WorldId, WorldKind,
};
use fforest_core::lift::hash::hash_bytes;
use fforest_core::refusal::Milestone;
use fforest_core::time::{ForestTime, TimeBounds, TimeEvidence, TimeSource};
use fforest_gym::arena::probe::evaluate_predicates;
use fforest_ledger::cas::CasStore;
use fforest_ledger::ledger::store::{CellJournal, StorageModel, StoreOptions};
use fforest_ledger::ledger::{LedgerRecord, RecordKind};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

fn t(sec: i64) -> ForestTime {
    ForestTime::from_micros(sec * 1_000_000)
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

fn base_inputs(root: &Path) -> Result<DoctorInputs, String> {
    let verbs_path = root.join("registries/verbs.toml");
    let verbs_bytes = fs::read(&verbs_path)
        .map_err(|e| format!("read {}: {e}", verbs_path.display()))?;
    let embedded = Digest32(hash_bytes(&verbs_bytes).0);
    let rider_path = root.join("docs/delivery/OPEN-SUB-RIDER.md");
    let rider = read_open_sub_rider(&rider_path);
    let build = BuildDigest(Digest32([0x11; 32]));
    Ok(DoctorInputs {
        milestone: Milestone::M1,
        active_ceiling: CeilingId("M1".to_owned()),
        build_digest: build,
        build_commit_time: Some(t(1_700_000_000)),
        anchor: static_doctor_anchor(t(1_767_225_600), build, Digest32([0x33; 32])),
        sealer: Ok(evaluate_predicates(
            t(1_767_220_000),
            true,
            true,
            true,
            true,
            true,
        )),
        separation: SeparationInput::NotBuiltM1,
        real: RealWorldStatus::Closed,
        fa_bridge: FaBridgeStatus::NotUnlocked,
        mcp_sidecar: McpSidecarStatus::NotUnlocked,
        mirrors: vec![MirrorReceiptStatus {
            verified: true,
            recorded_at: t(1_767_215_000),
        }],
        pins: PinsStatus::Admitted {
            since: Some(t(1_767_200_000)),
        },
        registries: RegistriesParityInput {
            embedded_verbs_digest: embedded,
            on_disk_verbs_digest: embedded,
            checked_at: Some(t(1_767_225_000)),
        },
        clock_anchor: ClockAnchorInput {
            latest_anchor_at: Some(t(1_767_225_000)),
            committed_head_times: vec![t(1_767_220_000)],
        },
        rider,
        kill_assessments: Vec::new(),
        recommended_action: None,
    })
}

fn emit_envelope(inputs: &DoctorInputs, req: &DoctorRequest) -> ExitCode {
    match execute_doctor(inputs, req) {
        Ok(env) => match env.to_json_line() {
            Ok(line) => {
                if let Err(e) = validate(line.as_bytes(), &doctor_verb_table()) {
                    eprintln!("envelope validation failed: {e:?}");
                    return ExitCode::from(8);
                }
                println!("{line}");
                ExitCode::from(env.exit.0)
            }
            Err(e) => {
                eprintln!("json encode failed: {e}");
                ExitCode::from(8)
            }
        },
        Err(refusal) => {
            let fix = refusal
                .fix_cmd()
                .map(|c| {
                    let mut parts = vec![c.verb.0.clone()];
                    parts.extend(c.argv.iter().map(|a| a.0.clone()));
                    parts.join(" ")
                })
                .unwrap_or_default();
            println!(
                "{{\"code\":{},\"exit\":{},\"fix_cmd\":\"{}\",\"what\":\"{}\"}}",
                refusal.code().0,
                refusal.exit().0,
                fix,
                refusal.what()
            );
            ExitCode::from(refusal.exit().0)
        }
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let Some(cmd) = args.first().map(String::as_str) else {
        eprintln!("usage: doctor_probe <healthy|stopped_sealer|stale_verbs|duplicate_runtime|component|kill_geo_1|vocab_ndjson> [args...]");
        return ExitCode::from(2);
    };
    let root = env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let mut inputs = match base_inputs(&root) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("init error: {e}");
            return ExitCode::from(5);
        }
    };

    match cmd {
        "healthy" => emit_envelope(&inputs, &DoctorRequest::default()),
        "stopped_sealer" => {
            inputs.sealer = Err(ProbeErrorKind::SocketUnreachable);
            emit_envelope(&inputs, &DoctorRequest::default())
        }
        "stale_verbs" => {
            let Some(scratch_verbs) = args.get(1) else {
                eprintln!("missing scratch verbs path");
                return ExitCode::from(2);
            };
            match RegistriesParityInput::from_disk(
                inputs.registries.embedded_verbs_digest,
                Path::new(scratch_verbs),
                Some(t(1_767_225_000)),
            ) {
                Ok(parity) => inputs.registries = parity,
                Err(e) => {
                    eprintln!("parity read failed: {e}");
                    return ExitCode::from(5);
                }
            }
            emit_envelope(&inputs, &DoctorRequest::default())
        }
        "duplicate_runtime" => {
            inputs.pins = PinsStatus::SecondRuntimeId {
                since: Some(t(1_767_224_000)),
            };
            emit_envelope(&inputs, &DoctorRequest::default())
        }
        "component" => {
            let Some(comp) = args.get(1) else {
                eprintln!("missing component name");
                return ExitCode::from(2);
            };
            emit_envelope(
                &inputs,
                &DoctorRequest {
                    component: Some(comp.clone()),
                },
            )
        }
        "kill_geo_1" => {
            let Some(ledger_dir) = args.get(1) else {
                eprintln!("missing scratch ledger dir");
                return ExitCode::from(2);
            };
            let dir = Path::new(ledger_dir);
            if let Err(e) = fs::create_dir_all(dir) {
                eprintln!("mkdir failed: {e}");
                return ExitCode::from(5);
            }
            let truth = match TruthCommitment::new(
                FamilyDigest(Digest32([0x10; 32])),
                Digest32([0x20; 32]),
                Vec::new(),
                HostId("sealer-probe".to_owned()),
            ) {
                Ok(tr) => tr,
                Err(e) => {
                    eprintln!("truth: {e}");
                    return ExitCode::from(8);
                }
            };
            let world = WorldKind::Sim {
                world: WorldId(Digest32([0x91; 32])),
                truth,
            };
            let ka = KillAssessment {
                kill: KillId(KILL_GEO_1.to_owned()),
                outcome: EvidenceOutcome::InsufficientEvidence,
                support: Digest32([0x44; 32]),
                material_band: None,
                additional_evidence_cost: None,
                research_option_value: None,
                disposition: Digest32([0x55; 32]),
                reentry: None,
            };
            let ka_bytes = match canonical::to_bytes(&ka) {
                Ok(b) => b,
                Err(e) => {
                    eprintln!("encode ka: {e}");
                    return ExitCode::from(8);
                }
            };
            let mut cas = match CasStore::open(dir) {
                Ok(c) => c,
                Err(e) => {
                    eprintln!("cas open: {e}");
                    return ExitCode::from(5);
                }
            };
            let body = match cas.put(&ka_bytes[..]) {
                Ok(d) => d.root,
                Err(e) => {
                    eprintln!("cas put: {e}");
                    return ExitCode::from(5);
                }
            };
            let mut journal = match CellJournal::open(dir, CELL_CLAIM, world.clone(), writable_options()) {
                Ok(j) => j,
                Err(e) => {
                    eprintln!("journal open: {e}");
                    return ExitCode::from(5);
                }
            };
            let genesis = match journal.genesis() {
                Ok(g) => g,
                Err(e) => {
                    eprintln!("journal genesis: {e}");
                    return ExitCode::from(5);
                }
            };
            let tb = match TimeBounds::new(
                t(1_767_220_000),
                t(1_767_220_000),
                TimeEvidence {
                    source: TimeSource::Mirror,
                    receipt: None,
                },
            ) {
                Ok(tb) => tb,
                Err(e) => {
                    eprintln!("timebounds: {e}");
                    return ExitCode::from(8);
                }
            };
            let rec = LedgerRecord {
                cell: CELL_CLAIM,
                epoch: 1,
                seq: 1,
                prev: genesis.digest(),
                body,
                cites: Vec::new(),
                kind: RecordKind::Custom(1),
                author: None,
                recorded: tb,
            };
            let empty_anchor = match Anchor::new(Vec::new()) {
                Ok(a) => a,
                Err(e) => {
                    eprintln!("anchor: {e}");
                    return ExitCode::from(8);
                }
            };
            if let Err(e) = journal.append(genesis.expected(), &empty_anchor, &[rec], |_| Ok(())) {
                eprintln!("journal append: {e}");
                return ExitCode::from(5);
            }
            match read_kill_assessments_from_ledger(dir, CELL_CLAIM, world) {
                Ok(assessments) => inputs.kill_assessments = assessments,
                Err(e) => {
                    eprintln!("read kill assessments: {e}");
                    return ExitCode::from(5);
                }
            }
            emit_envelope(&inputs, &DoctorRequest::default())
        }
        "vocab_ndjson" => {
            for row in &DOCTOR_VOCABULARY {
                let fb_json: Vec<String> = row
                    .fallbacks_active
                    .iter()
                    .map(|k| format!("\"{k}\""))
                    .collect();
                println!(
                    "{{\"component\":\"{}\",\"condition\":\"{}\",\"details\":\"{}\",\"fallbacks_active\":[{}],\"fix_hint\":\"{}\",\"recommended_action\":null,\"state\":\"{}\"}}",
                    row.component,
                    row.condition_key,
                    row.details,
                    fb_json.join(","),
                    row.fix_hint,
                    row.state.as_str()
                );
            }
            ExitCode::SUCCESS
        }
        other => {
            eprintln!("unknown command: {other}");
            ExitCode::from(2)
        }
    }
}
