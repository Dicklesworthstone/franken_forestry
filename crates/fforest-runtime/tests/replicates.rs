// Resolving the nested spawn and cancellation futures for CancelRoot exceeds
// rustc's default trait recursion depth in this integration test.
#![recursion_limit = "256"]

use fforest_core::ids::Digest32;
use fforest_core::kernelctl::{
    DeterminismClass, Kernel, KernelCtl, KernelStop, WorkBudget, draw_key,
};
use fforest_core::rand::{PhiloxKey, draw_u64};
use fforest_core::refusal::{ExitCode, REF_110, REF_218, Refusal};
use fforest_core::time::ForestTime;
use fforest_runtime::{
    BatchCancellation, ExecutionStage, ReplicateId, ReplicatePlan, Runtime, RuntimeBuildError,
    RuntimeRefusal, replicate_key, run_replicates, run_replicates_shared,
    run_replicates_with_cancel, validate_plan,
};
use std::collections::BTreeSet;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::time::Duration;

const ROOT: PhiloxKey = PhiloxKey {
    seed: 0x0123_4567_89ab_cdef,
    kernel: 0x1020_3040,
    tile: 0x5566_7788,
};

fn plan(n: u32) -> ReplicatePlan {
    ReplicatePlan {
        replicates: (0..n).map(ReplicateId).collect(),
        seed_root: ROOT,
        budget_each: WorkBudget {
            stand_years: 0,
            solver_iters: 32,
        },
        now: ForestTime::from_micros(-42_123_456),
        class: DeterminismClass::BitwisePortable,
    }
}

fn index(seed: PhiloxKey, n: u32) -> u32 {
    (0..n)
        .find(|&i| replicate_key(ROOT, ReplicateId(i)) == seed)
        .unwrap()
}

/// Pure fixture: identity-specific random access, one meter and fixed reduction.
#[derive(Clone)]
struct Toy;

#[derive(Clone, Debug, Eq, PartialEq)]
struct ToyOut {
    seed: PhiloxKey,
    now: ForestTime,
    class: DeterminismClass,
    budget: WorkBudget,
    sum: u128,
}

fn toy(ctl: &KernelCtl<'_>, steps: u64) -> Result<ToyOut, KernelStop> {
    let identity = PhiloxKey {
        seed: 123,
        kernel: 7,
        tile: 456,
    };
    let key = draw_key(&ctl.seed, &identity);
    let mut meter = ctl.meter();
    let mut sum = 0_u128;
    for i in 0..steps {
        meter.step_solver_iters(1)?;
        sum += u128::from(draw_u64(&key, i));
    }
    meter.checkpoint()?;
    Ok(ToyOut {
        seed: ctl.seed,
        now: ctl.now,
        class: ctl.determinism,
        budget: ctl.budget,
        sum,
    })
}

impl Kernel for Toy {
    type Input = u64;
    type Out = ToyOut;

    fn run(&self, ctl: &KernelCtl<'_>, input: &u64) -> Result<ToyOut, KernelStop> {
        toy(ctl, *input)
    }
}

fn assert_drained(rt: &Runtime) {
    assert!(rt.is_quiescent());
    let stats = rt.stats();
    assert_eq!(stats.opened_regions, stats.closed_regions);
}

#[test]
fn replicate_keys_match_independent_goldens_and_exact_twenty_byte_layout() {
    let expected = [
        (0x181f_6c30_b761_9f9d, 0x5791_2d16),
        (0xc7ed_b973_5f4d_2a06, 0xd18c_4e04),
        (0xfea6_0f9b_eebd_aa3d, 0x45f5_c93d),
        (0x5da7_52e2_f6d7_af8e, 0x7f8a_c866),
    ];
    for (n, (seed, tile)) in expected.into_iter().enumerate() {
        let actual = replicate_key(ROOT, ReplicateId(n as u32));
        assert_eq!(
            actual,
            PhiloxKey {
                seed,
                kernel: ROOT.kernel,
                tile
            }
        );
        let mut bytes = Vec::new();
        bytes.extend_from_slice(&ROOT.seed.to_le_bytes());
        bytes.extend_from_slice(&ROOT.kernel.to_le_bytes());
        bytes.extend_from_slice(&ROOT.tile.to_le_bytes());
        bytes.extend_from_slice(&(n as u32).to_le_bytes());
        assert_eq!(bytes.len(), 20);
        let digest = Digest32::derive("FFOREST-PHILOX-1/replicate", &bytes);
        assert_eq!(actual.seed.to_le_bytes(), digest.0[..8]);
        assert_eq!(actual.tile.to_le_bytes(), digest.0[8..12]);
    }
}

#[test]
fn ten_thousand_streams_are_distinct_and_all_root_fields_affect_derivation() {
    let keys: BTreeSet<_> = (0..10_000)
        .map(|i| {
            let key = replicate_key(ROOT, ReplicateId(i));
            assert_eq!(key.kernel, ROOT.kernel);
            (key.seed, key.tile)
        })
        .collect();
    assert_eq!(keys.len(), 10_000);
    let baseline = replicate_key(ROOT, ReplicateId(0));
    for changed in [
        PhiloxKey {
            seed: ROOT.seed ^ 1,
            ..ROOT
        },
        PhiloxKey {
            kernel: ROOT.kernel ^ 1,
            ..ROOT
        },
        PhiloxKey {
            tile: ROOT.tile ^ 1,
            ..ROOT
        },
    ] {
        let result = replicate_key(changed, ReplicateId(0));
        assert_ne!((result.seed, result.tile), (baseline.seed, baseline.tile));
    }
}

#[test]
fn invalid_plans_refuse_110_before_opening_any_region_or_submitting_a_task() {
    let rt = Runtime::new(1).unwrap();
    let mut cases: Vec<_> = [
        vec![],
        vec![ReplicateId(1)],
        vec![ReplicateId(0), ReplicateId(1), ReplicateId(3)],
        vec![ReplicateId(0), ReplicateId(1), ReplicateId(1)],
        vec![ReplicateId(1), ReplicateId(0)],
    ]
    .into_iter()
    .map(|replicates| ReplicatePlan {
        replicates,
        ..plan(1)
    })
    .collect();
    cases.push(ReplicatePlan {
        budget_each: WorkBudget::ZERO,
        ..plan(1)
    });
    for invalid in cases {
        let error = run_replicates(&rt, &invalid, &Toy, &2).unwrap_err();
        assert_eq!(error.exit(), ExitCode(2));
        assert!(matches!(error, RuntimeRefusal::Plan { refusal } if refusal.code() == REF_110));
        assert_eq!(rt.stats().opened_regions, 0);
        assert_eq!(rt.stats().submitted_tasks, 0);
    }
    for budget_each in [
        WorkBudget {
            stand_years: 5,
            solver_iters: 0,
        },
        WorkBudget {
            stand_years: 0,
            solver_iters: 5,
        },
    ] {
        validate_plan(&ReplicatePlan {
            budget_each,
            ..plan(1)
        })
        .unwrap();
    }
    assert_drained(&rt);
}

#[test]
fn one_task_per_replicate_preserves_seed_logical_time_class_and_budget() {
    let rt = Runtime::new(2).unwrap();
    let p = plan(12);
    let output = run_replicates(&rt, &p, &Toy, &16).unwrap();
    assert_eq!(output.len(), 12);
    for (expected, (id, output)) in output.iter().enumerate() {
        assert_eq!(id.0, expected as u32);
        assert_eq!(output.seed, replicate_key(ROOT, *id));
        assert_eq!(output.now, p.now);
        assert_eq!(output.class, p.class);
        assert_eq!(output.budget, p.budget_each);
    }
    assert_eq!(rt.stats().submitted_tasks, 12);
    assert_eq!(rt.stats().opened_regions, 1);
    assert_drained(&rt);
}

#[test]
fn results_are_identical_across_worker_counts_and_larger_plans() {
    let one = Runtime::new(1).unwrap();
    let four = Runtime::new(4).unwrap();
    let short = run_replicates(&one, &plan(4), &Toy, &32).unwrap();
    let long = run_replicates(&four, &plan(16), &Toy, &32).unwrap();
    assert_eq!(short, long[..4]);
    assert_drained(&one);
    assert_drained(&four);
}

struct ReverseCompletion {
    next: Mutex<u32>,
    changed: Condvar,
    order: Mutex<Vec<u32>>,
}

impl Kernel for ReverseCompletion {
    type Input = ();
    type Out = u32;

    fn run(&self, ctl: &KernelCtl<'_>, _: &()) -> Result<u32, KernelStop> {
        let id = index(ctl.seed, 4);
        let (mut next, timeout) = self
            .changed
            .wait_timeout_while(self.next.lock().unwrap(), Duration::from_secs(10), |next| {
                *next != id
            })
            .unwrap();
        assert!(
            !timeout.timed_out(),
            "all four runtime-owned workers must progress"
        );
        self.order.lock().unwrap().push(id);
        *next = next.wrapping_sub(1);
        self.changed.notify_all();
        Ok(id)
    }
}

#[test]
fn published_order_does_not_follow_completion_order() {
    let rt = Runtime::new(4).unwrap();
    let kernel = Arc::new(ReverseCompletion {
        next: Mutex::new(3),
        changed: Condvar::new(),
        order: Mutex::new(Vec::new()),
    });
    let output = run_replicates_shared(&rt, &plan(4), Arc::clone(&kernel), Arc::new(())).unwrap();
    assert_eq!(*kernel.order.lock().unwrap(), vec![3, 2, 1, 0]);
    assert_eq!(
        output,
        vec![
            (ReplicateId(0), 0),
            (ReplicateId(1), 1),
            (ReplicateId(2), 2),
            (ReplicateId(3), 3),
        ]
    );
    assert_drained(&rt);
}

struct CountSteps(Arc<AtomicUsize>);

impl Kernel for CountSteps {
    type Input = u64;
    type Out = ();

    fn run(&self, ctl: &KernelCtl<'_>, steps: &u64) -> Result<(), KernelStop> {
        let mut meter = ctl.meter();
        for _ in 0..*steps {
            meter.step_solver_iters(1)?;
            self.0.fetch_add(1, Ordering::AcqRel);
        }
        meter.checkpoint()
    }
}

#[test]
fn work_is_charged_before_step_and_budget_stop_has_no_output() {
    let rt = Runtime::new(2).unwrap();
    let count = Arc::new(AtomicUsize::new(0));
    let p = ReplicatePlan {
        budget_each: WorkBudget {
            stand_years: 0,
            solver_iters: 3,
        },
        ..plan(1)
    };
    let error = run_replicates_shared(
        &rt,
        &p,
        Arc::new(CountSteps(Arc::clone(&count))),
        Arc::new(4),
    )
    .unwrap_err();
    assert_eq!(count.load(Ordering::Acquire), 3);
    assert_eq!(error, RuntimeRefusal::Budget { done: vec![] });
    assert_eq!(error.exit(), ExitCode(4));
    assert_drained(&rt);
    // A child budget stop leaves its parent available.
    assert_eq!(run_replicates(&rt, &plan(1), &Toy, &1).unwrap().len(), 1);
    assert_drained(&rt);
}

struct Failures;
impl Kernel for Failures {
    type Input = ();
    type Out = u32;

    fn run(&self, ctl: &KernelCtl<'_>, _: &()) -> Result<u32, KernelStop> {
        let id = index(ctl.seed, 8);
        if id == 3 || id == 7 {
            let code = if id == 3 { REF_110 } else { REF_218 };
            return Err(Refusal::at(code, "fixture.kernel").unwrap().into());
        }
        Ok(id)
    }
}

#[test]
fn lowest_failing_kernel_keeps_its_original_refusal_and_exit() {
    for workers in [1, 4] {
        let rt = Runtime::new(workers).unwrap();
        let error =
            run_replicates_shared(&rt, &plan(8), Arc::new(Failures), Arc::new(())).unwrap_err();
        assert_eq!(error.exit(), ExitCode(2));
        assert_eq!(
            error,
            RuntimeRefusal::Kernel {
                at: ReplicateId(3),
                refusal: Refusal::at(REF_110, "fixture.kernel").unwrap(),
            }
        );
        assert_drained(&rt);
    }
}

struct LiveGuard(Arc<AtomicUsize>);
impl Drop for LiveGuard {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::AcqRel);
    }
}

struct CancelAtStep {
    token: BatchCancellation,
    cancel_at: u64,
    live: Arc<AtomicUsize>,
    steps: Arc<AtomicUsize>,
}

impl Kernel for CancelAtStep {
    type Input = u64;
    type Out = ToyOut;

    fn run(&self, ctl: &KernelCtl<'_>, steps: &u64) -> Result<ToyOut, KernelStop> {
        self.live.fetch_add(1, Ordering::AcqRel);
        let _guard = LiveGuard(Arc::clone(&self.live));
        let mut meter = ctl.meter();
        for i in 0..*steps {
            meter.step_solver_iters(1)?;
            self.steps.fetch_add(1, Ordering::AcqRel);
            if i == self.cancel_at {
                self.token.cancel();
            }
        }
        // Reached only if cancellation was not requested by this fixture.
        meter.checkpoint()?;
        toy(ctl, 0)
    }
}

#[test]
fn child_cancellation_drains_and_restart_matches_uninterrupted_values() {
    let rt = Runtime::new(4).unwrap();
    let baseline = run_replicates(&rt, &plan(8), &Toy, &16).unwrap();
    for cancel_at in [0, 1, 7, 15] {
        let token = BatchCancellation::new();
        let live = Arc::new(AtomicUsize::new(0));
        let steps = Arc::new(AtomicUsize::new(0));
        let error = run_replicates_with_cancel(
            &rt,
            &plan(8),
            Arc::new(CancelAtStep {
                token: token.clone(),
                cancel_at,
                live: Arc::clone(&live),
                steps: Arc::clone(&steps),
            }),
            Arc::new(16),
            &token,
        )
        .unwrap_err();
        assert_eq!(error.exit(), ExitCode(4));
        let RuntimeRefusal::Cancelled { done } = error else {
            panic!("expected cooperative cancellation");
        };
        assert!(done.windows(2).all(|ids| ids[0] < ids[1]));
        assert_eq!(live.load(Ordering::Acquire), 0);
        assert!(steps.load(Ordering::Acquire) >= (cancel_at + 1) as usize);
        assert_drained(&rt);
        assert!(!rt.is_cancelled());
        assert_eq!(run_replicates(&rt, &plan(8), &Toy, &16).unwrap(), baseline);
    }
}

#[test]
fn pre_cancelled_batch_runs_no_kernel_and_single_use_handle_cannot_be_reused() {
    let rt = Runtime::new(1).unwrap();
    let token = BatchCancellation::new();
    assert!(token.cancel());
    assert!(!token.cancel());
    let error =
        run_replicates_with_cancel(&rt, &plan(1), Arc::new(Toy), Arc::new(1), &token).unwrap_err();
    assert_eq!(error, RuntimeRefusal::Cancelled { done: vec![] });
    assert_eq!(rt.stats().opened_regions, 0);
    assert_eq!(rt.stats().submitted_tasks, 0);
    let reuse =
        run_replicates_with_cancel(&rt, &plan(1), Arc::new(Toy), Arc::new(1), &token).unwrap_err();
    assert!(matches!(reuse, RuntimeRefusal::Plan { refusal } if refusal.code() == REF_110));

    let completed = BatchCancellation::new();
    run_replicates_with_cancel(&rt, &plan(1), Arc::new(Toy), Arc::new(1), &completed).unwrap();
    assert!(!completed.cancel(), "publication has already completed");
    assert_drained(&rt);
}

#[derive(Debug)]
struct DropOutput(Arc<AtomicUsize>);
impl Drop for DropOutput {
    fn drop(&mut self) {
        self.0.fetch_add(1, Ordering::AcqRel);
    }
}

struct IgnoreCancel {
    token: BatchCancellation,
    drops: Arc<AtomicUsize>,
}
impl Kernel for IgnoreCancel {
    type Input = ();
    type Out = DropOutput;
    fn run(&self, _: &KernelCtl<'_>, _: &()) -> Result<DropOutput, KernelStop> {
        self.token.cancel();
        Ok(DropOutput(Arc::clone(&self.drops)))
    }
}

#[test]
fn final_probe_suppresses_a_cancellation_blind_kernels_late_value() {
    let rt = Runtime::new(1).unwrap();
    let token = BatchCancellation::new();
    let drops = Arc::new(AtomicUsize::new(0));
    let error = run_replicates_with_cancel(
        &rt,
        &plan(1),
        Arc::new(IgnoreCancel {
            token: token.clone(),
            drops: Arc::clone(&drops),
        }),
        Arc::new(()),
        &token,
    )
    .unwrap_err();
    assert_eq!(error, RuntimeRefusal::Cancelled { done: vec![] });
    assert_eq!(drops.load(Ordering::Acquire), 1);
    assert_drained(&rt);
}

struct PartialOutput(Arc<AtomicUsize>);
impl Kernel for PartialOutput {
    type Input = ();
    type Out = DropOutput;
    fn run(&self, ctl: &KernelCtl<'_>, _: &()) -> Result<DropOutput, KernelStop> {
        if index(ctl.seed, 2) == 0 {
            Ok(DropOutput(Arc::clone(&self.0)))
        } else {
            Err(KernelStop::BudgetExhausted { at_step: 0 })
        }
    }
}

#[test]
fn finished_ids_are_returned_without_retaining_completed_outputs_on_error() {
    let rt = Runtime::new(2).unwrap();
    let drops = Arc::new(AtomicUsize::new(0));
    let error = run_replicates_shared(
        &rt,
        &plan(2),
        Arc::new(PartialOutput(Arc::clone(&drops))),
        Arc::new(()),
    )
    .unwrap_err();
    assert_eq!(
        error,
        RuntimeRefusal::Budget {
            done: vec![ReplicateId(0)]
        }
    );
    assert_eq!(drops.load(Ordering::Acquire), 1);
    assert_drained(&rt);
}

struct PanicKernel(Arc<AtomicUsize>);
impl Kernel for PanicKernel {
    type Input = ();
    type Out = ();
    fn run(&self, ctl: &KernelCtl<'_>, _: &()) -> Result<(), KernelStop> {
        self.0.fetch_add(1, Ordering::AcqRel);
        let _guard = LiveGuard(Arc::clone(&self.0));
        if index(ctl.seed, 8) == 0 {
            panic!("fixture panic");
        }
        let mut meter = ctl.meter();
        for _ in 0..32 {
            meter.step_solver_iters(1)?;
        }
        meter.checkpoint()
    }
}

#[test]
fn backend_task_panic_is_distinct_and_every_sibling_retires_before_return() {
    let rt = Runtime::new(4).unwrap();
    let live = Arc::new(AtomicUsize::new(0));
    let error = run_replicates_shared(
        &rt,
        &plan(8),
        Arc::new(PanicKernel(Arc::clone(&live))),
        Arc::new(()),
    )
    .unwrap_err();
    assert_eq!(error.exit(), ExitCode(8));
    assert!(matches!(
        error,
        RuntimeRefusal::Execution {
            at: Some(ReplicateId(0)),
            stage: ExecutionStage::Join,
            ..
        }
    ));
    assert_eq!(live.load(Ordering::Acquire), 0);
    assert_drained(&rt);
}

struct CancelRoot(Runtime);
impl Kernel for CancelRoot {
    type Input = ();
    type Out = ();
    fn run(&self, ctl: &KernelCtl<'_>, _: &()) -> Result<(), KernelStop> {
        let _report = self.0.cancel();
        ctl.meter().checkpoint()
    }
}

#[test]
fn root_cancellation_closes_children_and_rejects_later_admission() {
    let rt = Runtime::new(2).unwrap();
    let error = run_replicates_shared(
        &rt,
        &plan(4),
        Arc::new(CancelRoot(rt.clone())),
        Arc::new(()),
    )
    .unwrap_err();
    assert!(matches!(error, RuntimeRefusal::Cancelled { .. }));
    assert!(rt.is_cancelled());
    let submitted = rt.stats().submitted_tasks;
    assert!(matches!(
        run_replicates(&rt, &plan(1), &Toy, &1),
        Err(RuntimeRefusal::Cancelled { done }) if done.is_empty()
    ));
    assert_eq!(rt.stats().submitted_tasks, submitted);
    let report = rt.shutdown(Duration::from_secs(5));
    assert!(report.quiescent);
    assert_eq!(report.live_tasks, 0);
    assert_eq!(report.pending_spawns, 0);
    assert_eq!(report.pending_obligations, 0);
    assert_eq!(report.queued_finalizers, 0);
    assert!(!report.has_pending_obligation_posts);
}

#[test]
fn zero_worker_configuration_is_explicitly_rejected() {
    assert!(matches!(
        Runtime::new(0),
        Err(RuntimeBuildError::ZeroWorkers)
    ));
}

#[test]
fn cancellation_during_admission_stays_exit_four_and_drains_submitted_tasks() {
    let rt = Runtime::new(1).unwrap();
    for _ in 0..8 {
        let token = BatchCancellation::new();
        let drops = Arc::new(AtomicUsize::new(0));
        let error = run_replicates_with_cancel(
            &rt,
            &plan(256),
            Arc::new(IgnoreCancel {
                token: token.clone(),
                drops,
            }),
            Arc::new(()),
            &token,
        )
        .unwrap_err();
        assert_eq!(error, RuntimeRefusal::Cancelled { done: vec![] });
        assert_eq!(error.exit(), ExitCode(4));
        assert_drained(&rt);
    }
}

#[test]
fn last_batch_returns_only_after_native_epilogue_is_quiescent() {
    let rt = Runtime::new(4).unwrap();
    for iteration in 0..64 {
        if iteration % 2 == 0 {
            assert_eq!(run_replicates(&rt, &plan(12), &Toy, &8).unwrap().len(), 12);
        } else {
            let token = BatchCancellation::new();
            let error = run_replicates_with_cancel(
                &rt,
                &plan(12),
                Arc::new(IgnoreCancel {
                    token: token.clone(),
                    drops: Arc::new(AtomicUsize::new(0)),
                }),
                Arc::new(()),
                &token,
            )
            .unwrap_err();
            assert!(matches!(error, RuntimeRefusal::Cancelled { .. }));
        }
        // Immediate observation: no test-side polling or grace period hides
        // a region notification racing the native retirement epilogue.
        assert_drained(&rt);
    }
}

struct ParkedBatch {
    started: std::sync::mpsc::SyncSender<()>,
    released: Arc<(Mutex<bool>, Condvar)>,
}

impl Kernel for ParkedBatch {
    type Input = ();
    type Out = ();

    fn run(&self, ctl: &KernelCtl<'_>, _: &()) -> Result<(), KernelStop> {
        self.started.send(()).unwrap();
        let (released, timeout) = self
            .released
            .1
            .wait_timeout_while(
                self.released.0.lock().unwrap(),
                Duration::from_secs(10),
                |released| !*released,
            )
            .unwrap();
        assert!(
            !timeout.timed_out(),
            "another batch must return before this batch is released"
        );
        assert!(*released);
        drop(released);
        ctl.meter().checkpoint()
    }
}

#[test]
fn completed_batch_does_not_wait_for_an_independent_running_batch() {
    let rt = Runtime::new(2).unwrap();
    let (started_tx, started_rx) = std::sync::mpsc::sync_channel(1);
    let released = Arc::new((Mutex::new(false), Condvar::new()));
    let parked = Arc::new(ParkedBatch {
        started: started_tx,
        released: Arc::clone(&released),
    });
    std::thread::scope(|scope| {
        let running =
            scope.spawn(|| run_replicates_shared(&rt, &plan(1), Arc::clone(&parked), Arc::new(())));
        started_rx.recv_timeout(Duration::from_secs(5)).unwrap();
        assert_eq!(run_replicates(&rt, &plan(4), &Toy, &8).unwrap().len(), 4);
        assert!(!*released.0.lock().unwrap());
        assert!(!rt.is_quiescent(), "the other real batch is still running");
        *released.0.lock().unwrap() = true;
        released.1.notify_all();
        running.join().unwrap().unwrap();
    });
    assert_drained(&rt);
    assert_eq!(rt.stats().opened_regions, 2);
    assert_eq!(rt.stats().closed_regions, 2);
}
