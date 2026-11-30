#![forbid(unsafe_code)]
//! FrankenForestry S0 core (std only, §31.5).

pub mod authz;
pub mod canonical;
pub mod cas;
pub mod card_conventions;
pub mod ids;
pub mod lift;
pub mod money;
pub mod refusal;
pub mod registry;
pub mod sha256;
pub mod time;
pub mod units;

// The registry grammar shares the canonical numeric formatter with tooling.
pub(crate) use canonical as canonical_json;
