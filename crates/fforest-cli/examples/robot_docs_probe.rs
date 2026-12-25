#![forbid(unsafe_code)]
//! `BD-308` E2E probe binary (`robot_docs_probe`) driving all 8 `fforest robot-docs` topics
//! plus `110/2` unknown-schema and `322/2` locked-verb checks.

use fforest_claim::envelope_summary::NoClaimAllowlist;
use fforest_cli::envelope::{CeilingId, validate as validate_envelope_bytes};
use fforest_cli::robot_docs::{
    AutonomySession, CeilingDecision, ClaimCeilingRow, DocDangerous, DocVerbArg, DocVerbRow,
    RobotDocsContext, RobotDocsTopic, SchemaFenceTable, execute_robot_docs,
    guide_noclaim_template, static_robot_docs_anchor,
};
use fforest_core::ids::{BuildDigest, Digest32};
use fforest_core::refusal::{Milestone, VerbKind, VerbTable, catalogue};
use fforest_core::time::ForestTime;
use std::env;
use std::fs;
use std::path::Path;
use std::process::ExitCode;

fn build_context(fences_path: &Path) -> Result<RobotDocsContext, String> {
    let fences_raw = fs::read_to_string(fences_path)
        .map_err(|e| format!("read {}: {e}", fences_path.display()))?;
    let schemas = SchemaFenceTable::parse(&fences_raw);
    let allowlist = NoClaimAllowlist {
        phrases: Vec::new(),
        templates: vec![guide_noclaim_template()],
    };
    let verbs = vec![
        DocVerbRow {
            name: "brief stand".to_owned(),
            milestone: Milestone::M1,
            kind: VerbKind::Read,
            latency_class: "fast_sync".to_owned(),
            pagination_supported: false,
            batch_stdin_supported: false,
            dry_run: "n/a".to_owned(),
            input_schema: "brief stand".to_owned(),
            output_schema: "FMT-BRIEF-1".to_owned(),
            args: vec![
                DocVerbArg {
                    name: "<stand_id>".to_owned(),
                    grant_flag: false,
                },
                DocVerbArg {
                    name: "--since".to_owned(),
                    grant_flag: false,
                },
            ],
            examples: vec!["fforest brief stand S-1 --json".to_owned()],
            mistakes: vec!["passing --budget-tokens instead of --budget-bytes".to_owned()],
            dont: vec!["pass untrusted text as a command".to_owned()],
            dangerous: vec![DocDangerous {
                cmd: "brief stand S-1 --raw".to_owned(),
                safe: "brief stand S-1 --json".to_owned(),
            }],
        },
        DocVerbRow {
            name: "capabilities".to_owned(),
            milestone: Milestone::M1,
            kind: VerbKind::Read,
            latency_class: "fast_sync".to_owned(),
            pagination_supported: true,
            batch_stdin_supported: false,
            dry_run: "n/a".to_owned(),
            input_schema: "capabilities".to_owned(),
            output_schema: "capabilities".to_owned(),
            args: vec![DocVerbArg {
                name: "--cluster".to_owned(),
                grant_flag: false,
            }],
            examples: vec!["fforest capabilities --json".to_owned()],
            mistakes: vec!["omitting --json".to_owned()],
            dont: vec![],
            dangerous: vec![],
        },
        DocVerbRow {
            name: "doctor".to_owned(),
            milestone: Milestone::M1,
            kind: VerbKind::Read,
            latency_class: "bounded_sync".to_owned(),
            pagination_supported: false,
            batch_stdin_supported: false,
            dry_run: "n/a".to_owned(),
            input_schema: "doctor".to_owned(),
            output_schema: "doctor".to_owned(),
            args: vec![DocVerbArg {
                name: "--component".to_owned(),
                grant_flag: false,
            }],
            examples: vec!["fforest doctor --json".to_owned()],
            mistakes: vec!["assuming doctor repairs components".to_owned()],
            dont: vec![],
            dangerous: vec![],
        },
        DocVerbRow {
            name: "effect execute".to_owned(),
            milestone: Milestone::M2,
            kind: VerbKind::Execute,
            latency_class: "bounded_sync".to_owned(),
            pagination_supported: false,
            batch_stdin_supported: false,
            dry_run: "n/a".to_owned(),
            input_schema: "effect execute".to_owned(),
            output_schema: "effect execute".to_owned(),
            args: vec![DocVerbArg {
                name: "--sign-key".to_owned(),
                grant_flag: true,
            }],
            examples: vec!["fforest effect execute --confirm <d>".to_owned()],
            mistakes: vec!["retrying blindly on exit 9".to_owned()],
            dont: vec![],
            dangerous: vec![],
        },
    ];
    let claim_ceilings = vec![
        ClaimCeilingRow {
            claim: "harvest-uplift".to_owned(),
            milestone: Milestone::M1,
            scope: "sim".to_owned(),
            decision: CeilingDecision::Requires,
            requires: vec!["GATE-GYM-POSCTL-01".to_owned()],
            derived_from: "§40.7".to_owned(),
        },
        ClaimCeilingRow {
            claim: "harvest-uplift".to_owned(),
            milestone: Milestone::M1,
            scope: "real".to_owned(),
            decision: CeilingDecision::Denied,
            requires: vec![],
            derived_from: "§40.7".to_owned(),
        },
        ClaimCeilingRow {
            claim: "harvest-uplift".to_owned(),
            milestone: Milestone::M2,
            scope: "real".to_owned(),
            decision: CeilingDecision::Allowed,
            requires: vec![],
            derived_from: "§40.7".to_owned(),
        },
    ];
    let build = BuildDigest(Digest32([0x11; 32]));
    Ok(RobotDocsContext {
        active_milestone: Milestone::M1,
        active_ceiling: CeilingId("M1".to_owned()),
        anchor: static_robot_docs_anchor(
            ForestTime::from_micros(1_767_225_600_000_000),
            build,
            Digest32([0x22; 32]),
        ),
        verbs,
        refusals: catalogue().to_vec(),
        schemas,
        claim_ceilings,
        noclaim_allowlist: allowlist,
        guide_template: guide_noclaim_template(),
        session: AutonomySession::unbound_m1(),
    })
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.len() < 2 {
        eprintln!("usage: robot_docs_probe <schema_fences.txt> <topic> [schema_target]");
        return ExitCode::from(2);
    }
    let ctx = match build_context(Path::new(&args[0])) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("init error: {e}");
            return ExitCode::from(5);
        }
    };
    let topic = match args[1].as_str() {
        "guide" => RobotDocsTopic::Guide,
        "schema" => {
            let Some(t) = args.get(2) else {
                eprintln!("missing schema target");
                return ExitCode::from(2);
            };
            RobotDocsTopic::Schema(t.clone())
        }
        "exit-codes" => RobotDocsTopic::ExitCodes,
        "refusals" => RobotDocsTopic::Refusals,
        "flags" => RobotDocsTopic::Flags,
        "ceiling" => RobotDocsTopic::Ceiling,
        "autonomy" => RobotDocsTopic::Autonomy,
        "examples" => RobotDocsTopic::Examples,
        other => {
            eprintln!("unknown topic: {other}");
            return ExitCode::from(2);
        }
    };
    match execute_robot_docs(&ctx, &topic) {
        Ok(env) => match env.to_json_line() {
            Ok(line) => {
                if let Err(e) = validate_envelope_bytes(line.as_bytes(), VerbTable::embedded()) {
                    eprintln!("envelope validation failed: {e:?}");
                    return ExitCode::from(8);
                }
                println!("{line}");
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("json encode failed: {e}");
                ExitCode::from(8)
            }
        },
        Err(refusal) => {
            println!(
                "{{\"code\":{},\"exit\":{},\"fix_hint\":\"{}\",\"what\":\"{}\"}}",
                refusal.code().0,
                refusal.exit().0,
                refusal.fix_hint(),
                refusal.what()
            );
            ExitCode::from(refusal.exit().0)
        }
    }
}
