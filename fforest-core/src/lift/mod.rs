//! §31.7 lifts into fforest-core: byte copies of FrankenSim at the FF-SIM-00 pin, each the origin blob after its
//! `registries/lifts.toml` row's patches, replayed by `xtask check-lifts` and never edited in place (INV-SCOPE-3).
//! This file is forestry's own and carries no provenance header; each lift bead adds only its own line.

// Each lift's bytes must stay its patch's replay (xtask check-lifts), so rustfmt leaves them alone.
#[rustfmt::skip]
pub mod hash;
#[rustfmt::skip]
pub mod philox;

#[cfg(test)]
mod golden;
