#![forbid(unsafe_code)]
//! Isolated public-data ingest closure (Layer V, asupersync-free; §31.4–§31.5, §33).
//!
//! Exchanges only frozen P-8 canonical JSON formats (INV-SUB-1: `FMT-DATASRC-1`,
//! `FMT-CORPUS-1`, `FMT-FIAPAIR-1`, `FMT-COVMASK-1`, `FMT-NOTICE-1`, `FMT-DIALECT-1`, `FMT-CAS-1`) with
//! the `main` workspace through `fforest-core` (S0). Never links `fforest-ledger` or
//! `fforest-runtime`.

pub mod bin_dispatch;
pub mod clock;
pub mod compile;
pub mod confidentiality;
pub mod dialects;
pub mod fallback;
pub mod fia_roster;
pub mod leaves;
pub mod licence;
pub mod mirror;
pub mod parity;
pub mod quarantine;
pub mod revoke;
pub mod sources;
