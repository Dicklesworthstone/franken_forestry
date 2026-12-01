//! Standalone diagnostic identities, not the registered FMT-LB-1 binary codec.
use super::{
    DistanceBasis, NetworkEdge, RoadClass, RouteError, RouteEvidence, RouteGapReason,
    RouteProvenance, RouteTables,
};
use fforest_core::{
    canonical::{self, Canonical, Value, obj, variant},
    ids::{CellId, Digest32, EdgeId, MarketNodeId, NodeId, ProvenanceRef, UnitId},
};
use std::collections::{BTreeMap, BTreeSet};

fn cell_value(cell: &CellId) -> Value {
    obj([
        (
            "tile",
            obj([("y", cell.tile.y.to_value()), ("x", cell.tile.x.to_value())]),
        ),
        ("row", cell.row.to_value()),
        ("col", cell.col.to_value()),
    ])
}

fn basis(value: DistanceBasis) -> Value {
    match value {
        DistanceBasis::GeodesicEllipsoid => Value::str("GeodesicEllipsoid"),
        DistanceBasis::LocalTangentGround => Value::str("LocalTangentGround"),
        DistanceBasis::ProjectedGrid { max_scale_err_ppm } => variant(
            "ProjectedGrid",
            obj([("max_scale_err_ppm", max_scale_err_ppm.to_value())]),
        ),
    }
}

fn class(value: RoadClass) -> Value {
    Value::str(match value {
        RoadClass::Paved => "Paved",
        RoadClass::AllWeather => "AllWeather",
        RoadClass::DryWeather => "DryWeather",
        RoadClass::Native => "Native",
        RoadClass::Closed => "Closed",
    })
}

fn reason(value: RouteGapReason) -> Value {
    Value::str(match value {
        RouteGapReason::Closed => "Closed",
        RouteGapReason::Unattached => "Unattached",
        RouteGapReason::NoPath => "NoPath",
        RouteGapReason::MixedBasis => "MixedBasis",
    })
}

pub(super) fn network_bytes(
    edges: &BTreeMap<EdgeId, NetworkEdge>,
    one_way: &BTreeSet<EdgeId>,
    off_property: &BTreeSet<EdgeId>,
) -> Result<Vec<u8>, RouteError> {
    Ok(canonical::encode(&obj([
        ("method", Value::str("monthly-distance-routes-v1")),
        (
            "edges",
            Value::Array(
                edges
                    .values()
                    .map(|edge| {
                        obj([
                            ("id", edge.id.to_value()),
                            ("from", edge.from.to_value()),
                            ("to", edge.to.to_value()),
                            ("length_mm", edge.length_mm.to_value()),
                            ("distance_basis", basis(edge.distance_basis)),
                            ("class", class(edge.class)),
                            ("grade_permille", i32::from(edge.grade_permille).to_value()),
                            ("season", edge.season.0.to_value()),
                            ("oneway", one_way.contains(&edge.id).to_value()),
                            ("off_property", off_property.contains(&edge.id).to_value()),
                        ])
                    })
                    .collect(),
            ),
        ),
    ]))?)
}

pub(super) fn network_id(
    edges: &BTreeMap<EdgeId, NetworkEdge>,
    one_way: &BTreeSet<EdgeId>,
    off_property: &BTreeSet<EdgeId>,
) -> Result<Digest32, RouteError> {
    Ok(Digest32::derive(
        "fforest-landbase/network/graph-v1",
        &network_bytes(edges, one_way, off_property)?,
    ))
}

pub(super) fn inputs(
    network: Digest32,
    units: &BTreeSet<UnitId>,
    access: &BTreeMap<UnitId, NodeId>,
    attach: &BTreeMap<MarketNodeId, NodeId>,
    cells: &BTreeMap<NodeId, CellId>,
    markets: &BTreeMap<MarketNodeId, CellId>,
    evidence: RouteEvidence,
) -> Result<Vec<u8>, RouteError> {
    Ok(canonical::encode(&obj([
        ("network", network.to_value()),
        ("units", units.to_value()),
        (
            "access",
            Value::Array(
                access
                    .iter()
                    .map(|(unit, node)| obj([("unit", unit.to_value()), ("node", node.to_value())]))
                    .collect(),
            ),
        ),
        (
            "attach",
            Value::Array(
                attach
                    .iter()
                    .map(|(market, node)| {
                        obj([("market", market.to_value()), ("node", node.to_value())])
                    })
                    .collect(),
            ),
        ),
        (
            "node_cells",
            Value::Array(
                cells
                    .iter()
                    .map(|(node, cell)| {
                        obj([("node", node.to_value()), ("cell", cell_value(cell))])
                    })
                    .collect(),
            ),
        ),
        (
            "market_cells",
            Value::Array(
                markets
                    .iter()
                    .map(|(market, cell)| {
                        obj([("market", market.to_value()), ("cell", cell_value(cell))])
                    })
                    .collect(),
            ),
        ),
        ("oracle_lane", evidence.oracle_lane.to_value()),
        ("transfer_aoa", evidence.transfer_aoa.to_value()),
    ]))?)
}

fn provenance(row: &RouteProvenance) -> Value {
    obj([
        ("edges", row.edges.to_value()),
        ("evidence", row.evidence.to_value()),
        ("off_property_mm", row.off_property_mm.to_value()),
    ])
}

pub(super) fn provenance_ref(
    inputs: Digest32,
    row: &RouteProvenance,
) -> Result<ProvenanceRef, RouteError> {
    let bytes = canonical::encode(&obj([
        ("inputs", inputs.to_value()),
        ("record", provenance(row)),
    ]))?;
    Ok(ProvenanceRef(Digest32::derive(
        "fforest-landbase/network/provenance-v1",
        &bytes,
    )))
}

pub(super) fn tables(tables: &RouteTables) -> Result<Vec<u8>, RouteError> {
    Ok(canonical::encode(&obj([
        ("method", Value::str("monthly-distance-routes-v1")),
        ("network", tables.network.to_value()),
        ("inputs", tables.inputs.to_value()),
        ("input_data", canonical::decode(&tables.input_bytes)?),
        (
            "claims",
            Value::Array(
                tables
                    .claims
                    .iter()
                    .map(|row| {
                        obj([
                            ("from", row.from.to_value()),
                            ("to", row.to.to_value()),
                            ("distance", row.distance.to_value()),
                            ("distance_basis", basis(row.distance_basis)),
                            (
                                "class_mix",
                                Value::Array(
                                    row.class_mix
                                        .iter()
                                        .map(|(kind, distance)| {
                                            Value::Array(vec![class(*kind), distance.to_value()])
                                        })
                                        .collect(),
                                ),
                            ),
                            ("season", row.season.0.to_value()),
                            ("provenance", row.provenance.to_value()),
                        ])
                    })
                    .collect(),
            ),
        ),
        (
            "provenance",
            Value::Array(
                tables
                    .provenance
                    .iter()
                    .map(|(id, row)| obj([("id", id.to_value()), ("record", provenance(row))]))
                    .collect(),
            ),
        ),
        (
            "gaps",
            Value::Array(
                tables
                    .gaps
                    .iter()
                    .map(|row| {
                        obj([
                            ("unit", row.unit.to_value()),
                            ("node", row.node.to_value()),
                            ("season", row.season.0.to_value()),
                            ("reason", reason(row.reason)),
                        ])
                    })
                    .collect(),
            ),
        ),
    ]))?)
}
