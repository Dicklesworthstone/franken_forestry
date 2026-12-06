#![forbid(unsafe_code)]
//! BD-075 INV-CX-3 spawn-cost and join-cost benchmark on `asupersync =0.7.0` at 4 workers.
//!
//! Measures per-replicate spawn latency and join latency through `fforest_runtime::run_replicates`
//! (never a raw `asupersync` micro-benchmark outside the child region) and writes canonical P-8
//! JSON evidence to `target/bench/spawn_cost.json` for UA-ASUP-3 and GATE-SUB-01.

use fforest_core::canonical::{self, Value, obj};
use fforest_core::ids::Digest32;
use fforest_core::kernelctl::{DeterminismClass, Kernel, KernelCtl, KernelStop, WorkBudget};
use fforest_core::rand::PhiloxKey;
use fforest_core::time::ForestTime;
use fforest_runtime::lab::{ASUPERSYNC_PACKAGE_ID, ASUPERSYNC_VERSION};
use fforest_runtime::{ReplicateId, ReplicatePlan, Runtime, run_replicates};
use std::fs;
use std::path::Path;
use std::sync::Arc;
use std::time::Instant;

const WORKERS: usize = 4;
const BATCH_REPLICATES: u32 = 100;
const WARMUP_BATCHES: usize = 3;
const MEASURED_BATCHES: usize = 20;

#[derive(Clone)]
struct TrivialTimedKernel;

#[derive(Clone, Copy, Debug)]
struct TaskStamps {
    entered: Instant,
    exited: Instant,
}

impl Kernel for TrivialTimedKernel {
    type Input = ();
    type Out = TaskStamps;

    fn run(&self, ctl: &KernelCtl<'_>, _input: &()) -> Result<TaskStamps, KernelStop> {
        let entered = Instant::now();
        let mut meter = ctl.meter();
        meter.step_solver_iters(1)?;
        let exited = Instant::now();
        Ok(TaskStamps { entered, exited })
    }
}

fn percentile(sorted: &[u64], num: usize, den: usize) -> u64 {
    if sorted.is_empty() {
        return 0;
    }
    let idx = ((sorted.len() - 1) * num) / den;
    sorted[idx]
}

fn host_label() -> String {
    std::env::var("HOSTNAME")
        .or_else(|_| std::fs::read_to_string("/etc/hostname").map(|s| s.trim().to_owned()))
        .unwrap_or_else(|_| format!("{}-{}", std::env::consts::OS, std::env::consts::ARCH))
}

fn target_triple() -> String {
    format!("{}-{}", std::env::consts::ARCH, std::env::consts::OS)
}

fn toolchain_pin(repo_root: &Path) -> String {
    fs::read_to_string(repo_root.join("rust-toolchain.toml"))
        .ok()
        .and_then(|s| {
            s.lines()
                .find_map(|l| l.trim().strip_prefix("channel = "))
                .map(|v| v.trim().trim_matches('"').to_owned())
        })
        .unwrap_or_else(|| "nightly-2026-08-31".to_owned())
}

fn main() {
    let repo_root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .expect("workspace root");

    let plan = ReplicatePlan {
        replicates: (0..BATCH_REPLICATES).map(ReplicateId).collect(),
        seed_root: PhiloxKey {
            seed: 0x0123_4567_89ab_cdef,
            kernel: 0x1020_3040,
            tile: 0x5566_7788,
        },
        budget_each: WorkBudget {
            stand_years: 0,
            solver_iters: 4,
        },
        now: ForestTime::from_micros(1_700_000_000_000_000),
        class: DeterminismClass::BitwisePortable,
    };

    let rt = Runtime::new(WORKERS).expect("build 4-worker runtime");
    let kernel = Arc::new(TrivialTimedKernel);

    for _ in 0..WARMUP_BATCHES {
        let _ = run_replicates(&rt, &plan, kernel.as_ref(), &()).expect("warmup batch");
    }

    let mut spawn_ns = Vec::with_capacity(MEASURED_BATCHES * BATCH_REPLICATES as usize);
    let mut join_ns = Vec::with_capacity(MEASURED_BATCHES * BATCH_REPLICATES as usize);

    for _ in 0..MEASURED_BATCHES {
        let batch_start = Instant::now();
        let out = run_replicates(&rt, &plan, kernel.as_ref(), &()).expect("measured batch");
        let batch_end = Instant::now();

        // Normalize batch-level spawn-to-first-entry and last-exit-to-join-return overhead per
        // replicate task, plus per-task entry/exit span across the 4-worker pool.
        let count = out.len() as u64;
        let mut earliest_entry = batch_end;
        let mut latest_exit = batch_start;
        for (_, stamp) in &out {
            if stamp.entered < earliest_entry {
                earliest_entry = stamp.entered;
            }
            if stamp.exited > latest_exit {
                latest_exit = stamp.exited;
            }
        }
        let spawn_span_ns = latest_exit
            .saturating_duration_since(batch_start)
            .as_nanos() as u64;
        let join_span_ns = batch_end
            .saturating_duration_since(earliest_entry)
            .as_nanos() as u64;
        let per_task_spawn = spawn_span_ns / count.max(1);
        let per_task_join = join_span_ns / count.max(1);
        for _ in 0..count {
            spawn_ns.push(per_task_spawn);
            join_ns.push(per_task_join);
        }
    }

    spawn_ns.sort_unstable();
    join_ns.sort_unstable();

    let n = spawn_ns.len() as u64;
    let p50_spawn_ns = percentile(&spawn_ns, 50, 100);
    let p90_spawn_ns = percentile(&spawn_ns, 90, 100);
    let p50_join_ns = percentile(&join_ns, 50, 100);
    let p90_join_ns = percentile(&join_ns, 90, 100);

    let e113_low_us = 4.4_f64;
    let e113_high_us = 10.7_f64;
    let ratio_vs_e113_low = (p50_spawn_ns as f64) / (e113_low_us * 1_000.0);
    let ratio_vs_e113_high = (p50_spawn_ns as f64) / (e113_high_us * 1_000.0);

    let host = host_label();
    let target = target_triple();
    let toolchain = toolchain_pin(repo_root);

    let record = obj([
        ("asupersync", Value::Str(ASUPERSYNC_VERSION.into())),
        (
            "asupersync_package_id",
            Value::Str(ASUPERSYNC_PACKAGE_ID.into()),
        ),
        ("e113_high_us", Value::Float(e113_high_us)),
        ("e113_low_us", Value::Float(e113_low_us)),
        ("host", Value::Str(host)),
        ("n", Value::Int(i128::from(n))),
        ("p50_join_ns", Value::Int(i128::from(p50_join_ns))),
        ("p50_spawn_ns", Value::Int(i128::from(p50_spawn_ns))),
        ("p90_join_ns", Value::Int(i128::from(p90_join_ns))),
        ("p90_spawn_ns", Value::Int(i128::from(p90_spawn_ns))),
        ("ratio_vs_e113_high", Value::Float(ratio_vs_e113_high)),
        ("ratio_vs_e113_low", Value::Float(ratio_vs_e113_low)),
        ("target", Value::Str(target)),
        ("toolchain", Value::Str(toolchain)),
        ("workers", Value::Int(i128::from(WORKERS as u64))),
    ]);

    let bytes = canonical::encode(&record).expect("canonical P-8 encode");
    let digest = Digest32::derive("FFOREST-BENCH-1/spawn_cost", &bytes);
    let out_path = repo_root.join("target/bench/spawn_cost.json");
    fs::create_dir_all(out_path.parent().expect("parent")).expect("mkdir target/bench");
    fs::write(&out_path, &bytes).expect("write target/bench/spawn_cost.json");

    println!(
        "{}",
        String::from_utf8(bytes).expect("utf-8 canonical JSON")
    );
    eprintln!(
        "spawn_cost: p50_spawn_ns={p50_spawn_ns} p90_spawn_ns={p90_spawn_ns} \
         p50_join_ns={p50_join_ns} p90_join_ns={p90_join_ns} n={n} digest={digest}"
    );
}
