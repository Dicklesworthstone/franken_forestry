#![forbid(unsafe_code)]
//! Supervised, all-or-nothing execution of pure forestry kernels.
//!
//! This crate is the only forestry owner of the pinned asynchronous runtime.
//! Kernels see only `fforest_core::kernelctl::KernelCtl`: explicit logical time,
//! keyed randomness, a logical work allowance, and a cancellation probe.
//!
//! A batch opens one child region and submits one drained blocking task per
//! replicate. Every task is joined and the region is closed before this API
//! returns. Cancellation is cooperative: kernels must charge their one work
//! meter before each step and poll at bounded intervals. A non-cooperative
//! kernel cannot be forcibly stopped without violating that ownership.
//!
//! The runtime preserves the requested determinism class; it cannot prove a
//! kernel obeys that class. No certificate or durable checkpoint is produced.
//!
//! ## Runtime encapsulation guarantees (BD-072)
//!
//! `Runtime.cx` and every `asupersync` type stay private to this crate:
//!
//! ```compile_fail
//! let rt = fforest_runtime::Runtime::new(1).unwrap();
//! let _cx = &rt.cx;
//! ```
//!
//! The sealer-facing safe APIs (`UnixListener`, `UnixStream`, `entropy`,
//! `wall_clock`) expose no `asupersync` types or modules:
//!
//! ```compile_fail
//! let _ = fforest_runtime::asupersync::Cx::for_testing();
//! ```
//!
//! ## Kernel boundary encapsulation (BD-076 / INV-CX-2)
//!
//! A pure forestry `Kernel` sees only `fforest_core::kernelctl::KernelCtl` and cannot
//! name `asupersync::Cx` or reach any backend runtime handle through this crate:
//!
//! ```compile_fail
//! use fforest_core::kernelctl::{Kernel, KernelCtl, KernelStop};
//! struct BadKernel;
//! impl Kernel for BadKernel {
//!     type Input = ();
//!     type Out = ();
//!     fn run(&self, ctl: &KernelCtl<'_>, _input: &()) -> Result<(), KernelStop> {
//!         let _cx: &asupersync::Cx = ctl.cx();
//!         Ok(())
//!     }
//! }
//! ```

mod engine;
pub mod lab;
mod sealer;
mod subprocess;

pub use engine::{
    BatchCancellation, Runtime, RuntimeBuildError, RuntimeStats, ShutdownReport, run_replicates,
    run_replicates_shared, run_replicates_with_cancel,
};
pub use sealer::{UnixListener, UnixStream, entropy, own_uid, peer_uid, wall_clock};
pub use subprocess::{SubprocessOutput, run_subprocess, run_subprocess_with_env};

use fforest_core::ids::Digest32;
use fforest_core::kernelctl::{DeterminismClass, WorkBudget};
use fforest_core::rand::PhiloxKey;
use fforest_core::refusal::{ExitCode, REF_110, Refusal};
use fforest_core::time::ForestTime;
use std::fmt;

/// Dense, ascending logical identity. It also fixes the reduction order.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct ReplicateId(pub u32);

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ReplicatePlan {
    pub replicates: Vec<ReplicateId>,
    pub seed_root: PhiloxKey,
    pub budget_each: WorkBudget,
    pub now: ForestTime,
    pub class: DeterminismClass,
}

/// The backend boundary that failed, distinct from a domain kernel refusal.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ExecutionStage {
    OpenRegion,
    Spawn,
    Join,
    CancelRegion,
    CloseRegion,
    /// Last active caller could not observe native epilogue quiescence.
    IdleDrain,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RuntimeRefusal {
    /// Complete replicate IDs only; no output values are published.
    Budget { done: Vec<ReplicateId> },
    /// Complete replicate IDs only; no output values are published.
    Cancelled { done: Vec<ReplicateId> },
    /// The lowest failing logical ID and the kernel's unchanged refusal.
    Kernel { at: ReplicateId, refusal: Refusal },
    /// Usage refusal 110, before opening a region or submitting tasks.
    Plan { refusal: Refusal },
    /// A backend admission, task panic or lifecycle failure. This is an
    /// execution failure (exit 8), not a new domain refusal catalogue row.
    Execution {
        at: Option<ReplicateId>,
        stage: ExecutionStage,
        message: String,
    },
}

impl RuntimeRefusal {
    pub fn exit(&self) -> ExitCode {
        match self {
            Self::Budget { .. } | Self::Cancelled { .. } => ExitCode(4),
            Self::Kernel { refusal, .. } | Self::Plan { refusal } => refusal.exit(),
            Self::Execution { .. } => ExitCode(8),
        }
    }
}

impl fmt::Display for RuntimeRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Budget { done } => {
                write!(f, "replicate work budget exhausted; finished {done:?}")
            }
            Self::Cancelled { done } => write!(f, "replicate batch cancelled; finished {done:?}"),
            Self::Kernel { at, refusal } => write!(f, "replicate {}: {refusal}", at.0),
            Self::Plan { refusal } => refusal.fmt(f),
            Self::Execution { at, stage, message } => {
                write!(f, "runtime {stage:?} failure at {at:?}: {message}")
            }
        }
    }
}

impl std::error::Error for RuntimeRefusal {}

pub(crate) fn plan_refusal(locator: &'static str) -> RuntimeRefusal {
    RuntimeRefusal::Plan {
        refusal: Refusal::at(REF_110, locator).expect("registered usage refusal and fixed locator"),
    }
}

/// Validate without obtaining any runtime authority or submitting any work.
pub fn validate_plan(plan: &ReplicatePlan) -> Result<(), RuntimeRefusal> {
    if plan.replicates.is_empty() {
        return Err(plan_refusal("replicate_plan.replicates.empty"));
    }
    if plan.budget_each.is_empty() {
        return Err(plan_refusal("replicate_plan.budget_each"));
    }
    for (expected, actual) in plan.replicates.iter().enumerate() {
        if u32::try_from(expected).ok() != Some(actual.0) {
            return Err(plan_refusal("replicate_plan.replicates.order"));
        }
    }
    Ok(())
}

/// Derive K_n with the exact §30.8 layout: u64 LE seed, u32 LE kernel,
/// u32 LE tile, then u32 LE replicate ID. There is no version prefix.
/// The root's kernel word is retained; the digest supplies seed and tile.
/// Kernels compose identity-specific draws using S0 `kernelctl::draw_key`.
#[must_use]
pub fn replicate_key(seed_root: PhiloxKey, n: ReplicateId) -> PhiloxKey {
    let mut material = [0; 20];
    material[..16].copy_from_slice(&seed_root.canonical_bytes());
    material[16..].copy_from_slice(&n.0.to_le_bytes());
    let digest = Digest32::derive("FFOREST-PHILOX-1/replicate", &material);
    let mut seed = [0; 8];
    let mut tile = [0; 4];
    seed.copy_from_slice(&digest.0[..8]);
    tile.copy_from_slice(&digest.0[8..12]);
    PhiloxKey {
        seed: u64::from_le_bytes(seed),
        kernel: seed_root.kernel,
        tile: u32::from_le_bytes(tile),
    }
}
