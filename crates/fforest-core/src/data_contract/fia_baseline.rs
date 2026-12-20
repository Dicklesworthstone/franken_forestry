//! In-memory visit alignment for FIA analyses. No codec, file or exchange
//! permission is defined here. FMT-FIAPAIR-1 is unchanged.
use super::{EcoUnitCode, EvalType, FiaPairCond, FiaPairRow, StateCode};
use crate::canonical;
use crate::ids::{Digest32, Sha256};
use crate::refusal::{REF_218, Refusal};
use crate::sha256::sha256;
use crate::time::ForestTime;
use crate::units::{Known, Ratio};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Publication {
    pub state: StateCode,
    pub kind: EvalType,
    pub id: u32,
    pub published: ForestTime,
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
    Refusal::at(REF_218, "data_contract.fia.previous_visit").expect("FIA alignment refusal")
}

#[allow(clippy::result_large_err)]
fn binding(row: &FiaPairRow) -> Result<Sha256, Refusal> {
    Ok(sha256(&canonical::to_bytes(row).map_err(|_| invalid())?))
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

    pub fn pair_id(&self) -> Digest32 {
        self.pair_id
    }

    pub fn previous_for(&self, row: &FiaPairRow) -> Result<&PreviousVisit, Refusal> {
        if row.id != self.pair_id || binding(row)? != self.binding {
            return Err(invalid());
        }
        Ok(&self.previous)
    }
}
