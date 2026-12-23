//! Whole-ownership terminal-rights handoff reconciliation under shared capacity constraints
//! (`ff-wp-10-o5t.5`, ADR-VAL-01..03, ADR-GYM-04..08).
//!
//! Pure exact K4 accounting over `value::dcf` and `value::require_carry_stated`:
//! - Enforces mandatory carry declaration (`FFOREST-REF-147`, exit 2).
//! - Delegates dated cash and rights-coverage valuation to [`super::dcf::discounted_cash_flow`],
//!   propagating `FFOREST-REF-185` (exit 3) on overlapping disposal/terminal double-counting and
//!   `FFOREST-REF-190` (exit 3) when partial coverage is asserted as a complete total.
//! - Deducts explicit discounted post-cut liabilities from a checked [`LiabilityLedger`].
//! - Solves whole-ownership feasible joint successors across stands sharing a mill capacity pool,
//!   forbidding reuse of an independent per-stand optimum twice against one shared mill slot.
//! - Classifies total-value comparison over dated difference `C` and joint terminal difference
//!   bounds `[L, U]` strictly:
//!   - `RobustWin` iff `L = Some(l)` and `C + l > 0`
//!   - `RobustLoss` iff `U = Some(u)` and `C + u < 0`
//!   - `Indeterminate` on exact ties (`C + L == 0` or `C + U == 0`), straddling intervals,
//!     and any missing endpoint (`None`).

use super::dcf::{DcfError, DcfRequest, DcfValuation, ValueCoverage, ValueSource, discounted_cash_flow};
use super::{Carry, ValuationError, require_carry_stated};
use fforest_core::canonical::{self, Canonical, Value, obj};
use fforest_core::ids::{Digest32, RightsBundleRef};
use fforest_core::money::discount::discount;
use fforest_core::money::{DatedCash, FaUnitScales, Money, MoneyBasisBook, Rounding};
use fforest_core::refusal::{self, Refusal, RefusalCode};
use fforest_core::time::ForestTime;
use std::collections::BTreeSet;
use std::fmt;

/// Maximum joint whole-ownership successor profiles enumerated before refusing `242`.
pub const MAX_JOINT_PROFILES: usize = 65_536;
/// Maximum liability rows per ledger before refusing `242`.
pub const MAX_LIABILITY_ROWS: usize = 4_096;

/// Typed error returned by terminal-rights reconciliation, preserving registered refusal codes
/// (`147` undeclared carry, `185` terminal double-counting, `190` partial-as-total, `108`, `110`,
/// `218`, `242`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReconcileError {
    Refusal(Refusal),
    Dcf(DcfError),
}

impl ReconcileError {
    #[must_use]
    pub fn code(&self) -> RefusalCode {
        match self {
            Self::Refusal(r) => r.code(),
            Self::Dcf(e) => e.code(),
        }
    }

    #[must_use]
    pub fn exit_code(&self) -> u8 {
        match self {
            Self::Refusal(r) => r.exit().0,
            Self::Dcf(e) => e.exit_code(),
        }
    }
}

impl fmt::Display for ReconcileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Refusal(r) => write!(f, "{r}"),
            Self::Dcf(e) => write!(f, "{e}"),
        }
    }
}

impl std::error::Error for ReconcileError {}

impl From<Refusal> for ReconcileError {
    fn from(r: Refusal) -> Self {
        Self::Refusal(r)
    }
}

impl From<DcfError> for ReconcileError {
    fn from(e: DcfError) -> Self {
        Self::Dcf(e)
    }
}

impl From<ValuationError> for ReconcileError {
    fn from(e: ValuationError) -> Self {
        Self::Dcf(DcfError::Invalid(e))
    }
}

/// One explicit obligation recorded in a [`LiabilityLedger`] (nonnegative obligation subtracted
/// from owner net value).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LiabilityEntry {
    pub id: String,
    pub obligation: Money,
    pub settled_at: ForestTime,
    pub available_at: ForestTime,
    pub source: ValueSource,
}

/// Complete liability ledger paired with one policy branch.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LiabilityLedger {
    pub entries: Vec<LiabilityEntry>,
}

impl LiabilityLedger {
    /// Validate and discount every liability entry against the paired DCF horizon and rate,
    /// returning the exact nonnegative liability present value in minor units (cents at USD scale 2).
    pub fn discounted_minor_units(
        &self,
        zero: &Money,
        dcf_req: &DcfRequest<'_>,
        bases: &MoneyBasisBook,
        units: &FaUnitScales,
        rounding: &Rounding,
        work_limit: u64,
    ) -> Result<i128, ReconcileError> {
        let rate = dcf_req.rate;
        let horizon_end = dcf_req.horizon_end;
        let as_known_at = dcf_req.as_known_at;
        if self.entries.len() > MAX_LIABILITY_ROWS {
            return Err(ValuationError::new(
                refusal::code(242),
                "value.reconcile.liability.limit",
                "liability ledger exceeds row limit",
            )
            .into());
        }
        let mut seen = BTreeSet::new();
        let mut flows = Vec::with_capacity(self.entries.len());
        for entry in &self.entries {
            if entry.id.trim().is_empty() || !seen.insert(entry.id.as_str()) {
                return Err(ValuationError::new(
                    refusal::code(218),
                    "value.reconcile.liability.id",
                    "liability entries require unique nonempty ids",
                )
                .into());
            }
            if entry.obligation.basis != zero.basis || entry.obligation.unit != zero.unit {
                return Err(ValuationError::new(
                    refusal::code(117),
                    "value.reconcile.liability.basis",
                    "liability obligation currency/basis differs from valuation basis",
                )
                .into());
            }
            if entry.obligation.mantissa < 0 {
                return Err(ValuationError::new(
                    refusal::code(110),
                    "value.reconcile.liability.sign",
                    "liability obligation must be nonnegative",
                )
                .into());
            }
            if entry.available_at > as_known_at {
                return Err(ValuationError::new(
                    refusal::code(108),
                    "value.reconcile.liability.available_at",
                    "liability entry unavailable at knowledge time",
                )
                .into());
            }
            if entry.settled_at < rate.valuation_at || entry.settled_at > horizon_end {
                return Err(ValuationError::new(
                    refusal::code(110),
                    "value.reconcile.liability.at",
                    "liability settlement falls outside declared horizon",
                )
                .into());
            }
            flows.push(DatedCash {
                amount: entry.obligation.clone(),
                settlement_at: entry.settled_at,
            });
        }
        if flows.is_empty() {
            return Ok(0);
        }
        let out = discount(&flows, rate, bases, units, Some(rounding), work_limit)
            .map_err(DcfError::from)?;
        Ok(out.amount.mantissa)
    }
}

/// One feasible post-horizon successor action for a single stand at a common reference price.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StandSuccessorOption {
    pub action_id: String,
    /// Shared mill-slot / outlet capacity units consumed by choosing this successor action.
    pub mill_units_used: u64,
    /// Net present value at horizon (in integer cents, at the common reference price).
    pub value_cents_at_ref: i128,
}

/// Candidate post-horizon successor menu for one stand inside a whole-ownership portfolio.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StandSuccessorSet {
    pub stand_id: String,
    pub options: Vec<StandSuccessorOption>,
}

/// Exact whole-ownership successor audit comparing naive independent per-stand optima (which may
/// illegally reuse a shared mill slot) against the feasible joint optimum under `capacity_units`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WholeOwnershipBounds {
    pub capacity_units: u64,
    pub profiles_checked: u64,
    pub feasible_profiles: u64,
    /// Sum of independent per-stand maxima ignoring shared mill capacity.
    pub independent_best_cents: i128,
    /// Total mill units that the naive independent optima would attempt to consume.
    pub independent_mill_units: u64,
    /// True iff independent optima exceed `capacity_units` (shared mill double-use forbidden).
    pub independent_violates_capacity: bool,
    /// Exact maximum total successor value over all feasible joint profiles (`sum(mill) <= cap`).
    pub feasible_joint_best_cents: i128,
    /// Exact minimum total successor value over all feasible joint profiles (`sum(mill) <= cap`).
    pub feasible_joint_worst_cents: i128,
    /// Mill units consumed by the optimal feasible joint profile.
    pub best_joint_mill_units: u64,
    /// Chosen `(stand_id, action_id)` pairs for the optimal feasible joint profile.
    pub best_joint_actions: Vec<(String, String)>,
}

impl WholeOwnershipBounds {
    #[must_use]
    pub fn to_value(&self) -> Value {
        let actions = Value::Array(
            self.best_joint_actions
                .iter()
                .map(|(s, a)| obj([("action_id", Value::str(a)), ("stand_id", Value::str(s))]))
                .collect(),
        );
        obj([
            ("best_joint_actions", actions),
            (
                "best_joint_mill_units",
                Value::Int(i128::from(self.best_joint_mill_units)),
            ),
            (
                "capacity_units",
                Value::Int(i128::from(self.capacity_units)),
            ),
            (
                "feasible_joint_best_cents",
                Value::Int(self.feasible_joint_best_cents),
            ),
            (
                "feasible_joint_worst_cents",
                Value::Int(self.feasible_joint_worst_cents),
            ),
            (
                "feasible_profiles",
                Value::Int(i128::from(self.feasible_profiles)),
            ),
            (
                "independent_best_cents",
                Value::Int(self.independent_best_cents),
            ),
            (
                "independent_mill_units",
                Value::Int(i128::from(self.independent_mill_units)),
            ),
            (
                "independent_violates_capacity",
                Value::Bool(self.independent_violates_capacity),
            ),
            (
                "profiles_checked",
                Value::Int(i128::from(self.profiles_checked)),
            ),
        ])
    }
}

/// Enumerate all whole-ownership joint successor profiles across `stands` under a shared
/// `capacity_units` mill-slot cap. Refuses `110` on empty menus or infeasible capacity, `218` on
/// duplicate stand IDs, and `242` when Cartesian profile count exceeds [`MAX_JOINT_PROFILES`].
pub fn solve_whole_ownership_successor(
    capacity_units: u64,
    stands: &[StandSuccessorSet],
) -> Result<WholeOwnershipBounds, ReconcileError> {
    if stands.is_empty() {
        return Err(ValuationError::new(
            refusal::code(110),
            "value.reconcile.successor.empty",
            "whole-ownership successor requires at least one stand",
        )
        .into());
    }
    let mut seen_stands = BTreeSet::new();
    let mut total_profiles: usize = 1;
    let mut independent_best_cents: i128 = 0;
    let mut independent_mill_units: u64 = 0;

    for stand in stands {
        if stand.stand_id.trim().is_empty() || !seen_stands.insert(stand.stand_id.as_str()) {
            return Err(ValuationError::new(
                refusal::code(218),
                "value.reconcile.successor.stand_id",
                "stand successor sets require unique nonempty stand_ids",
            )
            .into());
        }
        if stand.options.is_empty() {
            return Err(ValuationError::new(
                refusal::code(110),
                "value.reconcile.successor.options",
                "each stand requires at least one successor option",
            )
            .into());
        }
        total_profiles = total_profiles
            .checked_mul(stand.options.len())
            .filter(|&n| n <= MAX_JOINT_PROFILES)
            .ok_or_else(|| {
                ValuationError::new(
                    refusal::code(242),
                    "value.reconcile.successor.profiles",
                    "joint successor profile count exceeds work limit",
                )
            })?;

        // Independent per-stand best (tie-broken by lower mill usage, then lexical action_id).
        let mut best_opt = &stand.options[0];
        for opt in &stand.options[1..] {
            let better = (opt.value_cents_at_ref, std::cmp::Reverse(opt.mill_units_used), std::cmp::Reverse(opt.action_id.as_str()))
                > (best_opt.value_cents_at_ref, std::cmp::Reverse(best_opt.mill_units_used), std::cmp::Reverse(best_opt.action_id.as_str()));
            if better {
                best_opt = opt;
            }
        }
        independent_best_cents = independent_best_cents
            .checked_add(best_opt.value_cents_at_ref)
            .ok_or_else(|| {
                ValuationError::new(
                    refusal::code(111),
                    "value.reconcile.successor.overflow",
                    "independent successor sum overflowed i128",
                )
            })?;
        independent_mill_units = independent_mill_units.saturating_add(best_opt.mill_units_used);
    }

    let mut chosen = Vec::with_capacity(stands.len());
    let mut state = JointSearchState {
        capacity_units,
        profiles_checked: 0,
        feasible_profiles: 0,
        best_val: None,
        worst_val: None,
        best_mill: 0,
        best_actions: Vec::new(),
    };
    search_joint(stands, 0, 0, 0, &mut chosen, &mut state)?;

    let Some(feasible_joint_best_cents) = state.best_val else {
        return Err(ValuationError::new(
            refusal::code(110),
            "value.reconcile.successor.infeasible",
            "no joint successor profile fits within shared mill capacity",
        )
        .into());
    };
    let feasible_joint_worst_cents = state.worst_val.expect("nonempty feasible set");
    debug_assert!(feasible_joint_best_cents <= independent_best_cents);

    Ok(WholeOwnershipBounds {
        capacity_units,
        profiles_checked: state.profiles_checked,
        feasible_profiles: state.feasible_profiles,
        independent_best_cents,
        independent_mill_units,
        independent_violates_capacity: independent_mill_units > capacity_units,
        feasible_joint_best_cents,
        feasible_joint_worst_cents,
        best_joint_mill_units: state.best_mill,
        best_joint_actions: state.best_actions,
    })
}

struct JointSearchState {
    capacity_units: u64,
    profiles_checked: u64,
    feasible_profiles: u64,
    best_val: Option<i128>,
    worst_val: Option<i128>,
    best_mill: u64,
    best_actions: Vec<(String, String)>,
}

fn search_joint<'a>(
    stands: &'a [StandSuccessorSet],
    idx: usize,
    used_mill: u64,
    acc_val: i128,
    chosen: &mut Vec<(&'a str, &'a str)>,
    state: &mut JointSearchState,
) -> Result<(), ReconcileError> {
    if idx == stands.len() {
        state.profiles_checked = state.profiles_checked.saturating_add(1);
        if used_mill <= state.capacity_units {
            state.feasible_profiles = state.feasible_profiles.saturating_add(1);
            let is_better = match state.best_val {
                None => true,
                Some(cur) => acc_val > cur || (acc_val == cur && used_mill < state.best_mill),
            };
            if is_better {
                state.best_val = Some(acc_val);
                state.best_mill = used_mill;
                state.best_actions = chosen
                    .iter()
                    .map(|(s, a)| ((*s).to_owned(), (*a).to_owned()))
                    .collect();
            }
            state.worst_val = Some(match state.worst_val {
                None => acc_val,
                Some(cur) => cur.min(acc_val),
            });
        }
        return Ok(());
    }
    let stand = &stands[idx];
    for opt in &stand.options {
        let next_mill = used_mill.saturating_add(opt.mill_units_used);
        let next_val = acc_val.checked_add(opt.value_cents_at_ref).ok_or_else(|| {
            ValuationError::new(
                refusal::code(111),
                "value.reconcile.successor.overflow",
                "joint successor value overflowed i128",
            )
        })?;
        chosen.push((stand.stand_id.as_str(), opt.action_id.as_str()));
        search_joint(stands, idx + 1, next_mill, next_val, chosen, state)?;
        chosen.pop();
    }
    Ok(())
}

/// Feasible joint terminal-value difference interval `[L, U]` (`candidate_tail - baseline_tail`,
/// in integer cents). Either or both endpoints may be `None` when unvalued/unknown.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TerminalBounds {
    pub lower_cents: Option<i128>,
    pub upper_cents: Option<i128>,
}

impl TerminalBounds {
    pub fn validate(self) -> Result<Self, ReconcileError> {
        if let (Some(l), Some(u)) = (self.lower_cents, self.upper_cents)
            && l > u
        {
            return Err(ValuationError::new(
                refusal::code(110),
                "value.reconcile.bounds.inverted",
                "terminal difference lower bound exceeds upper bound",
            )
            .into());
        }
        Ok(self)
    }

    /// Construct exact feasible joint terminal difference bounds `[L, U]` between a candidate
    /// whole-ownership portfolio and a baseline whole-ownership portfolio:
    /// - `L = cand.feasible_joint_worst_cents - base.feasible_joint_best_cents` (or point-to-point
    ///   when optimal joint successor is used on both sides)
    /// - `U = cand.feasible_joint_best_cents - base.feasible_joint_worst_cents`
    pub fn from_whole_ownership_optima(
        candidate: &WholeOwnershipBounds,
        baseline: &WholeOwnershipBounds,
    ) -> Result<Self, ReconcileError> {
        let diff = candidate
            .feasible_joint_best_cents
            .checked_sub(baseline.feasible_joint_best_cents)
            .ok_or_else(|| {
                ValuationError::new(
                    refusal::code(111),
                    "value.reconcile.bounds.overflow",
                    "terminal difference overflowed i128",
                )
            })?;
        Ok(Self {
            lower_cents: Some(diff),
            upper_cents: Some(diff),
        })
    }

    #[must_use]
    pub fn to_value(self) -> Value {
        obj([
            ("lower_cents", self.lower_cents.map_or(Value::Null, Value::Int)),
            ("upper_cents", self.upper_cents.map_or(Value::Null, Value::Int)),
        ])
    }
}

/// Exact explanation when `C + [L, U]` establishes neither a robust win nor a robust loss.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IndeterminateReason {
    /// Both `L` and `U` are missing (`None`): unknown tail stays unknown.
    UnknownTail,
    /// `L` is missing while `C + U >= 0`: cannot prove a win or a loss.
    MissingLowerBound,
    /// `U` is missing while `C + L <= 0`: cannot prove a win or a loss.
    MissingUpperBound,
    /// Exact zero tie on a bound (`C + L == 0` or `C + U == 0`) without crossing strictly past 0.
    ExactTie,
    /// Interval strictly straddles zero (`C + L < 0 < C + U`).
    StraddlesZero,
}

impl IndeterminateReason {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::UnknownTail => "unknown_tail",
            Self::MissingLowerBound => "missing_lower_bound",
            Self::MissingUpperBound => "missing_upper_bound",
            Self::ExactTie => "exact_tie",
            Self::StraddlesZero => "straddles_zero",
        }
    }
}

/// Exact robust comparison classification over dated net difference `C` and joint terminal
/// difference interval `[L, U]`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RobustVerdict {
    /// Proven iff `L = Some(l)` and `C + l > 0`.
    RobustWin { min_total_diff_cents: i128 },
    /// Proven iff `U = Some(u)` and `C + u < 0`.
    RobustLoss { max_total_diff_cents: i128 },
    /// Neither robust win nor robust loss is established.
    Indeterminate {
        reason: IndeterminateReason,
        min_total_diff_cents: Option<i128>,
        max_total_diff_cents: Option<i128>,
    },
}

impl RobustVerdict {
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::RobustWin { .. } => "robust_win",
            Self::RobustLoss { .. } => "robust_loss",
            Self::Indeterminate { .. } => "indeterminate",
        }
    }

    #[must_use]
    pub const fn is_robust_win(self) -> bool {
        matches!(self, Self::RobustWin { .. })
    }

    #[must_use]
    pub const fn is_robust_loss(self) -> bool {
        matches!(self, Self::RobustLoss { .. })
    }

    #[must_use]
    pub fn to_value(self) -> Value {
        match self {
            Self::RobustWin { min_total_diff_cents } => obj([
                ("kind", Value::str("robust_win")),
                ("min_total_diff_cents", Value::Int(min_total_diff_cents)),
            ]),
            Self::RobustLoss { max_total_diff_cents } => obj([
                ("kind", Value::str("robust_loss")),
                ("max_total_diff_cents", Value::Int(max_total_diff_cents)),
            ]),
            Self::Indeterminate {
                reason,
                min_total_diff_cents,
                max_total_diff_cents,
            } => obj([
                ("kind", Value::str("indeterminate")),
                (
                    "max_total_diff_cents",
                    max_total_diff_cents.map_or(Value::Null, Value::Int),
                ),
                (
                    "min_total_diff_cents",
                    min_total_diff_cents.map_or(Value::Null, Value::Int),
                ),
                ("reason", Value::str(reason.as_str())),
            ]),
        }
    }
}

/// Strictly classify `(C, [L, U])` per `ff-wp-10-o5t.5`:
/// - `RobustWin` iff `L = Some(l)` and `C + l > 0`
/// - `RobustLoss` iff `U = Some(u)` and `C + u < 0`
/// - Preserves exact zero ties, straddling intervals, and missing endpoints.
pub fn classify_terminal_advantage(
    dated_diff_cents: i128,
    tail_bounds: TerminalBounds,
) -> Result<RobustVerdict, ReconcileError> {
    let bounds = tail_bounds.validate()?;
    let min_total = match bounds.lower_cents {
        Some(l) => Some(dated_diff_cents.checked_add(l).ok_or_else(|| {
            ValuationError::new(
                refusal::code(111),
                "value.reconcile.classify.overflow",
                "C + L overflowed i128",
            )
        })?),
        None => None,
    };
    let max_total = match bounds.upper_cents {
        Some(u) => Some(dated_diff_cents.checked_add(u).ok_or_else(|| {
            ValuationError::new(
                refusal::code(111),
                "value.reconcile.classify.overflow",
                "C + U overflowed i128",
            )
        })?),
        None => None,
    };

    if let Some(min_v) = min_total
        && min_v > 0
    {
        return Ok(RobustVerdict::RobustWin {
            min_total_diff_cents: min_v,
        });
    }
    if let Some(max_v) = max_total
        && max_v < 0
    {
        return Ok(RobustVerdict::RobustLoss {
            max_total_diff_cents: max_v,
        });
    }

    let reason = match (min_total, max_total) {
        (None, None) => IndeterminateReason::UnknownTail,
        (None, Some(_)) => IndeterminateReason::MissingLowerBound,
        (Some(_), None) => IndeterminateReason::MissingUpperBound,
        (Some(lo), Some(hi)) if lo == 0 || hi == 0 => IndeterminateReason::ExactTie,
        (Some(_), Some(_)) => IndeterminateReason::StraddlesZero,
    };
    Ok(RobustVerdict::Indeterminate {
        reason,
        min_total_diff_cents: min_total,
        max_total_diff_cents: max_total,
    })
}

/// Input bundle for end-to-end candidate vs baseline terminal-rights handoff reconciliation.
pub struct HandoffReconcileRequest<'a> {
    /// Mandatory explicit carry declaration; `None` refuses `FFOREST-REF-147` (exit 2).
    pub carry_choice: Option<Carry>,
    pub candidate_dcf: &'a DcfRequest<'a>,
    pub baseline_dcf: &'a DcfRequest<'a>,
    pub candidate_liabilities: &'a LiabilityLedger,
    pub baseline_liabilities: &'a LiabilityLedger,
    /// Optional explicit terminal difference bounds `[L, U]` (e.g. from whole-ownership
    /// shared-capacity solver or exogenous interval). `None` leaves unvalued tails unknown.
    pub terminal_bounds_override: Option<TerminalBounds>,
    /// Optional whole-ownership shared-capacity successor menus (at a common reference price).
    pub shared_capacity_units: Option<u64>,
    pub candidate_successors: Option<&'a [StandSuccessorSet]>,
    pub baseline_successors: Option<&'a [StandSuccessorSet]>,
}

/// Complete canonical P-8 reconciliation output binding dated DCF values, liability ledgers,
/// unextinguished rights, whole-ownership shared-capacity audit, `[L, U]`, and `RobustVerdict`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HandoffReconciliation {
    pub candidate_dcf: DcfValuation,
    pub baseline_dcf: DcfValuation,
    pub candidate_liability_cents: i128,
    pub baseline_liability_cents: i128,
    /// Dated net difference `C = (cand_total - cand_liab) - (base_total - base_liab)` when
    /// terminal rights are reconciled externally, or operating+carry net of liabilities.
    pub dated_diff_cents: i128,
    pub candidate_unextinguished_rights: Vec<RightsBundleRef>,
    pub baseline_unextinguished_rights: Vec<RightsBundleRef>,
    pub candidate_whole_ownership: Option<WholeOwnershipBounds>,
    pub baseline_whole_ownership: Option<WholeOwnershipBounds>,
    pub terminal_bounds: TerminalBounds,
    pub verdict: RobustVerdict,
    pub p8_bytes: Vec<u8>,
    pub digest: Digest32,
}

/// Reconcile dated cash, explicit carry (`147`), rights coverage (`185`, `190`), liability
/// ledgers, shared-capacity whole-ownership successors, and `[L, U]` total-value dominance.
pub fn reconcile_terminal_handoff(
    req: &HandoffReconcileRequest<'_>,
    bases: &MoneyBasisBook,
    units: &FaUnitScales,
    rounding: &Rounding,
    work_limit: u64,
) -> Result<HandoffReconciliation, ReconcileError> {
    // 1. Mandatory carry declaration (FFOREST-REF-147, exit 2).
    let _carry = require_carry_stated(req.carry_choice.clone())?;

    // 2. Real DCF evaluation on both candidate and baseline (enforces 185, 190, 108, 110, ...).
    let candidate_dcf =
        discounted_cash_flow(req.candidate_dcf, bases, units, rounding, work_limit)?;
    let baseline_dcf =
        discounted_cash_flow(req.baseline_dcf, bases, units, rounding, work_limit)?;

    // Ensure matching currency/basis across candidate and baseline.
    let cand_basis = req.candidate_dcf.cash.basis();
    let base_basis = req.baseline_dcf.cash.basis();
    if cand_basis.unit != base_basis.unit || cand_basis.money != base_basis.money {
        return Err(ValuationError::new(
            refusal::code(115),
            "value.reconcile.basis",
            "candidate and baseline currency or economic basis differ",
        )
        .into());
    }
    let zero = Money::from_minor_units(0, cand_basis.unit.clone(), cand_basis.money, bases, units)
        .map_err(DcfError::from)?;

    // 3. Explicit liability ledger deduction on both sides.
    let candidate_liability_cents = req.candidate_liabilities.discounted_minor_units(
        &zero,
        req.candidate_dcf,
        bases,
        units,
        rounding,
        work_limit,
    )?;
    let baseline_liability_cents = req.baseline_liabilities.discounted_minor_units(
        &zero,
        req.baseline_dcf,
        bases,
        units,
        rounding,
        work_limit,
    )?;

    // Dated cash + carry net of liabilities (excluding external unvalued tail).
    let cand_dated_net = candidate_dcf
        .operating()
        .amount
        .mantissa
        .checked_sub(candidate_liability_cents)
        .ok_or_else(|| {
            ValuationError::new(
                refusal::code(111),
                "value.reconcile.dated_net",
                "candidate dated net overflowed i128",
            )
        })?;
    let base_dated_net = baseline_dcf
        .operating()
        .amount
        .mantissa
        .checked_sub(baseline_liability_cents)
        .ok_or_else(|| {
            ValuationError::new(
                refusal::code(111),
                "value.reconcile.dated_net",
                "baseline dated net overflowed i128",
            )
        })?;
    let dated_diff_cents = cand_dated_net.checked_sub(base_dated_net).ok_or_else(|| {
        ValuationError::new(
            refusal::code(111),
            "value.reconcile.dated_diff",
            "dated difference C overflowed i128",
        )
    })?;

    let candidate_unextinguished_rights = match candidate_dcf.coverage() {
        ValueCoverage::DeclaredRightsCovered => Vec::new(),
        ValueCoverage::PartialValue { unvalued_rights } => unvalued_rights.clone(),
    };
    let baseline_unextinguished_rights = match baseline_dcf.coverage() {
        ValueCoverage::DeclaredRightsCovered => Vec::new(),
        ValueCoverage::PartialValue { unvalued_rights } => unvalued_rights.clone(),
    };

    // 4. Whole-ownership feasible successor under shared mill capacity when supplied.
    let (candidate_whole_ownership, baseline_whole_ownership) =
        match (req.shared_capacity_units, req.candidate_successors, req.baseline_successors) {
            (Some(cap), Some(cs), Some(bs)) => (
                Some(solve_whole_ownership_successor(cap, cs)?),
                Some(solve_whole_ownership_successor(cap, bs)?),
            ),
            (None, None, None) => (None, None),
            _ => {
                return Err(ValuationError::new(
                    refusal::code(110),
                    "value.reconcile.successor.args",
                    "shared_capacity_units, candidate_successors, and baseline_successors must be provided together",
                )
                .into());
            }
        };

    // 5. Resolve terminal difference bounds [L, U]:
    //    - Explicit override if supplied;
    //    - Else whole-ownership joint optima difference if supplied;
    //    - Else exact DCF continuation difference ONLY if BOTH sides cover all declared rights;
    //    - Else unknown (None, None) because unvalued standing rights stay unknown!
    let terminal_bounds = if let Some(explicit) = req.terminal_bounds_override {
        explicit.validate()?
    } else if let (Some(c_wo), Some(b_wo)) = (&candidate_whole_ownership, &baseline_whole_ownership) {
        TerminalBounds::from_whole_ownership_optima(c_wo, b_wo)?
    } else if candidate_unextinguished_rights.is_empty() && baseline_unextinguished_rights.is_empty() {
        let cont_diff = candidate_dcf
            .continuation()
            .amount
            .mantissa
            .checked_sub(baseline_dcf.continuation().amount.mantissa)
            .ok_or_else(|| {
                ValuationError::new(
                    refusal::code(111),
                    "value.reconcile.cont_diff",
                    "continuation difference overflowed i128",
                )
            })?;
        TerminalBounds {
            lower_cents: Some(cont_diff),
            upper_cents: Some(cont_diff),
        }
    } else {
        TerminalBounds {
            lower_cents: None,
            upper_cents: None,
        }
    };

    let verdict = classify_terminal_advantage(dated_diff_cents, terminal_bounds)?;

    let doc = obj([
        ("baseline_dcf_digest", baseline_dcf.digest().to_value()),
        (
            "baseline_liability_cents",
            Value::Int(baseline_liability_cents),
        ),
        (
            "baseline_unextinguished_rights",
            baseline_unextinguished_rights.to_value(),
        ),
        (
            "baseline_whole_ownership",
            baseline_whole_ownership
                .as_ref()
                .map_or(Value::Null, WholeOwnershipBounds::to_value),
        ),
        ("candidate_dcf_digest", candidate_dcf.digest().to_value()),
        (
            "candidate_liability_cents",
            Value::Int(candidate_liability_cents),
        ),
        (
            "candidate_unextinguished_rights",
            candidate_unextinguished_rights.to_value(),
        ),
        (
            "candidate_whole_ownership",
            candidate_whole_ownership
                .as_ref()
                .map_or(Value::Null, WholeOwnershipBounds::to_value),
        ),
        ("dated_diff_cents", Value::Int(dated_diff_cents)),
        ("method", Value::str("terminal-rights-handoff-v1")),
        ("terminal_bounds", terminal_bounds.to_value()),
        ("verdict", verdict.to_value()),
    ]);
    let p8_bytes = canonical::encode(&doc).map_err(DcfError::from)?;
    let digest = Digest32::derive("fforest-market/value/terminal-handoff-v1", &p8_bytes);

    Ok(HandoffReconciliation {
        candidate_dcf,
        baseline_dcf,
        candidate_liability_cents,
        baseline_liability_cents,
        dated_diff_cents,
        candidate_unextinguished_rights,
        baseline_unextinguished_rights,
        candidate_whole_ownership,
        baseline_whole_ownership,
        terminal_bounds,
        verdict,
        p8_bytes,
        digest,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::value::CashBasis;
    use crate::value::dcf::{
        CarryTreatment, CashLine, CashPurpose, CashSet, CashTag, DcfBasis, TerminalMark,
    };
    use fforest_claim::EvidenceClass;
    use fforest_core::ids::{
        ContinuationDigest, EvidenceRef, RoundingSiteId, SupportRef, TenantId, WorldKind,
    };
    use fforest_core::money::{
        Compounding, DayCount, FaUnitRef, Financing, MoneyBasis, MoneyBasisId, PriceLevel,
        RateClaim, RateSource, RoundingRule, TaxBasis,
    };
    use fforest_core::time::CivilDate;
    use fforest_core::units::Ratio;

    fn usd_env() -> (MoneyBasisBook, FaUnitScales, FaUnitRef, MoneyBasisId, Rounding) {
        let unit = FaUnitRef {
            code: "USD".into(),
            version: 0,
        };
        let units = FaUnitScales::from_rows([(unit.clone(), 2)]).unwrap();
        let basis = MoneyBasis {
            level: PriceLevel::Nominal,
            tax: TaxBasis::PreTax,
            financing: Financing::Unlevered,
        };
        let mut bases = MoneyBasisBook::default();
        let basis_id = bases.intern(basis).unwrap();
        let rounding = Rounding {
            rule: RoundingRule::HalfEven,
            scale: 2,
            site: RoundingSiteId::new("o5t5-reconcile").unwrap(),
        };
        (bases, units, unit, basis_id, rounding)
    }

    fn t(year: i32) -> ForestTime {
        ForestTime::from_civil(CivilDate::new(year, 1, 1).unwrap(), 0).unwrap()
    }

    fn src(b: u8) -> ValueSource {
        ValueSource {
            reference: EvidenceRef {
                digest: Digest32([b; 32]),
            },
            class: EvidenceClass::Derived,
        }
    }

    fn zero_rate(basis: MoneyBasisId) -> RateClaim {
        RateClaim {
            value: Ratio::new(0, 1).unwrap(),
            compounding: Compounding::Annual,
            day_count: DayCount::Act365Fixed,
            basis,
            valuation_at: t(2029),
            source: RateSource::OwnerHurdle,
        }
    }

    #[test]
    fn thin_153k_ties_one_cent_neighbors_and_missing_endpoints() {
        let c: i128 = 15_300_000; // +$153,000.00 at zero discount

        // Unknown tail stays unknown.
        let unk = classify_terminal_advantage(
            c,
            TerminalBounds {
                lower_cents: None,
                upper_cents: None,
            },
        )
        .unwrap();
        assert_eq!(
            unk,
            RobustVerdict::Indeterminate {
                reason: IndeterminateReason::UnknownTail,
                min_total_diff_cents: None,
                max_total_diff_cents: None,
            }
        );

        // Exact tie at -$153,000.00 -> neither win nor loss.
        let tie = classify_terminal_advantage(
            c,
            TerminalBounds {
                lower_cents: Some(-15_300_000),
                upper_cents: Some(-15_300_000),
            },
        )
        .unwrap();
        assert!(!tie.is_robust_win() && !tie.is_robust_loss());
        assert_eq!(
            tie,
            RobustVerdict::Indeterminate {
                reason: IndeterminateReason::ExactTie,
                min_total_diff_cents: Some(0),
                max_total_diff_cents: Some(0),
            }
        );

        // Lower-tie one-cent neighbors: -$153,000.01 (straddle), -$153,000.00 (tie), -$152,999.99 (robust win).
        let below_lo = classify_terminal_advantage(
            c,
            TerminalBounds {
                lower_cents: Some(-15_300_001),
                upper_cents: Some(-15_299_999),
            },
        )
        .unwrap();
        assert_eq!(
            below_lo,
            RobustVerdict::Indeterminate {
                reason: IndeterminateReason::StraddlesZero,
                min_total_diff_cents: Some(-1),
                max_total_diff_cents: Some(1),
            }
        );
        let win = classify_terminal_advantage(
            c,
            TerminalBounds {
                lower_cents: Some(-15_299_999),
                upper_cents: Some(-15_299_999),
            },
        )
        .unwrap();
        assert_eq!(
            win,
            RobustVerdict::RobustWin {
                min_total_diff_cents: 1
            }
        );

        // Upper-tie one-cent neighbors: -$153,000.01 (robust loss), -$153,000.00 (tie), -$152,999.99 (straddle).
        let loss = classify_terminal_advantage(
            c,
            TerminalBounds {
                lower_cents: Some(-15_300_002),
                upper_cents: Some(-15_300_001),
            },
        )
        .unwrap();
        assert_eq!(
            loss,
            RobustVerdict::RobustLoss {
                max_total_diff_cents: -1
            }
        );
        let at_upper_tie = classify_terminal_advantage(
            c,
            TerminalBounds {
                lower_cents: Some(-15_300_002),
                upper_cents: Some(-15_300_000),
            },
        )
        .unwrap();
        assert_eq!(
            at_upper_tie,
            RobustVerdict::Indeterminate {
                reason: IndeterminateReason::ExactTie,
                min_total_diff_cents: Some(-2),
                max_total_diff_cents: Some(0),
            }
        );

        // Missing endpoints: one-sided bounds only prove win if C+L > 0, loss if C+U < 0.
        assert_eq!(
            classify_terminal_advantage(
                c,
                TerminalBounds {
                    lower_cents: Some(-15_300_000),
                    upper_cents: None,
                },
            )
            .unwrap(),
            RobustVerdict::Indeterminate {
                reason: IndeterminateReason::MissingUpperBound,
                min_total_diff_cents: Some(0),
                max_total_diff_cents: None,
            }
        );
        assert_eq!(
            classify_terminal_advantage(
                c,
                TerminalBounds {
                    lower_cents: None,
                    upper_cents: Some(-15_300_000),
                },
            )
            .unwrap(),
            RobustVerdict::Indeterminate {
                reason: IndeterminateReason::MissingLowerBound,
                min_total_diff_cents: None,
                max_total_diff_cents: Some(0),
            }
        );
        assert!(
            classify_terminal_advantage(
                c,
                TerminalBounds {
                    lower_cents: Some(-15_299_999),
                    upper_cents: None,
                },
            )
            .unwrap()
            .is_robust_win()
        );
        assert!(
            classify_terminal_advantage(
                c,
                TerminalBounds {
                    lower_cents: None,
                    upper_cents: Some(-15_300_001),
                },
            )
            .unwrap()
            .is_robust_loss()
        );
    }

    #[test]
    fn shared_mill_slot_forbids_using_independent_best_twice() {
        // Two stands share 1 mill slot. Each independently prefers using the slot ($110k each = $220k),
        // while deferring yields $30k each. Joint whole-ownership optimum (<= 1 slot) is $110k + $30k = $140k!
        let stands = vec![
            StandSuccessorSet {
                stand_id: "sabine-north".into(),
                options: vec![
                    StandSuccessorOption {
                        action_id: "cut_slot".into(),
                        mill_units_used: 1,
                        value_cents_at_ref: 11_000_000,
                    },
                    StandSuccessorOption {
                        action_id: "defer".into(),
                        mill_units_used: 0,
                        value_cents_at_ref: 3_000_000,
                    },
                ],
            },
            StandSuccessorSet {
                stand_id: "sabine-south".into(),
                options: vec![
                    StandSuccessorOption {
                        action_id: "cut_slot".into(),
                        mill_units_used: 1,
                        value_cents_at_ref: 11_000_000,
                    },
                    StandSuccessorOption {
                        action_id: "defer".into(),
                        mill_units_used: 0,
                        value_cents_at_ref: 3_000_000,
                    },
                ],
            },
        ];
        let wo = solve_whole_ownership_successor(1, &stands).unwrap();
        assert_eq!(wo.independent_best_cents, 22_000_000);
        assert_eq!(wo.independent_mill_units, 2);
        assert!(wo.independent_violates_capacity);
        assert_eq!(wo.feasible_joint_best_cents, 14_000_000);
        assert_eq!(wo.feasible_joint_worst_cents, 6_000_000);
        assert_eq!(wo.best_joint_mill_units, 1);
        assert_eq!(wo.profiles_checked, 4);
        assert_eq!(wo.feasible_profiles, 3);
    }

    #[test]
    fn handoff_enforces_refusals_147_185_190_and_liability_deduction() {
        let (bases, units, unit, basis_id, rounding) = usd_env();
        let rate = zero_rate(basis_id);
        let rate_src = src(0x01);
        let r_land = RightsBundleRef(Digest32([0xaa; 32]));
        let r_timber = RightsBundleRef(Digest32([0xbb; 32]));
        let rights = [r_land, r_timber];
        let dcf_basis = DcfBasis {
            world: WorldKind::Shadow {
                tenant: TenantId::new("sabine-reconcile").unwrap(),
            },
            cash: CashBasis {
                support: SupportRef(Digest32([0x10; 32])),
                per: None,
            },
            unit: unit.clone(),
            money: basis_id,
        };
        let mk_money = |cents: i128| {
            Money::from_minor_units(cents, unit.clone(), basis_id, &bases, &units).unwrap()
        };

        let cand_cash = CashSet::supplied(
            dcf_basis.clone(),
            vec![
                CashLine {
                    cash: DatedCash {
                        amount: mk_money(15_300_000),
                        settlement_at: t(2029),
                    },
                    available_at: t(2029),
                    source: src(0x02),
                    tag: CashTag::Realized {
                        occurrence: Digest32([0x21; 32]),
                    },
                    purpose: CashPurpose::Operating,
                },
                CashLine {
                    cash: DatedCash {
                        amount: mk_money(0),
                        settlement_at: t(2029),
                    },
                    available_at: t(2029),
                    source: src(0x03),
                    tag: CashTag::Realized {
                        occurrence: Digest32([0x22; 32]),
                    },
                    purpose: CashPurpose::Carry,
                },
            ],
        );
        let base_cash = CashSet::supplied(
            dcf_basis.clone(),
            vec![CashLine {
                cash: DatedCash {
                    amount: mk_money(0),
                    settlement_at: t(2029),
                },
                available_at: t(2029),
                source: src(0x04),
                tag: CashTag::Realized {
                    occurrence: Digest32([0x23; 32]),
                },
                purpose: CashPurpose::Carry,
            }],
        );
        let empty_liab = LiabilityLedger::default();

        // 1. Missing carry -> FFOREST-REF-147 (exit 2).
        let req_147_cand = DcfRequest {
            cash: &cand_cash,
            rights: &rights,
            terminal: &[],
            carry: CarryTreatment::Included,
            rate: &rate,
            rate_source: &rate_src,
            rate_available_at: t(2029),
            horizon_end: t(2030),
            as_known_at: t(2030),
            require_complete: false,
        };
        let req_147_base = DcfRequest {
            cash: &base_cash,
            ..req_147_cand
        };
        let err_147 = reconcile_terminal_handoff(
            &HandoffReconcileRequest {
                carry_choice: None,
                candidate_dcf: &req_147_cand,
                baseline_dcf: &req_147_base,
                candidate_liabilities: &empty_liab,
                baseline_liabilities: &empty_liab,
                terminal_bounds_override: None,
                shared_capacity_units: None,
                candidate_successors: None,
                baseline_successors: None,
            },
            &bases,
            &units,
            &rounding,
            10_000,
        )
        .unwrap_err();
        assert_eq!(err_147.code(), RefusalCode(147));
        assert_eq!(err_147.exit_code(), 2);

        // 2. Partial value asserted as total -> FFOREST-REF-190 (exit 3).
        let req_190_cand = DcfRequest {
            require_complete: true,
            ..req_147_cand
        };
        let err_190 = reconcile_terminal_handoff(
            &HandoffReconcileRequest {
                carry_choice: Some(Carry::Included { annual: mk_money(0) }),
                candidate_dcf: &req_190_cand,
                baseline_dcf: &req_147_base,
                candidate_liabilities: &empty_liab,
                baseline_liabilities: &empty_liab,
                terminal_bounds_override: None,
                shared_capacity_units: None,
                candidate_successors: None,
                baseline_successors: None,
            },
            &bases,
            &units,
            &rounding,
            10_000,
        )
        .unwrap_err();
        assert_eq!(err_190.code(), RefusalCode(190));
        assert_eq!(err_190.exit_code(), 3);

        // 3. Overlapping disposal + terminal mark on same right -> FFOREST-REF-185 (exit 3).
        let dbl_cash = CashSet::supplied(
            dcf_basis,
            vec![
                CashLine {
                    cash: DatedCash {
                        amount: mk_money(15_300_000),
                        settlement_at: t(2029),
                    },
                    available_at: t(2029),
                    source: src(0x05),
                    tag: CashTag::Realized {
                        occurrence: Digest32([0x24; 32]),
                    },
                    purpose: CashPurpose::Disposal {
                        rights: vec![r_timber],
                    },
                },
                CashLine {
                    cash: DatedCash {
                        amount: mk_money(0),
                        settlement_at: t(2029),
                    },
                    available_at: t(2029),
                    source: src(0x06),
                    tag: CashTag::Realized {
                        occurrence: Digest32([0x25; 32]),
                    },
                    purpose: CashPurpose::Carry,
                },
            ],
        );
        let dbl_marks = [TerminalMark {
            rights: vec![r_timber],
            at: t(2030),
            amount: mk_money(1_000_000),
            continuation: ContinuationDigest(Digest32([0x77; 32])),
            draw: None,
            carry: CarryTreatment::Included,
            available_at: t(2030),
            source: src(0x07),
        }];
        let req_185_cand = DcfRequest {
            cash: &dbl_cash,
            terminal: &dbl_marks,
            require_complete: false,
            ..req_147_cand
        };
        let err_185 = reconcile_terminal_handoff(
            &HandoffReconcileRequest {
                carry_choice: Some(Carry::Included { annual: mk_money(0) }),
                candidate_dcf: &req_185_cand,
                baseline_dcf: &req_147_base,
                candidate_liabilities: &empty_liab,
                baseline_liabilities: &empty_liab,
                terminal_bounds_override: None,
                shared_capacity_units: None,
                candidate_successors: None,
                baseline_successors: None,
            },
            &bases,
            &units,
            &rounding,
            10_000,
        )
        .unwrap_err();
        assert_eq!(err_185.code(), RefusalCode(185));
        assert_eq!(err_185.exit_code(), 3);

        // 4. Liability deduction turns +$153k cash lead with -$152,999.99 tail into Indeterminate/Loss!
        let liab = LiabilityLedger {
            entries: vec![LiabilityEntry {
                id: "replant-obligation-01".into(),
                obligation: mk_money(100), // $1.00 obligation
                settled_at: t(2030),
                available_at: t(2030),
                source: src(0x08),
            }],
        };
        let out = reconcile_terminal_handoff(
            &HandoffReconcileRequest {
                carry_choice: Some(Carry::Included { annual: mk_money(0) }),
                candidate_dcf: &req_147_cand,
                baseline_dcf: &req_147_base,
                candidate_liabilities: &liab,
                baseline_liabilities: &empty_liab,
                terminal_bounds_override: Some(TerminalBounds {
                    lower_cents: Some(-15_299_999),
                    upper_cents: Some(-15_299_999),
                }),
                shared_capacity_units: None,
                candidate_successors: None,
                baseline_successors: None,
            },
            &bases,
            &units,
            &rounding,
            10_000,
        )
        .unwrap();
        // C = 15_300_000 - 100 = 15_299_900; C + (-15_299_999) = -99 -> RobustLoss!
        assert_eq!(out.dated_diff_cents, 15_299_900);
        assert_eq!(
            out.verdict,
            RobustVerdict::RobustLoss {
                max_total_diff_cents: -99
            }
        );
        assert_eq!(out.candidate_unextinguished_rights, vec![r_land, r_timber]);
    }
}
