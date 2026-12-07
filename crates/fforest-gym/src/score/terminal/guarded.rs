//! Join supplied-rule compliance and terminal value for the same actual episode.
//! This is an in-memory checked association, not a legal or promotion receipt.

use super::*;
use crate::env::requirements::{CheckedHarvestRequirements, GuardedStep, RequirementAudit};

/// Both components refer to one checked ending environment and ordered trace.
/// Construction is private so an audit from another run cannot qualify money.
#[derive(Debug)]
pub struct GuardedEpisodeValue {
    value: EpisodeValueReport,
    requirements: RequirementAudit,
}
impl GuardedEpisodeValue {
    /// The monetary model remains inspectable when a hard duty is unresolved.
    pub fn value(&self) -> &EpisodeValueReport {
        &self.value
    }
    pub fn requirements(&self) -> &RequirementAudit {
        &self.requirements
    }
    /// A complete supplied-model bound only when every supplied requirement is
    /// Compliant. A priced future duty still withholds this accessor until the
    /// physical trace satisfies it. This does not establish statutory legality,
    /// calibrated value, admitted continuation, sealing or promotion.
    pub fn compliant_total(&self) -> Option<&DiscountedInterval> {
        self.requirements
            .is_compliant()
            .then(|| self.value.total())
            .flatten()
    }
    pub fn remaining_budget(&self) -> LogicalBudget {
        self.value.remaining_budget()
    }
}

/// Audit the complete guarded history, bind its ordered receipts to the cash
/// request, then evaluate money with the remaining logical budget. Neither a
/// handoff date nor a terminal monetary mark is accepted from the caller.
#[allow(clippy::too_many_arguments)]
pub fn evaluate_guarded_episode_value<S: Clone>(
    ctl: &KernelCtl<'_>,
    request: &OperatingCashRequest<'_, S>,
    frozen: &FrozenEpisodeValuation,
    rules: &CheckedHarvestRequirements,
    history: &[&GuardedStep],
    bases: &MoneyBasisBook,
    scales: &FaUnitScales,
    quantities: &UnitRegistry,
    work_limit: u64,
) -> Result<GuardedEpisodeValue, TerminalError> {
    let handoff = request.environment.boundary();
    if handoff.at > ctl.now {
        return Err(invalid(
            108,
            "terminal.requirements.time",
            "ending physical state is unavailable at report time",
        ));
    }
    // Auditing the ending state uses its actual boundary. Reporting may occur
    // later; the value evaluator separately checks original report availability.
    let audit_ctl = KernelCtl {
        now: handoff.at,
        ..*ctl
    };
    let requirements = rules.audit(&audit_ctl, request.environment, history)?;
    let join_ctl = KernelCtl {
        budget: requirements.remaining_budget(),
        ..*ctl
    };
    let mut meter = join_ctl.meter();
    meter.step_solver_iters(requirements.history().len() as u64)?;
    if request.steps.len() != requirements.history().len() {
        return Err(invalid(
            612,
            "terminal.requirements.history",
            "cash and requirement audit must cover the same complete history",
        ));
    }
    for (step, expected) in request.steps.iter().zip(requirements.history()) {
        meter.checkpoint()?;
        if step.digest() != *expected {
            return Err(invalid(
                612,
                "terminal.requirements.history",
                "cash and requirement audit use different or reordered receipts",
            ));
        }
    }
    let value_ctl = KernelCtl {
        budget: meter.remaining(),
        ..*ctl
    };
    let value = evaluate_episode_value(
        &value_ctl, request, frozen, bases, scales, quantities, work_limit,
    )?;
    if requirements.environment() != value.operating().environment()
        || requirements.trace_root() != value.operating().trace_root()
        || requirements.at().at != value.operating().terminal_inventory().at
    {
        return Err(invalid(
            612,
            "terminal.requirements.handoff",
            "monetary and requirement results describe different ending states",
        ));
    }
    meter.checkpoint()?;
    Ok(GuardedEpisodeValue {
        value,
        requirements,
    })
}
