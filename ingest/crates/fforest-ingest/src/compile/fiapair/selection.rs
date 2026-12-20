//! Publication cuts apply before selecting plot visits. The same EVALID may
//! serve several types, but each state/type/cut has exactly one selected ID.

use std::collections::{BTreeMap, BTreeSet};

use fforest_core::data_contract::{EvalType, StateCode};
use fforest_core::refusal::{REF_257, Refusal};
use fforest_core::time::{CivilDate, ForestTime, MICROS_PER_DAY};

use super::{FiaCompileSpec, StatePanel, Visit};

pub(super) type EvaluationIds = Vec<(StateCode, EvalType, u32)>;
const TYPES: [EvalType; 4] = [
    EvalType::ExpCurr,
    EvalType::ExpGrow,
    EvalType::ExpMort,
    EvalType::ExpRemv,
];

/// The first mirror record containing this evaluation, if available.
/// Use one entry per (state, type, EVALID) in the source panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Evaluation {
    pub kind: EvalType,
    pub id: u32,
    pub end_invyr: u16,
    pub first_seen: Option<ForestTime>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Selection {
    pub state: StateCode,
    pub kind: EvalType,
    pub id: u32,
    pub published: ForestTime,
    pub used_lag: bool,
    pub holdout: bool,
}

fn invalid() -> Refusal {
    Refusal::at(REF_257, "ingest.fiapair.evaluation").expect("registered evaluation refusal")
}

impl Evaluation {
    pub fn published(&self) -> Result<ForestTime, Refusal> {
        if self.id == 0 || self.end_invyr == 0 {
            return Err(invalid());
        }
        if let Some(at) = self.first_seen {
            if at.to_civil().0.year() < i32::from(self.end_invyr) {
                return Err(invalid());
            }
            return Ok(at);
        }
        // GATE-TIME-01 uses 2,629,746 seconds per mean month. Apply the
        // 14.4-month upper lag in exact microseconds to inventory year-end.
        let dec31 = CivilDate::new(i32::from(self.end_invyr), 12, 31).map_err(|_| invalid())?;
        ForestTime::from_civil(dec31, MICROS_PER_DAY - 1)
            .and_then(|t| t.checked_add_micros(144 * 2_629_746 * 100_000))
            .ok_or_else(invalid)
    }
}

pub(super) struct Cuts {
    inventory: BTreeMap<(EvalType, u32), u16>,
    training: BTreeSet<(EvalType, u32)>,
    held: BTreeSet<(EvalType, u32)>,
}

impl Cuts {
    pub(super) fn select(
        panel: &StatePanel,
        spec: &FiaCompileSpec,
        selected: &mut Vec<Selection>,
    ) -> Result<Self, Refusal> {
        let mut inventory = BTreeMap::new();
        let mut dates = BTreeMap::new();
        let mut latest = BTreeMap::new();
        for &e in &panel.evaluations {
            let published = e.published()?;
            if inventory.insert((e.kind, e.id), e.end_invyr).is_some() {
                return Err(invalid());
            }
            let origin = (e.end_invyr, e.first_seen);
            if dates.insert(e.id, origin).is_some_and(|v| v != origin) {
                return Err(invalid());
            }
            if published > spec.as_of {
                continue;
            }
            let key = (published > spec.train_as_of, e.kind);
            let candidate = (published, e.id, e.first_seen.is_none());
            if latest.get(&key).is_none_or(|&old| old < candidate) {
                latest.insert(key, candidate);
            }
        }
        let mut training = BTreeSet::new();
        let mut held = BTreeSet::new();
        for (holdout, ids) in [(false, &mut training), (true, &mut held)] {
            for kind in TYPES {
                let &(published, id, used_lag) =
                    latest.get(&(holdout, kind)).ok_or_else(invalid)?;
                selected.push(Selection {
                    state: panel.state,
                    kind,
                    id,
                    published,
                    used_lag,
                    holdout,
                });
                if matches!(kind, EvalType::ExpGrow | EvalType::ExpMort) {
                    ids.insert((kind, id));
                }
            }
        }
        Ok(Self {
            inventory,
            training,
            held,
        })
    }

    /// Plot memberships are assessed against pinned selections. A plot may
    /// occur in many releases, but its stem measurements are read only once.
    pub(super) fn classify(&self, visit: &Visit, cut_year: i32) -> Result<Option<bool>, Refusal> {
        for key in &visit.membership {
            if self.inventory.get(key).is_none_or(|&end| visit.year > end) {
                return Err(invalid());
            }
        }
        if !visit.membership.is_disjoint(&self.training) {
            if i32::from(visit.year) > cut_year {
                return Err(invalid());
            }
            Ok(Some(false))
        } else if i32::from(visit.year) > cut_year && !visit.membership.is_disjoint(&self.held) {
            Ok(Some(true))
        } else {
            Ok(None)
        }
    }
}

pub(super) fn ids(selected: &[Selection], holdout: bool) -> EvaluationIds {
    selected
        .iter()
        .filter(|s| s.holdout == holdout)
        .map(|s| (s.state, s.kind, s.id))
        .collect()
}
