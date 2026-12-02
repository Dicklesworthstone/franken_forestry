//! Read-only, all-or-nothing batches of supplied-term stand projections.
//!
//! This connects the existing projection kernel to the caller's logical clock,
//! work allowance and cooperative cancellation probe. It does not evaluate a
//! biological model, advance tree slabs, or provide runtime persistence.

use crate::projection::{BoundFiveYearTerms, ProjectionError, StandProjection, StepContext};
use crate::state::{TreeListKey, WorldTreeSlab};
use fforest_core::kernelctl::{DeterminismClass, KernelCtl, KernelStop, WorkBudget};
use fforest_core::time::ForestTime;

/// The existing projection uses native square root and transcendental functions.
/// A caller requiring portable bits must wait for a portable projection kernel.
pub const PROJECTION_DETERMINISM: DeterminismClass = DeterminismClass::DeterministicPerIsa;

/// One already-bound member evaluation, from its opening for 1–5 growth years.
/// All requests in a batch must start at `KernelCtl::now`.
#[derive(Clone, Copy)]
pub struct StandProjectionRequest<'a> {
    pub terms: &'a BoundFiveYearTerms,
    pub context: &'a StepContext,
    pub years: u8,
}

/// Published only after every stand succeeds and the final cancellation poll.
#[derive(Debug, PartialEq)]
pub struct ProjectionBatch {
    /// Canonical `(realization, particle, stand)` order, independent of input order.
    pub projections: Vec<StandProjection>,
    /// Actual guarantee of this implementation, even if the request was weaker.
    pub determinism: DeterminismClass,
    /// Sum of the requested growth years, charged once for each distinct list.
    pub charged_stand_years: u64,
    /// Unused allowance; this kernel never spends solver iterations.
    pub remaining_budget: WorkBudget,
}

#[derive(Debug, Eq, PartialEq)]
pub enum ProjectionBatchError {
    UnsupportedDeterminism {
        required: DeterminismClass,
        available: DeterminismClass,
    },
    DuplicateStand(TreeListKey),
    LogicalTimeMismatch {
        list: TreeListKey,
        now: ForestTime,
        from: ForestTime,
    },
    Projection {
        list: TreeListKey,
        error: ProjectionError,
    },
    Stopped(KernelStop),
}

impl From<KernelStop> for ProjectionBatchError {
    fn from(stop: KernelStop) -> Self {
        Self::Stopped(stop)
    }
}

/// Project a batch with one shared, non-renewing logical work allowance.
///
/// Admission rejects unsupported determinism first, then polls cancellation.
/// Requests are sorted by `TreeListKey`; duplicate lists, logical-time mismatch
/// and invalid year counts are rejected before any stand projection. Every
/// admitted request is charged its growth years *before* invoking `project`.
/// Bound-context, opening-digest and partial-cycle checks remain with `project`.
/// A later failure discards all staged results; the borrowed slab is never changed.
///
/// Cancellation is cooperative at complete-stand boundaries and immediately
/// before publication, including for an empty batch. A single stand projection
/// is not interrupted between tree records. `KernelStop::at_step` counts charged
/// stand requests, not growth years or tree records. Budget is logical work,
/// not a wall-clock or memory bound, and no partial results are returned on a stop.
///
/// The supplied terms already select the member, so the control seed is unused.
/// Each context retains its own world and calendar. Equality with `ctl.now`
/// checks the opening instant; it does not establish a civil-date/calendar map
/// or aggregate the requests into a single world certificate.
pub fn project_batch(
    ctl: &KernelCtl<'_>,
    slab: &WorldTreeSlab,
    requests: &[StandProjectionRequest<'_>],
) -> Result<ProjectionBatch, ProjectionBatchError> {
    if !PROJECTION_DETERMINISM.satisfies(ctl.determinism) {
        return Err(ProjectionBatchError::UnsupportedDeterminism {
            required: ctl.determinism,
            available: PROJECTION_DETERMINISM,
        });
    }

    let mut meter = ctl.meter();
    meter.checkpoint()?;
    let mut ordered: Vec<_> = requests.iter().collect();
    ordered.sort_unstable_by(|a, b| a.context.list.cmp(&b.context.list));
    for pair in ordered.windows(2) {
        if pair[0].context.list == pair[1].context.list {
            return Err(ProjectionBatchError::DuplicateStand(
                pair[0].context.list.clone(),
            ));
        }
    }
    for request in &ordered {
        if request.context.from != ctl.now {
            return Err(ProjectionBatchError::LogicalTimeMismatch {
                list: request.context.list.clone(),
                now: ctl.now,
                from: request.context.from,
            });
        }
        if !(1..=5).contains(&request.years) {
            return Err(ProjectionBatchError::Projection {
                list: request.context.list.clone(),
                error: ProjectionError::InvalidYears,
            });
        }
    }

    let mut projections = Vec::with_capacity(ordered.len());
    for request in ordered {
        meter.step_stand_years(u64::from(request.years))?;
        projections.push(
            request
                .terms
                .project(slab, request.context, request.years)
                .map_err(|error| ProjectionBatchError::Projection {
                    list: request.context.list.clone(),
                    error,
                })?,
        );
    }
    meter.checkpoint()?;
    let remaining_budget = meter.remaining();
    Ok(ProjectionBatch {
        projections,
        determinism: PROJECTION_DETERMINISM,
        charged_stand_years: ctl.budget.stand_years - remaining_budget.stand_years,
        remaining_budget,
    })
}
