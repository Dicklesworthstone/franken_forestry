//! Probe binary for `BD-810` (`e2e/jobs.sh`) exercising accept, wait expiry, status, result
//! replay, cancel, checkpoint resume without double spend/send, and `--progress=json` heartbeats.

use fforest_cli::jobs::{
    JobRecord, JobResultReply, JobStore, derive_job_id, effective_wait_secs,
    sealer_heartbeat_stream, validate_job_id,
};
use fforest_core::ids::{Digest32, VerbId};
use fforest_core::time::ForestTime;
use std::env;
use std::process;

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 3 {
        eprintln!("usage: jobs_probe <store_dir> <accept-async|wait-expiry|step-complete|result|cancel|resume-drill|progress> [job_id]");
        process::exit(2);
    }
    let store = JobStore::open(&args[1]).expect("open JobStore");
    let now = ForestTime::from_micros(1_767_225_600_000_000);
    let principal = "e2e-agent";

    match args[2].as_str() {
        "accept-async" => {
            let wait = effective_wait_secs(None, true, false);
            assert_eq!(wait, 0);
            let req = Digest32([0x11; 32]);
            let verb = VerbId("fixture sleep".to_owned());
            let id = derive_job_id(principal, &verb, req, now).expect("derive id");
            store
                .append_record(
                    &id,
                    &JobRecord::Accepted {
                        principal: principal.to_owned(),
                        verb,
                        request_digest: req,
                        runner_pid: process::id(),
                        started_at: now,
                        sealer_deadline: None,
                    },
                )
                .expect("accept");
            println!("{{\"event\":\"job.accepted\",\"job\":\"{}\",\"state\":\"pending\"}}", id.0);
        }
        "wait-expiry" => {
            let wait = effective_wait_secs(Some(1), false, false);
            assert_eq!(wait, 1);
            let req = Digest32([0x22; 32]);
            let verb = VerbId("fixture sleep".to_owned());
            let id = derive_job_id(principal, &verb, req, now).expect("derive id");
            store
                .append_record(
                    &id,
                    &JobRecord::Accepted {
                        principal: principal.to_owned(),
                        verb,
                        request_digest: req,
                        runner_pid: process::id(),
                        started_at: now,
                        sealer_deadline: None,
                    },
                )
                .expect("accept");
            println!("{{\"event\":\"job.accepted\",\"job\":\"{}\",\"wait_s\":1,\"state\":\"pending\"}}", id.0);
        }
        "step-complete" => {
            let id = validate_job_id(args.get(3).expect("job_id")).expect("valid job_id");
            let view = store
                .run_or_resume_steps(principal, &id, 3, None, now, |step, _, _| {
                    Ok((step == 1, step == 2, Digest32([step as u8; 32])))
                })
                .expect("complete");
            println!("{{\"job\":\"{}\",\"state\":\"{}\"}}", view.id.0, view.state.as_str());
        }
        "result" => {
            let id = validate_job_id(args.get(3).expect("job_id")).expect("valid job_id");
            match store.job_result(principal, &id, now).expect("job_result") {
                JobResultReply::Replayed(env) => {
                    print!("{}", String::from_utf8_lossy(&env.bytes));
                    process::exit(i32::from(env.exit_code));
                }
                JobResultReply::AcceptedPending { event, exit_code, view } => {
                    println!("{{\"event\":\"{}\",\"job\":\"{}\",\"state\":\"{}\"}}", event, view.id.0, view.state.as_str());
                    process::exit(i32::from(exit_code));
                }
                JobResultReply::CancelledDegraded { status, exit_code, warning_code, view } => {
                    println!(
                        "{{\"status\":\"{}\",\"exit\":{},\"warning\":\"{}\",\"job\":\"{}\",\"state\":\"{}\"}}",
                        status, exit_code, warning_code, view.id.0, view.state.as_str()
                    );
                    process::exit(i32::from(exit_code));
                }
            }
        }
        "cancel" => {
            let id = validate_job_id(args.get(3).expect("job_id")).expect("valid job_id");
            let view = store.cancel_job(principal, &id, now).expect("cancel");
            println!("{{\"job\":\"{}\",\"state\":\"{}\"}}", view.id.0, view.state.as_str());
        }
        "resume-drill" => {
            let req = Digest32([0x33; 32]);
            let verb = VerbId("fixture sleep".to_owned());
            let id = derive_job_id(principal, &verb, req, now).expect("derive id");
            store
                .append_record(
                    &id,
                    &JobRecord::Accepted {
                        principal: principal.to_owned(),
                        verb,
                        request_digest: req,
                        runner_pid: 999999,
                        started_at: now,
                        sealer_deadline: None,
                    },
                )
                .expect("accept");
            let mut alpha = 0u32;
            let mut effects = 0u32;
            store
                .run_or_resume_steps(principal, &id, 4, Some(2), now, |step, a_done, e_done| {
                    let a = step == 1 && !a_done;
                    let e = step == 2 && !e_done;
                    if a { alpha += 1; }
                    if e { effects += 1; }
                    Ok((a, e, Digest32([step as u8; 32])))
                })
                .expect("partial");
            let fin = store
                .run_or_resume_steps(principal, &id, 4, None, now, |step, a_done, e_done| {
                    assert!(a_done && e_done);
                    Ok((false, false, Digest32([step as u8; 32])))
                })
                .expect("resume");
            println!(
                "{{\"job\":\"{}\",\"state\":\"{}\",\"alpha_spends\":{},\"effect_sends\":{}}}",
                fin.id.0,
                fin.state.as_str(),
                alpha,
                effects
            );
        }
        "progress" => {
            let req = Digest32([0x44; 32]);
            let verb = VerbId("gym qualify".to_owned());
            let dl = ForestTime::from_micros(now.as_micros() + 3_000_000);
            let id = derive_job_id(principal, &verb, req, now).expect("derive id");
            for hb in sealer_heartbeat_stream(&id, now, dl, dl) {
                eprintln!("{}", hb.to_json_line());
            }
            println!("{{\"event\":\"job.accepted\",\"job\":\"{}\",\"state\":\"pending\"}}", id.0);
        }
        other => {
            eprintln!("unknown subcommand: {other}");
            process::exit(2);
        }
    }
}
