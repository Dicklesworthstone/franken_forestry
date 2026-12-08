//! Exact monthly routes over an explicitly supplied road network (§13.4).
//!
//! M0 eligibility is exactly a non-Closed class and the month's season bit.
//! Direction and off-property flags are supplied source facts. Axle limits,
//! vehicle restrictions, legal access and booking belong to the §17 consumer;
//! no route returned here establishes those permissions or a travel time.

mod compile;
mod record;
mod search;

pub use compile::compile_routes;
pub use search::{RoadNetwork, route_search};

use crate::manifest::{LandbaseTypeError, UNIT_METRE, check_exact_qty};
use fforest_core::{
    canonical::{Canonical, Error as CanonicalError, Value},
    ids::{AoaId, CellId, Digest32, EdgeId, MarketNodeId, NodeId, ProvenanceRef, UnitId},
    refusal::{REF_107, REF_110, REF_111, REF_218, Refusal},
    time::SeasonMask,
    units::{EvidenceClass, ExactQty},
};
use std::{collections::BTreeMap, fmt, str::FromStr};

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum DistanceBasis {
    GeodesicEllipsoid,
    LocalTangentGround,
    ProjectedGrid { max_scale_err_ppm: u32 },
}

/// Declaration order is also the canonical class-mix order.
///
/// Exact P-8 / `FromStr` spellings: `Paved`, `AllWeather`, `DryWeather`, `Native`, `Closed`.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum RoadClass {
    Paved,
    AllWeather,
    DryWeather,
    Native,
    Closed,
}

impl RoadClass {
    pub const ALL: [Self; 5] = [
        Self::Paved,
        Self::AllWeather,
        Self::DryWeather,
        Self::Native,
        Self::Closed,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Paved => "Paved",
            Self::AllWeather => "AllWeather",
            Self::DryWeather => "DryWeather",
            Self::Native => "Native",
            Self::Closed => "Closed",
        }
    }
}

impl fmt::Display for RoadClass {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for RoadClass {
    type Err = LandbaseTypeError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "Paved" => Ok(Self::Paved),
            "AllWeather" => Ok(Self::AllWeather),
            "DryWeather" => Ok(Self::DryWeather),
            "Native" => Ok(Self::Native),
            "Closed" => Ok(Self::Closed),
            other => Err(LandbaseTypeError::UnknownRoadClass(other.to_owned())),
        }
    }
}

impl Canonical for RoadClass {
    fn to_value(&self) -> Value {
        Value::str(self.as_str())
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        let s = String::from_value(value)?;
        s.parse()
            .map_err(|_| CanonicalError::new(0, "invalid RoadClass spelling"))
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct NetworkEdge {
    pub id: EdgeId,
    pub from: NodeId,
    pub to: NodeId,
    pub length_mm: u64,
    pub distance_basis: DistanceBasis,
    pub class: RoadClass,
    pub grade_permille: i16,
    pub season: SeasonMask,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MarketAttach {
    pub node: MarketNodeId,
    pub at: NodeId,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct UnitAccess {
    pub unit: UnitId,
    pub node: NodeId,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct NodeCell {
    pub node: NodeId,
    pub cell: CellId,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RouteClaim {
    pub from: UnitId,
    pub to: MarketNodeId,
    /// Metres at scale 3: the mantissa is exact integer millimetres.
    pub distance: ExactQty,
    pub distance_basis: DistanceBasis,
    pub class_mix: Vec<(RoadClass, ExactQty)>,
    pub season: SeasonMask,
    pub provenance: ProvenanceRef,
}

impl RouteClaim {
    /// Construct after verifying `distance` and every `class_mix` quantity use `m` (`MeasUnit(5)`)
    /// at scale `3` (`B3D-WP-04-04`).
    pub fn new(
        from: UnitId,
        to: MarketNodeId,
        distance: ExactQty,
        distance_basis: DistanceBasis,
        class_mix: Vec<(RoadClass, ExactQty)>,
        season: SeasonMask,
        provenance: ProvenanceRef,
    ) -> Result<Self, LandbaseTypeError> {
        let claim = Self {
            from,
            to,
            distance,
            distance_basis,
            class_mix,
            season,
            provenance,
        };
        claim.validate_units()?;
        Ok(claim)
    }

    /// Check `B3D-WP-04-04` exact unit/scale bounds (`m`, scale `3`).
    pub fn validate_units(&self) -> Result<(), LandbaseTypeError> {
        check_exact_qty("RouteClaim.distance", &self.distance, UNIT_METRE, 3)?;
        for (_, qty) in &self.class_mix {
            check_exact_qty("RouteClaim.class_mix", qty, UNIT_METRE, 3)?;
        }
        Ok(())
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RouteProvenance {
    pub edges: Vec<EdgeId>,
    pub evidence: EvidenceClass,
    pub off_property_mm: u64,
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum RouteGapReason {
    Closed,
    Unattached,
    NoPath,
    MixedBasis,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RouteGap {
    pub unit: UnitId,
    pub node: MarketNodeId,
    pub season: SeasonMask,
    pub reason: RouteGapReason,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RouteRead {
    Claim(RouteClaim),
    Gap(RouteGap),
}

/// A checked shortest path. The empty path is valid when origin equals target;
/// constructing a distance claim still requires an explicit distance basis.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RoutePath {
    edges: Vec<EdgeId>,
    length_mm: u64,
}
impl RoutePath {
    pub fn edges(&self) -> &[EdgeId] {
        &self.edges
    }
    pub fn length_mm(&self) -> u64 {
        self.length_mm
    }
}

/// Source declarations, not evidence authenticated by this kernel. The caller
/// has admitted the graph, producer and area of applicability. Native graph
/// arithmetic is Derived; off-property or oracle routes are Transferred with
/// this supplied AOA. The kernel never invents one from an unsealed Landbase.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct RouteEvidence {
    pub oracle_lane: bool,
    pub transfer_aoa: AoaId,
}

/// Explicit rosters make missing attachments observable: absence of an access
/// row cannot silently remove a harvest unit from the output.
pub struct RouteInputs<'a> {
    pub units: &'a [UnitId],
    pub access: &'a [UnitAccess],
    pub attach: &'a [MarketAttach],
    pub node_cells: &'a [NodeCell],
    pub market_cells: &'a [(MarketNodeId, CellId)],
    pub evidence: RouteEvidence,
}

/// Frozen compiler output. Every supplied unit/market pair has exactly one
/// claim or gap for every month. This is not a sealed FMT-LB-1 artifact.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RouteTables {
    network: Digest32,
    inputs: Digest32,
    input_bytes: Vec<u8>,
    claims: Vec<RouteClaim>,
    provenance: BTreeMap<ProvenanceRef, RouteProvenance>,
    gaps: Vec<RouteGap>,
}
impl RouteTables {
    pub fn network_id(&self) -> Digest32 {
        self.network
    }
    pub fn inputs_id(&self) -> Digest32 {
        self.inputs
    }
    pub fn inputs_p8(&self) -> &[u8] {
        &self.input_bytes
    }
    pub fn claims(&self) -> &[RouteClaim] {
        &self.claims
    }
    pub fn gaps(&self) -> &[RouteGap] {
        &self.gaps
    }
    pub fn provenance(&self, id: ProvenanceRef) -> Option<&RouteProvenance> {
        self.provenance.get(&id)
    }
    pub fn provenance_rows(&self) -> impl Iterator<Item = (ProvenanceRef, &RouteProvenance)> {
        self.provenance.iter().map(|(id, row)| (*id, row))
    }
    /// None means the pair is outside these explicit rosters. It must not be
    /// interpreted as a closed route or a zero distance by a future view.
    pub fn route(
        &self,
        unit: UnitId,
        market: &MarketNodeId,
        month: u8,
    ) -> Result<Option<RouteRead>, RouteError> {
        month_check(month)?;
        if let Some(row) = self
            .claims
            .iter()
            .find(|row| row.from == unit && &row.to == market && row.season.contains_month(month))
        {
            return Ok(Some(RouteRead::Claim(row.clone())));
        }
        Ok(self
            .gaps
            .iter()
            .find(|row| row.unit == unit && &row.node == market && row.season.contains_month(month))
            .cloned()
            .map(RouteRead::Gap))
    }
    /// Standalone P-8 diagnostics, retaining the full graph identity. The
    /// registered binary Landbase table/root codec remains a separate layer.
    pub fn p8_bytes(&self) -> Result<Vec<u8>, RouteError> {
        record::tables(self)
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RouteError {
    InvalidIdentifier {
        kind: &'static str,
        value: String,
    },
    InvalidMonth {
        month: u8,
    },
    InvalidSeason {
        edge: EdgeId,
        mask: u16,
    },
    NonPositiveLength {
        edge: EdgeId,
    },
    DuplicateEdge {
        edge: EdgeId,
    },
    UnknownEdgeAttribute {
        attribute: &'static str,
        edge: EdgeId,
    },
    DuplicateEdgeAttribute {
        attribute: &'static str,
        edge: EdgeId,
    },
    DuplicateUnit {
        unit: UnitId,
    },
    DuplicateAccess {
        unit: UnitId,
    },
    UnknownAccessUnit {
        unit: UnitId,
    },
    DuplicateMarket {
        node: MarketNodeId,
    },
    DuplicateAttach {
        node: MarketNodeId,
    },
    UnknownAttachMarket {
        node: MarketNodeId,
    },
    DuplicateNodeCell {
        node: NodeId,
    },
    MissingNodeCell {
        node: NodeId,
    },
    LengthOverflow,
    ResourceLimit {
        resource: &'static str,
        limit: usize,
    },
    /// A zero-edge route has no edge from which to derive the required basis.
    MissingDistanceBasis {
        unit: UnitId,
        node: MarketNodeId,
    },
    Encoding(String),
}
impl RouteError {
    /// Convert this local routing error into a deterministic, catalogue-backed
    /// S0 [`Refusal`] with its exact spine exit code (never exit 1).
    pub fn to_refusal(&self) -> Refusal {
        let (code, where_) = match self {
            Self::InvalidIdentifier { .. } => (REF_110, "landbase.route.invalid_identifier"),
            Self::InvalidMonth { .. } => (REF_110, "landbase.route.invalid_month"),
            Self::InvalidSeason { .. } => (REF_110, "landbase.route.invalid_season"),
            Self::NonPositiveLength { .. } => (REF_110, "landbase.route.non_positive_length"),
            Self::DuplicateEdge { .. } => (REF_110, "landbase.route.duplicate_edge"),
            Self::UnknownEdgeAttribute { .. } => (REF_110, "landbase.route.unknown_edge_attribute"),
            Self::DuplicateEdgeAttribute { .. } => {
                (REF_110, "landbase.route.duplicate_edge_attribute")
            }
            Self::DuplicateUnit { .. } => (REF_110, "landbase.route.duplicate_unit"),
            Self::DuplicateAccess { .. } => (REF_110, "landbase.route.duplicate_access"),
            Self::UnknownAccessUnit { .. } => (REF_110, "landbase.route.unknown_access_unit"),
            Self::DuplicateMarket { .. } => (REF_110, "landbase.route.duplicate_market"),
            Self::DuplicateAttach { .. } => (REF_110, "landbase.route.duplicate_attach"),
            Self::UnknownAttachMarket { .. } => (REF_110, "landbase.route.unknown_attach_market"),
            Self::DuplicateNodeCell { .. } => (REF_110, "landbase.route.duplicate_node_cell"),
            Self::MissingNodeCell { .. } => (REF_110, "landbase.route.missing_node_cell"),
            Self::LengthOverflow => (REF_111, "landbase.route.length_overflow"),
            Self::ResourceLimit { .. } => (REF_111, "landbase.route.resource_limit"),
            Self::MissingDistanceBasis { .. } => (REF_107, "landbase.route.missing_distance_basis"),
            Self::Encoding(_) => (REF_218, "landbase.route.encoding"),
        };
        Refusal::at(code, where_).expect("owned landbase route refusal")
    }
}
impl fmt::Display for RouteError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "route input or arithmetic error: {self:?}")
    }
}
impl std::error::Error for RouteError {}
impl From<fforest_core::canonical::Error> for RouteError {
    fn from(error: fforest_core::canonical::Error) -> Self {
        Self::Encoding(error.to_string())
    }
}

fn identifier(kind: &'static str, value: &str) -> Result<(), RouteError> {
    limit("identifier bytes", value.len(), MAX_IDENTIFIER_BYTES)?;
    if fforest_core::ids::valid_key(value) {
        Ok(())
    } else {
        Err(RouteError::InvalidIdentifier {
            kind,
            value: value.into(),
        })
    }
}

// Resource ceilings for this standalone kernel, not forestry or access policy.
// Path labels store sorted edge indices, never repeated source strings.
pub const MAX_NETWORK_EDGES: usize = 16_384;
pub const MAX_NETWORK_NODES: usize = 4_096;
pub const MAX_IDENTIFIER_BYTES: usize = 256;
pub const MAX_SEARCH_WORK: usize = 1_048_576;
pub const MAX_PATH_ITEMS: usize = 131_072;
pub const MAX_ROUTE_PAIRS: usize = 1_024;

fn limit(resource: &'static str, count: usize, maximum: usize) -> Result<(), RouteError> {
    if count > maximum {
        Err(RouteError::ResourceLimit {
            resource,
            limit: maximum,
        })
    } else {
        Ok(())
    }
}
fn month_check(month: u8) -> Result<(), RouteError> {
    if (1..=12).contains(&month) {
        Ok(())
    } else {
        Err(RouteError::InvalidMonth { month })
    }
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod refusal_adapter_tests {
    use super::*;
    use fforest_core::refusal::row;

    #[test]
    fn every_route_error_variant_maps_to_owned_refusal() {
        let edge = EdgeId("E-1".into());
        let unit = UnitId(1);
        let node = NodeId("N-1".into());
        let market = MarketNodeId("M-1".into());
        let cases = [
            RouteError::InvalidIdentifier {
                kind: "node",
                value: "bad".into(),
            },
            RouteError::InvalidMonth { month: 0 },
            RouteError::InvalidSeason {
                edge: edge.clone(),
                mask: 0,
            },
            RouteError::NonPositiveLength { edge: edge.clone() },
            RouteError::DuplicateEdge { edge: edge.clone() },
            RouteError::UnknownEdgeAttribute {
                attribute: "one_way",
                edge: edge.clone(),
            },
            RouteError::DuplicateEdgeAttribute {
                attribute: "one_way",
                edge,
            },
            RouteError::DuplicateUnit { unit },
            RouteError::DuplicateAccess { unit },
            RouteError::UnknownAccessUnit { unit },
            RouteError::DuplicateMarket {
                node: market.clone(),
            },
            RouteError::DuplicateAttach {
                node: market.clone(),
            },
            RouteError::UnknownAttachMarket {
                node: market.clone(),
            },
            RouteError::DuplicateNodeCell { node: node.clone() },
            RouteError::MissingNodeCell { node },
            RouteError::LengthOverflow,
            RouteError::ResourceLimit {
                resource: "edges",
                limit: 1,
            },
            RouteError::MissingDistanceBasis { unit, node: market },
            RouteError::Encoding("bad p8".into()),
        ];
        for err in cases {
            let refusal = err.to_refusal();
            let entry = row(refusal.code()).expect("catalogue row exists");
            assert_eq!(refusal.exit(), entry.exit);
            assert_ne!(refusal.exit().0, 1);
            assert!(!refusal.code().is_retired());
        }
    }
}
