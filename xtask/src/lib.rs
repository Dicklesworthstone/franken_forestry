#![forbid(unsafe_code)]
//! xtask helpers: std only, and no forestry crate (layer T, §36.1).

// L-08 lift: its bytes must stay the origin's (xtask check-lifts, BD-017), so rustfmt leaves it alone.
#[rustfmt::skip]
pub mod blake3;
#[cfg(test)]
mod blake3_b3sum;
pub mod gates;
pub mod p8;
pub mod refusals;
pub mod sha256;
pub mod stack;
#[cfg(test)]
mod testkit;
pub mod toml;
