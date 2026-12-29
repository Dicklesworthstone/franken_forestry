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

pub mod codec;
pub mod crs;
pub mod model;
pub mod network;
pub mod overlay;
pub mod receipts;
pub mod topology;
pub mod validate;

pub use codec::{
    from_gpkg_blob, from_gpkg_blob_with_options, from_wkb, from_wkb_with_options, from_wkt,
    from_wkt_with_options, to_gpkg_blob, to_wkb, to_wkt,
};
pub use crs::{CrsCheck, CrsDef, CrsRows, check_declared_crs, parse_exact_decimal_ratio};
pub use model::{
    CrsEvidence, Feature, FeatureRef, Geometry, GeometryMm, Layer, Polygon, PolygonMm, ReadOptions,
    Ring, RingMm, Value,
};
pub use overlay::{
    CellCoord, GridSpec, OpeningRing, OverlayCell, OverlayFace, OverlayPolygon, OverlayResult,
    RatPoint, extract_opening_patches, largest_remainder_round, overlay_grid, pack_face_id,
    stage5_receipt_row, unpack_face_id,
};
pub use receipts::{StageReceiptRow, VectorStageCounts};
pub use validate::{validate, validate_quantized};

#[cfg(test)]
mod golden;
#[cfg(test)]
mod tests;
