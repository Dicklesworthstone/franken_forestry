#![forbid(unsafe_code)]
//! Forest inventory accounting, packed stands and member-term projection.
//!
//! The caller supplies admitted physical quantities and their world, Landbase
//! and calendar context. These kernels do not estimate growth, authenticate
//! evidence, fit biological coefficients or write a ledger.

pub mod inventory;
pub mod projection;
pub mod state;
