#![forbid(unsafe_code)]
//! FrankenForestry S0 core (std only, §31.5).

pub mod assurance;
pub mod authz;
pub mod canonical;
pub mod card_conventions;
pub mod cas;
pub mod claim;
pub mod data_contract;
pub mod evidence_outcome;
pub mod ids;
pub mod kernelctl;
pub mod lift;
pub mod math;
pub mod money;
pub mod rand;
pub mod refusal;
pub mod registry;
pub mod sha256;
pub mod snapshot;
pub mod time;
pub mod units;

// The registry grammar shares the canonical numeric formatter with tooling.
pub(crate) use canonical as canonical_json;
