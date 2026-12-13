//! Pair actual inherited-state continuations under one frozen reference policy.
//! Original and tail cash join before rounding; only final handoffs supply marks.

mod record;

use super::*;
use fforest_core::{
    canonical::{self, Canonical, Value, obj},
    money::wide::WideInt,
};

pub const MAX_PAIRED_CONTINUED_VALUE_RECORD_BYTES: usize = 64 * 1024 * 1024;

/// Constructor-private contrast of two complete original-plus-tail histories.
/// The child reports retain each actual inherited state and guarded audit.
#[derive(Debug)]
pub struct PairedContinuedEpisodeValue {
    pub(in crate::score) rules_digest: Option<Digest32>,
    frozen: Digest32,
    conditions: Digest32,
    candidate: ContinuedEpisodeValue,
    comparator: ContinuedEpisodeValue,
    stands: Vec<PairedStandComparison>,
    contrast: Option<DiscountedInterval>,
    bytes: Vec<u8>,
    digest: Digest32,
    remaining: LogicalBudget,
}
impl PairedContinuedEpisodeValue {
    pub fn candidate(&self) -> &ContinuedEpisodeValue {
        &self.candidate
    }
    pub fn comparator(&self) -> &ContinuedEpisodeValue {
        &self.comparator
    }
    pub fn coordinate(&self) -> &ScoreCoordinate {
        self.candidate.coordinate()
    }
    pub fn stand_comparisons(&self) -> &[PairedStandComparison] {
        &self.stands
    }
    /// Complete supplied-model candidate-minus-comparator bounds. Missing
    /// coverage in either actual continuation withholds the entire contrast.
    pub fn contrast(&self) -> Option<&DiscountedInterval> {
        self.contrast.as_ref()
    }
    /// Both histories must satisfy the same original normalized requirements.
    /// Timely actual tail planting may resolve an inherited source duty; a
    /// priced or cancelled mark cannot resolve a physical requirement.
    pub fn compliant_contrast(&self) -> Option<&DiscountedInterval> {
        if self
            .candidate
            .requirements()
            .is_some_and(ContinuedRequirementReport::is_compliant)
            && self
                .comparator
                .requirements()
                .is_some_and(ContinuedRequirementReport::is_compliant)
        {
            self.contrast()
        } else {
            None
        }
    }
    pub fn conditions(&self) -> Digest32 {
        self.conditions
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

/// Replay both original policies from a common opening and their actual tails
/// under the same frozen reference policy, future terms and final horizon.
#[allow(clippy::too_many_arguments)]
pub fn evaluate_paired_continued_episode_value<CS: Clone, CT: Clone, BS: Clone, BT: Clone>(
    ctl: &KernelCtl<'_>,
    candidate_source: &OperatingCashRequest<'_, CS>,
    candidate_tail: &OperatingCashRequest<'_, CT>,
    comparator_source: &OperatingCashRequest<'_, BS>,
    comparator_tail: &OperatingCashRequest<'_, BT>,
    frozen: &FrozenEpisodeValuation,
    bases: &MoneyBasisBook,
    scales: &FaUnitScales,
    quantities: &UnitRegistry,
    work_limit: u64,
) -> Result<PairedContinuedEpisodeValue, TerminalError> {
    evaluate(
        ctl,
        candidate_source,
        candidate_tail,
        comparator_source,
        comparator_tail,
        frozen,
        None,
        bases,
        scales,
        quantities,
        work_limit,
    )
}

/// Re-audit both source and tail histories while sharing one logical budget.
/// Source requirements must agree; their derived child opening harvest
/// histories may differ because the original policies took different actions.
#[allow(clippy::too_many_arguments)]
pub fn evaluate_guarded_paired_continued_episode_value<
    CS: Clone,
    CT: Clone,
    BS: Clone,
    BT: Clone,
>(
    ctl: &KernelCtl<'_>,
    candidate_source: &OperatingCashRequest<'_, CS>,
    candidate_tail: &OperatingCashRequest<'_, CT>,
    comparator_source: &OperatingCashRequest<'_, BS>,
    comparator_tail: &OperatingCashRequest<'_, BT>,
    frozen: &FrozenEpisodeValuation,
    candidate_history: ContinuedRequirementHistory<'_>,
    comparator_history: ContinuedRequirementHistory<'_>,
    bases: &MoneyBasisBook,
    scales: &FaUnitScales,
    quantities: &UnitRegistry,
    work_limit: u64,
) -> Result<PairedContinuedEpisodeValue, TerminalError> {
    evaluate(
        ctl,
        candidate_source,
        candidate_tail,
        comparator_source,
        comparator_tail,
        frozen,
        Some((candidate_history, comparator_history)),
        bases,
        scales,
        quantities,
        work_limit,
    )
}

#[allow(clippy::too_many_arguments)]
fn evaluate<CS: Clone, CT: Clone, BS: Clone, BT: Clone>(
    ctl: &KernelCtl<'_>,
    candidate_source: &OperatingCashRequest<'_, CS>,
    candidate_tail: &OperatingCashRequest<'_, CT>,
    comparator_source: &OperatingCashRequest<'_, BS>,
    comparator_tail: &OperatingCashRequest<'_, BT>,
    frozen: &FrozenEpisodeValuation,
    histories: Option<(
        ContinuedRequirementHistory<'_>,
        ContinuedRequirementHistory<'_>,
    )>,
    bases: &MoneyBasisBook,
    scales: &FaUnitScales,
    quantities: &UnitRegistry,
    work_limit: u64,
) -> Result<PairedContinuedEpisodeValue, TerminalError> {
    let mut meter = ctl.meter();
    meter.checkpoint()?;
    if let Some((a, b)) = histories {
        let a = a.continuation.source_rules().rules();
        let b = b.continuation.source_rules().rules();
        let rows = [a, b]
            .into_iter()
            .map(|r| {
                r.stands.len()
                    + r.adjacency.as_ref().map_or(0, Vec::len)
                    + r.opening_history.as_ref().map_or(0, |h| h.clearcuts.len())
            })
            .sum::<usize>();
        meter.step_solver_iters(rows as u64)?;
        if a != b {
            return Err(invalid(
                218,
                "continued.pair.requirements",
                "original policies must use identical normalized supplied requirements",
            ));
        }
    }
    let a = candidate_tail.environment.continuation().ok_or_else(|| {
        invalid(
            612,
            "continued.pair.handoff",
            "candidate tail has no opaque inherited-state handoff",
        )
    })?;
    let b = comparator_tail.environment.continuation().ok_or_else(|| {
        invalid(
            612,
            "continued.pair.handoff",
            "comparator tail has no opaque inherited-state handoff",
        )
    })?;
    meter.step_solver_iters(1)?;
    if a.recipe() != b.recipe()
        || a.reference_policy() != b.reference_policy()
        || a.horizon() != b.horizon()
        || candidate_tail.environment.boundary() != comparator_tail.environment.boundary()
    {
        return Err(invalid(
            218,
            "continued.pair.reference",
            "both tails require the same frozen reference policy, future terms and final horizon",
        ));
    }
    let admission_ctl = KernelCtl {
        budget: meter.remaining(),
        ..*ctl
    };
    // Child opening specifications deliberately bind different parent traces.
    // Common-condition admission must compare the actual original openings.
    let (conditions, remaining) =
        paired::check_pair(&admission_ctl, candidate_source, comparator_source, frozen)?;
    let candidate_ctl = KernelCtl {
        budget: remaining,
        ..*ctl
    };
    let candidate = if let Some((history, _)) = histories {
        evaluate_guarded_continued_episode_value(
            &candidate_ctl,
            candidate_source,
            candidate_tail,
            frozen,
            history,
            bases,
            scales,
            quantities,
            work_limit,
        )?
    } else {
        evaluate_continued_episode_value(
            &candidate_ctl,
            candidate_source,
            candidate_tail,
            frozen,
            bases,
            scales,
            quantities,
            work_limit,
        )?
    };
    let comparator_ctl = KernelCtl {
        budget: candidate.remaining_budget(),
        ..*ctl
    };
    let comparator = if let Some((_, history)) = histories {
        evaluate_guarded_continued_episode_value(
            &comparator_ctl,
            comparator_source,
            comparator_tail,
            frozen,
            history,
            bases,
            scales,
            quantities,
            work_limit,
        )?
    } else {
        evaluate_continued_episode_value(
            &comparator_ctl,
            comparator_source,
            comparator_tail,
            frozen,
            bases,
            scales,
            quantities,
            work_limit,
        )?
    };
    let join_ctl = KernelCtl {
        budget: comparator.remaining_budget(),
        ..*ctl
    };
    join(
        &join_ctl,
        candidate_tail,
        comparator_tail,
        frozen,
        conditions,
        candidate,
        comparator,
        bases,
        scales,
        work_limit,
    )
}

#[allow(clippy::too_many_arguments)]
fn join<CT: Clone, BT: Clone>(
    ctl: &KernelCtl<'_>,
    candidate_request: &OperatingCashRequest<'_, CT>,
    comparator_request: &OperatingCashRequest<'_, BT>,
    frozen: &FrozenEpisodeValuation,
    source_conditions: Digest32,
    candidate: ContinuedEpisodeValue,
    comparator: ContinuedEpisodeValue,
    bases: &MoneyBasisBook,
    scales: &FaUnitScales,
    work_limit: u64,
) -> Result<PairedContinuedEpisodeValue, TerminalError> {
    let mut meter = ctl.meter();
    meter.checkpoint()?;
    let a = candidate.tail();
    let b = comparator.tail();
    if candidate.coordinate() != comparator.coordinate()
        || candidate.recipe() != comparator.recipe()
        || candidate.reference_policy() != comparator.reference_policy()
        || candidate.dynamics() != comparator.dynamics()
        || a.frozen != frozen.digest()
        || b.frozen != frozen.digest()
        || a.operating().terminal_inventory().at != b.operating().terminal_inventory().at
    {
        return Err(invalid(
            218,
            "continued.pair.value",
            "recomputed continuations use different frozen conditions or monetary coordinates",
        ));
    }
    let at = a.operating().terminal_inventory().at;
    let conditions = record::digest(
        "SuppliedPairedContinuedConditions",
        obj([
            ("source_conditions", source_conditions.to_value()),
            ("recipe", candidate.recipe().to_value()),
            ("reference_policy", candidate.reference_policy().to_value()),
            ("dynamics", candidate.dynamics().to_value()),
            ("final_at", at.to_value()),
            (
                "final_on",
                candidate_request.environment.boundary().on.to_value(),
            ),
        ]),
    )?;
    let mut arithmetic = WorkBudget::new(work_limit)?;
    let rows = candidate.source().cash().lines().len()
        + comparator.source().cash().lines().len()
        + a.operating().cash().lines().len()
        + b.operating().cash().lines().len()
        + a.provisions().len()
        + b.provisions().len()
        + frozen.stands().len()
        + candidate_request.environment.obligations().len()
        + comparator_request.environment.obligations().len();
    meter.step_solver_iters(rows as u64)?;
    let candidate_duties = paired::group_obligations(candidate_request.environment.obligations());
    let comparator_duties = paired::group_obligations(comparator_request.environment.obligations());
    let mut lower = Vec::new();
    for (report, reverse) in [(&candidate, false), (&comparator, true)] {
        for line in report
            .source()
            .cash()
            .lines()
            .iter()
            .chain(report.tail().operating().cash().lines())
        {
            paired::append_signed(&mut lower, &line.cash, reverse);
        }
        // Source-H marks and provisions have already been replaced by an
        // actual inherited-state future. Only remaining final-T duties enter.
        for provision in report.tail().provisions() {
            paired::append_signed(
                &mut lower,
                &DatedCash {
                    amount: provision.amount.clone(),
                    settlement_at: provision.due_at,
                },
                !reverse,
            );
        }
    }
    let mut upper = lower.clone();
    let mut stands = Vec::with_capacity(frozen.stands().len());
    for ((a, b), rule) in a.stands().iter().zip(b.stands()).zip(frozen.stands()) {
        meter.checkpoint()?;
        let candidate_handoff = paired::handoff(
            candidate_request,
            rule,
            conditions,
            candidate_duties.get(&rule.list).map_or(&[], Vec::as_slice),
            &mut meter,
        )?;
        let comparator_handoff = paired::handoff(
            comparator_request,
            rule,
            conditions,
            comparator_duties.get(&rule.list).map_or(&[], Vec::as_slice),
            &mut meter,
        )?;
        let bounds = a
            .query
            .as_ref()
            .and_then(|q| q.bounds())
            .zip(b.query.as_ref().and_then(|q| q.bounds()));
        let (method, deduction) = match bounds {
            None => (PairedStandMethod::MissingBounds, None),
            Some((a, b)) if candidate_handoff == comparator_handoff => {
                if a != b {
                    return Err(invalid(
                        218,
                        "continued.pair.cancellation",
                        "identical final handoff and table produced different bounds",
                    ));
                }
                (
                    PairedStandMethod::CancelledIdenticalHandoff,
                    Some(WideInt::from_i128(0)),
                )
            }
            Some((a, b)) => {
                for (flows, own, other) in [
                    (&mut lower, &a.lower, &b.upper),
                    (&mut upper, &a.upper, &b.lower),
                ] {
                    paired::append_signed(
                        flows,
                        &DatedCash {
                            amount: own.clone(),
                            settlement_at: at,
                        },
                        false,
                    );
                    paired::append_signed(
                        flows,
                        &DatedCash {
                            amount: other.clone(),
                            settlement_at: at,
                        },
                        true,
                    );
                }
                let width = WideInt::from_i128(b.upper.mantissa)
                    .sub(&WideInt::from_i128(b.lower.mantissa), &mut arithmetic)?;
                (PairedStandMethod::BoundedDifferentHandoff, Some(width))
            }
        };
        stands.push(PairedStandComparison {
            list: rule.list.clone(),
            table: rule.table.digest(),
            candidate_handoff,
            comparator_handoff,
            method,
            comparator_deduction_minor: deduction,
        });
    }
    if lower.is_empty() {
        let zero = DatedCash {
            amount: Money {
                mantissa: 0,
                unit: frozen.endpoint().basis.unit.clone(),
                basis: frozen.endpoint().basis.money,
            },
            settlement_at: at,
        };
        lower.push(zero.clone());
        upper.push(zero);
    }
    meter.step_solver_iters((lower.len() + upper.len()) as u64)?;
    let contrast = if candidate.total().is_some() && comparator.total().is_some() {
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
    meter.checkpoint()?;
    let mut report = PairedContinuedEpisodeValue {
        rules_digest: candidate.requirements().map(|r| paired::rules_digest(r.source())).transpose()?,
        frozen: frozen.digest(),
        conditions,
        candidate,
        comparator,
        stands,
        contrast,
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
pub fn replay_paired_continued_episode_value<CS: Clone, CT: Clone, BS: Clone, BT: Clone>(
    ctl: &KernelCtl<'_>,
    recorded: &[u8],
    candidate_source: &OperatingCashRequest<'_, CS>,
    candidate_tail: &OperatingCashRequest<'_, CT>,
    comparator_source: &OperatingCashRequest<'_, BS>,
    comparator_tail: &OperatingCashRequest<'_, BT>,
    frozen: &FrozenEpisodeValuation,
    bases: &MoneyBasisBook,
    scales: &FaUnitScales,
    quantities: &UnitRegistry,
    work_limit: u64,
) -> Result<PairedContinuedEpisodeValue, TerminalError> {
    if recorded.len() > MAX_PAIRED_CONTINUED_VALUE_RECORD_BYTES {
        return Err(invalid(
            624,
            "continued.pair.replay",
            "paired continuation record exceeds byte ceiling",
        ));
    }
    let report = evaluate_paired_continued_episode_value(
        ctl,
        candidate_source,
        candidate_tail,
        comparator_source,
        comparator_tail,
        frozen,
        bases,
        scales,
        quantities,
        work_limit,
    )?;
    if recorded != report.p8_bytes() {
        return Err(invalid(
            218,
            "continued.pair.replay",
            "paired continuation replay differs",
        ));
    }
    Ok(report)
}

#[allow(clippy::too_many_arguments)]
pub fn replay_guarded_paired_continued_episode_value<CS: Clone, CT: Clone, BS: Clone, BT: Clone>(
    ctl: &KernelCtl<'_>,
    recorded: &[u8],
    candidate_source: &OperatingCashRequest<'_, CS>,
    candidate_tail: &OperatingCashRequest<'_, CT>,
    comparator_source: &OperatingCashRequest<'_, BS>,
    comparator_tail: &OperatingCashRequest<'_, BT>,
    frozen: &FrozenEpisodeValuation,
    candidate_history: ContinuedRequirementHistory<'_>,
    comparator_history: ContinuedRequirementHistory<'_>,
    bases: &MoneyBasisBook,
    scales: &FaUnitScales,
    quantities: &UnitRegistry,
    work_limit: u64,
) -> Result<PairedContinuedEpisodeValue, TerminalError> {
    if recorded.len() > MAX_PAIRED_CONTINUED_VALUE_RECORD_BYTES {
        return Err(invalid(
            624,
            "continued.pair.replay",
            "paired continuation record exceeds byte ceiling",
        ));
    }
    let report = evaluate_guarded_paired_continued_episode_value(
        ctl,
        candidate_source,
        candidate_tail,
        comparator_source,
        comparator_tail,
        frozen,
        candidate_history,
        comparator_history,
        bases,
        scales,
        quantities,
        work_limit,
    )?;
    if recorded != report.p8_bytes() {
        return Err(invalid(
            218,
            "continued.pair.replay",
            "guarded paired continuation replay differs",
        ));
    }
    Ok(report)
}
