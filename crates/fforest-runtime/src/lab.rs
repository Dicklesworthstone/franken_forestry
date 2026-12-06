//! Deterministic INV-CX-5 `LabRuntime` protocol harness at the pinned FF-AS-00 runtime
//! (`asupersync =0.7.0`; BD-074).
//!
//! No `asupersync` type escapes this module's public signatures (`INV-CX-1`).
//! Production replicate execution lives solely in `crate::engine` (`run_replicates*`) and
//! never imports or invokes this module.

use crate::{
    ExecutionStage, ReplicateId, ReplicatePlan, RuntimeRefusal, replicate_key, validate_plan,
};
use asupersync::lab::{LabConfig, LabRuntime};
use asupersync::record::region::RegionState;
use asupersync::types::{Budget, CancelReason, RegionId};
use fforest_core::kernelctl::{CancelProbe, Kernel, KernelCtl, KernelStop};
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::task::{Context, Poll};

/// Pinned FF-AS-00 `asupersync` version exercised by the LabRuntime suite.
pub const ASUPERSYNC_VERSION: &str = "0.7.0";
/// Canonical Cargo package ID for the pinned FF-AS-00 runtime.
pub const ASUPERSYNC_PACKAGE_ID: &str =
    "registry+https://github.com/rust-lang/crates.io-index#asupersync@0.7.0";

/// Parameters for one deterministic seeded `LabRuntime` batch run.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct LabBatchSpec {
    /// Deterministic `LabRuntime` schedule seed (`0..=999` under INV-CX-5).
    pub seed: u64,
    /// Number of virtual workers modeled by the lab scheduler.
    pub workers: usize,
    /// Optional mid-unit cancellation point expressed as the `CancelProbe::requested`
    /// poll count at which cooperative cancellation fires inside a running replicate.
    pub cancel_after_polls: Option<u64>,
}

impl LabBatchSpec {
    /// Uninterrupted seeded lab run.
    #[must_use]
    pub const fn uninterrupted(seed: u64, workers: usize) -> Self {
        Self {
            seed,
            workers,
            cancel_after_polls: None,
        }
    }

    /// Seeded lab run injecting a cooperative mid-replicate cancel after `poll_limit`
    /// `CancelProbe` polls.
    #[must_use]
    pub const fn cancel_at_poll(seed: u64, workers: usize, poll_limit: u64) -> Self {
        Self {
            seed,
            workers,
            cancel_after_polls: Some(poll_limit),
        }
    }
}

/// Forestry-owned INV-CX-5 observation report for one deterministic `LabRuntime` run.
///
/// Built from forestry's own direct inspection of `LabRuntime` live tasks and regions
/// rather than relying on unfed upstream oracles (`UA-ASUP-2`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LabBatchReport<O> {
    pub seed: u64,
    pub result: Result<Vec<(ReplicateId, O)>, RuntimeRefusal>,
    /// Count of live tasks plus non-closed child regions after quiescence (must be 0).
    pub scopes_live_after_quiescence: usize,
    /// Live tasks remaining in the lab runtime after region close (must be 0).
    pub live_tasks_after_quiescence: usize,
    /// Whether the batch child region remained non-closed after drain (must be false).
    pub child_region_open_after_quiescence: bool,
    /// Count of partial outputs published on an interrupted batch (must be 0).
    pub partial_outputs_published: usize,
    /// Whether `LabRuntime::is_quiescent()` holds after closing the batch region.
    pub quiescent: bool,
    /// Total deterministic lab scheduler steps executed.
    pub lab_steps: u64,
    /// Lab trace certificate schedule hash (deterministic per seed).
    pub schedule_hash: u64,
    /// Lab Foata/Mazurkiewicz trace fingerprint.
    pub trace_fingerprint: u64,
    /// Any `LabRuntime::check_invariants()` violations recorded.
    pub invariant_violations: Vec<String>,
}

/// Yield `remaining` times so the deterministic multi-worker `LabRuntime` scheduler
/// interleaves replicate tasks according to its seed.
struct DeterministicYield {
    remaining: u8,
}

impl Future for DeterministicYield {
    type Output = ();

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        if self.remaining == 0 {
            Poll::Ready(())
        } else {
            self.remaining -= 1;
            cx.waker().wake_by_ref();
            Poll::Pending
        }
    }
}

/// Harness-only future that never completes (used solely by `self_test::run_with_leaked_scope`).
struct NeverComplete;

impl Future for NeverComplete {
    type Output = ();

    fn poll(self: Pin<&mut Self>, _cx: &mut Context<'_>) -> Poll<()> {
        Poll::Pending
    }
}

struct LabCancelGate {
    requested: AtomicBool,
    polls: AtomicU64,
    cancel_after_polls: Option<u64>,
}

impl LabCancelGate {
    fn new(cancel_after_polls: Option<u64>) -> Self {
        Self {
            requested: AtomicBool::new(false),
            polls: AtomicU64::new(0),
            cancel_after_polls,
        }
    }

    fn is_requested(&self) -> bool {
        self.requested.load(Ordering::Acquire)
    }

    fn trigger(&self) {
        self.requested.store(true, Ordering::Release);
    }
}

struct LabProbe<'a> {
    gate: &'a LabCancelGate,
}

impl CancelProbe for LabProbe<'_> {
    fn requested(&self) -> bool {
        if self.gate.is_requested() {
            return true;
        }
        let n = self.gate.polls.fetch_add(1, Ordering::AcqRel) + 1;
        if self
            .gate
            .cancel_after_polls
            .is_some_and(|limit| n >= limit)
        {
            self.gate.trigger();
            return true;
        }
        asupersync::Cx::current().is_some_and(|cx| cx.is_cancel_requested())
    }
}

enum LabReplicateOutcome<T> {
    Complete(T),
    Stopped(KernelStop),
    Cancelled,
}

#[derive(Clone, Copy, Default)]
struct HarnessDefects {
    leak_scope: bool,
    partial_publish: bool,
}

/// Execute `plan` deterministically inside a seeded `asupersync::lab::LabRuntime` child
/// region with one lab task per replicate, fixed ascending join order, optional mid-unit
/// cancel injection, explicit region close, and direct live-scope/quiescence observation.
pub fn run_lab_replicates<K>(
    spec: &LabBatchSpec,
    plan: &ReplicatePlan,
    kernel: Arc<K>,
    input: Arc<K::Input>,
) -> LabBatchReport<K::Out>
where
    K: Kernel + Send + Sync + 'static,
    K::Input: Send + Sync + 'static,
    K::Out: Send + 'static,
{
    run_lab_inner(spec, plan, kernel, input, HarnessDefects::default())
}

fn run_lab_inner<K>(
    spec: &LabBatchSpec,
    plan: &ReplicatePlan,
    kernel: Arc<K>,
    input: Arc<K::Input>,
    defects: HarnessDefects,
) -> LabBatchReport<K::Out>
where
    K: Kernel + Send + Sync + 'static,
    K::Input: Send + Sync + 'static,
    K::Out: Send + 'static,
{
    if let Err(err) = validate_plan(plan) {
        return LabBatchReport {
            seed: spec.seed,
            result: Err(err),
            scopes_live_after_quiescence: 0,
            live_tasks_after_quiescence: 0,
            child_region_open_after_quiescence: false,
            partial_outputs_published: 0,
            quiescent: true,
            lab_steps: 0,
            schedule_hash: 0,
            trace_fingerprint: 0,
            invariant_violations: Vec::new(),
        };
    }

    let config = LabConfig::new(spec.seed)
        .worker_count(spec.workers.max(1))
        .panic_on_leak(false)
        .panic_on_futurelock(false)
        .panic_on_cancellation_violation(false)
        .max_steps(500_000);
    let mut lab = LabRuntime::new(config);
    let root = lab.state.create_root_region(Budget::INFINITE);
    let child = match lab.state.create_child_region(root, Budget::INFINITE) {
        Ok(region) => region,
        Err(error) => {
            return LabBatchReport {
                seed: spec.seed,
                result: Err(RuntimeRefusal::Execution {
                    at: None,
                    stage: ExecutionStage::OpenRegion,
                    message: error.to_string(),
                }),
                scopes_live_after_quiescence: 0,
                live_tasks_after_quiescence: 0,
                child_region_open_after_quiescence: false,
                partial_outputs_published: 0,
                quiescent: lab.is_quiescent(),
                lab_steps: 0,
                schedule_hash: 0,
                trace_fingerprint: 0,
                invariant_violations: Vec::new(),
            };
        }
    };

    let gate = Arc::new(LabCancelGate::new(spec.cancel_after_polls));
    let mut handles = Vec::with_capacity(plan.replicates.len());
    let mut execution_error: Option<RuntimeRefusal> = None;

    for &at in &plan.replicates {
        let kernel = Arc::clone(&kernel);
        let input = Arc::clone(&input);
        let task_gate = Arc::clone(&gate);
        let seed = replicate_key(plan.seed_root, at);
        let now = plan.now;
        let budget = plan.budget_each;
        let determinism = plan.class;
        let yield_rounds = 1 + ((spec.seed ^ u64::from(at.0)) % 3) as u8;

        match lab.state.create_task(child, Budget::INFINITE, async move {
            DeterministicYield {
                remaining: yield_rounds,
            }
            .await;
            let probe = LabProbe { gate: &task_gate };
            if probe.requested() {
                return LabReplicateOutcome::Cancelled;
            }
            let ctl = KernelCtl {
                seed,
                now,
                budget,
                determinism,
                cancel: &probe,
            };
            match kernel.run(&ctl, &input) {
                Ok(out) if !task_gate.is_requested() => LabReplicateOutcome::Complete(out),
                Ok(_) => LabReplicateOutcome::Cancelled,
                Err(stop) => LabReplicateOutcome::Stopped(stop),
            }
        }) {
            Ok((task_id, handle)) => {
                lab.scheduler
                    .lock()
                    .schedule(task_id, Budget::INFINITE.priority);
                handles.push((at, handle));
            }
            Err(error) => {
                execution_error = Some(RuntimeRefusal::Execution {
                    at: Some(at),
                    stage: ExecutionStage::Spawn,
                    message: error.to_string(),
                });
                gate.trigger();
                break;
            }
        }
    }

    // Harness self-test defect ONLY: spawn an unclosed sibling child region holding a
    // non-terminating task so `detects_leaked_scope` proves the oracle reports real leaks.
    if defects.leak_scope
        && let Ok(leaked_region) = lab.state.create_child_region(root, Budget::INFINITE)
        && let Ok((leaked_task, _leaked_handle)) =
            lab.state
                .create_task(leaked_region, Budget::INFINITE, NeverComplete)
    {
        lab.scheduler
            .lock()
            .schedule(leaked_task, Budget::INFINITE.priority);
    }

    let mut region_cancel_sent = false;
    while !lab.scheduler.lock().is_empty() {
        lab.step_for_test();
        if gate.is_requested() && !region_cancel_sent {
            region_cancel_sent = true;
            cancel_and_schedule(&mut lab, child, "forestry lab mid-replicate cancel");
        }
    }

    // Drain any remaining scheduled work for the batch child region.
    lab.run_until_idle();

    // Consume join outcomes strictly in ascending ReplicateId order (INV-CX-3).
    let mut outputs = Vec::with_capacity(handles.len());
    let mut kernel_refusal = None;
    let mut budget_exhausted = false;
    let mut cancelled = gate.is_requested();

    for (at, mut handle) in handles {
        match handle.try_join() {
            Ok(Some(LabReplicateOutcome::Complete(value))) => outputs.push((at, value)),
            Ok(Some(LabReplicateOutcome::Stopped(KernelStop::Refused(refusal)))) => {
                if kernel_refusal.is_none() {
                    kernel_refusal = Some((at, refusal));
                }
                gate.trigger();
            }
            Ok(Some(LabReplicateOutcome::Stopped(KernelStop::BudgetExhausted { .. }))) => {
                budget_exhausted = true;
                gate.trigger();
            }
            Ok(Some(LabReplicateOutcome::Stopped(KernelStop::Cancelled { .. })))
            | Ok(Some(LabReplicateOutcome::Cancelled)) => {
                cancelled = true;
                gate.trigger();
            }
            Ok(None) => {
                execution_error.get_or_insert_with(|| RuntimeRefusal::Execution {
                    at: Some(at),
                    stage: ExecutionStage::Join,
                    message: "lab replicate task did not complete before join".into(),
                });
            }
            Err(error) => {
                if matches!(error, asupersync::runtime::JoinError::Cancelled(_)) {
                    cancelled = true;
                } else {
                    execution_error.get_or_insert_with(|| RuntimeRefusal::Execution {
                        at: Some(at),
                        stage: ExecutionStage::Join,
                        message: error.to_string(),
                    });
                }
            }
        }
    }

    // Close the batch child region explicitly and drive to quiescence.
    if !region_cancel_sent {
        cancel_and_schedule(&mut lab, child, "forestry lab batch close");
    }
    lab.state.advance_region_state(child);
    if defects.leak_scope {
        lab.run_until_idle();
    } else {
        lab.run_until_quiescent();
    }

    let live_tasks_after_quiescence = lab.state.live_task_count();
    let child_region_open_after_quiescence = lab
        .state
        .region(child)
        .is_some_and(|r| r.state() != RegionState::Closed);
    let non_root_open_regions = lab
        .state
        .regions_iter()
        .filter(|(_, r)| r.id != root && r.state() != RegionState::Closed)
        .count();
    let scopes_live_after_quiescence = live_tasks_after_quiescence + non_root_open_regions;
    let quiescent = lab.is_quiescent();
    let report = lab.report();

    let (result, partial_outputs_published) = if let Some(err) = execution_error {
        (Err(err), 0)
    } else if let Some((at, refusal)) = kernel_refusal {
        (Err(RuntimeRefusal::Kernel { at, refusal }), 0)
    } else if budget_exhausted {
        let done: Vec<ReplicateId> = outputs.iter().map(|(at, _)| *at).collect();
        (Err(RuntimeRefusal::Budget { done }), 0)
    } else if cancelled {
        let done: Vec<ReplicateId> = outputs.iter().map(|(at, _)| *at).collect();
        let leaked_outputs = if defects.partial_publish {
            outputs.len().max(1)
        } else {
            0
        };
        (Err(RuntimeRefusal::Cancelled { done }), leaked_outputs)
    } else {
        (Ok(outputs), 0)
    };

    LabBatchReport {
        seed: spec.seed,
        result,
        scopes_live_after_quiescence,
        live_tasks_after_quiescence,
        child_region_open_after_quiescence,
        partial_outputs_published,
        quiescent,
        lab_steps: report.steps_total,
        schedule_hash: report.trace_certificate.schedule_hash,
        trace_fingerprint: report.trace_fingerprint,
        invariant_violations: report.invariant_violations,
    }
}

fn cancel_and_schedule(lab: &mut LabRuntime, region: RegionId, reason: &'static str) {
    let cancel_reason = CancelReason::user(reason);
    let (tasks, wakes) = lab
        .state
        .cancel_request(region, &cancel_reason, None)
        .into_parts();
    {
        let mut sched = lab.scheduler.lock();
        for &(task_id, priority) in &tasks {
            sched.schedule_cancel(task_id, priority);
        }
    }
    wakes.dispatch();
}

/// Harness-only planted-defect runners proving the BD-074 INV-CX-5 suite can fail.
/// Production code never calls this module.
#[doc(hidden)]
pub mod self_test {
    use super::*;

    /// Plant a task + child region that outlives batch close so the oracle must report
    /// `scopes_live_after_quiescence > 0`.
    pub fn run_with_leaked_scope<K>(
        spec: &LabBatchSpec,
        plan: &ReplicatePlan,
        kernel: Arc<K>,
        input: Arc<K::Input>,
    ) -> LabBatchReport<K::Out>
    where
        K: Kernel + Send + Sync + 'static,
        K::Input: Send + Sync + 'static,
        K::Out: Send + 'static,
    {
        run_lab_inner(
            spec,
            plan,
            kernel,
            input,
            HarnessDefects {
                leak_scope: true,
                partial_publish: false,
            },
        )
    }

    /// Plant an early partial-output publication on a cancelled batch so the oracle must
    /// report `partial_outputs_published > 0`.
    pub fn run_with_partial_publish<K>(
        spec: &LabBatchSpec,
        plan: &ReplicatePlan,
        kernel: Arc<K>,
        input: Arc<K::Input>,
    ) -> LabBatchReport<K::Out>
    where
        K: Kernel + Send + Sync + 'static,
        K::Input: Send + Sync + 'static,
        K::Out: Send + 'static,
    {
        run_lab_inner(
            spec,
            plan,
            kernel,
            input,
            HarnessDefects {
                leak_scope: false,
                partial_publish: true,
            },
        )
    }

    /// Plant both a leaked scope and a partial publish simultaneously (`classes_independent`).
    pub fn run_with_leaked_scope_and_partial_publish<K>(
        spec: &LabBatchSpec,
        plan: &ReplicatePlan,
        kernel: Arc<K>,
        input: Arc<K::Input>,
    ) -> LabBatchReport<K::Out>
    where
        K: Kernel + Send + Sync + 'static,
        K::Input: Send + Sync + 'static,
        K::Out: Send + 'static,
    {
        run_lab_inner(
            spec,
            plan,
            kernel,
            input,
            HarnessDefects {
                leak_scope: true,
                partial_publish: true,
            },
        )
    }
}
