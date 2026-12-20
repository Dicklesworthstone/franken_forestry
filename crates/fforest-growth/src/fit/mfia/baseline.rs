//! Bind the previous-visit inputs to the exact S0 row before assigning stems.
use super::super::design::checked_conditions;
use super::{MfiaDesign, bad};
use fforest_core::canonical::{self, Canonical};
use fforest_core::data_contract::{
    EcoUnitCode, EvalType, FiaPairCond, FiaPairCorpus, FiaPairRow, FiaTreeStatus, StateCode,
};
use fforest_core::ids::{Digest32, Sha256};
use fforest_core::refusal::{REF_257, REF_258, Refusal};
use fforest_core::sha256::sha256;
use fforest_core::time::ForestTime;
use fforest_core::units::{Known, Ratio};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Publication {
    pub state: StateCode,
    pub kind: EvalType,
    pub id: u32,
    pub published: ForestTime,
}

fn wrong_eval() -> Refusal {
    Refusal::at(REF_257, "growth.mfia.evaluations").expect("registered EVALID refusal")
}

#[allow(clippy::result_large_err)]
pub(super) fn check_publications(
    train: &FiaPairCorpus,
    dates: &[Publication],
) -> Result<(), Refusal> {
    let mut states = BTreeSet::new();
    for snap in &train.snapshots {
        let code = match &snap.state.0 {
            b"TX" => "48",
            b"LA" => "22",
            b"MS" => "28",
            b"AL" => "01",
            _ => return Err(wrong_eval()),
        };
        if snap.content_sha256 == Sha256::default() {
            return Err(Refusal::at(REF_258, "growth.mfia.unpinned").expect("snapshot refusal"));
        }
        states.insert(code);
    }
    let required: BTreeSet<_> = train.evalids.iter().copied().collect();
    if required.len() != dates.len() || required.len() != states.len() * 4 {
        return Err(wrong_eval());
    }
    let mut seen = BTreeSet::new();
    let mut issued = BTreeMap::new();
    for &p in dates {
        if !required.contains(&(p.state, p.kind, p.id))
            || p.id == 0
            || p.published > train.as_of
            || !seen.insert((p.state, p.kind))
            || !train.snapshots.iter().any(|s| s.state == p.state)
            || issued
                .insert((p.state, p.id), p.published)
                .is_some_and(|date| date != p.published)
        {
            return Err(wrong_eval());
        }
    }
    for row in &train.pairs {
        let county = row.county.as_str();
        if !states.contains(&county[..2])
            || &county[2..] == "000"
            || i32::from(row.meas_year) > train.as_of.to_civil().0.year()
        {
            return Err(wrong_eval());
        }
    }
    Ok(())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum PlotBasis {
    Microplot,
    Subplot,
    Macroplot,
}

#[derive(Clone, PartialEq)]
pub struct PreviousCondition {
    pub row: FiaPairCond,
    pub sampled: BTreeMap<PlotBasis, Ratio>,
}

/// Companion data used while the linked visits are in memory. A None link
/// denotes an entirely new condition. Entrants lack an initial plot basis.
pub struct PreviousVisit {
    pub year: u16,
    pub eco: Known<EcoUnitCode>,
    pub conditions: Vec<PreviousCondition>,
    pub previous_by_current: BTreeMap<u8, Option<u8>>,
    pub initial_basis: Vec<Option<PlotBasis>>,
}

pub struct Baseline {
    pair_id: Digest32,
    binding: Sha256,
    previous: PreviousVisit,
}

fn invalid() -> Refusal {
    bad("growth.mfia.previous_visit")
}

#[allow(clippy::result_large_err)]
fn binding(row: &FiaPairRow) -> Result<Sha256, Refusal> {
    Ok(sha256(&canonical::to_bytes(row).map_err(|_| invalid())?))
}

#[allow(clippy::result_large_err)]
pub(super) fn index(
    rows: &[Baseline],
    count: usize,
) -> Result<BTreeMap<Digest32, &Baseline>, Refusal> {
    let all: BTreeMap<_, _> = rows.iter().map(|b| (b.pair_id, b)).collect();
    if all.len() != rows.len() || rows.len() != count {
        return Err(invalid());
    }
    Ok(all)
}

#[allow(clippy::result_large_err)]
fn add_share(total: &mut Ratio, share: Ratio) -> Result<(), Refusal> {
    *total = total.checked_add(share).ok_or_else(invalid)?;
    if share <= Ratio::ZERO || *total > Ratio::ONE {
        return Err(invalid());
    }
    Ok(())
}

#[allow(clippy::result_large_err)]
impl Baseline {
    /// Freeze positional plot bases with the exact row order to prevent stale
    /// joins. This checks the input identity, not the source's authenticity.
    pub fn bind(row: &FiaPairRow, previous: PreviousVisit) -> Result<Self, Refusal> {
        if row.prev_meas_year != previous.year || row.stems.len() != previous.initial_basis.len() {
            return Err(invalid());
        }
        Ok(Self {
            pair_id: row.id,
            binding: binding(row)?,
            previous,
        })
    }

    pub(super) fn collect(&self, row: &FiaPairRow, design: &mut MfiaDesign) -> Result<(), Refusal> {
        let current = checked_conditions(row)?;
        let old = &self.previous;
        if binding(row)? != self.binding || !current.keys().eq(old.previous_by_current.keys()) {
            return Err(invalid());
        }
        let eco = match &old.eco {
            Known::Is(code) => {
                Some(EcoUnitCode::from_value(&code.to_value()).map_err(|_| invalid())?)
            }
            Known::Unknown(_) => None,
        };
        let mut groups = BTreeMap::new();
        let mut sampled = BTreeMap::new();
        let mut prop = Ratio::ZERO;
        for condition in &old.conditions {
            let c = &condition.row;
            c.validate().map_err(|_| invalid())?;
            if c.cond_id == 0 || groups.insert(c.cond_id, (condition, Vec::new())).is_some() {
                return Err(invalid());
            }
            add_share(&mut prop, c.condprop)?;
            for (&basis, &area) in &condition.sampled {
                add_share(sampled.entry(basis).or_insert(Ratio::ZERO), area)?;
            }
        }

        let linked: BTreeSet<_> = old
            .previous_by_current
            .values()
            .copied()
            .flatten()
            .collect();
        if linked.iter().any(|id| !groups.contains_key(id)) {
            return Err(invalid());
        }
        design.support.new_conditions += old
            .previous_by_current
            .values()
            .filter(|id| id.is_none())
            .count();
        for (stem, &basis) in row.stems.iter().zip(&old.initial_basis) {
            if (stem.status == FiaTreeStatus::Ingrowth) != basis.is_none() {
                return Err(invalid());
            }
            let Some(prior) = old.previous_by_current[&stem.cond_id] else {
                if basis.is_some() {
                    return Err(invalid());
                }
                continue;
            };
            let (condition, entries) = groups.get_mut(&prior).ok_or_else(invalid)?;
            let share = match basis {
                Some(b) => Some(*condition.sampled.get(&b).ok_or_else(invalid)?),
                None => None,
            };
            entries.push((stem, share));
        }
        let before = design.support.eligible_conditions;
        for (id, (condition, stems)) in groups {
            design.support.previous_conditions += 1;
            if condition.row.stdorgcd != 1 || condition.row.fortypcd != 161 {
                continue;
            }
            // No recorded successor or no sampled basis cannot be counted
            // as a remeasured condition with zero ingrowth.
            if !linked.contains(&id) || condition.sampled.is_empty() {
                return Err(invalid());
            }
            design.support.eligible_conditions += 1;
            super::roster::collect(design, row, &condition.row, &eco, stems)?;
        }
        if design.support.eligible_conditions == before {
            return Err(invalid());
        }
        Ok(())
    }
}
