//! Synthetic BD-128 hand network: monthly alternatives and explicit gaps.
//! These source facts are a demonstration, not certified access or haul data.
use fforest_core::{
    ids::{AoaId, CellId, Digest32, EdgeId, MarketNodeId, NodeId, TileId, UnitId},
    time::SeasonMask,
};
use fforest_landbase::{
    DistanceBasis, MarketAttach, NetworkEdge, NodeCell, RoadClass, RoadNetwork, RouteEvidence,
    RouteInputs, RouteTables, UnitAccess, compile_routes,
};

fn edge(id: &str, from: &str, to: &str, mm: u64, class: RoadClass, season: u16) -> NetworkEdge {
    NetworkEdge {
        id: EdgeId::new(id).unwrap(),
        from: NodeId::new(from).unwrap(),
        to: NodeId::new(to).unwrap(),
        length_mm: mm,
        distance_basis: DistanceBasis::LocalTangentGround,
        class,
        grade_permille: 0,
        season: SeasonMask(season),
    }
}
fn show(tables: &RouteTables) {
    for route in tables.claims() {
        let provenance = tables.provenance(route.provenance).unwrap();
        let path = provenance
            .edges
            .iter()
            .map(EdgeId::as_str)
            .collect::<Vec<_>>()
            .join(",");
        println!(
            "months=0x{:04X}; path={path}; distance={} mm; evidence={:?}",
            route.season.0, route.distance.mantissa, provenance.evidence
        );
    }
    for gap in tables.gaps() {
        println!(
            "months=0x{:04X}; unavailable={:?}",
            gap.season.0, gap.reason
        );
    }
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut edges = vec![
        edge("e-09", "U", "A", 1000, RoadClass::Native, 0x0fff),
        edge("e-02", "U", "B", 1000, RoadClass::Closed, 0x0fff),
        edge("e-01", "A", "C", 2000, RoadClass::AllWeather, 0x003f),
        edge("e-08", "B", "C", 2000, RoadClass::Paved, 0x0fff),
        edge("e-05", "C", "M", 3000, RoadClass::Paved, 0x0fff),
        edge("e-99", "U", "M", 7000, RoadClass::Native, 0x0fff),
    ];
    let units = [UnitId(0)];
    let access = [UnitAccess {
        unit: units[0],
        node: NodeId::new("U")?,
    }];
    let market = MarketNodeId::new("MILL-A")?;
    let attach = [MarketAttach {
        node: market.clone(),
        at: NodeId::new("M")?,
    }];
    let cells: Vec<_> = ["U", "A", "B", "C", "M"]
        .into_iter()
        .enumerate()
        .map(|(i, id)| NodeCell {
            node: NodeId::new(id).unwrap(),
            cell: CellId {
                tile: TileId { y: 0, x: 0 },
                row: 5,
                col: i as u16 + 1,
            },
        })
        .collect();
    let markets = [(market, cells[4].cell)];
    let off_property = [EdgeId::new("e-05")?, EdgeId::new("e-08")?];
    let evidence = RouteEvidence {
        oracle_lane: false,
        transfer_aoa: AoaId(Digest32::derive("route-probe", b"synthetic-hand-network")),
    };
    let compile = |edges: &[NetworkEdge]| {
        compile_routes(
            &RoadNetwork::new(edges, &[], &off_property)?,
            RouteInputs {
                units: &units,
                access: &access,
                attach: &attach,
                node_cells: &cells,
                market_cells: &markets,
                evidence,
            },
        )
    };
    println!("Synthetic fixture: e-02 closed; e-01 open January-June. Distances only.");
    let alternatives = compile(&edges)?;
    assert_eq!(alternatives.claims().len(), 2);
    assert!(alternatives.gaps().is_empty());
    show(&alternatives);
    edges
        .iter_mut()
        .find(|edge| edge.id.as_str() == "e-99")
        .unwrap()
        .class = RoadClass::Closed;
    println!("Closing the alternative e-99 preserves the unavailable months:");
    let closed = compile(&edges)?;
    assert_eq!(closed.claims().len(), 1);
    assert_eq!(closed.gaps()[0].season, SeasonMask(0x0fc0));
    show(&closed);
    println!("graph identity: {}", closed.network_id());
    println!("complete compilation inputs: {}", closed.inputs_id());
    Ok(())
}
