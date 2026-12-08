#![forbid(unsafe_code)]

//! Sealed, coordinate-free Landbase contract and kernels (Layer K0, main closure, std-only;
//! §13.1–§13.5, `B3D-WP-04-01`).
//!
//! Exactly five modules (`manifest`, `coverage`, `terrain`, `network`, `amend`). Every public
//! type is re-exported at the crate root; S0 handles (`CellId`, `TileId`, `UnitId`, `LandbaseId`,
//! `FootprintRef`, `FootprintGranularity`, `EcoUnitCode`, `FvsSnEcoUnit`) live in `fforest-core`
//! and are never redefined here:
//!
//! ```compile_fail
//! use fforest_landbase::CellId;
//! ```
//! ```compile_fail
//! use fforest_landbase::EcoUnitCode;
//! ```
//! ```compile_fail
//! use fforest_landbase::FvsSnEcoUnit;
//! ```
//!
//! `SourceInput.sha256` is strictly [`fforest_core::ids::Sha256`], never `Digest32`:
//!
//! ```compile_fail
//! use fforest_core::data_contract::LicenceTier;
//! use fforest_core::ids::{Digest32, SourceRef};
//! use fforest_landbase::{SourceInput, Vintage};
//! let _ = SourceInput {
//!     source: SourceRef(Digest32([0; 32])),
//!     sha256: Digest32([0; 32]),
//!     tier: LicenceTier::T1PublicDomain,
//!     vintage: Vintage { year: 2026, edition: "v1".into() },
//! };
//! ```
//!
//! `UnitRef` is a typed coverage handle and never wraps `UnitId`:
//!
//! ```compile_fail
//! use fforest_core::ids::UnitId;
//! use fforest_landbase::UnitRef;
//! let _ = UnitRef::Unit(UnitId(1));
//! ```
//!
//! No `Default` impl exists on types whose zero value would mean flat ground, never cut, not
//! adjacent, or empty coverage (`INV-LB-7`):
//!
//! ```compile_fail
//! let _ = fforest_landbase::CellTerrain::default();
//! ```
//! ```compile_fail
//! let _ = fforest_landbase::Adjacency::default();
//! ```
//! ```compile_fail
//! let _ = fforest_landbase::Coverage::default();
//! ```
//! ```compile_fail
//! let _ = fforest_landbase::UnitTerrain::default();
//! ```
//!
//! Retired §13.6 codes `133` and `137` have no constant (`B3D-WP-04-09`, `BD-122`):
//!
//! ```compile_fail
//! let _ = fforest_core::refusal::REF_133;
//! ```
//! ```compile_fail
//! let _ = fforest_core::refusal::REF_137;
//! ```
//!
//! Neither [`Landbase`] nor [`LandbaseView`] exposes `area_legal` (`INV-LB-2`, `B3D-WP-04-25`):
//!
//! ```compile_fail
//! fn check(lb: &fforest_landbase::Landbase, u: &fforest_landbase::UnitRef) {
//!     let _ = lb.area_legal(u);
//! }
//! ```
//! ```compile_fail
//! fn check<V: fforest_landbase::LandbaseView>(v: &V, u: &fforest_landbase::UnitRef) {
//!     let _ = v.area_legal(u);
//! }
//! ```
//!
//! Sealed [`LandbaseManifest`] cannot be mutated after [`load`] (`sealed_manifest_has_no_setter`,
//! `INV-LB-9`, `BD-124`, `B3D-WP-04-31`):
//!
//! ```compile_fail
//! fn sealed_manifest_has_no_setter(lb: &mut fforest_landbase::Landbase) {
//!     let _ = lb.manifest_mut();
//! }
//! ```
//! ```compile_fail
//! fn sealed_manifest_immutable(lb: &fforest_landbase::Landbase) {
//!     lb.manifest().cell_m = 10;
//! }
//! ```

pub mod amend;
pub mod coverage;
pub mod manifest;
pub mod network;
pub mod terrain;

pub use amend::{AmendOp, AmendmentFaceMap, LandbaseAmendment};

pub use coverage::{
    Adjacency, AgentCode, AreaError, AreaGis, CellCoverage, Coverage, CoverageAtom,
    CoverageDictionaries, CoverageError, CoverageIndex, ExternalOpening, FaceId, FaceIncidence,
    HarvestUnit, OpeningKind, OpeningRecord, PlotJoinTarget, TileAtoms, UnitArea, UnitRef,
    UnknownCause, area_bound, check_area_gis_class, check_inv_lb1, check_support_resolution,
    projection_bound_cm2, refuse_136, refuse_plot_recovery,
};

pub use manifest::{
    AreaRow, CertificateRow, CrsCode, Direction, FMT_LB1_AOA_DOMAIN,
    FMT_LB1_FOOTPRINT_ATOMS_DOMAIN, FMT_LB1_FOOTPRINT_FACES_DOMAIN, FMT_LB1_MAGIC,
    FMT_LB1_MANIFEST_DOMAIN, FMT_LB1_ROOT_DOMAIN, FMT_LB1_TRANSFORM_DOMAIN, FMT_LB1_VERSION,
    FaceOrderKey, FootprintRow, Formation, FuelConnectivity, Knownness, Landbase, LandbaseArtifact,
    LandbaseManifest, LandbaseTypeError, LocalMetricSpec, MVC0_OPENINGS_KNOWN_FROM_US, Producer,
    RouteProvenanceRow, Sealed, SourceInput, StageReceipt, StreamCrossing, SupersessionError,
    TABLE_KEYS, TRANSFERRED_ORACLE_LABEL, Tables, TileAtomGroup, TileSumRow, TransformReceipt,
    TransformStep, UNIT_METRE, UNIT_SQUARE_METRE, UnitFormation, UnitShape, UnknownTally,
    VerticalRef, Vintage, aoa_for_landbase, canonical_face_order, compute_table_digests, decode,
    encode, encode_structural, footprint_atoms_digest, footprint_faces_digest, load,
    require_certifiable, require_certifiable_producer, require_certifiable_with_id, root,
    root_from_digests, try_root, validate_vintage_supersession,
};

pub use network::{
    DistanceBasis, MarketAttach, NetworkEdge, NodeCell, RoadClass, RoadNetwork, RouteClaim,
    RouteError, RouteEvidence, RouteGap, RouteGapReason, RouteInputs, RoutePath, RouteProvenance,
    RouteRead, RouteTables, UnitAccess, compile_routes, route_search,
};

pub use terrain::{
    CellSlope, CellTerrain, ResolutionCertificate, SIM_THRESHOLDS, StandSite, TerrainBlock,
    TerrainClass, TerrainProfile, TerrainRead, TerrainRule, TerrainSource, UnitTerrain, refuse_138,
    terrain_class, unit_meets_subgrid,
};

/// K0 kernel read API (`BD-120` placeholder; pinned `B3D-WP-04-13` method set added by `BD-132`
/// and frozen at `BD-149`). Absent evidence reads `Unknown`, never zero.
pub trait LandbaseView {}

/// Marker trait for downstream carriers whose canonical identity binds a sealed [`LandbaseId`]
/// (`WorldSpec` seed, `EvidenceCut`, `PlanCertificate`; `BD-124`, `INV-LB-9`, `B3D-WP-04-31 (2)`).
pub trait BindsLandbase {
    fn landbase(&self) -> &fforest_core::ids::LandbaseId;
}
