//! Pure stdin/stdout probe backing `e2e/wp05_recover01.sh` (`BD-168`, §14.8 `GATE-GROW-RECOVER-01`).
//! ZERO filesystem or environment access (K1 S0/K `s0k-io` capability discipline).
//!
//! Stdin protocol: `--reps <N> --arm <main|zero|low|height|mortality>` (or `<N> <arm>`).

use fforest_core::canonical::{self, Canonical, Value, obj};
use fforest_core::kernelctl::{DeterminismClass, KernelCtl, NeverCancel, WorkBudget};
use fforest_core::rand::PhiloxKey;
use fforest_core::time::ForestTime;
use fforest_growth::fit::recovery::{
    Probe, RECOVER_K, RECOVER_KERNEL_WORD, pinned_dgp_params_digest, run_arm, seed_root_bytes,
};
use std::io::{self, Read};
use std::process::ExitCode;

fn probe_ctl() -> KernelCtl<'static> {
    static NC: NeverCancel = NeverCancel;
    KernelCtl {
        seed: PhiloxKey {
            seed: 1,
            kernel: RECOVER_KERNEL_WORD,
            tile: 0,
        },
        now: ForestTime::from_micros(1_780_272_000_000_000),
        budget: WorkBudget {
            stand_years: 0,
            solver_iters: 100,
        },
        determinism: DeterminismClass::BitwisePortable,
        cancel: &NC,
    }
}

fn parse_request(input: &str) -> Result<(u32, Probe), String> {
    let tokens: Vec<&str> = input.split_whitespace().collect();
    let (reps_s, arm_s) = match tokens.as_slice() {
        ["--reps", r, "--arm", a] | ["--arm", a, "--reps", r] => (*r, *a),
        [r, a] => (*r, *a),
        _ => {
            return Err(
                "usage on stdin: --reps <N> --arm <main|zero|low|height|mortality>".to_owned(),
            );
        }
    };
    let reps: u32 = reps_s
        .parse()
        .map_err(|_| format!("invalid --reps `{reps_s}`"))?;
    if reps == 0 {
        return Err("--reps must be >= 1".to_owned());
    }
    let probe = Probe::from_name(arm_s).ok_or_else(|| format!("unknown --arm `{arm_s}`"))?;
    Ok((reps, probe))
}

fn opt_finite(v: f64) -> Value {
    if v.is_finite() {
        v.to_value()
    } else {
        Value::Null
    }
}

fn main() -> ExitCode {
    let mut input = String::new();
    if io::stdin().read_to_string(&mut input).is_err() {
        eprintln!("failed to read stdin");
        return ExitCode::from(2);
    }
    let (reps, probe) = match parse_request(&input) {
        Ok(req) => req,
        Err(msg) => {
            eprintln!("{msg}");
            return ExitCode::from(2);
        }
    };

    let ctl = probe_ctl();
    let arm = match run_arm(probe, reps, &ctl) {
        Ok(arm) => arm,
        Err(err) => {
            eprintln!("recover01_probe error: {err}");
            return ExitCode::from(err.exit().0);
        }
    };

    let counts = Value::Array(
        arm.per_coef_within_2se_counts
            .iter()
            .map(|&c| (c as u64).to_value())
            .collect(),
    );
    let rep_rows = Value::Array(
        arm.replicates
            .iter()
            .map(|r| {
                obj([
                    ("converged", r.converged.to_value()),
                    ("growth_receipt_digest", r.growth_receipt_digest.to_value()),
                    (
                        "mortality_receipt_digest",
                        r.mortality_receipt_digest.to_value(),
                    ),
                    ("predicted_ref_ddbh_in", opt_finite(r.predicted_ref_ddbh_in)),
                    (
                        "per_coef_within_2se",
                        r.per_coef_within_2se.to_vec().to_value(),
                    ),
                    ("recovered", r.effective_recovered(probe).to_value()),
                    ("rep", r.replicate.to_value()),
                    ("w", opt_finite(r.w)),
                    ("w_g", opt_finite(r.w_g)),
                    ("w_m", opt_finite(r.w_m)),
                ])
            })
            .collect(),
    );

    let out = obj([
        ("arm", probe.to_value()),
        ("converged", (arm.converged_count as u64).to_value()),
        ("dgp_params_digest", pinned_dgp_params_digest().to_value()),
        ("foil_mean_ddbh_avg", arm.foil_mean_ddbh_avg.to_value()),
        ("k", (RECOVER_K as u64).to_value()),
        ("per_coef_within_2se_counts", counts),
        ("recovered", (arm.recovered_count as u64).to_value()),
        ("replicates", rep_rows),
        ("reps", reps.to_value()),
        ("seed_root", seed_root_bytes(probe).to_value()),
    ]);

    match canonical::encode(&out) {
        Ok(bytes) => {
            println!("{}", String::from_utf8_lossy(&bytes));
            if arm.converged_count == arm.total {
                ExitCode::SUCCESS
            } else {
                ExitCode::from(1)
            }
        }
        Err(e) => {
            eprintln!("canonical encode failed: {e}");
            ExitCode::from(1)
        }
    }
}
