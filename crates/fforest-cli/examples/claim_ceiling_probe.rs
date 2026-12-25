#![forbid(unsafe_code)]
//! `BD-315` E2E probe binary (`claim_ceiling_probe`) driving all render-time `G-CEIL-1` cases
//! (allowed, missing-row, missing-gate, wrong-scope, `fs1-value-nipf` after `GATE-VALUE-01` Pass,
//! and `robot-docs ceiling` over the real generated `registries/claim_ceiling.toml`).

use fforest_claim::envelope_summary::NoClaimAllowlist;
use fforest_cli::ceiling::{
    CeilingDecision as CeilDec, ClaimCeilingRegistry, GCeil1, NIPF_RECEIPT_TASK,
    ROBUST_HEADROOM_SLUG, parse_milestone_str,
};
use fforest_cli::envelope::{CeilingId, CeilingKey};
use fforest_cli::robot_docs::{
    AutonomySession, CeilingDecision as DocDec, ClaimCeilingRow, RobotDocsContext, RobotDocsTopic,
    SchemaFenceTable, execute_robot_docs, guide_noclaim_template, static_robot_docs_anchor,
};
use fforest_core::assurance::{GateMeasurementRecord, GitObjectId, Verdict};
use fforest_core::ids::{BeadId, BuildDigest, Digest32, GateId, HostId, Milestone, Sha256};
use fforest_core::refusal::Milestone as RefMilestone;
use fforest_core::time::ForestTime;
use std::env;
use std::fs;
use std::process::ExitCode;

fn map_ms(m: &str) -> RefMilestone {
    match m {
        "M0" => RefMilestone::M0,
        "M1" => RefMilestone::M1,
        "M2" => RefMilestone::M2,
        "M3" => RefMilestone::M3,
        _ => RefMilestone::M4,
    }
}

fn pass_record(gate: &str, scope: &str, ms: Milestone) -> GateMeasurementRecord {
    GateMeasurementRecord {
        gate: GateId(gate.to_owned()),
        definition: Digest32([0x01; 32]),
        scope: scope.to_owned(),
        milestone: ms,
        run: 1,
        alpha_run: None,
        command: vec!["xtask".to_owned(), "gate".to_owned()],
        exit_code: 0,
        inputs: vec![],
        outputs: Digest32([0x02; 32]),
        commit: GitObjectId::Sha1([0xaa; 20]),
        tree: GitObjectId::Sha1([0xbb; 20]),
        xtask_sha256: Sha256([0x03; 32]),
        cargo_lock_sha256: Sha256([0x04; 32]),
        host: HostId("hz2".to_owned()),
        measurements: Digest32([0x05; 32]),
        n: 20,
        n_eff: None,
        synthetic: true,
        verdict: Verdict::Pass,
        applicability_evidence: None,
        dispositions: vec![],
        bead: BeadId("BD-315".to_owned()),
    }
}

fn run_check(guard: &GCeil1, key: CeilingKey) -> ExitCode {
    match guard.check_item(&key, "envelope.data.claim_0") {
        Ok(()) => {
            println!("{{\"verdict\":\"allowed\",\"exit\":0}}");
            ExitCode::SUCCESS
        }
        Err(r) => {
            let fix = r
                .fix_cmd()
                .map(|c| c.verb.0.clone())
                .unwrap_or_default();
            println!(
                "{{\"code\":{},\"exit\":{},\"fix_cmd\":\"{}\",\"docs\":\"{}\"}}",
                r.code().0,
                r.exit().0,
                fix,
                r.docs().as_str()
            );
            ExitCode::from(r.exit().0)
        }
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.len() < 2 {
        eprintln!("usage: claim_ceiling_probe <claim_ceiling.toml> <allowed|missing_row|missing_gate|wrong_scope|nipf_headroom|robot_docs_ceiling> [milestone]");
        return ExitCode::from(2);
    }
    let bytes = match fs::read(&args[0]) {
        Ok(b) => b,
        Err(e) => {
            eprintln!("read {}: {e}", args[0]);
            return ExitCode::from(5);
        }
    };
    let reg = match ClaimCeilingRegistry::from_toml_bytes(&bytes) {
        Ok(r) => r,
        Err(r) => {
            eprintln!("load failed: {r}");
            return ExitCode::from(r.exit().0);
        }
    };
    let ms = args
        .get(2)
        .and_then(|s| parse_milestone_str(s))
        .unwrap_or(Milestone::M1);

    match args[1].as_str() {
        "allowed" => {
            let g = GCeil1::new(Milestone::M1, &reg, vec![]);
            run_check(
                &g,
                CeilingKey {
                    slug: "policy-beats-slate".to_owned(),
                    scope: "wedge".to_owned(),
                    receipt_task: None,
                },
            )
        }
        "missing_row" => {
            let g = GCeil1::new(Milestone::M0, &reg, vec![]);
            run_check(
                &g,
                CeilingKey {
                    slug: "policy-beats-slate".to_owned(),
                    scope: "wedge".to_owned(),
                    receipt_task: None,
                },
            )
        }
        "missing_gate" => {
            let g = GCeil1::new(Milestone::M2, &reg, vec![]);
            run_check(
                &g,
                CeilingKey {
                    slug: "policy-beats-slate".to_owned(),
                    scope: "fs1-analog".to_owned(),
                    receipt_task: None,
                },
            )
        }
        "wrong_scope" => {
            let g = GCeil1::new(
                Milestone::M2,
                &reg,
                vec![pass_record("GATE-GYM-FAM-01", "FS-1", Milestone::M2)],
            );
            run_check(
                &g,
                CeilingKey {
                    slug: "policy-beats-slate".to_owned(),
                    scope: "fs1".to_owned(),
                    receipt_task: None,
                },
            )
        }
        "nipf_headroom" => {
            let g = GCeil1::new(
                Milestone::M2,
                &reg,
                vec![pass_record("GATE-VALUE-01", "FS-1", Milestone::M2)],
            );
            run_check(
                &g,
                CeilingKey {
                    slug: ROBUST_HEADROOM_SLUG.to_owned(),
                    scope: "FS-1".to_owned(),
                    receipt_task: Some(NIPF_RECEIPT_TASK.to_owned()),
                },
            )
        }
        "robot_docs_ceiling" => {
            let doc_rows: Vec<ClaimCeilingRow> = reg
                .rows
                .iter()
                .map(|r| ClaimCeilingRow {
                    claim: r.claim.clone(),
                    milestone: map_ms(&r.milestone.0),
                    scope: r.scope.clone(),
                    decision: match r.decision {
                        CeilDec::Denied => DocDec::Denied,
                        CeilDec::Allowed => DocDec::Allowed,
                        CeilDec::Requires => DocDec::Requires,
                    },
                    requires: r.requires.clone(),
                    derived_from: "§40.7".to_owned(),
                })
                .collect();
            let active_ref_ms = match ms {
                Milestone::M0 => RefMilestone::M0,
                Milestone::M1 => RefMilestone::M1,
                Milestone::M2 => RefMilestone::M2,
                Milestone::M3 => RefMilestone::M3,
                Milestone::M4 => RefMilestone::M4,
            };
            let build = BuildDigest(Digest32([0x11; 32]));
            let ctx = RobotDocsContext {
                active_milestone: active_ref_ms,
                active_ceiling: CeilingId(format!("{ms:?}")),
                anchor: static_robot_docs_anchor(
                    ForestTime::from_micros(1_767_225_600_000_000),
                    build,
                    Digest32([0x22; 32]),
                ),
                verbs: vec![],
                refusals: vec![],
                schemas: SchemaFenceTable::default(),
                claim_ceilings: doc_rows,
                noclaim_allowlist: NoClaimAllowlist {
                    phrases: vec![],
                    templates: vec![guide_noclaim_template()],
                },
                guide_template: guide_noclaim_template(),
                session: AutonomySession::unbound_m1(),
            };
            match execute_robot_docs(&ctx, &RobotDocsTopic::Ceiling) {
                Ok(env) => match env.to_json_line() {
                    Ok(line) => {
                        println!("{line}");
                        ExitCode::SUCCESS
                    }
                    Err(e) => {
                        eprintln!("json encode: {e}");
                        ExitCode::from(8)
                    }
                },
                Err(r) => {
                    eprintln!("robot-docs ceiling failed: {r}");
                    ExitCode::from(r.exit().0)
                }
            }
        }
        other => {
            eprintln!("unknown subcommand: {other}");
            ExitCode::from(2)
        }
    }
}
