//! Anytime-valid forecast monitors. `eproc` is the §31.7 L-04 lift of FrankenSim's fs-eproc at the FF-SIM-00 pin:
//! byte copies of the origin files after their `registries/lifts.toml` patches, replayed by `xtask check-lifts` and
//! never edited in place (INV-SCOPE-3). This file is forestry's own and carries no provenance header; the forestry
//! monitors (BD-274, BD-650) live beside the lift, and each bead adds only its own lines.

// The lifted bytes must stay their patches' replay (xtask check-lifts), so rustfmt leaves them alone.
#[rustfmt::skip]
pub mod eproc;

#[cfg(test)]
mod eproc_golden;
