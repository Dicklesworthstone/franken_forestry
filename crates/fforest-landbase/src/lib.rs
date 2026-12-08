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

pub mod amend;
pub mod coverage;
pub mod manifest;
pub mod network;
pub mod terrain;

pub use amend::{AmendOp, AmendmentFaceMap, LandbaseAmendment};

pub use coverage::{
    Adjacency, AgentCode, AreaError, AreaGis, CellCoverage, Coverage, CoverageAtom,
    CoverageDictionaries, CoverageError, CoverageIndex, ExternalOpening, FaceId, FaceIncidence,
    HarvestUnit, OpeningKind, OpeningRecord, TileAtoms, UnitArea, UnitRef, projection_bound_cm2,
};

pub use manifest::{
    CrsCode, FMT_LB1_MANIFEST_DOMAIN, LandbaseManifest, LandbaseTypeError, LocalMetricSpec,
    Producer, SourceInput, TRANSFERRED_ORACLE_LABEL, UNIT_METRE, UNIT_SQUARE_METRE, VerticalRef,
    Vintage, require_certifiable, require_certifiable_producer, require_certifiable_with_id,
};

pub use network::{
    DistanceBasis, MarketAttach, NetworkEdge, NodeCell, RoadClass, RoadNetwork, RouteClaim,
    RouteError, RouteEvidence, RouteGap, RouteGapReason, RouteInputs, RoutePath, RouteProvenance,
    RouteRead, RouteTables, UnitAccess, compile_routes, route_search,
};

pub use terrain::{
    CellSlope, CellTerrain, ResolutionCertificate, SIM_THRESHOLDS, StandSite, TerrainBlock,
    TerrainClass, TerrainProfile, TerrainRead, TerrainRule, TerrainSource, UnitTerrain,
    terrain_class,
};

/// K0 kernel read API (`BD-120` placeholder; pinned `B3D-WP-04-13` method set added by `BD-132`
/// and frozen at `BD-149`). Absent evidence reads `Unknown`, never zero.
pub trait LandbaseView {}
