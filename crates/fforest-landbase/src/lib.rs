#![forbid(unsafe_code)]

//! Coordinate-free Landbase coverage and road network kernels.

pub mod coverage;
pub mod network;
pub mod terrain;

pub use coverage::{
    CellCoverage, CoverageAtom, CoverageDictionaries, CoverageError, CoverageIndex, FaceId,
    TileAtoms, UnitRef,
};

pub use network::{
    DistanceBasis, MarketAttach, NetworkEdge, NodeCell, RoadClass, RoadNetwork, RouteClaim,
    RouteError, RouteEvidence, RouteGap, RouteGapReason, RouteInputs, RoutePath, RouteProvenance,
    RouteRead, RouteTables, UnitAccess, compile_routes, route_search,
};

pub use terrain::{
    CellSlope, TerrainBlock, TerrainClass, TerrainProfile, TerrainRead, TerrainRule, TerrainSource,
    terrain_class,
};
