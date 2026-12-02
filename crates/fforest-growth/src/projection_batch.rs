//! All-or-nothing batches of supplied-term stand projections and advancement.
//!
//! This connects the existing projection kernel to the caller's logical clock,
//! work allowance and cooperative cancellation probe. Advancement validates every
//! affected slice before mutation. No biological model or runtime persistence is
//! provided here.

use crate::projection::{
    BoundFiveYearTerms, PackedProjection, ProjectionError, StandAdvance, StandProjection,
    StepContext, pack_projection,
};
use crate::state::{RecordReplacement, SlabError, TreeListKey, WorldTreeSlab};
use fforest_core::kernelctl::{DeterminismClass, KernelCtl, KernelStop, WorkBudget, WorkMeter};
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

/// One supplied-term advance to an explicit caller-resolved growth boundary.
/// `to > context.from` is checked; mapping `years` to site-calendar dates remains
/// the caller's responsibility, just as for `BoundFiveYearTerms::advance`.
#[derive(Clone, Copy)]
pub struct StandAdvanceRequest<'a> {
    pub terms: &'a BoundFiveYearTerms,
    pub context: &'a StepContext,
    pub years: u8,
    pub to: ForestTime,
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

/// Returned only after every requested list has been committed atomically.
#[derive(Debug, PartialEq)]
pub struct StandAdvanceBatch {
    /// Biological estimates, storage adjustments and closing contexts, in full
    /// canonical `TreeListKey` order. Each stand retains its own explicit `to`.
    pub advances: Vec<StandAdvance>,
    pub determinism: DeterminismClass,
    pub charged_stand_years: u64,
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
    /// A replacement could not be validated; no affected list was written.
    Storage(SlabError),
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
    let mut meter = ctl.meter();
    let ordered = admit_requests(ctl, &mut meter, requests)?;
    let mut projections = Vec::with_capacity(ordered.len());
    for index in ordered {
        projections.push(project_one(&mut meter, slab, requests[index])?);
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

/// Compute and commit every requested stand, or leave the entire slab unchanged.
///
/// This uses the same admission, projection and work meter as `project_batch`,
/// then the same f32 packing and storage accounting as single-stand `advance`.
/// Invalid closing boundaries are rejected before projecting any stand. Public
/// mutable projection reports are never accepted as commit inputs.
///
/// All record rosters, opening digests and packed values are validated before
/// the final cancellation poll. An exclusive slab borrow then protects those
/// validated slices until an infallible commit; cancellation is not polled once
/// live writes begin. This is atomic at the API boundary, not durable storage or
/// a hardware transaction. Only affected records are staged, not a whole-world
/// copy. Memory use is not bounded by the logical stand-year allowance.
///
/// Polls occur at admission, before each stand projection/packing step, and just
/// before commit (N + 2 for N successful requests). Stops use the same meter and
/// charged-stand count throughout; packing never renews or recharges the budget.
///
/// Keep each returned closing context for the next step and re-evaluate terms
/// against that opening. The slab stores no authoritative event clock: no-op
/// replay prevention and site-calendar mapping remain caller responsibilities.
pub fn advance_batch(
    ctl: &KernelCtl<'_>,
    slab: &mut WorldTreeSlab,
    requests: &[StandAdvanceRequest<'_>],
) -> Result<StandAdvanceBatch, ProjectionBatchError> {
    let mut meter = ctl.meter();
    let projection_requests: Vec<_> = requests
        .iter()
        .map(|request| StandProjectionRequest {
            terms: request.terms,
            context: request.context,
            years: request.years,
        })
        .collect();
    let ordered = admit_requests(ctl, &mut meter, &projection_requests)?;
    for &index in &ordered {
        let request = &requests[index];
        if request.to <= request.context.from {
            return Err(ProjectionBatchError::Projection {
                list: request.context.list.clone(),
                error: ProjectionError::InvalidEndBoundary,
            });
        }
    }

    let mut packed = Vec::with_capacity(ordered.len());
    let mut replacements = Vec::with_capacity(ordered.len());
    for index in ordered {
        let projection = project_one(&mut meter, slab, projection_requests[index])?;
        let PackedProjection {
            records,
            storage,
            packing,
        } = pack_projection(slab, &projection).map_err(|error| {
            ProjectionBatchError::Projection {
                list: projection.context.list.clone(),
                error,
            }
        })?;
        replacements.push(RecordReplacement {
            key: projection.context.list.clone(),
            opening: projection.opening,
            records,
        });
        packed.push((projection, requests[index].to, storage, packing));
    }
    let staged = slab
        .prepare_record_batch(replacements)
        .map_err(ProjectionBatchError::Storage)?;
    // Allocate reports and clone their contexts before the last cancellation
    // checkpoint. The live writes below cannot fail or return a partial batch.
    let advances = packed
        .into_iter()
        .zip(staged.closing().iter().copied())
        .map(|((projection, to, storage, packing), closing)| {
            let mut closing_context = projection.context.clone();
            closing_context.from = to;
            StandAdvance {
                projection,
                closing_context,
                closing,
                storage,
                packing,
            }
        })
        .collect();
    let remaining_budget = meter.remaining();
    let result = StandAdvanceBatch {
        advances,
        determinism: PROJECTION_DETERMINISM,
        charged_stand_years: ctl.budget.stand_years - remaining_budget.stand_years,
        remaining_budget,
    };
    meter.checkpoint()?;
    staged.commit();
    Ok(result)
}

fn admit_requests(
    ctl: &KernelCtl<'_>,
    meter: &mut WorkMeter<'_>,
    requests: &[StandProjectionRequest<'_>],
) -> Result<Vec<usize>, ProjectionBatchError> {
    if !PROJECTION_DETERMINISM.satisfies(ctl.determinism) {
        return Err(ProjectionBatchError::UnsupportedDeterminism {
            required: ctl.determinism,
            available: PROJECTION_DETERMINISM,
        });
    }

    meter.checkpoint()?;
    let mut ordered: Vec<_> = (0..requests.len()).collect();
    ordered.sort_unstable_by(|&a, &b| requests[a].context.list.cmp(&requests[b].context.list));
    for pair in ordered.windows(2) {
        if requests[pair[0]].context.list == requests[pair[1]].context.list {
            return Err(ProjectionBatchError::DuplicateStand(
                requests[pair[0]].context.list.clone(),
            ));
        }
    }
    for &index in &ordered {
        let request = &requests[index];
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

    Ok(ordered)
}

fn project_one(
    meter: &mut WorkMeter<'_>,
    slab: &WorldTreeSlab,
    request: StandProjectionRequest<'_>,
) -> Result<StandProjection, ProjectionBatchError> {
    meter.step_stand_years(u64::from(request.years))?;
    request
        .terms
        .project(slab, request.context, request.years)
        .map_err(|error| ProjectionBatchError::Projection {
            list: request.context.list.clone(),
            error,
        })
}
