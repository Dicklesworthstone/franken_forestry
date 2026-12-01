#![forbid(unsafe_code)]
//! Pure forest inventory accounting and numerical step conservation.
//!
//! The caller supplies admitted physical quantities and their world, Landbase
//! and calendar context. These kernels do not estimate growth, authenticate
//! evidence, run a biological model or write a ledger.

pub mod inventory;
pub mod state;
