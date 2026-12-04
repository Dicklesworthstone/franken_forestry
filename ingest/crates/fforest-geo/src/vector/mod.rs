//! Vector geometry. The exact predicates are the §31.7 L-05 lift: byte copies of FrankenSim's
//! `fs-ivl/src/{predicates.rs, expansion.rs}` at the FF-SIM-00 pin, each the origin blob after its
//! `registries/lifts.toml` row's patches, replayed by `xtask check-lifts` and never edited in place (INV-SCOPE-3).
//! This file is forestry's own and carries no provenance header.
//!
//! Every orientation, in-circle and in-sphere test in this crate goes through [`predicates`], never a float
//! determinant (B3D-WP-04-12: BD-135's validity checks and BD-137's overlay use only these predicates).

// Each lift's bytes must stay its patch's replay (xtask check-lifts), so rustfmt leaves them alone.
#[rustfmt::skip]
pub mod predicates;
// fs-ivl's lib.rs declares `expansion` beside `predicates`; predicates.rs reaches it as `super::expansion` (L-05's
// one prefix rewrite), and the file keeps the module path the lift decision names (B3D-WP-14-02).
#[rustfmt::skip]
#[path = "predicates/expansion.rs"]
pub mod expansion;

#[cfg(test)]
mod golden;
