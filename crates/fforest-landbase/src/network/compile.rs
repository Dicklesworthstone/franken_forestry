use super::{
    MAX_NETWORK_NODES, MAX_ROUTE_PAIRS, RoadClass, RoadNetwork, RouteClaim, RouteError,
    RouteEvidence, RouteGap, RouteGapReason, RouteInputs, RoutePath, RouteProvenance, RouteTables,
    identifier, limit, record, search::SearchWork,
};
use crate::{Landbase, Producer};
use fforest_core::{
    ids::{AoaId, CellId, Digest32, EdgeId, MarketNodeId, UnitId},
    refusal::{REF_218, Refusal},
    time::SeasonMask,
    units::{EvidenceClass, ExactQty, MeasUnit},
};
use std::collections::{BTreeMap, BTreeSet};

/// Compile all twelve months for every explicitly named unit/market pair.
/// Missing unit access or invalid market attachment produces Unattached;
/// absence of a supplied network layer belongs to the future Landbase loader
/// and must not be replaced by an empty graph here.
pub fn compile_routes(
    network: &RoadNetwork,
    input: RouteInputs<'_>,
) -> Result<RouteTables, RouteError> {
    limit("unit roster", input.units.len(), MAX_ROUTE_PAIRS)?;
    limit("market roster", input.market_cells.len(), MAX_ROUTE_PAIRS)?;
    limit("unit access rows", input.access.len(), MAX_ROUTE_PAIRS)?;
    limit(
        "market attachment rows",
        input.attach.len(),
        MAX_ROUTE_PAIRS,
    )?;
    limit("node-cell rows", input.node_cells.len(), MAX_NETWORK_NODES)?;
    limit(
        "unit-market pairs",
        input.units.len() * input.market_cells.len(),
        MAX_ROUTE_PAIRS,
    )?;
    let mut units = BTreeSet::new();
    for &unit in input.units {
        if !units.insert(unit) {
            return Err(RouteError::DuplicateUnit { unit });
        }
    }
    let mut markets = BTreeMap::new();
    for (node, cell) in input.market_cells {
        identifier("MarketNodeId", node.as_str())?;
        if markets.insert(node.clone(), *cell).is_some() {
            return Err(RouteError::DuplicateMarket { node: node.clone() });
        }
    }
    let mut access = BTreeMap::new();
    for row in input.access {
        identifier("NodeId", row.node.as_str())?;
        if !units.contains(&row.unit) {
            return Err(RouteError::UnknownAccessUnit { unit: row.unit });
        }
        if access.insert(row.unit, row.node.clone()).is_some() {
            return Err(RouteError::DuplicateAccess { unit: row.unit });
        }
    }
    let mut attach = BTreeMap::new();
    for row in input.attach {
        identifier("MarketNodeId", row.node.as_str())?;
        identifier("NodeId", row.at.as_str())?;
        if !markets.contains_key(&row.node) {
            return Err(RouteError::UnknownAttachMarket {
                node: row.node.clone(),
            });
        }
        if attach.insert(row.node.clone(), row.at.clone()).is_some() {
            return Err(RouteError::DuplicateAttach {
                node: row.node.clone(),
            });
        }
    }
    let mut cells = BTreeMap::new();
    for row in input.node_cells {
        identifier("NodeId", row.node.as_str())?;
        if cells.insert(row.node.clone(), row.cell).is_some() {
            return Err(RouteError::DuplicateNodeCell {
                node: row.node.clone(),
            });
        }
    }
    for node in network.nodes() {
        if !cells.contains_key(node) {
            return Err(RouteError::MissingNodeCell { node: node.clone() });
        }
    }
    let input_bytes = record::inputs(
        network.id(),
        &units,
        &access,
        &attach,
        &cells,
        &markets,
        input.evidence,
    )?;
    let inputs = Digest32::derive("fforest-landbase/network/compile-inputs-v1", &input_bytes);
    let mut output = RouteTables {
        network: network.id(),
        inputs,
        input_bytes,
        claims: Vec::new(),
        provenance: BTreeMap::new(),
        gaps: Vec::new(),
    };
    let mut work = SearchWork::new();
    for unit in units {
        for (market, haul_cell) in &markets {
            let endpoints = access
                .get(&unit)
                .zip(attach.get(market))
                .filter(|(origin, target)| {
                    network.contains_node(origin)
                        && network.contains_node(target)
                        && cells.get(*target) == Some(haul_cell)
                });
            let Some((origin, target)) = endpoints else {
                output.gaps.push(gap(
                    unit,
                    market,
                    RouteGapReason::Unattached,
                    SeasonMask::ALL_YEAR,
                ));
                continue;
            };
            if !network.connected(origin, target, &mut work)? {
                output.gaps.push(gap(
                    unit,
                    market,
                    RouteGapReason::NoPath,
                    SeasonMask::ALL_YEAR,
                ));
                continue;
            }
            let mut winners: BTreeMap<Vec<_>, (RoutePath, u16)> = BTreeMap::new();
            let mut unavailable = BTreeMap::<RouteGapReason, u16>::new();
            for month in 1..=12 {
                let bit = 1 << (month - 1);
                match network.search(origin, target, month, &mut work)? {
                    None => *unavailable.entry(RouteGapReason::Closed).or_default() |= bit,
                    Some(path) => {
                        let Some(first) = path.edges.first() else {
                            return Err(RouteError::MissingDistanceBasis {
                                unit,
                                node: market.clone(),
                            });
                        };
                        let basis = network.edges[first].distance_basis;
                        if path
                            .edges
                            .iter()
                            .any(|id| network.edges[id].distance_basis != basis)
                        {
                            *unavailable.entry(RouteGapReason::MixedBasis).or_default() |= bit;
                            continue;
                        }
                        winners
                            .entry(path.edges.clone())
                            .and_modify(|(_, mask)| *mask |= bit)
                            .or_insert((path, bit));
                    }
                }
            }
            for (_, (path, mask)) in winners {
                append_claim(
                    network,
                    unit,
                    market,
                    path,
                    SeasonMask(mask),
                    input.evidence,
                    &mut output,
                )?;
            }
            for (reason, mask) in unavailable {
                output
                    .gaps
                    .push(gap(unit, market, reason, SeasonMask(mask)));
            }
        }
    }
    output
        .claims
        .sort_by(|a, b| (a.from, &a.to, a.season.0).cmp(&(b.from, &b.to, b.season.0)));
    output
        .gaps
        .sort_by(|a, b| (a.unit, &a.node, a.season.0).cmp(&(b.unit, &b.node, b.season.0)));
    Ok(output)
}

impl RouteEvidence {
    /// Bind transferred oracle routes to the original CSV bundle. The landbase
    /// root cannot be used here because the routes themselves are part of it.
    pub fn oracle(intermediates: Digest32) -> Self {
        Self {
            oracle_lane: true,
            transfer_aoa: AoaId(Digest32::derive(
                "FMT-LB-1/oracle-route-aoa",
                &intermediates.0,
            )),
        }
    }
}

impl Landbase {
    /// Recover the checked route compiler output for a loaded GDAL landbase.
    ///
    /// FMT-LB-1 omits these three source declarations. Every claim's provenance
    /// binds the original graph, full market roster, cells, and producer evidence.
    /// With gaps alone there is no such binding, so we cannot attest a replay.
    /// This verifies reproducibility of the sealed routes, not legal access.
    pub fn replay_oracle_routes(
        &self,
        one_way: &[EdgeId],
        off_property: &[EdgeId],
        market_cells: &[(MarketNodeId, CellId)],
    ) -> Result<RouteTables, Refusal> {
        let refuse = |at| Refusal::at(REF_218, at).expect("fixed route replay locator");
        if !matches!(&self.manifest().producer, Producer::ExternalOracle { tool, .. } if tool == "gdal")
        {
            return Err(refuse("landbase.route.oracle_required"));
        }
        let tables = self.tables();
        if tables.routes.is_empty() {
            return Err(refuse("landbase.route.no_bound_path"));
        }
        let intermediates = tables
            .receipts
            .iter()
            .find(|r| r.stage == 2 && r.name == "oracle_recipe")
            .and_then(|r| r.outputs.iter().find(|(key, _)| key == "intermediates"))
            .map(|(_, digest)| *digest)
            .ok_or_else(|| refuse("landbase.route.missing_intermediates"))?;
        limit("unit roster", tables.harvest_units.len(), MAX_ROUTE_PAIRS)
            .map_err(|err| err.to_refusal())?;
        let units: Vec<_> = tables.harvest_units.iter().map(|unit| unit.id).collect();
        let network = RoadNetwork::new(&tables.network_edges, one_way, off_property)
            .map_err(|err| err.to_refusal())?;
        let replay = compile_routes(
            &network,
            RouteInputs {
                units: &units,
                access: &tables.unit_access,
                attach: &tables.market_attach,
                node_cells: &tables.node_cell,
                market_cells,
                evidence: RouteEvidence::oracle(intermediates),
            },
        )
        .map_err(|err| err.to_refusal())?;
        if replay.claims() != tables.routes {
            return Err(refuse("landbase.route.claim_mismatch"));
        }
        if replay.gaps() != tables.route_gaps {
            return Err(refuse("landbase.route.gap_mismatch"));
        }
        if !replay.provenance_rows().eq(tables
            .route_provenance
            .iter()
            .map(|row| (row.id, &row.provenance)))
        {
            return Err(refuse("landbase.route.provenance_mismatch"));
        }
        Ok(replay)
    }
}

fn gap(
    unit: UnitId,
    market: &MarketNodeId,
    reason: RouteGapReason,
    season: SeasonMask,
) -> RouteGap {
    RouteGap {
        unit,
        node: market.clone(),
        season,
        reason,
    }
}

fn append_claim(
    network: &RoadNetwork,
    unit: UnitId,
    market: &MarketNodeId,
    path: RoutePath,
    season: SeasonMask,
    evidence: RouteEvidence,
    output: &mut RouteTables,
) -> Result<(), RouteError> {
    let mut by_class = BTreeMap::<RoadClass, u64>::new();
    let mut off_property_mm = 0_u64;
    for id in &path.edges {
        let edge = &network.edges[id];
        let sum = by_class.entry(edge.class).or_default();
        *sum = sum
            .checked_add(edge.length_mm)
            .ok_or(RouteError::LengthOverflow)?;
        if network.off_property.contains(id) {
            off_property_mm = off_property_mm
                .checked_add(edge.length_mm)
                .ok_or(RouteError::LengthOverflow)?;
        }
    }
    let provenance = RouteProvenance {
        edges: path.edges.clone(),
        off_property_mm,
        evidence: if evidence.oracle_lane || off_property_mm > 0 {
            EvidenceClass::Transferred {
                aoa: evidence.transfer_aoa,
            }
        } else {
            EvidenceClass::Derived
        },
    };
    let provenance_id = record::provenance_ref(output.inputs, &provenance)?;
    let distance_basis = network.edges[&path.edges[0]].distance_basis;
    output.provenance.insert(provenance_id, provenance);
    output.claims.push(RouteClaim {
        from: unit,
        to: market.clone(),
        distance: metres(path.length_mm),
        distance_basis,
        class_mix: by_class
            .into_iter()
            .map(|(class, mm)| (class, metres(mm)))
            .collect(),
        season,
        provenance: provenance_id,
    });
    Ok(())
}

fn metres(mm: u64) -> ExactQty {
    // FMT-UNITS-1's append-only unit 5 is the metre; scale 3 stores mm.
    ExactQty::new(i128::from(mm), 3, MeasUnit(5))
}
