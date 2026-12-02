//! Execute a finite harvest policy on a supplied, fully observed price path.
//!
//! Decisions use the current cell of the supplied finite law, never a future
//! realization. The fixed benchmark is chosen at the opening state. Calendar
//! dates must reproduce the solver's annual periods under its own day count.
//! The resulting cash and continuation are exact; monetary DCF export is a
//! separate operation whose quantization effect is reported explicitly.

use super::{
    Carry, FiniteHarvestTiming, FiniteHarvestTimingRequest, MarketContext, NotCalibrated,
    TimingDecision, ValuationError, WideFrac, WorkBudget, admit_basis, bounded_record, cash,
    finite_harvest_timing, fraction,
};
use crate::value::{
    ExactCashValue,
    dcf::{
        CarryTreatment, CashLine, CashPurpose, CashSet, CashTag, DcfBasis, DcfError, DcfRequest,
        DcfValuation, TerminalMark, ValueSource, discounted_cash_flow,
    },
    evidence, record,
};
use fforest_core::{
    canonical::{self, Canonical, Value, obj},
    ids::{ContinuationDigest, Digest32, RightsBundleRef, ScenarioDrawId, WorldKind},
    money::{
        DatedCash, DiscountBounds, Money, MoneyRoundingRecord, RateClaim, Rounding, RoundingRule,
    },
    refusal,
    time::{ForestTime, YearFraction},
    units::EvidenceClass,
};
use std::collections::BTreeMap;

/// A current-state observation at the instant of decision and cash settlement.
/// Its source must already be available. This is supplied scenario evidence,
/// not an authenticated observation, a hidden-state release, or a price sample
/// projected onto a finite grid.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HarvestPathPoint {
    pub age: u16,
    pub state: Digest32,
    pub at: ForestTime,
    pub available_at: ForestTime,
    pub source: ValueSource,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DecisionTieBreak {
    Cut,
    Hold,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FixedAgeTieBreak {
    Earliest,
    Latest,
}

pub struct HarvestPathRequest<'a> {
    pub timing: &'a FiniteHarvestTimingRequest<'a>,
    /// Exactly one point per age, in chronological order, including all points
    /// after either policy cuts. All transitions are checked before any result.
    pub path: &'a [HarvestPathPoint],
    pub draw: ScenarioDrawId,
    /// The complete policy, yields, rate and continuation were supplied by this
    /// date. A policy learned after the opening decision is not admissible.
    pub policy_available_at: ForestTime,
    pub decision_tie: DecisionTieBreak,
    pub fixed_age_tie: FixedAgeTieBreak,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HarvestAction {
    Cut,
    Hold,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HarvestCashKind {
    Harvest,
    Carry,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HarvestPathDecision {
    age: u16,
    state: Digest32,
    at: ForestTime,
    action: HarvestAction,
    optimal_decision: TimingDecision,
}
impl HarvestPathDecision {
    pub fn age(&self) -> u16 {
        self.age
    }
    pub fn state(&self) -> Digest32 {
        self.state
    }
    pub fn at(&self) -> ForestTime {
        self.at
    }
    pub fn action(&self) -> HarvestAction {
        self.action
    }
    /// The finite law's recommendation, also retained for a fixed-age action.
    pub fn optimal_decision(&self) -> TimingDecision {
        self.optimal_decision
    }
}

/// Signed exact major-currency cash on the retained support and denominator.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExactHarvestCash {
    at: ForestTime,
    kind: HarvestCashKind,
    amount: ExactCashValue,
}
impl ExactHarvestCash {
    pub fn at(&self) -> ForestTime {
        self.at
    }
    pub fn kind(&self) -> HarvestCashKind {
        self.kind
    }
    pub fn amount(&self) -> &ExactCashValue {
        &self.amount
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HarvestPathOutcome {
    harvest_age: u16,
    harvest_at: ForestTime,
    decisions: Vec<HarvestPathDecision>,
    cash: Vec<ExactHarvestCash>,
    continuation: ExactCashValue,
    operating_pv: ExactCashValue,
    continuation_pv: ExactCashValue,
    total_pv: ExactCashValue,
}
impl HarvestPathOutcome {
    pub fn harvest_age(&self) -> u16 {
        self.harvest_age
    }
    pub fn harvest_at(&self) -> ForestTime {
        self.harvest_at
    }
    pub fn decisions(&self) -> &[HarvestPathDecision] {
        &self.decisions
    }
    pub fn cash(&self) -> &[ExactHarvestCash] {
        &self.cash
    }
    /// Bare land at harvest, included once. It is a mark, not sale proceeds.
    pub fn continuation(&self) -> &ExactCashValue {
        &self.continuation
    }
    pub fn operating_pv(&self) -> &ExactCashValue {
        &self.operating_pv
    }
    pub fn continuation_pv(&self) -> &ExactCashValue {
        &self.continuation_pv
    }
    pub fn total_pv(&self) -> &ExactCashValue {
        &self.total_pv
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HarvestPolicyKind {
    Adaptive,
    FixedAge,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HarvestPathComparison {
    timing: FiniteHarvestTiming,
    adaptive: HarvestPathOutcome,
    fixed: HarvestPathOutcome,
    realized_gain: ExactCashValue,
    expected_adaptive: ExactCashValue,
    expected_fixed: ExactCashValue,
    expected_gain: ExactCashValue,
    path_probability: WideFrac,
    draw: ScenarioDrawId,
    rate: RateClaim,
    policy_available_at: ForestTime,
    available_at: ForestTime,
    rate_source: ValueSource,
    carry: CarryTreatment,
    evidence: EvidenceClass,
    input_bytes: Vec<u8>,
    inputs: Digest32,
    work_used: u64,
}
impl HarvestPathComparison {
    pub fn timing(&self) -> &FiniteHarvestTiming {
        &self.timing
    }
    pub fn adaptive(&self) -> &HarvestPathOutcome {
        &self.adaptive
    }
    pub fn fixed(&self) -> &HarvestPathOutcome {
        &self.fixed
    }
    /// Realized adaptive minus the ex ante fixed benchmark. It can be negative.
    pub fn realized_gain(&self) -> &ExactCashValue {
        &self.realized_gain
    }
    pub fn expected_adaptive(&self) -> &ExactCashValue {
        &self.expected_adaptive
    }
    pub fn expected_fixed(&self) -> &ExactCashValue {
        &self.expected_fixed
    }
    /// Conditional on the opening observation, under the entire supplied law.
    pub fn expected_gain(&self) -> &ExactCashValue {
        &self.expected_gain
    }
    /// Probability of the complete path conditional on its opening state.
    pub fn path_probability(&self) -> &WideFrac {
        &self.path_probability
    }
    pub fn draw(&self) -> ScenarioDrawId {
        self.draw
    }
    /// Conservative availability of the complete author-side replay record,
    /// including path observations after either policy has stopped.
    pub fn available_at(&self) -> ForestTime {
        self.available_at
    }
    pub fn calibration(&self) -> NotCalibrated {
        NotCalibrated
    }
    pub fn evidence(&self) -> &EvidenceClass {
        &self.evidence
    }
    pub fn inputs(&self) -> Digest32 {
        self.inputs
    }
    pub fn inputs_p8(&self) -> &[u8] {
        &self.input_bytes
    }
    pub fn work_used(&self) -> u64 {
        self.work_used
    }

    pub fn p8_bytes(&self) -> Result<Vec<u8>, ValuationError> {
        bounded_record(obj([
            ("method", Value::str("finite-harvest-path-replay-v1")),
            (
                "scope",
                Value::str(
                    "supplied finite law and path; no continuous-price or confirmation certificate",
                ),
            ),
            ("calibration", Value::str("NotCalibrated")),
            ("inputs", self.inputs.to_value()),
            ("input_data", canonical::decode(&self.input_bytes)?),
            ("adaptive", outcome_value(&self.adaptive)),
            ("fixed_age", outcome_value(&self.fixed)),
            ("realized_gain", record::exact_cash(&self.realized_gain)),
            (
                "expected_adaptive",
                record::exact_cash(&self.expected_adaptive),
            ),
            ("expected_fixed", record::exact_cash(&self.expected_fixed)),
            ("expected_gain", record::exact_cash(&self.expected_gain)),
            ("path_probability", fraction(&self.path_probability)),
            ("available_at", self.available_at.to_value()),
            ("evidence", self.evidence.to_value()),
            ("work_used", self.work_used.to_value()),
        ]))
    }

    pub fn digest(&self) -> Result<Digest32, ValuationError> {
        Ok(Digest32::derive(
            "fforest-market/value/harvest-path-result-v1",
            &self.p8_bytes()?,
        ))
    }
}

/// Solve once, select the strongest fixed-age benchmark at the opening state,
/// and execute both policies on the same complete path. All path points must
/// be supplied even when harvesting occurs early; impossible later transitions
/// and unavailable observations are refused before returning either outcome.
pub fn evaluate_harvest_path(
    request: &HarvestPathRequest<'_>,
    context: &MarketContext<'_>,
    work_limit: u64,
) -> Result<HarvestPathComparison, ValuationError> {
    if request.path.is_empty() || request.path.len() != request.timing.years.len() {
        return Err(error(
            110,
            "path",
            "supply exactly one observation for every policy age",
        ));
    }
    if request.path.len() > super::MAX_TIMING_YEARS {
        return Err(error(
            242,
            "path",
            "path exceeds the finite timing age bound",
        ));
    }
    let timing = finite_harvest_timing(request.timing, context, work_limit)?;
    let mut work = WorkBudget::new(work_limit - timing.work_used())?;
    let basis = admit_basis(
        request.timing.basis,
        &request.timing.states[0].price,
        context,
        &mut work,
    )?;
    let rate = request.timing.basis.rate;
    let opening = &request.path[0];
    if opening.at != rate.valuation_at || request.policy_available_at > opening.at {
        return Err(error(
            108,
            "opening",
            "policy must be available by the opening valuation and decision date",
        ));
    }
    let mut years: Vec<_> = request.timing.years.iter().map(|year| year.age).collect();
    years.sort();
    let arcs: BTreeMap<_, _> = request
        .timing
        .transitions
        .iter()
        .map(|arc| ((arc.from, arc.to), arc.probability))
        .collect();
    let mut probability = WideFrac::integer(1);
    let mut class = timing.evidence().clone();
    let mut available_at = request.policy_available_at;
    let mut factors = Vec::with_capacity(request.path.len());
    let mut factor = WideFrac::integer(1);
    for (index, point) in request.path.iter().enumerate() {
        if point.age != years[index] || timing.cell(point.age, point.state).is_none() {
            return Err(error(
                218,
                "state",
                "path age or state is not in the complete ordered policy table",
            ));
        }
        if point.available_at > point.at {
            return Err(error(
                108,
                "observation",
                "current price state is not available at its decision",
            ));
        }
        let elapsed = rate
            .day_count
            .year_fraction(opening.at, point.at)
            .map_err(|e| error(110, "date", e.to_string()))?;
        if elapsed.num() != index as i128 || elapsed.den() != 1 {
            return Err(error(
                110,
                "date",
                "dates must equal the solver's integer annual periods under the rate day count",
            ));
        }
        if index > 0 {
            let previous = &request.path[index - 1];
            let step = rate
                .day_count
                .year_fraction(previous.at, point.at)
                .map_err(|e| error(110, "date", e.to_string()))?;
            if point.at <= previous.at || step != YearFraction::ONE {
                return Err(error(
                    110,
                    "date",
                    "each decision interval must advance by exactly one discount year",
                ));
            }
            let p = arcs.get(&(previous.state, point.state)).ok_or_else(|| {
                error(
                    218,
                    "transition",
                    "path contains an impossible zero-probability transition",
                )
            })?;
            probability = probability.mul(&WideFrac::from_ratio(*p), &mut work)?;
            factor = factor.mul(&basis.beta, &mut work)?;
        }
        canonical::to_bytes(&point.source.class)?;
        class = evidence::meet(&class, &point.source.class);
        available_at = available_at.max(point.available_at);
        factors.push(factor.clone());
    }
    let fixed_choice = timing
        .fixed_age_choices()
        .iter()
        .find(|choice| choice.state() == opening.state)
        .ok_or_else(|| error(218, "opening", "opening state has no fixed-age comparison"))?;
    let fixed_age = match request.fixed_age_tie {
        FixedAgeTieBreak::Earliest => fixed_choice.best_ages()[0],
        FixedAgeTieBreak::Latest => *fixed_choice
            .best_ages()
            .last()
            .expect("solver retains a best age"),
    };
    let expected_adaptive = timing
        .cell(opening.age, opening.state)
        .expect("checked")
        .value()
        .clone();
    let expected_fixed = fixed_choice.value().clone();
    let expected_gain = fixed_choice.timing_gain().clone();
    let carry = match request.timing.basis.carry {
        Carry::Included { .. } => CarryTreatment::Included,
        Carry::Excluded => CarryTreatment::Excluded,
    };
    let execute = |fixed_age: Option<u16>,
                   work: &mut WorkBudget|
     -> Result<HarvestPathOutcome, ValuationError> {
        let mut decisions = Vec::new();
        let mut flows = Vec::new();
        let mut operating = WideFrac::integer(0);
        for (index, point) in request.path.iter().enumerate() {
            let cell = timing
                .cell(point.age, point.state)
                .expect("all path cells checked");
            let cut = match fixed_age {
                Some(age) => point.age == age,
                None => match cell.decision() {
                    TimingDecision::Cut | TimingDecision::ForcedCut => true,
                    TimingDecision::Hold => false,
                    TimingDecision::Either => request.decision_tie == DecisionTieBreak::Cut,
                },
            };
            decisions.push(HarvestPathDecision {
                age: point.age,
                state: point.state,
                at: point.at,
                action: if cut {
                    HarvestAction::Cut
                } else {
                    HarvestAction::Hold
                },
                optimal_decision: cell.decision(),
            });
            if cut {
                let harvest = cell.cut().fraction().sub(&basis.bare, work)?;
                operating = operating.add(&harvest.mul(&factors[index], work)?, work)?;
                flows.push(ExactHarvestCash {
                    at: point.at,
                    kind: HarvestCashKind::Harvest,
                    amount: cash(&basis.template, harvest),
                });
                let continuation_pv = basis.bare.mul(&factors[index], work)?;
                let total = operating.add(&continuation_pv, work)?;
                return Ok(HarvestPathOutcome {
                    harvest_age: point.age,
                    harvest_at: point.at,
                    decisions,
                    cash: flows,
                    continuation: cash(&basis.template, basis.bare.clone()),
                    operating_pv: cash(&basis.template, operating),
                    continuation_pv: cash(&basis.template, continuation_pv),
                    total_pv: cash(&basis.template, total),
                });
            }
            if index + 1 == request.path.len() {
                return Err(error(
                    101,
                    "terminal",
                    "policy did not cut by the mandatory terminal age",
                ));
            }
            if carry == CarryTreatment::Included {
                let amount = basis.carry.negated();
                operating = operating.add(&amount.mul(&factors[index + 1], work)?, work)?;
                flows.push(ExactHarvestCash {
                    at: request.path[index + 1].at,
                    kind: HarvestCashKind::Carry,
                    amount: cash(&basis.template, amount),
                });
            }
        }
        Err(error(101, "terminal", "empty admitted path"))
    };
    let adaptive = execute(None, &mut work)?;
    let fixed = execute(Some(fixed_age), &mut work)?;
    let realized_gain = cash(
        &basis.template,
        adaptive
            .total_pv
            .fraction()
            .sub(fixed.total_pv.fraction(), &mut work)?,
    );
    let input_bytes = bounded_record(obj([
        ("method", Value::str("finite-harvest-path-replay-v1")),
        ("policy_inputs", timing.inputs().to_value()),
        ("policy_input_data", canonical::decode(timing.inputs_p8())?),
        ("policy_result", timing.digest()?.to_value()),
        (
            "policy_available_at",
            request.policy_available_at.to_value(),
        ),
        ("draw", request.draw.to_value()),
        (
            "decision_tie",
            Value::str(match request.decision_tie {
                DecisionTieBreak::Cut => "Cut",
                DecisionTieBreak::Hold => "Hold",
            }),
        ),
        (
            "fixed_age_tie",
            Value::str(match request.fixed_age_tie {
                FixedAgeTieBreak::Earliest => "Earliest",
                FixedAgeTieBreak::Latest => "Latest",
            }),
        ),
        ("fixed_age", fixed_age.to_value()),
        (
            "path",
            Value::Array(request.path.iter().map(point_value).collect()),
        ),
    ]))?;
    let work_used = timing.work_used() + work.used();
    let inputs = Digest32::derive("fforest-market/value/harvest-path-inputs-v1", &input_bytes);
    Ok(HarvestPathComparison {
        timing,
        adaptive,
        fixed,
        realized_gain,
        expected_adaptive,
        expected_fixed,
        expected_gain,
        path_probability: probability,
        draw: request.draw,
        rate: rate.clone(),
        policy_available_at: request.policy_available_at,
        available_at,
        rate_source: ValueSource {
            reference: request.timing.basis.provenance.rate,
            class: request.timing.basis.provenance.rate_class.clone(),
        },
        carry,
        evidence: class,
        input_bytes,
        inputs,
        work_used,
    })
}

/// Additional accounting scope for a monetary DCF export. The supplied
/// continuation identity and rights are not credentials for confirmation or
/// a legal title opinion. A per-acre result retains that exact denominator.
pub struct HarvestDcfRequest<'a> {
    pub world: WorldKind,
    pub rights: &'a [RightsBundleRef],
    pub continuation: ContinuationDigest,
    pub as_known_at: ForestTime,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HarvestDcfExport {
    cash: CashSet,
    terminal: TerminalMark,
    rounding_records: Vec<MoneyRoundingRecord>,
    valuation: DcfValuation,
    quantization_delta: ExactCashValue,
    bytes: Vec<u8>,
    digest: Digest32,
    work_used: u64,
}
impl HarvestDcfExport {
    pub fn cash(&self) -> &CashSet {
        &self.cash
    }
    pub fn terminal(&self) -> &TerminalMark {
        &self.terminal
    }
    /// One record per cash row, then one for the bare-land mark.
    pub fn rounding_records(&self) -> &[MoneyRoundingRecord] {
        &self.rounding_records
    }
    pub fn valuation(&self) -> &DcfValuation {
        &self.valuation
    }
    /// Exact DCF of the exported cash/mark minus the unrounded policy path PV.
    /// Display rounding of the final DCF is not included in this difference.
    pub fn quantization_delta(&self) -> &ExactCashValue {
        &self.quantization_delta
    }
    pub fn p8_bytes(&self) -> &[u8] {
        &self.bytes
    }
    pub fn digest(&self) -> Digest32 {
        self.digest
    }
    pub fn work_used(&self) -> u64 {
        self.work_used
    }
}

impl HarvestPathComparison {
    /// Export dated integer Money, then invoke the existing DCF kernel. This
    /// separate boundary rounds cash legs and the LEV mark explicitly, retains
    /// every rounding record, and reports their exact discounted effect. The
    /// original policy decisions and exact path value are never overwritten.
    pub fn to_dcf(
        &self,
        policy: HarvestPolicyKind,
        request: &HarvestDcfRequest<'_>,
        rounding: &Rounding,
        context: &MarketContext<'_>,
        work_limit: u64,
    ) -> Result<HarvestDcfExport, DcfError> {
        let outcome = match policy {
            HarvestPolicyKind::Adaptive => &self.adaptive,
            HarvestPolicyKind::FixedAge => &self.fixed,
        };
        let template = &outcome.total_pv;
        if request.rights.len() > crate::value::dcf::MAX_DCF_ROWS {
            return Err(error(
                242,
                "export.rights",
                "declared accounting scopes exceed the DCF row bound",
            )
            .into());
        }
        if context.currency_units.scale(template.unit())? != template.scale() {
            return Err(error(115, "export.scale", "admitted currency scale changed").into());
        }
        if rounding.rule != RoundingRule::HalfEven {
            return Err(error(
                121,
                "export.rounding",
                "path monetary export requires HalfEven",
            )
            .into());
        }
        if let Some(per) = &template.cash_basis().per {
            let current = context
                .quantities
                .bind_exact(per.quantity().value(), per.quantity().bases().clone())
                .map_err(|e| error(109, "export.cash_per", e.to_string()))?;
            if &current != per.quantity() {
                return Err(error(
                    109,
                    "export.cash_per",
                    "cash denominator definition changed",
                )
                .into());
            }
        }
        let mut work = WorkBudget::new(work_limit)?;
        let mut rounding_records = Vec::new();
        let mut export_amount = |amount: &ExactCashValue| -> Result<Money, DcfError> {
            let (money, record) = Money::from_fraction(
                amount.fraction(),
                amount.unit().clone(),
                amount.basis(),
                Some(rounding),
                context.money_bases,
                context.currency_units,
                &mut work,
            )?;
            rounding_records.push(record);
            Ok(money)
        };
        let source = ValueSource {
            reference: fforest_core::ids::EvidenceRef {
                digest: self.digest()?,
            },
            class: self.evidence.clone(),
        };
        let mut lines = Vec::with_capacity(outcome.cash.len() + 1);
        for flow in &outcome.cash {
            lines.push(CashLine {
                cash: DatedCash {
                    amount: export_amount(&flow.amount)?,
                    settlement_at: flow.at,
                },
                available_at: self.available_at,
                source: source.clone(),
                tag: CashTag::Scenario { draw: self.draw },
                purpose: match flow.kind {
                    HarvestCashKind::Harvest => CashPurpose::Operating,
                    HarvestCashKind::Carry => CashPurpose::Carry,
                },
            });
        }
        // Immediate cutting has no held interval. DCF's Included convention
        // still requires a dated explicit zero, rather than an inferred cost.
        if self.carry == CarryTreatment::Included
            && !outcome
                .cash
                .iter()
                .any(|flow| flow.kind == HarvestCashKind::Carry)
        {
            lines.push(CashLine {
                cash: DatedCash {
                    amount: export_amount(&cash(template, WideFrac::integer(0)))?,
                    settlement_at: self.rate.valuation_at,
                },
                available_at: self.available_at,
                source: source.clone(),
                tag: CashTag::Scenario { draw: self.draw },
                purpose: CashPurpose::Carry,
            });
        }
        let terminal = TerminalMark {
            rights: request.rights.to_vec(),
            at: outcome.harvest_at,
            amount: export_amount(&outcome.continuation)?,
            continuation: request.continuation,
            draw: Some(self.draw),
            carry: self.carry,
            available_at: self.available_at,
            source,
        };
        let cash_set = CashSet::supplied(
            DcfBasis {
                world: request.world.clone(),
                cash: template.cash_basis().clone(),
                unit: template.unit().clone(),
                money: template.basis(),
            },
            lines,
        );
        let valuation = discounted_cash_flow(
            &DcfRequest {
                cash: &cash_set,
                rights: request.rights,
                terminal: std::slice::from_ref(&terminal),
                carry: self.carry,
                rate: &self.rate,
                rate_source: &self.rate_source,
                rate_available_at: self.policy_available_at,
                horizon_end: outcome.harvest_at,
                as_known_at: request.as_known_at,
                require_complete: true,
            },
            context.money_bases,
            context.currency_units,
            rounding,
            work_limit - work.used(),
        )?;
        let before_reconcile = work.used() + valuation.work_used();
        let mut reconcile = WorkBudget::new(work_limit - before_reconcile)?;
        let DiscountBounds::Exact(bytes) = &valuation.total().record.bounds else {
            return Err(error(
                101,
                "export.identity",
                "integer annual path unexpectedly produced an inexact DCF",
            )
            .into());
        };
        let exported_pv = WideFrac::from_bytes(bytes, &mut reconcile)?;
        let delta = exported_pv.sub(outcome.total_pv.fraction(), &mut reconcile)?;
        let quantization_delta = cash(template, delta);
        let work_used = before_reconcile + reconcile.used();
        let bytes = bounded_record(obj([
            ("method", Value::str("finite-harvest-path-dcf-export-v1")),
            ("calibration", Value::str("NotCalibrated")),
            ("path_result", self.digest()?.to_value()),
            (
                "policy",
                Value::str(match policy {
                    HarvestPolicyKind::Adaptive => "Adaptive",
                    HarvestPolicyKind::FixedAge => "FixedAge",
                }),
            ),
            ("exact_path_pv", record::exact_cash(&outcome.total_pv)),
            ("rounding_records", rounding_records.to_value()),
            ("dcf", canonical::decode(valuation.p8_bytes())?),
            (
                "quantization_delta",
                record::exact_cash(&quantization_delta),
            ),
            ("work_used", work_used.to_value()),
        ]))?;
        let digest = Digest32::derive("fforest-market/value/harvest-path-dcf-export-v1", &bytes);
        Ok(HarvestDcfExport {
            cash: cash_set,
            terminal,
            rounding_records,
            valuation,
            quantization_delta,
            bytes,
            digest,
            work_used,
        })
    }
}

fn point_value(point: &HarvestPathPoint) -> Value {
    obj([
        ("age", point.age.to_value()),
        ("state", point.state.to_value()),
        ("at", point.at.to_value()),
        ("available_at", point.available_at.to_value()),
        ("source", point.source.reference.digest.to_value()),
        ("evidence", point.source.class.to_value()),
    ])
}

fn outcome_value(outcome: &HarvestPathOutcome) -> Value {
    obj([
        ("harvest_age", outcome.harvest_age.to_value()),
        ("harvest_at", outcome.harvest_at.to_value()),
        (
            "decisions",
            Value::Array(
                outcome
                    .decisions
                    .iter()
                    .map(|decision| {
                        obj([
                            ("age", decision.age.to_value()),
                            ("state", decision.state.to_value()),
                            ("at", decision.at.to_value()),
                            (
                                "action",
                                Value::str(match decision.action {
                                    HarvestAction::Cut => "Cut",
                                    HarvestAction::Hold => "Hold",
                                }),
                            ),
                            ("optimal_decision", decision.optimal_decision.value()),
                        ])
                    })
                    .collect(),
            ),
        ),
        (
            "cash",
            Value::Array(
                outcome
                    .cash
                    .iter()
                    .map(|flow| {
                        obj([
                            ("at", flow.at.to_value()),
                            (
                                "kind",
                                Value::str(match flow.kind {
                                    HarvestCashKind::Harvest => "Harvest",
                                    HarvestCashKind::Carry => "Carry",
                                }),
                            ),
                            ("amount", record::exact_cash(&flow.amount)),
                        ])
                    })
                    .collect(),
            ),
        ),
        (
            "continuation_at_harvest",
            record::exact_cash(&outcome.continuation),
        ),
        ("operating_pv", record::exact_cash(&outcome.operating_pv)),
        (
            "continuation_pv",
            record::exact_cash(&outcome.continuation_pv),
        ),
        ("total_pv", record::exact_cash(&outcome.total_pv)),
    ])
}

fn error(code: u16, field: &str, detail: impl Into<String>) -> ValuationError {
    ValuationError::new(
        refusal::code(code),
        &format!("value.timing.path.{field}"),
        detail,
    )
}
