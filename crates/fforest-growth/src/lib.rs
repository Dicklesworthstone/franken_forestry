#![forbid(unsafe_code)]
//! Forest inventory accounting, packed stands, supplied growth, harvests and planting.
//!
//! The caller supplies admitted physical quantities and their world, Landbase
//! and calendar context. These kernels advance supplied member terms and cutting
//! prescriptions. They do not authenticate evidence, fit biological coefficients,
//! authorize treatments or write a ledger.

pub mod biophysical;
pub mod cards;
pub mod cycle;
pub mod families;
pub mod fit;
pub mod harvest;
pub mod inventory;
pub mod projection;
pub mod projection_batch;
pub mod regen;
pub mod state;
