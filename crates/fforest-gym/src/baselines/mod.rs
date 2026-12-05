//! Exact BL-6 discovery controller for a supplied micro-basket (§27.8, BD-238).
//! Each stand can be held or final-cut once. Alternative values are incremental
//! opening PV relative to hold, including any supplied regeneration economics.
//! Volume, topology and PV rows are assumptions, never inferred from actor truth.

mod record;

use crate::{
    env::{Controller, ControllerDecision, ControllerFailure, ProposedAction},
    wire::{
        Action, ActorFrame, AgeWindow, DecisionTier, SpeciesCode, StockClass, TierAction,
        WastePolicy,
    },
};
use fforest_core::{
    ids::{Digest32, StandId},
    kernelctl::{KernelCtl, KernelStop, WorkBudget},
    money::MoneyBasisId,
    refusal::RefusalCode,
    time::ForestTime,
};
use std::fmt;

const MAX_STANDS: usize = 16;
const MAX_PERIODS: usize = 16;
const MAX_ROSTERS: u64 = 1_000_000;

#[derive(Clone, Debug)]
pub struct FlowPeriod {
    pub opening: ForestTime,
    pub minimum_m3: u64,
    pub maximum_m3: u64,
}

#[derive(Clone, Debug)]
pub struct CutAlternative {
    /// Index into the chronological annual periods.
    pub period: u8,
    pub merchantable_m3: u32,
    /// Total incremental present value in USD cents on the declared basis.
    pub incremental_pv_cents: i64,
}

/// The native policy always leaves slash on site. An optional planting dose
/// uses bare-root CMC stock immediately after harvest; other prescriptions
/// require another controller.
#[derive(Clone, Debug)]
pub struct StandChoices {
    pub stand: StandId,
    pub window: AgeWindow,
    pub replant: Option<(SpeciesCode, u16)>,
    pub cuts: Vec<CutAlternative>,
}

#[derive(Clone, Debug)]
pub struct GreenUpPair {
    pub left: StandId,
    pub right: StandId,
    /// A separation of one prohibits cutting both in the same period.
    pub minimum_periods: u8,
}

#[derive(Clone, Debug)]
pub struct BasketProblem {
    /// Source for the complete supplied physical and economic alternatives.
    pub source: Digest32,
    pub available_at: ForestTime,
    pub usd_basis: MoneyBasisId,
    pub periods: Vec<FlowPeriod>,
    /// Maximum absolute change between consecutive period harvest volumes.
    pub max_flow_change_m3: Option<u64>,
    pub stands: Vec<StandChoices>,
    pub neighbors: Vec<GreenUpPair>,
}

#[derive(Debug)]
pub enum ScheduleError {
    Invalid(&'static str),
    Limit,
    Unavailable,
    Infeasible { problem: Digest32, examined: u64 },
    Stopped(KernelStop),
    Encoding,
}

impl fmt::Display for ScheduleError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "micro-basket schedule: {self:?}")
    }
}
impl std::error::Error for ScheduleError {}

#[derive(Clone, Debug)]
pub struct BasketSchedule {
    problem: BasketProblem,
    problem_digest: Digest32,
    identity: Digest32,
    chosen: Vec<Option<u8>>,
    totals: Vec<u64>,
    pv_cents: i128,
    examined: u64,
    feasible: u64,
}

impl BasketSchedule {
    pub fn problem(&self) -> &BasketProblem {
        &self.problem
    }
    pub fn problem_digest(&self) -> Digest32 {
        self.problem_digest
    }
    /// Canonical stand order, with None for hold and Some(period) for a cut.
    pub fn choices(&self) -> &[Option<u8>] {
        &self.chosen
    }
    pub fn period_totals_m3(&self) -> &[u64] {
        &self.totals
    }
    pub fn incremental_pv_cents(&self) -> i128 {
        self.pv_cents
    }
    pub fn examined(&self) -> u64 {
        self.examined
    }
    pub fn feasible(&self) -> u64 {
        self.feasible
    }
}

/// Exhaust all hold-or-cut rosters, reserving one solver iteration per roster.
/// Equal optima select the lexicographically first schedule (stand id order,
/// hold before cuts, early cuts first).
pub fn solve_micro_basket(
    ctl: &KernelCtl<'_>,
    input: &BasketProblem,
) -> Result<BasketSchedule, ScheduleError> {
    let mut meter = ctl.meter();
    meter.checkpoint().map_err(ScheduleError::Stopped)?;
    let n = input.stands.len();
    let periods = input.periods.len();
    if n == 0 || periods == 0 {
        return Err(ScheduleError::Invalid("empty basket or periods"));
    }
    if n > MAX_STANDS || periods > MAX_PERIODS || input.neighbors.len() > n * (n - 1) / 2 {
        return Err(ScheduleError::Limit);
    }
    if input.available_at > ctl.now || ctl.now > input.periods[0].opening {
        return Err(ScheduleError::Unavailable);
    }
    let mut examined = 1u64;
    for stand in &input.stands {
        if stand.cuts.len() > periods || !valid_id(&stand.stand) {
            return Err(ScheduleError::Invalid("stand or alternative roster"));
        }
        examined *= stand.cuts.len() as u64 + 1;
        if examined > MAX_ROSTERS {
            return Err(ScheduleError::Limit);
        }
    }
    if input
        .neighbors
        .iter()
        .any(|p| !valid_id(&p.left) || !valid_id(&p.right))
    {
        return Err(ScheduleError::Invalid("neighbor stand id"));
    }
    let (first, time) = input.periods[0].opening.to_civil();
    for (p, period) in input.periods.iter().enumerate() {
        let (date, offset) = period.opening.to_civil();
        if period.minimum_m3 > period.maximum_m3
            || date.year() != first.year() + p as i32
            || (date.month(), date.day(), offset) != (first.month(), first.day(), time)
        {
            return Err(ScheduleError::Invalid(
                "flow bounds or annual opening dates",
            ));
        }
    }
    let mut problem = input.clone();
    problem.stands.sort_by(|a, b| a.stand.cmp(&b.stand));
    if problem
        .stands
        .windows(2)
        .any(|pair| pair[0].stand == pair[1].stand)
    {
        return Err(ScheduleError::Invalid("duplicate stand"));
    }
    for stand in &mut problem.stands {
        stand.cuts.sort_by_key(|cut| cut.period);
        if stand.window.min_y > stand.window.max_y
            || stand.replant.is_some_and(|(s, tpa)| s.0 == 0 || tpa == 0)
            || stand
                .cuts
                .iter()
                .any(|c| usize::from(c.period) >= periods || c.merchantable_m3 == 0)
            || stand
                .cuts
                .windows(2)
                .any(|pair| pair[0].period == pair[1].period)
        {
            return Err(ScheduleError::Invalid(
                "invalid or duplicate cut alternative",
            ));
        }
    }
    for edge in &mut problem.neighbors {
        if edge.left > edge.right {
            std::mem::swap(&mut edge.left, &mut edge.right);
        }
    }
    problem
        .neighbors
        .sort_by(|a, b| (&a.left, &a.right).cmp(&(&b.left, &b.right)));
    let mut edges = Vec::with_capacity(problem.neighbors.len());
    let index = |id: &StandId| {
        problem
            .stands
            .binary_search_by(|row| row.stand.cmp(id))
            .map_err(|_| ScheduleError::Invalid("unknown neighboring stand"))
    };
    for (i, edge) in problem.neighbors.iter().enumerate() {
        if edge.left == edge.right
            || edge.minimum_periods == 0
            || i > 0
                && (edge.left == problem.neighbors[i - 1].left
                    && edge.right == problem.neighbors[i - 1].right)
        {
            return Err(ScheduleError::Invalid("invalid or duplicate green-up pair"));
        }
        edges.push((
            index(&edge.left)?,
            index(&edge.right)?,
            edge.minimum_periods,
        ));
    }
    meter
        .charge(WorkBudget {
            stand_years: 0,
            solver_iters: examined,
        })
        .map_err(ScheduleError::Stopped)?;
    let problem_digest = record::problem(&problem)?;
    let mut best = None;
    let mut feasible = 0;
    let mut selected = [None; MAX_STANDS];
    for ordinal in 0..examined {
        if ordinal % 256 == 0 {
            meter.checkpoint().map_err(ScheduleError::Stopped)?;
        }
        let mut digits = ordinal;
        let mut totals = [0u64; MAX_PERIODS];
        let mut pv = 0i128;
        for (s, stand) in problem.stands.iter().enumerate().rev() {
            let radix = 1 + stand.cuts.len() as u64;
            let choice = digits % radix;
            digits /= radix;
            selected[s] = if choice == 0 {
                None
            } else {
                let cut = &stand.cuts[choice as usize - 1];
                totals[usize::from(cut.period)] += u64::from(cut.merchantable_m3);
                pv += i128::from(cut.incremental_pv_cents);
                Some(cut.period)
            };
        }
        let volumes = &totals[..periods];
        if problem.periods.iter().zip(volumes).any(|(p, v)| !(p.minimum_m3..=p.maximum_m3).contains(v))
            || problem.max_flow_change_m3.is_some_and(|limit| volumes.windows(2).any(|w| w[0].abs_diff(w[1]) > limit))
            || edges.iter().any(|&(a,b,min)| matches!((selected[a], selected[b]), (Some(x),Some(y)) if x.abs_diff(y) < min)) {
            continue;
        }
        feasible += 1;
        if best.as_ref().is_none_or(|&(value, _, _)| pv > value) {
            best = Some((pv, selected, totals));
        }
    }
    meter.checkpoint().map_err(ScheduleError::Stopped)?;
    let (pv_cents, chosen, totals) = best.ok_or(ScheduleError::Infeasible {
        problem: problem_digest,
        examined,
    })?;
    let chosen = chosen[..n].to_vec();
    let totals = totals[..periods].to_vec();
    let identity = record::solution(
        problem_digest,
        &chosen,
        &totals,
        pv_cents,
        examined,
        feasible,
    )?;
    Ok(BasketSchedule {
        problem,
        problem_digest,
        identity,
        chosen,
        totals,
        pv_cents,
        examined,
        feasible,
    })
}

fn valid_id(id: &StandId) -> bool {
    id.as_str().len() <= 128 && StandId::new(id.as_str()).is_ok()
}

#[derive(Clone)]
pub struct ScheduleState {
    schedule: Digest32,
    next: u8,
}

fn invalid_epoch() -> ControllerFailure {
    ControllerFailure {
        code: RefusalCode(606),
        field: "schedule.epoch",
        detail: "a scheduled decision requires its bound controller, annual opening and ownership tier",
    }
}

impl Controller for BasketSchedule {
    type State = ScheduleState;
    fn identity(&self) -> Digest32 {
        self.identity
    }
    fn bind(&self) -> Self::State {
        ScheduleState {
            schedule: self.identity,
            next: 0,
        }
    }
    fn state_digest(&self, state: &Self::State) -> Result<Digest32, ControllerFailure> {
        if state.schedule != self.identity || usize::from(state.next) > self.problem.periods.len() {
            return Err(invalid_epoch());
        }
        record::state(self.identity, state.next).map_err(|_| ControllerFailure {
            code: RefusalCode(218),
            field: "schedule.state",
            detail: "could not encode the canonical controller state",
        })
    }
    fn validate_frame(&self, _: &ActorFrame) -> Result<(), ControllerFailure> {
        Ok(())
    }
    fn decide(
        &self,
        state: &mut Self::State,
        frame: &ActorFrame,
        due: &[DecisionTier],
    ) -> Result<ControllerDecision, ControllerFailure> {
        let source = self.state_digest(state)?;
        let p = state.next;
        if self
            .problem
            .periods
            .get(usize::from(p))
            .is_none_or(|period| period.opening != frame.at)
            || !due.contains(&DecisionTier::Ownership)
        {
            return Err(invalid_epoch());
        }
        let mut actions = Vec::new();
        for (stand, choice) in self.problem.stands.iter().zip(&self.chosen) {
            if *choice != Some(p) {
                continue;
            }
            let mut emit = |action| {
                actions.push(ProposedAction {
                    tier: DecisionTier::Ownership,
                    ordinal: actions.len() as u32,
                    action: TierAction::Stand {
                        stand: stand.stand.clone(),
                        action,
                    },
                })
            };
            emit(Action::FinalHarvest {
                window: stand.window,
                waste: WastePolicy::LeaveOnSite,
            });
            if let Some((species, tpa)) = stand.replant {
                emit(Action::Plant {
                    species,
                    tpa,
                    stock: StockClass::BareRootCmc,
                });
            }
        }
        state.next += 1;
        Ok(ControllerDecision { source, actions })
    }
}
