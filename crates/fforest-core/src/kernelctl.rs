//! Pure kernel execution controls (BD-041; plan §§12.4 and 30.8).
//!
//! Kernels receive logical time, an explicit replicate seed, a determinism
//! class and cooperative cancellation. They never obtain a runtime, clock or
//! mutable global random stream. Charge work before performing it and return
//! a stop without publishing partial output. A meter remains stopped after
//! its first failure; retrying requires a fresh invocation from committed state.

use crate::canonical::{Canonical, Error, Value};
use crate::ids::Digest32;
use crate::rand::PhiloxKey;
use crate::refusal::{ExitCode, Refusal};
use crate::time::ForestTime;
use std::fmt;

/// Strongest to weakest, in the order specified by ADR-DET-01.
/// A class is a declared execution requirement, not proof of compliance.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum DeterminismClass {
    Exact,
    BitwisePortable,
    DeterministicPerIsa,
    ThreadVariant,
}

impl DeterminismClass {
    pub const fn satisfies(self, required: Self) -> bool {
        (self as u8) <= (required as u8)
    }

    pub const fn name(self) -> &'static str {
        match self {
            Self::Exact => "Exact",
            Self::BitwisePortable => "BitwisePortable",
            Self::DeterministicPerIsa => "DeterministicPerIsa",
            Self::ThreadVariant => "ThreadVariant",
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "Exact" => Some(Self::Exact),
            "BitwisePortable" => Some(Self::BitwisePortable),
            "DeterministicPerIsa" => Some(Self::DeterministicPerIsa),
            "ThreadVariant" => Some(Self::ThreadVariant),
            _ => None,
        }
    }

    /// Thread-dependent exploration cannot be put on a certificate (INV-DET-2).
    pub const fn certifiable(self) -> bool {
        !matches!(self, Self::ThreadVariant)
    }
}

impl Canonical for DeterminismClass {
    fn to_value(&self) -> Value {
        Value::str(self.name())
    }

    fn from_value(value: &Value) -> Result<Self, Error> {
        value
            .as_str()
            .and_then(Self::from_name)
            .ok_or_else(|| Error::new(0, "invalid DeterminismClass"))
    }
}

/// Deterministic lifted math, or platform math explicitly permitted by a row.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MathPath {
    Det,
    Isa,
}

/// Select the permitted math implementation without strengthening a guarantee.
/// `Exact` kernels still perform exact integer/rational work; selecting `Det`
/// for a helper does not turn a floating-point result into an exact result.
pub const fn math_path(class: DeterminismClass, isa_math_permitted: bool) -> MathPath {
    match class {
        DeterminismClass::Exact | DeterminismClass::BitwisePortable => MathPath::Det,
        _ if isa_math_permitted => MathPath::Isa,
        _ => MathPath::Det,
    }
}

/// The caller supplies the cancellation signal; the kernel only polls it.
pub trait CancelProbe {
    fn requested(&self) -> bool;
}

/// Explicit uncancellable control for bounded local calculations and fixtures.
#[derive(Clone, Copy, Debug, Default)]
pub struct NeverCancel;

impl CancelProbe for NeverCancel {
    fn requested(&self) -> bool {
        false
    }
}

/// Logical work units, independent of wall time and processor speed.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct WorkBudget {
    pub stand_years: u64,
    pub solver_iters: u64,
}

impl WorkBudget {
    pub const ZERO: Self = Self {
        stand_years: 0,
        solver_iters: 0,
    };

    pub const fn is_empty(self) -> bool {
        self.stand_years == 0 && self.solver_iters == 0
    }
}

/// The only execution context pure kernels need. `seed` is the replicate key;
/// compose it with an identity key using [`draw_key`] before drawing.
#[derive(Clone, Copy)]
pub struct KernelCtl<'a> {
    pub seed: PhiloxKey,
    pub now: ForestTime,
    pub budget: WorkBudget,
    pub determinism: DeterminismClass,
    pub cancel: &'a dyn CancelProbe,
}

impl<'a> KernelCtl<'a> {
    /// Create one meter for a complete invocation, shared by all its substeps.
    /// Starting another meter restarts the allowance; kernels must not do so
    /// between stands, tree records or solver iterations.
    pub fn meter(&self) -> WorkMeter<'a> {
        WorkMeter {
            left: self.budget,
            steps: 0,
            cancel: self.cancel,
            stopped: None,
        }
    }

    pub const fn math_path(&self, isa_math_permitted: bool) -> MathPath {
        math_path(self.determinism, isa_math_permitted)
    }
}

/// A pure run returns either a complete value or a reason to stop.
pub trait Kernel {
    type Input;
    type Out;

    fn run(&self, ctl: &KernelCtl<'_>, input: &Self::Input) -> Result<Self::Out, KernelStop>;
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum KernelStop {
    Refused(Refusal),
    /// Zero-based index of the next work batch; no work in this batch ran.
    Cancelled {
        at_step: u64,
    },
    /// The requested batch did not fit; neither budget dimension was debited.
    BudgetExhausted {
        at_step: u64,
    },
}

impl KernelStop {
    pub fn exit(&self) -> ExitCode {
        match self {
            Self::Refused(refusal) => refusal.exit(),
            Self::Cancelled { .. } | Self::BudgetExhausted { .. } => ExitCode(4),
        }
    }
}

impl From<Refusal> for KernelStop {
    fn from(refusal: Refusal) -> Self {
        Self::Refused(refusal)
    }
}

impl fmt::Display for KernelStop {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Refused(refusal) => refusal.fmt(f),
            Self::Cancelled { at_step } => write!(f, "kernel cancelled before step {at_step}"),
            Self::BudgetExhausted { at_step } => {
                write!(f, "kernel work budget exhausted before step {at_step}")
            }
        }
    }
}

impl std::error::Error for KernelStop {}

/// An invocation's remaining allowance and sticky stop state.
///
/// A batch can debit both dimensions atomically. `completed_steps` counts
/// accepted nonempty batches, not the number of tree records or work units.
/// Zero-sized charges are cancellation checkpoints and never advance the count.
pub struct WorkMeter<'a> {
    left: WorkBudget,
    steps: u64,
    cancel: &'a dyn CancelProbe,
    stopped: Option<KernelStop>,
}

impl WorkMeter<'_> {
    pub const fn remaining(&self) -> WorkBudget {
        self.left
    }

    pub const fn completed_steps(&self) -> u64 {
        self.steps
    }

    /// Poll at a safe boundary, including immediately before publishing output.
    /// A past stop stays effective even if the external cancellation flag clears.
    pub fn checkpoint(&mut self) -> Result<(), KernelStop> {
        if let Some(stop) = &self.stopped {
            return Err(stop.clone());
        }
        if self.cancel.requested() {
            let stop = KernelStop::Cancelled {
                at_step: self.steps,
            };
            self.stopped = Some(stop.clone());
            return Err(stop);
        }
        Ok(())
    }

    /// Check cancellation, then charge the complete next batch before it runs.
    /// Failure preserves both counters and latches the first stop reason.
    pub fn charge(&mut self, work: WorkBudget) -> Result<(), KernelStop> {
        self.checkpoint()?;
        if work.is_empty() {
            return Ok(());
        }
        let next = self
            .left
            .stand_years
            .checked_sub(work.stand_years)
            .zip(self.left.solver_iters.checked_sub(work.solver_iters))
            .zip(self.steps.checked_add(1));
        let Some(((stand_years, solver_iters), steps)) = next else {
            let stop = KernelStop::BudgetExhausted {
                at_step: self.steps,
            };
            self.stopped = Some(stop.clone());
            return Err(stop);
        };
        self.left = WorkBudget {
            stand_years,
            solver_iters,
        };
        self.steps = steps;
        Ok(())
    }

    pub fn step_stand_years(&mut self, count: u64) -> Result<(), KernelStop> {
        self.charge(WorkBudget {
            stand_years: count,
            solver_iters: 0,
        })
    }

    pub fn step_solver_iters(&mut self, count: u64) -> Result<(), KernelStop> {
        self.charge(WorkBudget {
            stand_years: 0,
            solver_iters: count,
        })
    }
}

/// Compose a replicate key with an ADR-DET-02 logical identity key.
/// The 24-byte preimage is replicate seed/tile then identity seed/tile,
/// both little-endian. The identity's registered kernel word is preserved.
pub fn draw_key(replicate: &PhiloxKey, identity: &PhiloxKey) -> PhiloxKey {
    let mut material = [0; 24];
    material[..12].copy_from_slice(&replicate.key12());
    material[12..].copy_from_slice(&identity.key12());
    PhiloxKey::from_digest(
        Digest32::derive("FFOREST-PHILOX-1/draw", &material),
        identity.kernel,
    )
}
