#![forbid(unsafe_code)]

//! Coordinate-free Landbase kernels. The network compiler operates on explicit
//! caller-admitted graph facts; it does not load or seal a Landbase artifact.

pub mod network;

pub use network::{
    DistanceBasis, MarketAttach, NetworkEdge, NodeCell, RoadClass, RoadNetwork, RouteClaim,
    RouteError, RouteEvidence, RouteGap, RouteGapReason, RouteInputs, RoutePath, RouteProvenance,
    RouteRead, RouteTables, UnitAccess, compile_routes, route_search,
};
