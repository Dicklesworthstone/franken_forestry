#![forbid(unsafe_code)]
//! BD-074 INV-CX-5 `LabRuntime` structured-concurrency & replay suite (seeds 0..=999).
//!
//! Exercises `fforest_runtime::lab::run_lab_replicates` directly inside `fforest-runtime`
//! (the only forestry crate allowed to name `asupersync`; INV-CX-1). The full
//! checkpoint-commit + crash-interrupt + ledger-recovery protocol over the same 1,000 seeds
//! lives in `crates/fforest-ledger/tests/labruntime_protocol.rs` (zero `layers.toml` cycle).

use fforest_core::canonical::{self, Value, obj};
use fforest_core::ids::Digest32;
use fforest_core::kernelctl::{
    DeterminismClass, Kernel, KernelCtl, KernelStop, WorkBudget, draw_key,
};
use fforest_core::rand::{PhiloxKey, draw_u64};
use fforest_core::time::ForestTime;
use fforest_runtime::lab::{LabBatchSpec, run_lab_replicates, self_test};
use fforest_runtime::{ReplicateId, ReplicatePlan, RuntimeRefusal};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

const SEED_ROOT: PhiloxKey = PhiloxKey {
    seed: 0x0123_4567_89ab_cdef,
    kernel: 0x1020_3040,
    tile: 0x5566_7788,
};

const REPLICATES: u32 = 16;
const STEPS_PER_REPLICATE: u64 = 8;
const VIRTUAL_WORKERS: usize = 4;

fn make_plan() -> ReplicatePlan {
    ReplicatePlan {
        replicates: (0..REPLICATES).map(ReplicateId).collect(),
        seed_root: SEED_ROOT,
        budget_each: WorkBudget {
            stand_years: 0,
            solver_iters: STEPS_PER_REPLICATE,
        },
        now: ForestTime::from_micros(1_700_000_000_000_000),
        class: DeterminismClass::BitwisePortable,
    }
}

#[derive(Clone)]
struct ToyKernel;

#[derive(Clone, Debug, Eq, PartialEq)]
struct ToyOut {
    seed: PhiloxKey,
    sum: u128,
}

impl Kernel for ToyKernel {
    type Input = u64;
    type Out = ToyOut;

    fn run(&self, ctl: &KernelCtl<'_>, steps: &u64) -> Result<ToyOut, KernelStop> {
        let identity = PhiloxKey {
            seed: 123,
            kernel: 7,
            tile: 456,
        };
        let key = draw_key(&ctl.seed, &identity);
        let mut meter = ctl.meter();
        let mut sum = 0_u128;
        for i in 0..*steps {
            meter.step_solver_iters(1)?;
            sum += u128::from(draw_u64(&key, i));
        }
        meter.checkpoint()?;
        Ok(ToyOut {
            seed: ctl.seed,
            sum,
        })
    }
}

/// Planted defective kernel whose output depends on a host-mutated call counter
/// (modeling wall-clock nondeterminism) so `detects_replay_mismatch` proves replay
/// failure detection is independent of scope leaks.
#[derive(Clone)]
struct NondeterministicKernel {
    nonce: Arc<AtomicU64>,
}

impl Kernel for NondeterministicKernel {
    type Input = u64;
    type Out = ToyOut;

    fn run(&self, ctl: &KernelCtl<'_>, steps: &u64) -> Result<ToyOut, KernelStop> {
        let mut out = ToyKernel.run(ctl, steps)?;
        let bump = self.nonce.fetch_add(1, Ordering::AcqRel);
        out.sum = out.sum.wrapping_add(u128::from(bump));
        Ok(out)
    }
}

fn batch_digest(outputs: &[(ReplicateId, ToyOut)]) -> Digest32 {
    let rows: Vec<Value> = outputs
        .iter()
        .map(|(id, out)| {
            obj([
                ("id", Value::Int(i128::from(id.0))),
                ("seed", Value::Int(i128::from(out.seed.seed))),
                ("sum", Value::Str(out.sum.to_string())),
                ("tile", Value::Int(i128::from(out.seed.tile))),
            ])
        })
        .collect();
    let bytes = canonical::encode(&Value::Array(rows)).expect("P-8 encode");
    Digest32::derive("FFOREST-LABRUNTIME-1/output", &bytes)
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum ReplayVerdict {
    Match,
    ProvisionalMismatch,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct SeedVerdict {
    seed: u64,
    scopes_live_after_quiescence: usize,
    partial_outputs_published: usize,
    replay: ReplayVerdict,
}

impl SeedVerdict {
    fn passed(&self) -> bool {
        self.scopes_live_after_quiescence == 0
            && self.partial_outputs_published == 0
            && self.replay == ReplayVerdict::Match
    }
}

fn cancel_poll_for_seed(seed: u64) -> u64 {
    // Mid-unit cancel between 1 and ~60% of total poll opportunities so some replicates
    // finish and at least one is cancelled mid-unit.
    let span = u64::from(REPLICATES) * (STEPS_PER_REPLICATE / 2);
    1 + (seed % span.max(1))
}

mod labruntime {
    use super::*;

    #[test]
    fn protocol_seeds_0_999() {
        let plan = make_plan();
        let kernel = Arc::new(ToyKernel);
        let input = Arc::new(STEPS_PER_REPLICATE);

        let reference_report = run_lab_replicates(
            &LabBatchSpec::uninterrupted(0, VIRTUAL_WORKERS),
            &plan,
            Arc::clone(&kernel),
            Arc::clone(&input),
        );
        assert_eq!(reference_report.scopes_live_after_quiescence, 0);
        assert!(reference_report.quiescent);
        let reference_outputs = reference_report.result.expect("reference run succeeds");
        let reference_ids: Vec<ReplicateId> = reference_outputs.iter().map(|(id, _)| *id).collect();
        let reference_digest = batch_digest(&reference_outputs);

        let mut failures = Vec::new();
        for seed in 0_u64..1_000 {
            let cancel_poll = cancel_poll_for_seed(seed);
            let cancelled_report = run_lab_replicates(
                &LabBatchSpec::cancel_at_poll(seed, VIRTUAL_WORKERS, cancel_poll),
                &plan,
                Arc::clone(&kernel),
                Arc::clone(&input),
            );
            let done_ids = match &cancelled_report.result {
                Err(RuntimeRefusal::Cancelled { done }) => done.clone(),
                other => panic!("seed {seed}: expected mid-replicate Cancelled, got {other:?}"),
            };
            assert!(
                done_ids.windows(2).all(|w| w[0] < w[1]),
                "seed {seed}: completed ids must be strictly ascending"
            );
            assert!(
                done_ids.len() < reference_ids.len(),
                "seed {seed}: mid-replicate cancel must interrupt before all replicates finish"
            );

            // Restart: rerun full plan deterministically under the same LabRuntime seed.
            let restart_report = run_lab_replicates(
                &LabBatchSpec::uninterrupted(seed, VIRTUAL_WORKERS),
                &plan,
                Arc::clone(&kernel),
                Arc::clone(&input),
            );
            let scopes_live = cancelled_report.scopes_live_after_quiescence
                + restart_report.scopes_live_after_quiescence;
            let partial_published = cancelled_report.partial_outputs_published
                + restart_report.partial_outputs_published;
            let replay = match &restart_report.result {
                Ok(out) => {
                    let ids: Vec<ReplicateId> = out.iter().map(|(id, _)| *id).collect();
                    if ids == reference_ids && batch_digest(out) == reference_digest {
                        ReplayVerdict::Match
                    } else {
                        ReplayVerdict::ProvisionalMismatch
                    }
                }
                Err(_) => ReplayVerdict::ProvisionalMismatch,
            };

            let verdict = SeedVerdict {
                seed,
                scopes_live_after_quiescence: scopes_live,
                partial_outputs_published: partial_published,
                replay,
            };
            if !verdict.passed() {
                failures.push(verdict);
            }
        }
        assert!(
            failures.is_empty(),
            "INV-CX-5 LabRuntime failures across seeds 0..=999: {:?}",
            &failures[..failures.len().min(5)]
        );
    }

    #[test]
    fn detects_leaked_scope() {
        let plan = make_plan();
        let kernel = Arc::new(ToyKernel);
        let input = Arc::new(STEPS_PER_REPLICATE);

        let reference = run_lab_replicates(
            &LabBatchSpec::uninterrupted(0, VIRTUAL_WORKERS),
            &plan,
            Arc::clone(&kernel),
            Arc::clone(&input),
        )
        .result
        .expect("reference");
        let ref_digest = batch_digest(&reference);

        let cancelled = self_test::run_with_leaked_scope(
            &LabBatchSpec::cancel_at_poll(7, VIRTUAL_WORKERS, cancel_poll_for_seed(7)),
            &plan,
            Arc::clone(&kernel),
            Arc::clone(&input),
        );
        let restart = run_lab_replicates(
            &LabBatchSpec::uninterrupted(7, VIRTUAL_WORKERS),
            &plan,
            Arc::clone(&kernel),
            Arc::clone(&input),
        )
        .result
        .expect("restart");

        assert!(
            cancelled.scopes_live_after_quiescence > 0,
            "leaked scope defect must report scopes_live_after_quiescence > 0"
        );
        assert_eq!(cancelled.partial_outputs_published, 0);
        assert_eq!(batch_digest(&restart), ref_digest);
    }

    #[test]
    fn detects_partial_publish() {
        let plan = make_plan();
        let cancelled = self_test::run_with_partial_publish(
            &LabBatchSpec::cancel_at_poll(11, VIRTUAL_WORKERS, cancel_poll_for_seed(11)),
            &plan,
            Arc::new(ToyKernel),
            Arc::new(STEPS_PER_REPLICATE),
        );
        assert_eq!(cancelled.scopes_live_after_quiescence, 0);
        assert!(
            cancelled.partial_outputs_published > 0,
            "planted early publish must report partial_outputs_published > 0"
        );
    }

    #[test]
    fn detects_replay_mismatch() {
        let plan = make_plan();
        let kernel = Arc::new(NondeterministicKernel {
            nonce: Arc::new(AtomicU64::new(1)),
        });
        let input = Arc::new(STEPS_PER_REPLICATE);

        let ref_report = run_lab_replicates(
            &LabBatchSpec::uninterrupted(5, VIRTUAL_WORKERS),
            &plan,
            Arc::clone(&kernel),
            Arc::clone(&input),
        );
        let restart_report = run_lab_replicates(
            &LabBatchSpec::uninterrupted(5, VIRTUAL_WORKERS),
            &plan,
            Arc::clone(&kernel),
            Arc::clone(&input),
        );
        assert_eq!(ref_report.scopes_live_after_quiescence, 0);
        assert_eq!(restart_report.scopes_live_after_quiescence, 0);
        assert_eq!(restart_report.partial_outputs_published, 0);
        assert_ne!(
            batch_digest(&ref_report.result.expect("ref")),
            batch_digest(&restart_report.result.expect("restart")),
            "nondeterministic kernel must trigger provisional_mismatch only"
        );
    }

    #[test]
    fn classes_independent() {
        let plan = make_plan();
        let report = self_test::run_with_leaked_scope_and_partial_publish(
            &LabBatchSpec::cancel_at_poll(19, VIRTUAL_WORKERS, cancel_poll_for_seed(19)),
            &plan,
            Arc::new(ToyKernel),
            Arc::new(STEPS_PER_REPLICATE),
        );
        assert!(report.scopes_live_after_quiescence > 0);
        assert!(report.partial_outputs_published > 0);
    }
}
