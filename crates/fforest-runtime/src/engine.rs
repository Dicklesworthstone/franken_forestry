use crate::{
    ExecutionStage, ReplicateId, ReplicatePlan, RuntimeRefusal, plan_refusal, replicate_key,
    validate_plan,
};
use asupersync::Cx;
use asupersync::cx::{ChildRegion, ChildRegionError, ChildRegionSpec};
use asupersync::runtime::region_table::RegionCreateError;
use asupersync::runtime::{JoinError, RootDrainOutcome, RuntimeBuilder, SpawnError};
use asupersync::types::{Budget, CancelReason};
use fforest_core::kernelctl::{CancelProbe, Kernel, KernelCtl, KernelStop};
use std::fmt;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

// This bounds backend bookkeeping after all submitted work and child regions
// have already drained. It is not a deadline for a kernel or a logical clock.
const IDLE_DRAIN_BOUND: Duration = Duration::from_secs(5);
/// How long the last active caller must observe uninterrupted native
/// quiescence before returning: about 35 times the longest transient
/// measured (under 30 µs), and small next to a batch.
const QUIESCENCE_SETTLE: Duration = Duration::from_millis(1);

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RuntimeBuildError {
    ZeroWorkers,
    Backend(String),
}

impl fmt::Display for RuntimeBuildError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ZeroWorkers => f.write_str("runtime requires at least one worker"),
            Self::Backend(message) => write!(f, "runtime construction failed: {message}"),
        }
    }
}

impl std::error::Error for RuntimeBuildError {}

/// Cumulative observations, not estimates of scheduler-internal live tasks.
/// A submitted task can subsequently be refused by backend admission.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct RuntimeStats {
    pub opened_regions: u64,
    pub submitted_tasks: u64,
    pub closed_regions: u64,
}

#[derive(Default)]
struct Counters {
    opened_regions: AtomicU64,
    submitted_tasks: AtomicU64,
    closed_regions: AtomicU64,
}

#[derive(Default)]
struct BatchAdmission {
    active: usize,
    cleanup_failed: bool,
}

/// An actual observation of the backend root's shutdown protocol.
/// A timeout retains unfinished work in the runtime and never claims a drain.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ShutdownReport {
    pub quiescent: bool,
    pub live_tasks: usize,
    pub pending_obligations: usize,
    pub live_regions: usize,
    pub queued_finalizers: usize,
    pub pending_spawns: usize,
    pub has_pending_obligation_posts: bool,
}

/// Sole owner of native scheduling authority. Clones share the same root.
/// No backend context, region, task handle or error type escapes this API.
#[derive(Clone)]
pub struct Runtime {
    executor: asupersync::runtime::Runtime,
    cx: Cx,
    stopped: Arc<AtomicBool>,
    counters: Arc<Counters>,
    admission: Arc<Mutex<BatchAdmission>>,
}

impl Runtime {
    /// Construct an explicitly sized runtime. Scheduler and blocking workers
    /// are both bounded by `workers`; a replicate runs on the runtime's own
    /// drained blocking pool, never on a forestry-created thread executor.
    pub fn new(workers: usize) -> Result<Self, RuntimeBuildError> {
        if workers == 0 {
            return Err(RuntimeBuildError::ZeroWorkers);
        }
        let executor = RuntimeBuilder::new()
            .worker_threads(workers)
            .blocking_threads(0, workers)
            .build()
            .map_err(|error| RuntimeBuildError::Backend(error.to_string()))?;
        let cx = executor.request_cx_with_budget(Budget::INFINITE);
        Ok(Self {
            executor,
            cx,
            stopped: Arc::new(AtomicBool::new(false)),
            counters: Arc::new(Counters::default()),
            admission: Arc::new(Mutex::new(BatchAdmission::default())),
        })
    }

    /// Request root cancellation without waiting for quiescence. This stops
    /// all batches and permanently closes admission on this runtime.
    /// Use a fresh runtime after root shutdown, or use `BatchCancellation`
    /// to interrupt just one batch while keeping its parent usable.
    #[must_use]
    pub fn cancel(&self) -> ShutdownReport {
        self.shutdown(Duration::ZERO)
    }

    /// Close the root and wait up to `bound` for its real drain. A timed-out
    /// call keeps the runtime and its unfinished children alive; it may be
    /// repeated after cooperative kernels have returned.
    #[must_use]
    pub fn shutdown(&self, bound: Duration) -> ShutdownReport {
        self.stopped.store(true, Ordering::Release);
        let report = self.executor.shutdown_drained(bound);
        ShutdownReport {
            quiescent: report.outcome == RootDrainOutcome::Quiescent,
            live_tasks: report.live_tasks,
            pending_obligations: report.pending_obligations,
            live_regions: report.live_regions,
            queued_finalizers: report.queued_finalizers,
            pending_spawns: report.pending_spawns,
            has_pending_obligation_posts: report.has_pending_obligation_posts,
        }
    }

    #[must_use]
    pub fn is_cancelled(&self) -> bool {
        self.stopped.load(Ordering::Acquire)
    }

    /// Ask the backend whether tasks and I/O are quiescent. An open, idle
    /// parent can be quiescent and remain available for another batch.
    #[must_use]
    pub fn is_quiescent(&self) -> bool {
        self.executor.is_quiescent()
    }

    #[must_use]
    pub fn stats(&self) -> RuntimeStats {
        RuntimeStats {
            opened_regions: self.counters.opened_regions.load(Ordering::Acquire),
            submitted_tasks: self.counters.submitted_tasks.load(Ordering::Acquire),
            closed_regions: self.counters.closed_regions.load(Ordering::Acquire),
        }
    }
}

/// Track complete caller lifetimes, including `block_on`'s own task-record
/// retirement. Child-region closure can notify its waiter before the worker
/// finishes dispatching that closure's cancellation/retirement effects.
///
/// Only an otherwise idle parent can wait for global native quiescence. The
/// admission lock excludes a new batch during that final check; a batch that
/// finishes while another is active never waits for the other batch.
struct BatchActivity<'a> {
    runtime: &'a Runtime,
    finished: bool,
}

impl<'a> BatchActivity<'a> {
    fn enter(
        runtime: &'a Runtime,
        cancellation: &BatchCancellation,
    ) -> Result<Self, RuntimeRefusal> {
        let mut admission = runtime
            .admission
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if runtime.is_cancelled() || cancellation.is_cancelled() {
            return Err(RuntimeRefusal::Cancelled { done: Vec::new() });
        }
        if admission.cleanup_failed {
            return Err(RuntimeRefusal::Execution {
                at: None,
                stage: ExecutionStage::IdleDrain,
                message: "previous native cleanup did not complete; use a fresh runtime".into(),
            });
        }
        admission.active += 1;
        Ok(Self {
            runtime,
            finished: false,
        })
    }

    fn finish(mut self) -> Result<(), RuntimeRefusal> {
        let mut admission = self
            .runtime
            .admission
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        admission.active -= 1;
        self.finished = true;
        if admission.active != 0 {
            return Ok(());
        }

        // Preserve any failure from a concurrently unwinding caller, and
        // leave admission failed closed if this epilogue itself unwinds.
        let previously_failed = admission.cleanup_failed;
        admission.cleanup_failed = true;
        let started = Instant::now();
        // Quiescence must hold for QUIESCENCE_SETTLE, not for one observation.
        // The backend can report quiescent while a cancellation effect is
        // between its bookkeeping tables, then show it live for a moment.
        // Measured on mac-arm64-01: 2 of 640 cancelled batches were not
        // quiescent at return, each for under 30 µs, and 0 of 640 completed
        // batches. Any non-quiescent observation restarts the window.
        let mut quiet_since: Option<Instant> = None;
        loop {
            if self.runtime.executor.is_quiescent() {
                let since = *quiet_since.get_or_insert_with(Instant::now);
                if since.elapsed() >= QUIESCENCE_SETTLE {
                    break;
                }
                std::thread::yield_now();
                continue;
            }
            quiet_since = None;
            if started.elapsed() >= IDLE_DRAIN_BOUND {
                return Err(RuntimeRefusal::Execution {
                    at: None,
                    stage: ExecutionStage::IdleDrain,
                    message: format!(
                        "native bookkeeping did not quiesce within {} ms after all batches drained",
                        IDLE_DRAIN_BOUND.as_millis(),
                    ),
                });
            }
            // Workers retire their already-completed dispatch effects. No
            // user batch is running, and this never requests root shutdown.
            std::thread::sleep(Duration::from_millis(1));
        }
        admission.cleanup_failed = previously_failed;
        Ok(())
    }
}

impl Drop for BatchActivity<'_> {
    fn drop(&mut self) {
        if !self.finished {
            let mut admission = self
                .runtime
                .admission
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            admission.active -= 1;
            // An unwind has no successful cleanup result. Preserve backend
            // ownership and require a fresh parent for further admission.
            admission.cleanup_failed = true;
        }
    }
}

#[derive(Clone, Copy, Default, Eq, PartialEq)]
enum CancelPhase {
    #[default]
    Fresh,
    Running,
    Finished,
}

#[derive(Default)]
struct CancelState {
    phase: CancelPhase,
    region: Option<ChildRegion>,
    backend_error: Option<String>,
}

#[derive(Default)]
struct CancelInner {
    requested: AtomicBool,
    state: Mutex<CancelState>,
}

/// A single-use batch cancellation handle. Clones address the same batch.
/// Cancelling before admission runs no kernel; cancelling a running batch
/// requests the real child region's close and is visible to every kernel.
/// The parent remains usable after that child has drained.
#[derive(Clone, Default)]
pub struct BatchCancellation {
    inner: Arc<CancelInner>,
}

impl fmt::Debug for BatchCancellation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("BatchCancellation")
            .field("requested", &self.is_cancelled())
            .finish_non_exhaustive()
    }
}

impl BatchCancellation {
    pub fn new() -> Self {
        Self::default()
    }

    /// Request cancellation, returning true only for a newly accepted request.
    /// False means the batch already finished or cancellation was already
    /// requested. This call requests a drain; the runner performs and awaits it.
    pub fn cancel(&self) -> bool {
        let mut state = self
            .inner
            .state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if state.phase == CancelPhase::Finished || self.inner.requested.swap(true, Ordering::AcqRel)
        {
            return false;
        }
        let error = state.region.as_ref().and_then(|region| {
            region
                .cancel(CancelReason::user("forestry replicate cancellation"))
                .err()
        });
        if let Some(error) = error {
            state.backend_error = Some(error.to_string());
        }
        true
    }

    #[must_use]
    pub fn is_cancelled(&self) -> bool {
        self.inner.requested.load(Ordering::Acquire)
    }

    fn claim(&self) -> Result<BatchLease, RuntimeRefusal> {
        let mut state = self
            .inner
            .state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if state.phase != CancelPhase::Fresh {
            return Err(plan_refusal("replicate_batch.cancellation.reused"));
        }
        state.phase = CancelPhase::Running;
        Ok(BatchLease {
            cancellation: self.clone(),
        })
    }
}

/// The public token retains an owned child region only while this lease runs.
/// Its Drop is a panic-path backstop; ordinary errors always take and close
/// the region explicitly after joining all submitted tasks.
struct BatchLease {
    cancellation: BatchCancellation,
}

impl BatchLease {
    fn install(&self, region: ChildRegion) {
        let mut state = self
            .cancellation
            .inner
            .state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if self.cancellation.is_cancelled() {
            if let Err(error) =
                region.cancel(CancelReason::user("forestry cancelled before admission"))
            {
                state.backend_error = Some(error.to_string());
            }
        }
        state.region = Some(region);
    }

    fn take_region(&self) -> ChildRegion {
        self.cancellation
            .inner
            .state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .region
            .take()
            .expect("runner installed its child region")
    }

    /// Publication linearizes under the same lock as batch cancellation.
    /// Cancellation after this point cannot revoke an already completed run.
    fn finish(&self) -> (bool, Option<String>) {
        let mut state = self
            .cancellation
            .inner
            .state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        state.phase = CancelPhase::Finished;
        (self.cancellation.is_cancelled(), state.backend_error.take())
    }
}

impl Drop for BatchLease {
    fn drop(&mut self) {
        let region = {
            let mut state = self
                .cancellation
                .inner
                .state
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            state.phase = CancelPhase::Finished;
            state.region.take()
        };
        drop(region);
    }
}

struct KernelProbe<'a> {
    cx: &'a Cx,
    cancellation: &'a BatchCancellation,
    parent_stopped: &'a AtomicBool,
}

impl CancelProbe for KernelProbe<'_> {
    fn requested(&self) -> bool {
        self.parent_stopped.load(Ordering::Acquire)
            || self.cancellation.is_cancelled()
            || self.cx.is_cancel_requested()
    }
}

enum ReplicateOutcome<T> {
    Complete(T),
    Stopped(KernelStop),
    Cancelled,
}

/// Convenience form for clonable kernel/input values. Each is cloned once,
/// then shared immutably by all replicates. Use `run_replicates_shared` for
/// large or non-clonable inputs already owned by an `Arc`.
pub fn run_replicates<K>(
    rt: &Runtime,
    plan: &ReplicatePlan,
    kernel: &K,
    input: &K::Input,
) -> Result<Vec<(ReplicateId, K::Out)>, RuntimeRefusal>
where
    K: Kernel + Clone + Send + Sync + 'static,
    K::Input: Clone + Send + Sync + 'static,
    K::Out: Send + 'static,
{
    validate_plan(plan)?;
    run_replicates_shared(rt, plan, Arc::new(kernel.clone()), Arc::new(input.clone()))
}

/// Execute immutable, owned inputs without cloning their contents.
/// The `'static` bound is an ownership bound, not a requirement to leak data:
/// the region joins every task before this function returns.
pub fn run_replicates_shared<K>(
    rt: &Runtime,
    plan: &ReplicatePlan,
    kernel: Arc<K>,
    input: Arc<K::Input>,
) -> Result<Vec<(ReplicateId, K::Out)>, RuntimeRefusal>
where
    K: Kernel + Send + Sync + 'static,
    K::Input: Send + Sync + 'static,
    K::Out: Send + 'static,
{
    run_replicates_with_cancel(rt, plan, kernel, input, &BatchCancellation::new())
}

/// Execute one supervised child region with an externally cancellable batch.
///
/// Every submitted task is joined even after a stop or panic. Backend errors
/// take precedence because they can invalidate lifecycle accounting; otherwise
/// the lowest kernel refusal wins, then budget exhaustion, then cancellation.
/// Finished IDs in stop results are sorted but no output values escape.
/// Successful output is published only after child-region quiescence and the
/// final cancellation gate. A restart supplies a fresh cancellation handle
/// and reruns the entire same plan from the caller's committed input.
pub fn run_replicates_with_cancel<K>(
    rt: &Runtime,
    plan: &ReplicatePlan,
    kernel: Arc<K>,
    input: Arc<K::Input>,
    cancellation: &BatchCancellation,
) -> Result<Vec<(ReplicateId, K::Out)>, RuntimeRefusal>
where
    K: Kernel + Send + Sync + 'static,
    K::Input: Send + Sync + 'static,
    K::Out: Send + 'static,
{
    validate_plan(plan)?;
    let lease = cancellation.claim()?;
    if rt.is_cancelled() || cancellation.is_cancelled() {
        return Err(RuntimeRefusal::Cancelled { done: Vec::new() });
    }

    let activity = BatchActivity::enter(rt, cancellation)?;
    let result = rt.executor.block_on(async {
        let region = match rt.cx.open_child_region(ChildRegionSpec::inherit()).await {
            Ok(region) => region,
            Err(error)
                if (rt.is_cancelled() || cancellation.is_cancelled())
                    && matches!(
                        &error,
                        ChildRegionError::RuntimeUnavailable
                            | ChildRegionError::Create(
                                RegionCreateError::ParentNotFound(_)
                                    | RegionCreateError::ParentClosed { .. }
                            )
                    ) =>
            {
                return Err(RuntimeRefusal::Cancelled { done: Vec::new() });
            }
            Err(error) => {
                return Err(RuntimeRefusal::Execution {
                    at: None,
                    stage: ExecutionStage::OpenRegion,
                    message: error.to_string(),
                });
            }
        };
        rt.counters.opened_regions.fetch_add(1, Ordering::AcqRel);
        let cx = region.cx().clone();
        lease.install(region);

        let mut handles = Vec::with_capacity(plan.replicates.len());
        let mut execution_error = None;
        let mut cancelled = false;
        for &at in &plan.replicates {
            if rt.is_cancelled() || cancellation.is_cancelled() {
                cancelled = true;
                break;
            }
            let kernel = Arc::clone(&kernel);
            let input = Arc::clone(&input);
            let child_cancellation = cancellation.clone();
            let parent_stopped = Arc::clone(&rt.stopped);
            let seed = replicate_key(plan.seed_root, at);
            let now = plan.now;
            let budget = plan.budget_each;
            let determinism = plan.class;
            match cx.spawn_blocking_drained(move |child| {
                let probe = KernelProbe {
                    cx: &child,
                    cancellation: &child_cancellation,
                    parent_stopped: &parent_stopped,
                };
                if probe.requested() {
                    return ReplicateOutcome::Cancelled;
                }
                let ctl = KernelCtl {
                    seed,
                    now,
                    budget,
                    determinism,
                    cancel: &probe,
                };
                match kernel.run(&ctl, &input) {
                    Ok(output) if !probe.requested() => ReplicateOutcome::Complete(output),
                    Ok(_) => ReplicateOutcome::Cancelled,
                    Err(stop) => ReplicateOutcome::Stopped(stop),
                }
            }) {
                Ok(handle) => {
                    rt.counters.submitted_tasks.fetch_add(1, Ordering::AcqRel);
                    handles.push((at, handle));
                }
                Err(error)
                    if (rt.is_cancelled() || cancellation.is_cancelled())
                        && matches!(
                            &error,
                            SpawnError::RuntimeUnavailable
                                | SpawnError::RegionClosed(_)
                                | SpawnError::RegionNotFound(_)
                        ) =>
                {
                    // Cancellation can close admission between the preflight
                    // above and the backend submission. It is a stop, not a
                    // failed execution; already submitted children still drain.
                    cancelled = true;
                    cancellation.cancel();
                    break;
                }
                Err(error) => {
                    record_execution(
                        &mut execution_error,
                        at,
                        ExecutionStage::Spawn,
                        error.to_string(),
                    );
                    cancellation.cancel();
                    break;
                }
            }
        }

        let mut output = Vec::with_capacity(handles.len());
        let mut kernel_refusal = None;
        let mut budget_exhausted = false;

        // Waiting in logical order ensures no lower-ID failure is suppressed
        // by the decision to cancel a later failing replicate's siblings.
        for (at, mut handle) in handles {
            match handle.join().await {
                Ok(ReplicateOutcome::Complete(value)) => output.push((at, value)),
                Ok(ReplicateOutcome::Stopped(KernelStop::Refused(refusal))) => {
                    if kernel_refusal.is_none() {
                        kernel_refusal = Some((at, refusal));
                    }
                    cancellation.cancel();
                }
                Ok(ReplicateOutcome::Stopped(KernelStop::BudgetExhausted { .. })) => {
                    budget_exhausted = true;
                    cancellation.cancel();
                }
                Ok(ReplicateOutcome::Stopped(KernelStop::Cancelled { .. }))
                | Ok(ReplicateOutcome::Cancelled)
                | Err(JoinError::Cancelled(_)) => {
                    cancelled = true;
                    cancellation.cancel();
                }
                Err(error) => {
                    record_execution(
                        &mut execution_error,
                        at,
                        ExecutionStage::Join,
                        error.to_string(),
                    );
                    cancellation.cancel();
                }
            }
        }

        // Unlike soft blocking-task cancellation, the handles above already
        // waited for closure/capture retirement. Close now proves the child
        // region's finalizers and pending admissions have also quiesced.
        match lease.take_region().close().await {
            Ok(()) => {
                rt.counters.closed_regions.fetch_add(1, Ordering::AcqRel);
            }
            Err(error) => {
                execution_error = Some(RuntimeRefusal::Execution {
                    at: None,
                    stage: ExecutionStage::CloseRegion,
                    message: error.to_string(),
                });
            }
        }
        let (requested, cancel_error) = lease.finish();
        if let Some(message) = cancel_error {
            if execution_error.is_none() {
                execution_error = Some(RuntimeRefusal::Execution {
                    at: None,
                    stage: ExecutionStage::CancelRegion,
                    message,
                });
            }
        }
        if let Some(error) = execution_error {
            return Err(error);
        }
        if let Some((at, refusal)) = kernel_refusal {
            return Err(RuntimeRefusal::Kernel { at, refusal });
        }
        if budget_exhausted {
            return Err(RuntimeRefusal::Budget {
                done: output.iter().map(|(at, _)| *at).collect(),
            });
        }
        if cancelled || requested || rt.is_cancelled() {
            return Err(RuntimeRefusal::Cancelled {
                done: output.iter().map(|(at, _)| *at).collect(),
            });
        }
        Ok(output)
    });
    // Run after `block_on` has retired its caller-side accounting task. A
    // cleanup failure takes precedence over any result of the domain work.
    activity.finish()?;
    result
}

fn record_execution(
    slot: &mut Option<RuntimeRefusal>,
    at: ReplicateId,
    stage: ExecutionStage,
    message: String,
) {
    let replace = match slot {
        Some(RuntimeRefusal::Execution {
            at: Some(previous), ..
        }) => at < *previous,
        None => true,
        _ => false,
    };
    if replace {
        *slot = Some(RuntimeRefusal::Execution {
            at: Some(at),
            stage,
            message,
        });
    }
}
