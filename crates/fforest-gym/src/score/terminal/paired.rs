//! Pair actual supplied episodes before rounding, with checked handoff cancellation.
//! The numerical contrast and supplied-rule qualification are not promotion.

mod record;

use super::*;
use crate::env::requirements::{CheckedHarvestRequirements, GuardedStep, RequirementAudit};
use fforest_core::{
    canonical::{self, Canonical, Value, obj},
    money::wide::WideInt,
};

pub const MAX_PAIRED_VALUE_RECORD_BYTES: usize = 64 * 1024 * 1024;

/// The cancellation decision concerns the complete physical state, not its
/// age/stock table coordinates or the coincidence of two numeric bounds.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PairedStandMethod {
    CancelledIdenticalHandoff,
    BoundedDifferentHandoff,
    MissingBounds,
}
#[derive(Clone, Debug)]
pub struct PairedStandComparison {
    pub list: TreeListKey,
    pub table: Digest32,
    pub candidate_handoff: Digest32,
    pub comparator_handoff: Digest32,
    pub method: PairedStandMethod,
    /// Exact nonnegative comparator upper-minus-lower in integer minor units
    /// at H. Zero for an identical handoff; None for missing continuation bounds.
    /// This is not a discounted display amount.
    pub comparator_deduction_minor: Option<WideInt>,
}
#[derive(Clone, Copy)]
pub struct PairedRequirementHistory<'a> {
    pub rules: &'a CheckedHarvestRequirements,
    pub history: &'a [&'a GuardedStep],
}

#[derive(Debug)]
enum ArmValue {
    Plain(Box<EpisodeValueReport>),
    Guarded(Box<GuardedEpisodeValue>),
}
pub(super) fn rules_digest(audit: &RequirementAudit) -> Result<Digest32, TerminalError> {
    record::digest("SuppliedPairedRequirements", record::requirements(audit.rules()))
}

impl ArmValue {
    fn value(&self) -> &EpisodeValueReport {
        match self {
            Self::Plain(value) => value,
            Self::Guarded(value) => value.value(),
        }
    }
    fn requirements(&self) -> Option<&RequirementAudit> {
        match self {
            Self::Plain(_) => None,
            Self::Guarded(value) => Some(value.requirements()),
        }
    }
}

/// Constructor-private pairing of recomputed episodes and their exact inputs.
#[derive(Debug)]
pub struct PairedEpisodeValue {
    pub(in crate::score) rules_digest: Option<Digest32>,
    frozen: Digest32,
    conditions: Digest32,
    candidate: ArmValue,
    comparator: ArmValue,
    stands: Vec<PairedStandComparison>,
    contrast: Option<DiscountedInterval>,
    bytes: Vec<u8>,
    digest: Digest32,
    remaining: LogicalBudget,
}
impl PairedEpisodeValue {
    pub fn candidate(&self) -> &EpisodeValueReport {
        self.candidate.value()
    }
    pub fn comparator(&self) -> &EpisodeValueReport {
        self.comparator.value()
    }
    pub fn candidate_requirements(&self) -> Option<&RequirementAudit> {
        self.candidate.requirements()
    }
    pub fn comparator_requirements(&self) -> Option<&RequirementAudit> {
        self.comparator.requirements()
    }
    pub fn coordinate(&self) -> &ScoreCoordinate {
        self.candidate().coordinate()
    }
    pub fn stand_comparisons(&self) -> &[PairedStandComparison] {
        &self.stands
    }
    /// Complete supplied-model candidate-minus-comparator bounds. Missing asset,
    /// continuation or liability coverage in either arm withholds this result.
    pub fn contrast(&self) -> Option<&DiscountedInterval> {
        self.contrast.as_ref()
    }
    /// Both opaque audits must satisfy the identical normalized requirements.
    /// The plain evaluator never grants this accessor, even for a zero contrast.
    pub fn compliant_contrast(&self) -> Option<&DiscountedInterval> {
        if self
            .candidate_requirements()
            .is_some_and(RequirementAudit::is_compliant)
            && self
                .comparator_requirements()
                .is_some_and(RequirementAudit::is_compliant)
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

/// Evaluate two complete physical/cash histories against one frozen recipe.
/// Different policies and action paths are allowed; world, draw, opening forest,
/// actual horizon, growth/observation recipes and random stream must agree.
#[allow(clippy::too_many_arguments)]
pub fn evaluate_paired_episode_value<C: Clone, B: Clone>(
    ctl: &KernelCtl<'_>,
    candidate: &OperatingCashRequest<'_, C>,
    comparator: &OperatingCashRequest<'_, B>,
    frozen: &FrozenEpisodeValuation,
    bases: &MoneyBasisBook,
    scales: &FaUnitScales,
    quantities: &UnitRegistry,
    work_limit: u64,
) -> Result<PairedEpisodeValue, TerminalError> {
    let (conditions, remaining) = check_pair(ctl, candidate, comparator, frozen)?;
    let candidate_ctl = KernelCtl {
        budget: remaining,
        ..*ctl
    };
    let candidate_value = evaluate_episode_value(
        &candidate_ctl,
        candidate,
        frozen,
        bases,
        scales,
        quantities,
        work_limit,
    )?;
    let comparator_ctl = KernelCtl {
        budget: candidate_value.remaining_budget(),
        ..*ctl
    };
    let comparator_value = evaluate_episode_value(
        &comparator_ctl,
        comparator,
        frozen,
        bases,
        scales,
        quantities,
        work_limit,
    )?;
    let join_ctl = KernelCtl {
        budget: comparator_value.remaining_budget(),
        ..*ctl
    };
    join_pair(
        &join_ctl,
        candidate,
        comparator,
        frozen,
        conditions,
        ArmValue::Plain(Box::new(candidate_value)),
        ArmValue::Plain(Box::new(comparator_value)),
        bases,
        scales,
        work_limit,
    )
}

/// The guarded variant audits each arm against its own environment-bound
/// requirements, while requiring their normalized rule contents to be equal.
/// It shares one logical budget across both audits, both values and the pair.
#[allow(clippy::too_many_arguments)]
pub fn evaluate_guarded_paired_episode_value<C: Clone, B: Clone>(
    ctl: &KernelCtl<'_>,
    candidate: &OperatingCashRequest<'_, C>,
    comparator: &OperatingCashRequest<'_, B>,
    frozen: &FrozenEpisodeValuation,
    candidate_history: PairedRequirementHistory<'_>,
    comparator_history: PairedRequirementHistory<'_>,
    bases: &MoneyBasisBook,
    scales: &FaUnitScales,
    quantities: &UnitRegistry,
    work_limit: u64,
) -> Result<PairedEpisodeValue, TerminalError> {
    let mut meter = ctl.meter();
    meter.checkpoint()?;
    let rules_work = [candidate_history.rules, comparator_history.rules]
        .into_iter()
        .map(|r| {
            let r = r.rules();
            r.stands.len()
                + r.adjacency.as_ref().map_or(0, Vec::len)
                + r.opening_history.as_ref().map_or(0, |h| h.clearcuts.len())
        })
        .sum::<usize>();
    meter.step_solver_iters(rules_work as u64)?;
    if candidate_history.rules.rules() != comparator_history.rules.rules() {
        return Err(invalid(
            218,
            "terminal.pair.requirements",
            "paired arms must use identical normalized supplied requirements",
        ));
    }
    let check_ctl = KernelCtl {
        budget: meter.remaining(),
        ..*ctl
    };
    let (conditions, remaining) = check_pair(&check_ctl, candidate, comparator, frozen)?;
    let candidate_ctl = KernelCtl {
        budget: remaining,
        ..*ctl
    };
    let candidate_value = evaluate_guarded_episode_value(
        &candidate_ctl,
        candidate,
        frozen,
        candidate_history.rules,
        candidate_history.history,
        bases,
        scales,
        quantities,
        work_limit,
    )?;
    let comparator_ctl = KernelCtl {
        budget: candidate_value.remaining_budget(),
        ..*ctl
    };
    let comparator_value = evaluate_guarded_episode_value(
        &comparator_ctl,
        comparator,
        frozen,
        comparator_history.rules,
        comparator_history.history,
        bases,
        scales,
        quantities,
        work_limit,
    )?;
    let join_ctl = KernelCtl {
        budget: comparator_value.remaining_budget(),
        ..*ctl
    };
    join_pair(
        &join_ctl,
        candidate,
        comparator,
        frozen,
        conditions,
        ArmValue::Guarded(Box::new(candidate_value)),
        ArmValue::Guarded(Box::new(comparator_value)),
        bases,
        scales,
        work_limit,
    )
}

pub(super) fn check_pair<C: Clone, B: Clone>(
    ctl: &KernelCtl<'_>,
    candidate: &OperatingCashRequest<'_, C>,
    comparator: &OperatingCashRequest<'_, B>,
    frozen: &FrozenEpisodeValuation,
) -> Result<(Digest32, LogicalBudget), TerminalError> {
    let mut meter = ctl.meter();
    meter.checkpoint()?;
    let candidate_spec = candidate.environment.specification();
    let comparator_spec = comparator.environment.specification();
    meter.step_solver_iters(
        (candidate_spec.stands.len() + comparator_spec.stands.len() + 1) as u64,
    )?;
    if candidate_spec != comparator_spec {
        return Err(invalid(
            218,
            "terminal.pair.opening_specification",
            "paired policies must share the complete opening environment specification",
        ));
    }
    if candidate.environment.opening_observation() != comparator.environment.opening_observation() {
        return Err(invalid(
            218,
            "terminal.pair.opening_observation",
            "paired policies must receive the same actual opening observation",
        ));
    }
    if candidate.endpoint != frozen.endpoint()
        || comparator.endpoint != frozen.endpoint()
        || candidate.environment.boundary() != comparator.environment.boundary()
        || candidate.environment.commerce().map(|c| c.binding())
            != comparator.environment.commerce().map(|c| c.binding())
    {
        return Err(invalid(
            218,
            "terminal.pair.coordinate",
            "pairing requires one world, draw, rights, frozen valuation and actual handoff",
        ));
    }
    if candidate.steps.is_empty()
        || candidate.steps.len() != comparator.steps.len()
        || candidate.steps.len() > super::super::episode::MAX_EPISODE_STEPS
    {
        return Err(invalid(
            612,
            "terminal.pair.history",
            "both arms must cover the same nonempty annual interval schedule",
        ));
    }
    let a = candidate.steps[0].growth();
    let b = comparator.steps[0].growth();
    if a.opening_slab() != b.opening_slab() || a.opening_clock() != b.opening_clock() {
        return Err(invalid(
            218,
            "terminal.pair.opening",
            "paired policies must start from the same actual forest and clock",
        ));
    }
    let bytes = candidate
        .steps
        .iter()
        .chain(comparator.steps.iter())
        .try_fold(0usize, |n, step| n.checked_add(step.supplied_bytes().len()))
        .ok_or_else(|| invalid(624, "terminal.pair.bytes", "input byte count overflow"))?;
    if bytes > 2 * super::super::episode::MAX_EPISODE_INPUT_BYTES {
        return Err(invalid(
            624,
            "terminal.pair.bytes",
            "paired annual inputs exceed the byte ceiling",
        ));
    }
    meter.step_solver_iters(
        (candidate.steps.len() + comparator.steps.len()) as u64 + (bytes as u64).div_ceil(1024),
    )?;
    // Read immutable constructor-private receipts, not caller assertions about
    // a common seed or recipe. The ordinary episode replay below checks their
    // complete chains and ending environments.
    let mut conventions = Vec::with_capacity(candidate.steps.len());
    for (a, b) in candidate.steps.iter().zip(comparator.steps) {
        meter.checkpoint()?;
        let a = canonical::decode(a.supplied_bytes())
            .map_err(|_| invalid(218, "terminal.pair.receipt", "invalid annual receipt"))?;
        let b = canonical::decode(b.supplied_bytes())
            .map_err(|_| invalid(218, "terminal.pair.receipt", "invalid annual receipt"))?;
        if a.get("version").and_then(Value::as_int) != Some(1)
            || b.get("version").and_then(Value::as_int) != Some(1)
        {
            return Err(invalid(
                218,
                "terminal.pair.receipt",
                "unsupported annual receipt",
            ));
        }
        let mut values = Vec::new();
        for field in [
            "at",
            "next",
            "growth_source",
            "observation_source",
            "seed_commit",
            "survival",
            "determinism",
        ] {
            let left = a.get(field).ok_or_else(|| {
                invalid(
                    218,
                    "terminal.pair.receipt",
                    "annual conditioning is missing",
                )
            })?;
            if b.get(field) != Some(left) {
                return Err(invalid(
                    218,
                    "terminal.pair.conditions",
                    "annual dates, model recipes or random streams differ",
                ));
            }
            values.push((field, left.clone()));
        }
        conventions.push(obj(values));
    }
    let conditions = record::digest(
        "SuppliedPairedConditions",
        obj([
            ("frozen", frozen.digest().to_value()),
            ("opening_forest", Digest32(a.opening_slab().0).to_value()),
            ("opening_clock", a.opening_clock().to_value()),
            (
                "opening_observation",
                candidate.environment.opening_observation().to_value(),
            ),
            (
                "opening_specification",
                record::environment_spec(candidate_spec),
            ),
            (
                "commercial_book",
                candidate
                    .environment
                    .commerce()
                    .map(|c| c.binding())
                    .to_value(),
            ),
            ("annual", Value::Array(conventions)),
        ]),
    )?;
    meter.checkpoint()?;
    Ok((conditions, meter.remaining()))
}

#[allow(clippy::too_many_arguments)]
fn join_pair<C: Clone, B: Clone>(
    ctl: &KernelCtl<'_>,
    candidate_request: &OperatingCashRequest<'_, C>,
    comparator_request: &OperatingCashRequest<'_, B>,
    frozen: &FrozenEpisodeValuation,
    conditions: Digest32,
    candidate: ArmValue,
    comparator: ArmValue,
    bases: &MoneyBasisBook,
    scales: &FaUnitScales,
    work_limit: u64,
) -> Result<PairedEpisodeValue, TerminalError> {
    let mut meter = ctl.meter();
    meter.checkpoint()?;
    let a = candidate.value();
    let b = comparator.value();
    if a.coordinate() != b.coordinate()
        || a.frozen != frozen.digest()
        || b.frozen != frozen.digest()
    {
        return Err(invalid(
            218,
            "terminal.pair.value",
            "recomputed episode values use different frozen coordinates",
        ));
    }
    let mut arithmetic = WorkBudget::new(work_limit)?;
    let rows = a.operating().cash().lines().len()
        + b.operating().cash().lines().len()
        + a.provisions().len()
        + b.provisions().len()
        + frozen.stands().len()
        + candidate_request.environment.obligations().len()
        + comparator_request.environment.obligations().len();
    meter.step_solver_iters(rows as u64)?;
    let candidate_duties = group_obligations(candidate_request.environment.obligations());
    let comparator_duties = group_obligations(comparator_request.environment.obligations());
    let mut lower = Vec::new();
    for line in a.operating().cash().lines() {
        append_signed(&mut lower, &line.cash, false);
    }
    for line in b.operating().cash().lines() {
        append_signed(&mut lower, &line.cash, true);
    }
    for provision in a.provisions() {
        append_signed(
            &mut lower,
            &DatedCash {
                amount: provision.amount.clone(),
                settlement_at: provision.due_at,
            },
            true,
        );
    }
    for provision in b.provisions() {
        append_signed(
            &mut lower,
            &DatedCash {
                amount: provision.amount.clone(),
                settlement_at: provision.due_at,
            },
            false,
        );
    }
    let mut upper = lower.clone();
    let at = a.operating().terminal_inventory().at;
    let mut stands = Vec::with_capacity(frozen.stands().len());
    for ((a, b), rule) in a.stands().iter().zip(b.stands()).zip(frozen.stands()) {
        meter.checkpoint()?;
        let candidate_handoff = record::handoff(
            candidate_request,
            rule,
            conditions,
            candidate_duties.get(&rule.list).map_or(&[], Vec::as_slice),
            &mut meter,
        )?;
        let comparator_handoff = record::handoff(
            comparator_request,
            rule,
            conditions,
            comparator_duties.get(&rule.list).map_or(&[], Vec::as_slice),
            &mut meter,
        )?;
        let pair = a
            .query
            .as_ref()
            .and_then(|q| q.bounds())
            .zip(b.query.as_ref().and_then(|q| q.bounds()));
        let (method, deduction) = match pair {
            None => (PairedStandMethod::MissingBounds, None),
            Some((a, b)) if candidate_handoff == comparator_handoff => {
                if a != b {
                    return Err(invalid(
                        218,
                        "terminal.pair.cancellation",
                        "identical handoff and table produced different bounds",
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
                    append_signed(
                        flows,
                        &DatedCash {
                            amount: own.clone(),
                            settlement_at: at,
                        },
                        false,
                    );
                    append_signed(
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
    let contrast = if a.total().is_some() && b.total().is_some() {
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
    let mut report = PairedEpisodeValue {
        rules_digest: candidate.requirements().map(rules_digest).transpose()?,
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

pub(super) fn group_obligations(
    obligations: &[PlantByObligation],
) -> BTreeMap<TreeListKey, Vec<&PlantByObligation>> {
    let mut map = BTreeMap::<TreeListKey, Vec<&PlantByObligation>>::new();
    for duty in obligations {
        map.entry(duty.list.clone()).or_default().push(duty);
    }
    map
}

/// Preserve the full i128 monetary domain while reversing a comparator leg.
/// +2^127 is represented by two same-date legs, which the core kernel groups
/// in wide integers before discounting; no intermediate display rounding occurs.
pub(super) fn append_signed(into: &mut Vec<DatedCash>, flow: &DatedCash, reverse: bool) {
    let mut row = flow.clone();
    if reverse && row.amount.mantissa == i128::MIN {
        row.amount.mantissa = i128::MAX;
        into.push(row.clone());
        row.amount.mantissa = 1;
    } else if reverse {
        row.amount.mantissa = -row.amount.mantissa;
    }
    into.push(row);
}

/// Share the exact packed-state, management, duty and commercial identity with
/// comparisons whose final handoff follows an actual reference continuation.
pub(super) fn handoff<S: Clone>(
    request: &OperatingCashRequest<'_, S>,
    rule: &StandContinuation,
    conditions: Digest32,
    obligations: &[&PlantByObligation],
    meter: &mut WorkMeter<'_>,
) -> Result<Digest32, TerminalError> {
    record::handoff(request, rule, conditions, obligations, meter)
}

#[allow(clippy::too_many_arguments)]
pub fn replay_paired_episode_value<C: Clone, B: Clone>(
    ctl: &KernelCtl<'_>,
    recorded: &[u8],
    candidate: &OperatingCashRequest<'_, C>,
    comparator: &OperatingCashRequest<'_, B>,
    frozen: &FrozenEpisodeValuation,
    bases: &MoneyBasisBook,
    scales: &FaUnitScales,
    quantities: &UnitRegistry,
    work_limit: u64,
) -> Result<PairedEpisodeValue, TerminalError> {
    if recorded.len() > MAX_PAIRED_VALUE_RECORD_BYTES {
        return Err(invalid(
            624,
            "terminal.pair.replay",
            "paired record exceeds ceiling",
        ));
    }
    let report = evaluate_paired_episode_value(
        ctl, candidate, comparator, frozen, bases, scales, quantities, work_limit,
    )?;
    if recorded != report.p8_bytes() {
        return Err(invalid(
            218,
            "terminal.pair.replay",
            "paired value replay differs",
        ));
    }
    Ok(report)
}

#[allow(clippy::too_many_arguments)]
pub fn replay_guarded_paired_episode_value<C: Clone, B: Clone>(
    ctl: &KernelCtl<'_>,
    recorded: &[u8],
    candidate: &OperatingCashRequest<'_, C>,
    comparator: &OperatingCashRequest<'_, B>,
    frozen: &FrozenEpisodeValuation,
    candidate_history: PairedRequirementHistory<'_>,
    comparator_history: PairedRequirementHistory<'_>,
    bases: &MoneyBasisBook,
    scales: &FaUnitScales,
    quantities: &UnitRegistry,
    work_limit: u64,
) -> Result<PairedEpisodeValue, TerminalError> {
    if recorded.len() > MAX_PAIRED_VALUE_RECORD_BYTES {
        return Err(invalid(
            624,
            "terminal.pair.replay",
            "paired record exceeds ceiling",
        ));
    }
    let report = evaluate_guarded_paired_episode_value(
        ctl,
        candidate,
        comparator,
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
            "terminal.pair.replay",
            "guarded paired value replay differs",
        ));
    }
    Ok(report)
}
