//! Value an actual reference-policy continuation from an opaque inherited state.
//! A finite rollout never supplies its own terminal amount or an optimal bound.

mod custody;
mod record;

use super::*;
use crate::env::{
    continuation::ContinuationHandoff,
    requirements::{
        ContinuationRequirements, GuardedStep, RequirementAudit, RequirementFinding,
        RequirementReason, RequirementStatus,
    },
};
use crate::score::episode::ContinuationContract;
use fforest_core::canonical::{self, Canonical, Value, obj};
use fforest_market::value::dcf::CashTag;

pub const MAX_CONTINUED_VALUE_RECORD_BYTES: usize = 64 * 1024 * 1024;

#[derive(Clone, Copy)]
pub struct ContinuedRequirementHistory<'a> {
    pub continuation: &'a ContinuationRequirements,
    pub source: &'a [&'a GuardedStep],
    pub tail: &'a [&'a GuardedStep],
}

/// The original audit stays intact. Only a named pending duty that the actual
/// tail subsequently fulfils on time can stop blocking the combined result.
#[derive(Debug)]
pub struct ContinuedRequirementReport {
    derivation: Digest32,
    source: RequirementAudit,
    tail: RequirementAudit,
    resolved_source_obligations: Vec<Digest32>,
    unresolved_source_findings: Vec<RequirementFinding>,
}
impl ContinuedRequirementReport {
    pub fn derivation(&self) -> Digest32 {
        self.derivation
    }
    pub fn source(&self) -> &RequirementAudit {
        &self.source
    }
    pub fn tail(&self) -> &RequirementAudit {
        &self.tail
    }
    pub fn resolved_source_obligations(&self) -> &[Digest32] {
        &self.resolved_source_obligations
    }
    pub fn unresolved_source_findings(&self) -> &[RequirementFinding] {
        &self.unresolved_source_findings
    }
    pub fn is_compliant(&self) -> bool {
        self.unresolved_source_findings.is_empty() && self.tail.is_compliant()
    }
}

/// Constructor-private join of the original cash history and its actual tail.
/// Source handoff marks and provisions are never added: only the final tail
/// state supplies a mark and any remaining future planting provision.
#[derive(Debug)]
pub struct ContinuedEpisodeValue {
    source: OperatingCashReport,
    tail: EpisodeValueReport,
    handoff: Digest32,
    plan: Digest32,
    recipe: Digest32,
    dynamics: Digest32,
    reference_policy: Digest32,
    coordinate: ScoreCoordinate,
    cash: DiscountOutcome,
    cash_enclosure: ScoreEnclosure,
    total: Option<DiscountedInterval>,
    requirements: Option<ContinuedRequirementReport>,
    bytes: Vec<u8>,
    digest: Digest32,
    remaining: LogicalBudget,
}
impl ContinuedEpisodeValue {
    pub fn source(&self) -> &OperatingCashReport {
        &self.source
    }
    pub fn tail(&self) -> &EpisodeValueReport {
        &self.tail
    }
    pub fn handoff(&self) -> Digest32 {
        self.handoff
    }
    pub fn plan(&self) -> Digest32 {
        self.plan
    }
    pub fn recipe(&self) -> Digest32 {
        self.recipe
    }
    pub fn dynamics(&self) -> Digest32 {
        self.dynamics
    }
    pub fn reference_policy(&self) -> Digest32 {
        self.reference_policy
    }
    pub fn coordinate(&self) -> &ScoreCoordinate {
        &self.coordinate
    }
    pub fn cash_pv(&self) -> &ScoreEnclosure {
        &self.cash_enclosure
    }
    pub fn cash_proof(&self) -> &DiscountOutcome {
        &self.cash
    }
    /// Bound for the supplied reference policy plus its proved final model.
    /// A finite path alone cannot provide this bound or establish optimality.
    pub fn total(&self) -> Option<&DiscountedInterval> {
        self.total.as_ref()
    }
    pub fn requirements(&self) -> Option<&ContinuedRequirementReport> {
        self.requirements.as_ref()
    }
    /// Requires complete monetary coverage and both actual guarded histories.
    /// Raw continuation value never grants requirement qualification.
    pub fn compliant_total(&self) -> Option<&DiscountedInterval> {
        self.requirements()
            .filter(|requirements| requirements.is_compliant())
            .and_then(|_| self.total())
    }
    pub fn p8_bytes(&self) -> &[u8] {
        &self.bytes
    }
    pub fn digest(&self) -> Digest32 {
        self.digest
    }
    pub fn remaining_budget(&self) -> LogicalBudget {
        self.remaining
    }
}

/// Recompute a complete original episode and its inherited-state continuation.
/// The tail must be produced by the frozen environment continuation API. One
/// unchanged endpoint/rate values all original dated flows from the same start.
#[allow(clippy::too_many_arguments)]
pub fn evaluate_continued_episode_value<S: Clone, T: Clone>(
    ctl: &KernelCtl<'_>,
    source: &OperatingCashRequest<'_, S>,
    tail: &OperatingCashRequest<'_, T>,
    frozen: &FrozenEpisodeValuation,
    bases: &MoneyBasisBook,
    scales: &FaUnitScales,
    quantities: &UnitRegistry,
    work_limit: u64,
) -> Result<ContinuedEpisodeValue, TerminalError> {
    evaluate(
        ctl, source, tail, frozen, None, bases, scales, quantities, work_limit,
    )
}

/// Re-audit both histories under one remaining budget. The derived rule object
/// carries the source's validated clearcuts across the handoff; newly freezing
/// a similar rule set at H cannot replace that evidence.
#[allow(clippy::too_many_arguments)]
pub fn evaluate_guarded_continued_episode_value<S: Clone, T: Clone>(
    ctl: &KernelCtl<'_>,
    source: &OperatingCashRequest<'_, S>,
    tail: &OperatingCashRequest<'_, T>,
    frozen: &FrozenEpisodeValuation,
    history: ContinuedRequirementHistory<'_>,
    bases: &MoneyBasisBook,
    scales: &FaUnitScales,
    quantities: &UnitRegistry,
    work_limit: u64,
) -> Result<ContinuedEpisodeValue, TerminalError> {
    evaluate(
        ctl,
        source,
        tail,
        frozen,
        Some(history),
        bases,
        scales,
        quantities,
        work_limit,
    )
}

#[allow(clippy::too_many_arguments)]
fn evaluate<S: Clone, T: Clone>(
    ctl: &KernelCtl<'_>,
    source_request: &OperatingCashRequest<'_, S>,
    tail_request: &OperatingCashRequest<'_, T>,
    frozen: &FrozenEpisodeValuation,
    history: Option<ContinuedRequirementHistory<'_>>,
    bases: &MoneyBasisBook,
    scales: &FaUnitScales,
    quantities: &UnitRegistry,
    work_limit: u64,
) -> Result<ContinuedEpisodeValue, TerminalError> {
    let mut meter = ctl.meter();
    meter.checkpoint()?;
    if source_request.environment.continuation().is_some()
        || source_request.endpoint != frozen.endpoint()
        || tail_request.endpoint != frozen.endpoint()
        || source_request.report_at > ctl.now
        || tail_request.report_at != ctl.now
        || source_request.steps.is_empty()
        || tail_request.steps.is_empty()
        || source_request.steps.len() > super::super::episode::MAX_EPISODE_STEPS
        || tail_request.steps.len() > super::super::episode::MAX_EPISODE_STEPS
        || source_request.contracts.len() > super::super::episode::MAX_EPISODE_CONTRACTS
        || tail_request.contracts.len() > super::super::episode::MAX_EPISODE_CONTRACTS
    {
        return Err(invalid(
            612,
            "continued.inputs",
            "one complete source and one bounded tail require a common original endpoint",
        ));
    }
    let source_carry = match source_request.carry {
        EpisodeCarry::Included(_) => CarryTreatment::Included,
        EpisodeCarry::Excluded { .. } => CarryTreatment::Excluded,
    };
    if source_carry != frozen.carry {
        return Err(invalid(
            115,
            "continued.carry",
            "original, tail and final continuation must share the frozen carry treatment",
        ));
    }
    let handoff = tail_request.environment.continuation().ok_or_else(|| {
        invalid(
            612,
            "continued.handoff",
            "tail is not an inherited-state continuation",
        )
    })?;
    let remaining = handoff.matches_source(ctl, source_request.environment)?;
    let check_ctl = KernelCtl {
        budget: remaining,
        ..*ctl
    };
    meter = check_ctl.meter();
    check_tail_opening(source_request, tail_request, frozen, handoff, &mut meter)?;
    let dynamics = common_dynamics(source_request, tail_request, &mut meter)?;

    let source_ctl = KernelCtl {
        now: source_request.report_at,
        budget: meter.remaining(),
        ..*ctl
    };
    let source = evaluate_operating_cash(
        &source_ctl,
        source_request,
        bases,
        scales,
        quantities,
        work_limit,
    )?;
    let context_ctl = KernelCtl {
        budget: source.remaining_budget(),
        ..*ctl
    };
    meter = context_ctl.meter();
    let inventory = source.terminal_inventory();
    let custody_required =
        !inventory.unsold_wood.is_empty() || !inventory.uninvoiced_deliveries.is_empty();
    let cash_context = cash_context(
        source_request,
        tail_request,
        handoff,
        custody_required,
        inventory.custody,
        &mut meter,
        work_limit,
    )?;
    let requirements = if let Some(history) = history {
        let audit_ctl = KernelCtl {
            budget: meter.remaining(),
            ..*ctl
        };
        let (requirements, remaining) =
            audit_histories(&audit_ctl, source_request, tail_request, handoff, history)?;
        let after_audit = KernelCtl {
            budget: remaining,
            ..*ctl
        };
        // Keep the owner of this meter in scope through the tail call below.
        let tail = evaluate_episode_value_scoped(
            &after_audit,
            tail_request,
            frozen,
            bases,
            scales,
            quantities,
            work_limit,
            Some(&cash_context),
        )?;
        return join(
            ctl,
            source,
            tail,
            frozen,
            handoff,
            dynamics,
            Some(requirements),
            bases,
            scales,
            work_limit,
        );
    } else {
        None
    };
    let tail_ctl = KernelCtl {
        budget: meter.remaining(),
        ..*ctl
    };
    let tail = evaluate_episode_value_scoped(
        &tail_ctl,
        tail_request,
        frozen,
        bases,
        scales,
        quantities,
        work_limit,
        Some(&cash_context),
    )?;
    join(
        ctl,
        source,
        tail,
        frozen,
        handoff,
        dynamics,
        requirements,
        bases,
        scales,
        work_limit,
    )
}

fn check_tail_opening<S: Clone, T: Clone>(
    source: &OperatingCashRequest<'_, S>,
    tail: &OperatingCashRequest<'_, T>,
    frozen: &FrozenEpisodeValuation,
    handoff: &ContinuationHandoff,
    meter: &mut WorkMeter<'_>,
) -> Result<(), TerminalError> {
    meter.step_solver_iters(1)?;
    let first = tail.steps[0];
    if handoff.parent_opening().at != frozen.endpoint.rate.valuation_at
        || handoff.available_at() > frozen.endpoint.rate.valuation_at
        || handoff.child_binding() != tail.environment.binding()
        || handoff.reference_policy() != tail.environment.policy_identity()
        || handoff.boundary() != source.environment.boundary()
        || handoff.horizon() != tail.environment.boundary()
        || first.opening() != handoff.child_opening()
        || first.growth().opening_slab() != source.environment.slab().digest()
        || first.growth().opening_clock() != source.environment.clock().digest()
        || first.commerce().map(|book| book.opening_book()) != handoff.child_commerce()
    {
        return Err(invalid(
            218,
            "continued.handoff",
            "tail history must begin at the exact inherited physical and commercial state",
        ));
    }
    meter.checkpoint()?;
    Ok(())
}

/// Current supplied continuation scope uses one world/model/random convention.
/// Comparing immutable receipts prevents a horizon-time change of declared
/// model or random stream. Callbacks remain trusted supplied implementations.
fn common_dynamics<S: Clone, T: Clone>(
    source: &OperatingCashRequest<'_, S>,
    tail: &OperatingCashRequest<'_, T>,
    meter: &mut WorkMeter<'_>,
) -> Result<Digest32, TerminalError> {
    let bytes = source
        .steps
        .iter()
        .chain(tail.steps)
        .try_fold(0usize, |n, step| n.checked_add(step.supplied_bytes().len()))
        .ok_or_else(|| invalid(624, "continued.dynamics", "input byte count overflow"))?;
    if bytes > 2 * super::super::episode::MAX_EPISODE_INPUT_BYTES {
        return Err(invalid(
            624,
            "continued.dynamics",
            "combined annual input byte ceiling",
        ));
    }
    meter.step_solver_iters(
        (source.steps.len() + tail.steps.len()) as u64 + (bytes as u64).div_ceil(1024),
    )?;
    let first = canonical::decode(source.steps[0].supplied_bytes())
        .map_err(|_| invalid(218, "continued.dynamics", "invalid source receipt"))?;
    let fields = [
        "growth_source",
        "observation_source",
        "survival",
        "seed_commit",
        "determinism",
    ];
    let mut expected = Vec::with_capacity(fields.len());
    for field in fields {
        let value = first.get(field).ok_or_else(|| {
            invalid(
                218,
                "continued.dynamics",
                "source model convention is missing",
            )
        })?;
        expected.push((field, value.clone()));
    }
    for step in source.steps.iter().chain(tail.steps) {
        meter.checkpoint()?;
        let value = canonical::decode(step.supplied_bytes())
            .map_err(|_| invalid(218, "continued.dynamics", "invalid annual receipt"))?;
        if value.get("version").and_then(Value::as_int) != Some(1)
            || expected
                .iter()
                .any(|(field, expected)| value.get(field) != Some(expected))
        {
            return Err(invalid(
                218,
                "continued.dynamics",
                "source and tail must preserve declared growth, observation, survival and random conventions",
            ));
        }
    }
    record::digest("SuppliedContinuedDynamics", obj(expected))
}

fn cash_context<'a, S: Clone, T: Clone>(
    source: &'a OperatingCashRequest<'a, S>,
    tail: &OperatingCashRequest<'_, T>,
    handoff: &ContinuationHandoff,
    custody_required: bool,
    source_custody_digest: Digest32,
    meter: &mut WorkMeter<'_>,
    work_limit: u64,
) -> Result<ContinuationCashContext<'a>, TerminalError> {
    let rows = source
        .contracts
        .iter()
        .map(|c| c.cash.receipts().len() + c.cash.invoices().len())
        .sum::<usize>();
    meter.step_solver_iters((rows + source.contracts.len() + tail.contracts.len()) as u64)?;
    meter.step_solver_iters(
        (tail.custody.seen_lot_ids().len() + tail.custody.harvest_receipts().len()) as u64,
    )?;
    // An independent empty/new-stock tail remains valid when every source
    // physical asset was already delivered/disposed and invoiced. Any retained
    // physical identity instead requires the complete cumulative history.
    // A refreshed inherited contract may issue its first invoice in the tail
    // after an advance-only source with empty custody. That first sale still
    // needs a checked physical extension from the exact source snapshot.
    let source_admissions: BTreeMap<_, _> = source
        .contracts
        .iter()
        .map(|contract| (contract.cash.contract(), contract.invoicing.digest()))
        .collect();
    let refreshed_contract = tail.contracts.iter().any(|later| {
        source_admissions
            .get(later.cash.contract())
            .is_some_and(|earlier| *earlier != later.invoicing.digest())
    });
    let cumulative_custody = custody_required
        || refreshed_contract
        || tail
            .custody
            .seen_lot_ids()
            .iter()
            .any(|id| source.custody.seen_lot_ids().contains(id))
        || tail
            .custody
            .harvest_receipts()
            .keys()
            .any(|id| source.custody.harvest_receipts().contains_key(id));
    let parent_custody = if cumulative_custody {
        custody::check_extension(
            source.custody,
            source_custody_digest,
            tail,
            meter,
            work_limit,
        )?;
        Some(source.custody)
    } else {
        None
    };
    let tail_contracts: BTreeSet<_> = tail.contracts.iter().map(|c| c.cash.contract()).collect();
    let mut parent_receipts = BTreeMap::new();
    let mut parent_contracts = BTreeMap::new();
    let mut parent_invoices = BTreeMap::new();
    let mut parent_deliveries = BTreeMap::new();
    for contract in source.contracts {
        meter.checkpoint()?;
        if (contract.cash.totals().unapplied_advance.mantissa != 0
            || contract.cash.invoices().iter().any(|invoice| {
                invoice.open_principal().mantissa != 0 || invoice.held().mantissa != 0
            }))
            && !tail_contracts.contains(contract.cash.contract())
        {
            return Err(invalid(
                218,
                "continued.receivables",
                "every source contract with unpaid invoices or unapplied advances requires a complete final replay",
            ));
        }
        parent_contracts.insert(
            contract.cash.contract().clone(),
            ContinuationContract {
                invoicing: contract.invoicing,
                cash: contract.cash,
            },
        );
        for invoice in contract.cash.invoices() {
            meter.checkpoint()?;
            parent_invoices.insert(invoice.invoice(), contract.cash.contract().clone());
            parent_deliveries.insert(
                invoice.operational_source(),
                contract.cash.contract().clone(),
            );
        }
        for receipt in contract.cash.receipts() {
            meter.checkpoint()?;
            if parent_receipts
                .insert((contract.cash.contract().clone(), receipt.event()), receipt)
                .is_some()
            {
                return Err(invalid(
                    218,
                    "continued.payment",
                    "duplicate source payment",
                ));
            }
        }
    }
    for credit in handoff.inherited_credits() {
        meter.checkpoint()?;
        if parent_receipts
            .get(&(credit.contract.clone(), credit.receipt.event()))
            .copied()
            != Some(&credit.receipt)
        {
            return Err(invalid(
                218,
                "continued.payment",
                "inherited spendable receipts must occur unchanged in checked source cash",
            ));
        }
    }
    Ok(ContinuationCashContext {
        valuation_at: handoff.parent_opening().at,
        opening: handoff.boundary().at,
        parent_custody,
        parent_receipts,
        parent_contracts,
        parent_invoices,
        parent_deliveries,
    })
}

fn check_audit<S: Clone>(
    request: &OperatingCashRequest<'_, S>,
    audit: &RequirementAudit,
    meter: &mut WorkMeter<'_>,
) -> Result<(), TerminalError> {
    meter.step_solver_iters(audit.history().len() as u64)?;
    if audit.environment() != request.environment.binding()
        || audit.trace_root() != request.environment.trace_root()
        || audit.at() != request.environment.boundary()
        || audit.history().len() != request.steps.len()
    {
        return Err(invalid(
            612,
            "continued.requirements",
            "audit and cash histories differ",
        ));
    }
    for (step, expected) in request.steps.iter().zip(audit.history()) {
        meter.checkpoint()?;
        if step.digest() != *expected {
            return Err(invalid(
                612,
                "continued.requirements",
                "audit and cash steps differ",
            ));
        }
    }
    Ok(())
}

fn audit_histories<S: Clone, T: Clone>(
    ctl: &KernelCtl<'_>,
    source: &OperatingCashRequest<'_, S>,
    tail: &OperatingCashRequest<'_, T>,
    handoff: &ContinuationHandoff,
    history: ContinuedRequirementHistory<'_>,
) -> Result<(ContinuedRequirementReport, LogicalBudget), TerminalError> {
    if history.continuation.handoff() != handoff.digest()
        || history.continuation.source_snapshot() != handoff.parent_snapshot()
    {
        return Err(invalid(
            218,
            "continued.requirements",
            "derived requirements belong to a different inherited handoff",
        ));
    }
    let source_ctl = KernelCtl {
        now: source.environment.boundary().at,
        ..*ctl
    };
    let source_audit = history.continuation.source_rules().audit(
        &source_ctl,
        source.environment,
        history.source,
    )?;
    let join_ctl = KernelCtl {
        budget: source_audit.remaining_budget(),
        ..*ctl
    };
    let mut meter = join_ctl.meter();
    check_audit(source, &source_audit, &mut meter)?;
    if source_audit.history() != history.continuation.source_audit().history()
        || source_audit.rules() != history.continuation.source_audit().rules()
    {
        return Err(invalid(
            218,
            "continued.requirements",
            "derived clearcut history does not match the source audit",
        ));
    }
    let tail_ctl = KernelCtl {
        now: tail.environment.boundary().at,
        budget: meter.remaining(),
        ..*ctl
    };
    let tail_audit =
        history
            .continuation
            .rules()
            .audit(&tail_ctl, tail.environment, history.tail)?;
    let final_ctl = KernelCtl {
        budget: tail_audit.remaining_budget(),
        ..*ctl
    };
    meter = final_ctl.meter();
    check_audit(tail, &tail_audit, &mut meter)?;
    meter.step_solver_iters(
        (source_audit.findings().len()
            + handoff.inherited_obligations().len()
            + tail.environment.obligations().len()) as u64,
    )?;
    let inherited: BTreeMap<_, _> = handoff
        .inherited_obligations()
        .iter()
        .map(|d| (d.id, d))
        .collect();
    let ending: BTreeMap<_, _> = tail
        .environment
        .obligations()
        .iter()
        .map(|d| (d.id, d))
        .collect();
    let mut resolved = BTreeSet::new();
    let mut unresolved = Vec::new();
    for finding in source_audit.findings() {
        meter.checkpoint()?;
        if finding.status.is_compliant() {
            continue;
        }
        let healed = match &finding.status {
            RequirementStatus::Indeterminate {
                reason: RequirementReason::OutstandingPlanting { obligation, due_at },
            } => inherited
                .get(obligation)
                .zip(ending.get(obligation))
                .is_some_and(|(old, new)| {
                    old.id == new.id
                        && old.list == new.list
                        && old.list.stand == finding.stand
                        && old.created_at == new.created_at
                        && old.source == new.source
                        && old.due_at == *due_at
                        && new.due_at == *due_at
                        && old.status == PlantByStatus::Open
                        && matches!(new.status, PlantByStatus::Satisfied { at, .. }
                        if at >= handoff.boundary().at && at <= *due_at)
                })
                .then_some(*obligation),
            _ => None,
        };
        if let Some(id) = healed {
            resolved.insert(id);
        } else {
            unresolved.push(finding.clone());
        }
    }
    meter.checkpoint()?;
    Ok((
        ContinuedRequirementReport {
            derivation: history.continuation.digest(),
            source: source_audit,
            tail: tail_audit,
            resolved_source_obligations: resolved.into_iter().collect(),
            unresolved_source_findings: unresolved,
        },
        meter.remaining(),
    ))
}

#[allow(clippy::too_many_arguments)]
fn join(
    ctl: &KernelCtl<'_>,
    source: OperatingCashReport,
    tail: EpisodeValueReport,
    frozen: &FrozenEpisodeValuation,
    handoff: &ContinuationHandoff,
    dynamics: Digest32,
    requirements: Option<ContinuedRequirementReport>,
    bases: &MoneyBasisBook,
    scales: &FaUnitScales,
    work_limit: u64,
) -> Result<ContinuedEpisodeValue, TerminalError> {
    let join_ctl = KernelCtl {
        budget: tail.remaining_budget(),
        ..*ctl
    };
    let mut meter = join_ctl.meter();
    meter.checkpoint()?;
    let rows = source.cash().lines().len()
        + tail.operating().cash().lines().len()
        + tail.stands().len()
        + tail.provisions().len();
    if rows > 2 * super::super::episode::MAX_EPISODE_ROWS
        || source
            .p8_bytes()
            .len()
            .saturating_add(tail.p8_bytes().len())
            > MAX_CONTINUED_VALUE_RECORD_BYTES
    {
        return Err(invalid(
            624,
            "continued.join",
            "combined row or evidence byte ceiling",
        ));
    }
    meter.step_solver_iters(rows as u64)?;
    let mut seen = BTreeSet::new();
    let mut cash = Vec::new();
    for line in source
        .cash()
        .lines()
        .iter()
        .chain(tail.operating().cash().lines())
    {
        meter.checkpoint()?;
        let contribution = match line.tag {
            CashTag::Realized { occurrence } => (0_u8, None, occurrence),
            CashTag::Scenario { draw } => (1_u8, Some(draw), line.source.reference.digest),
        };
        if !seen.insert(contribution) {
            return Err(invalid(
                218,
                "continued.cash",
                "cash contribution repeated across handoff",
            ));
        }
        cash.push(line.cash.clone());
    }
    if tail
        .operating()
        .cash()
        .lines()
        .iter()
        .any(|line| line.cash.settlement_at < handoff.boundary().at)
    {
        return Err(invalid(
            108,
            "continued.cash",
            "tail cash predates its inherited opening",
        ));
    }
    if cash.is_empty() {
        cash.push(DatedCash {
            amount: Money {
                mantissa: 0,
                unit: frozen.endpoint.basis.unit.clone(),
                basis: frozen.endpoint.basis.money,
            },
            settlement_at: tail.operating().terminal_inventory().at,
        });
    }
    let mut arithmetic = WorkBudget::new(work_limit)?;
    let cash_proof = discount_flows(&cash, frozen, bases, scales, work_limit)?;
    let cash_enclosure = discounted_enclosure(&cash_proof, bases, scales, &mut arithmetic)?;
    let total = if tail.total().is_some() {
        let mut lower = cash.clone();
        let mut upper = cash;
        for stand in tail.stands() {
            meter.checkpoint()?;
            let bounds = stand
                .query
                .as_ref()
                .and_then(|query| query.bounds())
                .ok_or_else(|| {
                    invalid(218, "continued.mark", "complete tail omitted a stand bound")
                })?;
            lower.push(DatedCash {
                amount: bounds.lower.clone(),
                settlement_at: tail.operating().terminal_inventory().at,
            });
            upper.push(DatedCash {
                amount: bounds.upper.clone(),
                settlement_at: tail.operating().terminal_inventory().at,
            });
        }
        for provision in tail.provisions() {
            meter.checkpoint()?;
            let mut amount = provision.amount.clone();
            amount.mantissa = amount
                .mantissa
                .checked_neg()
                .ok_or_else(|| invalid(111, "continued.provision", "provision sign overflow"))?;
            let cost = DatedCash {
                amount,
                settlement_at: provision.due_at,
            };
            lower.push(cost.clone());
            upper.push(cost);
        }
        meter.step_solver_iters((lower.len() + upper.len()) as u64)?;
        Some(discount_interval(
            &lower,
            &upper,
            frozen,
            bases,
            scales,
            work_limit,
            &mut arithmetic,
        )?)
    } else {
        None
    };
    let coordinate = ScoreCoordinate {
        valuation_rule: record::digest(
            "SuppliedContinuedValueRule",
            obj([
                ("frozen", frozen.digest().to_value()),
                ("recipe", handoff.recipe().to_value()),
                ("dynamics", dynamics.to_value()),
            ]),
        )?,
        ..source.coordinate().clone()
    };
    meter.checkpoint()?;
    let mut report = ContinuedEpisodeValue {
        source,
        tail,
        handoff: handoff.digest(),
        plan: handoff.plan(),
        recipe: handoff.recipe(),
        dynamics,
        reference_policy: handoff.reference_policy(),
        coordinate,
        cash: cash_proof,
        cash_enclosure,
        total,
        requirements,
        bytes: Vec::new(),
        digest: Digest32::default(),
        remaining: meter.remaining(),
    };
    report.bytes = record::report(&report)?;
    report.digest = Digest32::derive("FMT-CAPPROG-1", &report.bytes);
    meter.checkpoint()?;
    Ok(report)
}

#[allow(clippy::too_many_arguments)]
pub fn replay_continued_episode_value<S: Clone, T: Clone>(
    ctl: &KernelCtl<'_>,
    recorded: &[u8],
    source: &OperatingCashRequest<'_, S>,
    tail: &OperatingCashRequest<'_, T>,
    frozen: &FrozenEpisodeValuation,
    bases: &MoneyBasisBook,
    scales: &FaUnitScales,
    quantities: &UnitRegistry,
    work_limit: u64,
) -> Result<ContinuedEpisodeValue, TerminalError> {
    if recorded.len() > MAX_CONTINUED_VALUE_RECORD_BYTES {
        return Err(invalid(
            624,
            "continued.replay",
            "record exceeds byte ceiling",
        ));
    }
    let report = evaluate_continued_episode_value(
        ctl, source, tail, frozen, bases, scales, quantities, work_limit,
    )?;
    if report.p8_bytes() != recorded {
        return Err(invalid(
            218,
            "continued.replay",
            "continued value replay differs",
        ));
    }
    Ok(report)
}

#[allow(clippy::too_many_arguments)]
pub fn replay_guarded_continued_episode_value<S: Clone, T: Clone>(
    ctl: &KernelCtl<'_>,
    recorded: &[u8],
    source: &OperatingCashRequest<'_, S>,
    tail: &OperatingCashRequest<'_, T>,
    frozen: &FrozenEpisodeValuation,
    history: ContinuedRequirementHistory<'_>,
    bases: &MoneyBasisBook,
    scales: &FaUnitScales,
    quantities: &UnitRegistry,
    work_limit: u64,
) -> Result<ContinuedEpisodeValue, TerminalError> {
    if recorded.len() > MAX_CONTINUED_VALUE_RECORD_BYTES {
        return Err(invalid(
            624,
            "continued.replay",
            "record exceeds byte ceiling",
        ));
    }
    let report = evaluate_guarded_continued_episode_value(
        ctl, source, tail, frozen, history, bases, scales, quantities, work_limit,
    )?;
    if report.p8_bytes() != recorded {
        return Err(invalid(
            218,
            "continued.replay",
            "guarded continued value replay differs",
        ));
    }
    Ok(report)
}
