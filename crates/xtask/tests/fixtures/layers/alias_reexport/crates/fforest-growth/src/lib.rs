#![forbid(unsafe_code)]

pub mod shim;
use fforest_ledger as ledger;

/// Planted K1 -> S1 back-edge through a crate alias.
pub fn record(_: ledger::Ledger) {}
