use super::*;
use fforest_core::{
    canonical::{self, Value},
    ids::{AoaId, TileId},
    units::{MeasUnit, QuantityKind, Ratio, UnitRegistry},
};

fn n(id: &str) -> NodeId {
    NodeId::new(id).unwrap()
}
fn e(id: &str) -> EdgeId {
    EdgeId::new(id).unwrap()
}
fn market(id: &str) -> MarketNodeId {
    MarketNodeId::new(id).unwrap()
}
fn cell(col: u16) -> CellId {
    CellId {
        tile: TileId { y: 0, x: 0 },
        row: 5,
        col,
    }
}
fn edge(id: &str, from: &str, to: &str, mm: u64, class: RoadClass) -> NetworkEdge {
    NetworkEdge {
        id: e(id),
        from: n(from),
        to: n(to),
        length_mm: mm,
        distance_basis: DistanceBasis::LocalTangentGround,
        class,
        grade_permille: 0,
        season: SeasonMask::ALL_YEAR,
    }
}
fn n1() -> Vec<NetworkEdge> {
    vec![
        edge("e-09", "U", "A", 1000, RoadClass::Native),
        edge("e-02", "U", "B", 1000, RoadClass::Native),
        edge("e-01", "A", "C", 2000, RoadClass::AllWeather),
        edge("e-08", "B", "C", 2000, RoadClass::Paved),
        edge("e-05", "C", "M", 3000, RoadClass::Paved),
        edge("e-99", "U", "M", 7000, RoadClass::Native),
    ]
}
fn path(ids: &[&str]) -> Vec<EdgeId> {
    ids.iter().map(|id| e(id)).collect()
}

struct Fixture {
    edges: Vec<NetworkEdge>,
    one_way: Vec<EdgeId>,
    off_property: Vec<EdgeId>,
    units: Vec<UnitId>,
    access: Vec<UnitAccess>,
    attach: Vec<MarketAttach>,
    cells: Vec<NodeCell>,
    markets: Vec<(MarketNodeId, CellId)>,
    evidence: RouteEvidence,
}
impl Fixture {
    fn new() -> Self {
        Self {
            edges: n1(),
            one_way: vec![],
            off_property: path(&["e-08", "e-05"]),
            units: vec![UnitId(0)],
            access: vec![UnitAccess {
                unit: UnitId(0),
                node: n("U"),
            }],
            attach: vec![MarketAttach {
                node: market("MILL-A"),
                at: n("M"),
            }],
            cells: ["U", "A", "B", "C", "M"]
                .into_iter()
                .enumerate()
                .map(|(i, id)| NodeCell {
                    node: n(id),
                    cell: cell(i as u16 + 1),
                })
                .collect(),
            markets: vec![(market("MILL-A"), cell(5))],
            evidence: RouteEvidence {
                oracle_lane: false,
                transfer_aoa: AoaId(Digest32([7; 32])),
            },
        }
    }
    fn network(&self) -> Result<RoadNetwork, RouteError> {
        RoadNetwork::new(&self.edges, &self.one_way, &self.off_property)
    }
    fn compile(&self) -> Result<RouteTables, RouteError> {
        compile_routes(
            &self.network()?,
            RouteInputs {
                units: &self.units,
                access: &self.access,
                attach: &self.attach,
                node_cells: &self.cells,
                market_cells: &self.markets,
                evidence: self.evidence,
            },
        )
    }
    fn edge_mut(&mut self, id: &str) -> &mut NetworkEdge {
        self.edges.iter_mut().find(|row| row.id == e(id)).unwrap()
    }
}

fn assert_partition(tables: &RouteTables, unit: UnitId, node: &MarketNodeId) {
    let mut mask = 0;
    for season in tables
        .claims()
        .iter()
        .filter(|c| c.from == unit && &c.to == node)
        .map(|c| c.season)
        .chain(
            tables
                .gaps()
                .iter()
                .filter(|g| g.unit == unit && &g.node == node)
                .map(|g| g.season),
        )
    {
        assert_ne!(season.0, 0);
        assert_eq!(mask & season.0, 0);
        mask |= season.0;
    }
    assert_eq!(mask, SeasonMask::ALL_YEAR.0);
}

#[test]
fn route_dijkstra_hand_network() {
    let mut f = Fixture::new();
    let winner = f
        .network()
        .unwrap()
        .route_search(&n("U"), &n("M"), 1)
        .unwrap()
        .unwrap();
    assert_eq!(winner.edges(), path(&["e-02", "e-08", "e-05"]));
    assert_eq!(winner.length_mm(), 6000);
    f.edge_mut("e-02").class = RoadClass::Closed;
    assert_eq!(
        f.network()
            .unwrap()
            .route_search(&n("U"), &n("M"), 1)
            .unwrap()
            .unwrap()
            .edges(),
        path(&["e-09", "e-01", "e-05"])
    );
}

#[test]
fn route_equal_distance_full_sequence_tie() {
    let a = route_search(&n1(), &n("U"), &n("M"), 1).unwrap().unwrap();
    // The smaller incoming edge at C would select the wrong equal-length path.
    assert_ne!(a.edges(), path(&["e-09", "e-01", "e-05"]));
    let edges = [
        edge("e-03", "U", "A", 1000, RoadClass::Native),
        edge("e-07", "A", "B", 1000, RoadClass::Native),
        edge("e-04", "A", "C", 1000, RoadClass::Native),
        edge("e-01", "B", "D", 1000, RoadClass::Native),
        edge("e-11", "C", "D", 1000, RoadClass::Native),
        edge("e-05", "D", "M", 1000, RoadClass::Native),
    ];
    let winner = route_search(&edges, &n("U"), &n("M"), 1).unwrap().unwrap();
    assert_eq!(winner.length_mm(), 4000);
    assert_eq!(winner.edges(), path(&["e-03", "e-04", "e-11", "e-05"]));
    assert_ne!(winner.edges(), path(&["e-03", "e-07", "e-01", "e-05"]));
    assert!(e("E0000000002") < e("E0000000010"));
    assert!(path(&["e-01"]) < path(&["e-01", "e-02"]));
}

#[test]
fn route_claim_matches_13_4_fields_and_class_mix_sums() {
    let output = Fixture::new().compile().unwrap();
    assert!(output.gaps().is_empty());
    assert_eq!(output.claims().len(), 1);
    let RouteClaim {
        from,
        to,
        distance,
        distance_basis,
        class_mix,
        season,
        provenance,
    } = &output.claims()[0];
    assert_eq!(*from, UnitId(0));
    assert_eq!(*to, market("MILL-A"));
    assert_eq!(*distance, ExactQty::new(6000, 3, MeasUnit(5)));
    assert_eq!(*distance_basis, DistanceBasis::LocalTangentGround);
    assert_eq!(*season, SeasonMask::ALL_YEAR);
    assert_eq!(
        class_mix,
        &vec![
            (RoadClass::Paved, ExactQty::new(5000, 3, MeasUnit(5))),
            (RoadClass::Native, ExactQty::new(1000, 3, MeasUnit(5))),
        ]
    );
    assert_eq!(
        class_mix
            .iter()
            .map(|(_, value)| value.mantissa)
            .sum::<i128>(),
        distance.mantissa
    );
    let p = output.provenance(*provenance).unwrap();
    assert_eq!(p.edges, path(&["e-02", "e-08", "e-05"]));
    assert_eq!(
        *provenance,
        record::provenance_ref(output.inputs_id(), p).unwrap()
    );
    let registry = UnitRegistry::embedded().unwrap();
    let metre = registry.row(MeasUnit(5)).unwrap();
    assert_eq!(metre.dimension, QuantityKind::Length);
    assert_eq!(metre.si, Some(Ratio::ONE));
    assert_partition(&output, UnitId(0), &market("MILL-A"));
}

#[test]
fn monthly_alternatives_merge_identical_sequences_and_preserve_closure_gaps() {
    let mut f = Fixture::new();
    f.edge_mut("e-02").class = RoadClass::Closed;
    f.edge_mut("e-01").season = SeasonMask(0x003f);
    let output = f.compile().unwrap();
    assert_eq!(output.claims().len(), 2);
    assert_eq!(output.claims()[0].season, SeasonMask(0x003f));
    assert_eq!(output.claims()[1].season, SeasonMask(0x0fc0));
    assert_eq!(
        output
            .provenance(output.claims()[1].provenance)
            .unwrap()
            .edges,
        path(&["e-99"])
    );
    assert_partition(&output, UnitId(0), &market("MILL-A"));
    f.edge_mut("e-99").class = RoadClass::Closed;
    let closed = f.compile().unwrap();
    assert_eq!(closed.claims().len(), 1);
    assert_eq!(
        closed.gaps(),
        &[RouteGap {
            unit: UnitId(0),
            node: market("MILL-A"),
            season: SeasonMask(0x0fc0),
            reason: RouteGapReason::Closed
        }]
    );
    assert_partition(&closed, UnitId(0), &market("MILL-A"));
}

#[test]
fn market_attach_in_haul_cell_and_missing_access_preserve_full_rosters() {
    let mut f = Fixture::new();
    f.units.push(UnitId(1));
    f.markets.push((market("MILL-B"), cell(5)));
    let output = f.compile().unwrap();
    assert_eq!(output.claims().len(), 1);
    assert_eq!(output.gaps().len(), 3);
    assert!(
        output
            .gaps()
            .iter()
            .all(|g| g.reason == RouteGapReason::Unattached)
    );
    for unit in &f.units {
        for (market, _) in &f.markets {
            assert_partition(&output, *unit, market);
        }
    }
    f.cells.iter_mut().find(|c| c.node == n("M")).unwrap().cell = cell(6);
    let output = f.compile().unwrap();
    assert!(output.claims().is_empty());
    assert_eq!(output.gaps().len(), 4);
}

#[test]
fn mixed_distance_basis_gives_gap_without_selecting_a_longer_alternative() {
    let mut f = Fixture::new();
    f.edge_mut("e-08").distance_basis = DistanceBasis::GeodesicEllipsoid;
    let output = f.compile().unwrap();
    assert!(output.claims().is_empty());
    assert_eq!(output.gaps()[0].reason, RouteGapReason::MixedBasis);
    assert_eq!(output.gaps()[0].season, SeasonMask::ALL_YEAR);
}

#[test]
fn open_lb5_off_property_transferred_and_oracle_always_transferred() {
    let mut f = Fixture::new();
    let output = f.compile().unwrap();
    let p = output.provenance(output.claims()[0].provenance).unwrap();
    assert_eq!(p.off_property_mm, 5000);
    assert_eq!(
        p.evidence,
        EvidenceClass::Transferred {
            aoa: f.evidence.transfer_aoa
        }
    );
    f.off_property.clear();
    let native = f.compile().unwrap();
    assert_eq!(
        native
            .provenance(native.claims()[0].provenance)
            .unwrap()
            .evidence,
        EvidenceClass::Derived
    );
    f.evidence.oracle_lane = true;
    let oracle = f.compile().unwrap();
    let p = oracle.provenance(oracle.claims()[0].provenance).unwrap();
    assert_eq!(p.off_property_mm, 0);
    assert_eq!(
        p.evidence,
        EvidenceClass::Transferred {
            aoa: f.evidence.transfer_aoa
        }
    );
    assert_ne!(native.inputs_id(), oracle.inputs_id());
}

#[test]
fn oneway_edge_respected_and_no_path_is_not_a_closure() {
    let mut f = Fixture::new();
    let road = f.edge_mut("e-05");
    road.from = n("M");
    road.to = n("C");
    f.one_way.push(e("e-05"));
    let output = f.compile().unwrap();
    assert_eq!(
        output
            .provenance(output.claims()[0].provenance)
            .unwrap()
            .edges,
        path(&["e-99"])
    );
    f.edges.retain(|edge| edge.id != e("e-99"));
    let output = f.compile().unwrap();
    assert_eq!(output.gaps()[0].reason, RouteGapReason::NoPath);
    // In the reverse direction the one-way edge is usable.
    assert!(
        f.network()
            .unwrap()
            .route_search(&n("M"), &n("U"), 1)
            .unwrap()
            .is_some()
    );
}

#[test]
fn input_order_does_not_change_graph_or_compiled_diagnostics() {
    let mut f = Fixture::new();
    f.units.push(UnitId(2));
    f.markets.push((market("OTHER"), cell(5)));
    let expected = f.compile().unwrap();
    let graph = f.network().unwrap();
    f.edges.reverse();
    f.one_way.reverse();
    f.off_property.reverse();
    f.units.reverse();
    f.access.reverse();
    f.attach.reverse();
    f.cells.reverse();
    f.markets.reverse();
    assert_eq!(graph.id(), f.network().unwrap().id());
    assert_eq!(
        graph.p8_bytes().unwrap(),
        f.network().unwrap().p8_bytes().unwrap()
    );
    assert_eq!(expected, f.compile().unwrap());
    assert_eq!(
        expected.p8_bytes().unwrap(),
        f.compile().unwrap().p8_bytes().unwrap()
    );
}

#[test]
fn provenance_binds_graph_and_attachment_inputs_even_when_edge_sequence_matches() {
    let mut f = Fixture::new();
    f.edges = vec![edge("e-99", "U", "M", 7000, RoadClass::Native)];
    f.off_property.clear();
    let a = f.compile().unwrap();
    f.access[0].node = n("M");
    f.attach[0].at = n("U");
    f.markets[0].1 = cell(1);
    let b = f.compile().unwrap();
    assert_eq!(a.network_id(), b.network_id());
    assert_eq!(a.claims()[0].distance, b.claims()[0].distance);
    assert_ne!(a.inputs_id(), b.inputs_id());
    assert_ne!(a.claims()[0].provenance, b.claims()[0].provenance);
    f.edges[0].length_mm += 1;
    let c = f.compile().unwrap();
    assert_ne!(b.network_id(), c.network_id());
    assert_ne!(b.claims()[0].provenance, c.claims()[0].provenance);
}

#[test]
fn graph_validation_rejects_invalid_values_even_on_closed_edges() {
    let mut f = Fixture::new();
    f.edges[0].length_mm = 0;
    f.edges[0].class = RoadClass::Closed;
    assert!(matches!(
        f.network(),
        Err(RouteError::NonPositiveLength { .. })
    ));
    f.edges = n1();
    f.edges[0].season = SeasonMask(0x1000);
    assert!(matches!(f.network(), Err(RouteError::InvalidSeason { .. })));
    f.edges = n1();
    f.edges.push(f.edges[0].clone());
    assert!(matches!(f.network(), Err(RouteError::DuplicateEdge { .. })));
    f.edges = n1();
    f.edges[0].from = NodeId(" ".into());
    assert!(matches!(
        f.network(),
        Err(RouteError::InvalidIdentifier { .. })
    ));
    f.edges = n1();
    f.one_way = path(&["absent"]);
    assert!(matches!(
        f.network(),
        Err(RouteError::UnknownEdgeAttribute { .. })
    ));
    f.one_way = path(&["e-02", "e-02"]);
    assert!(matches!(
        f.network(),
        Err(RouteError::DuplicateEdgeAttribute { .. })
    ));
    assert_eq!(
        route_search(&n1(), &n("U"), &n("M"), 0),
        Err(RouteError::InvalidMonth { month: 0 })
    );
}

#[test]
fn compiler_rejects_ambiguous_rosters_and_incomplete_node_cells() {
    let mut f = Fixture::new();
    f.units.push(UnitId(0));
    assert!(matches!(f.compile(), Err(RouteError::DuplicateUnit { .. })));
    f = Fixture::new();
    f.access.push(f.access[0].clone());
    assert!(matches!(
        f.compile(),
        Err(RouteError::DuplicateAccess { .. })
    ));
    f = Fixture::new();
    f.access[0].unit = UnitId(44);
    assert!(matches!(
        f.compile(),
        Err(RouteError::UnknownAccessUnit { .. })
    ));
    f = Fixture::new();
    f.attach.push(f.attach[0].clone());
    assert!(matches!(
        f.compile(),
        Err(RouteError::DuplicateAttach { .. })
    ));
    f = Fixture::new();
    f.attach[0].node = market("OTHER");
    assert!(matches!(
        f.compile(),
        Err(RouteError::UnknownAttachMarket { .. })
    ));
    f = Fixture::new();
    f.markets.push(f.markets[0].clone());
    assert!(matches!(
        f.compile(),
        Err(RouteError::DuplicateMarket { .. })
    ));
    f = Fixture::new();
    f.cells.push(f.cells[0].clone());
    assert!(matches!(
        f.compile(),
        Err(RouteError::DuplicateNodeCell { .. })
    ));
    f = Fixture::new();
    f.cells.retain(|row| row.node != n("B"));
    assert_eq!(
        f.compile(),
        Err(RouteError::MissingNodeCell { node: n("B") })
    );
}

#[test]
fn unavailable_unknown_scope_and_zero_edge_basis_remain_distinct() {
    let f = Fixture::new();
    let tables = f.compile().unwrap();
    assert!(matches!(
        tables.route(UnitId(0), &market("MILL-A"), 1).unwrap(),
        Some(RouteRead::Claim(_))
    ));
    assert_eq!(
        tables.route(UnitId(99), &market("MILL-A"), 1).unwrap(),
        None
    );
    assert_eq!(
        tables.route(UnitId(0), &market("MILL-A"), 13),
        Err(RouteError::InvalidMonth { month: 13 })
    );
    assert_eq!(
        route_search(&[], &n("unknown"), &n("unknown"), 1).unwrap(),
        None
    );
    let mut f = Fixture::new();
    f.access[0].node = n("M");
    let zero = f
        .network()
        .unwrap()
        .route_search(&n("M"), &n("M"), 1)
        .unwrap()
        .unwrap();
    assert_eq!(zero.length_mm(), 0);
    assert!(zero.edges().is_empty());
    assert_eq!(
        f.compile(),
        Err(RouteError::MissingDistanceBasis {
            unit: UnitId(0),
            node: market("MILL-A")
        })
    );
}

#[test]
fn exact_u64_lengths_reject_real_overflow_but_ignore_useless_return_cycles() {
    let mut edges = vec![edge("big", "A", "B", u64::MAX, RoadClass::Paved)];
    let maximum = route_search(&edges, &n("A"), &n("B"), 1).unwrap().unwrap();
    assert_eq!(maximum.length_mm(), u64::MAX);
    edges.push(edge("over", "B", "C", 1, RoadClass::Paved));
    assert_eq!(
        route_search(&edges, &n("A"), &n("C"), 1),
        Err(RouteError::LengthOverflow)
    );
    edges.pop();
    edges.push(edge("island", "C", "D", 1, RoadClass::Paved));
    assert_eq!(route_search(&edges, &n("A"), &n("C"), 1).unwrap(), None);
}

#[test]
fn long_chains_and_deep_ties_succeed_with_shared_prefix_labels() {
    // 600-edge chain (previously exhausted MAX_PATH_ITEMS = 131,072 under whole-sequence labels)
    // and maximum 4,095-edge chain (MAX_NETWORK_NODES = 4,096) both succeed deterministically.
    for chain_len in [600_usize, MAX_NETWORK_NODES - 1] {
        let edges: Vec<_> = (0..chain_len)
            .map(|i| {
                edge(
                    &format!("E{i:06}"),
                    &format!("N{i}"),
                    &format!("N{}", i + 1),
                    1,
                    RoadClass::Paved,
                )
            })
            .collect();
        let found = route_search(&edges, &n("N0"), &n(&format!("N{chain_len}")), 1)
            .expect("long chain succeeds")
            .expect("path exists");
        assert_eq!(found.length_mm, chain_len as u64);
        assert_eq!(found.edges.len(), chain_len);
        assert_eq!(found.edges.first().unwrap(), &e("E000000"));
        assert_eq!(
            found.edges.last().unwrap(),
            &e(&format!("E{:06}", chain_len - 1))
        );
    }

    // Equal-distance 600-edge shared-prefix tie: two routes share 598 edges then diverge
    // onto a 2-hop vs 1-hop equal-distance suffix where the earlier edge ID decides.
    let mut tie_edges: Vec<_> = (0..598_usize)
        .map(|i| {
            edge(
                &format!("E{i:06}"),
                &format!("N{i}"),
                &format!("N{}", i + 1),
                10,
                RoadClass::Paved,
            )
        })
        .collect();
    // 2-hop branch: E999001 (5 mm) + E999999 (5 mm) = 10 mm; lexicographically smaller first edge.
    tie_edges.push(edge("E999001", "N598", "MID", 5, RoadClass::Paved));
    tie_edges.push(edge("E999999", "MID", "END", 5, RoadClass::Paved));
    // 1-hop branch: E999002 (10 mm) = 10 mm; lexicographically larger first edge.
    tie_edges.push(edge("E999002", "N598", "END", 10, RoadClass::Paved));

    let tied = route_search(&tie_edges, &n("N0"), &n("END"), 1)
        .expect("deep tie search succeeds")
        .expect("path exists");
    assert_eq!(tied.length_mm, 598 * 10 + 10);
    assert_eq!(tied.edges.len(), 600);
    assert_eq!(tied.edges[598], e("E999001"));
    assert_eq!(tied.edges[599], e("E999999"));
}

#[test]
fn bounded_path_storage_refuses_when_limit_exhausted_without_partial_results() {
    let edges: Vec<_> = (0..600)
        .map(|i| {
            edge(
                &format!("E{i:06}"),
                &format!("N{i}"),
                &format!("N{}", i + 1),
                1,
                RoadClass::Paved,
            )
        })
        .collect();
    let net = RoadNetwork::new(&edges, &[], &[]).expect("valid 600-edge chain");
    // Exact boundary: 600-edge chain requires exactly 600 stored shared-prefix path nodes.
    assert!(matches!(
        net.search_with_path_limit(&n("N0"), &n("N600"), 1, &mut search::SearchWork::new(), 599),
        Err(RouteError::ResourceLimit {
            resource: "stored path indices",
            limit: 599,
        })
    ));
    let ok = net
        .search_with_path_limit(&n("N0"), &n("N600"), 1, &mut search::SearchWork::new(), 600)
        .expect("600 nodes fit within limit 600")
        .expect("path found");
    assert_eq!(ok.edges.len(), 600);

    let mut bad = n1();
    bad[0].id = EdgeId("e".repeat(MAX_IDENTIFIER_BYTES + 1));
    assert!(matches!(
        RoadNetwork::new(&bad, &[], &[]),
        Err(RouteError::ResourceLimit { .. })
    ));
}

#[test]
fn no_travel_time_fields_in_route_records() {
    let tables = Fixture::new().compile().unwrap();
    let RouteProvenance {
        edges: _,
        evidence: _,
        off_property_mm: _,
    } = tables.provenance_rows().next().unwrap().1;
    let RouteGap {
        unit: _,
        node: _,
        season: _,
        reason: _,
    } = RouteGap {
        unit: UnitId(0),
        node: market("M"),
        season: SeasonMask::ALL_YEAR,
        reason: RouteGapReason::Closed,
    };
    let value = canonical::decode(&tables.p8_bytes().unwrap()).unwrap();
    fn check(value: &Value) {
        match value {
            Value::Object(fields) => {
                for (key, value) in fields {
                    assert!(
                        !["time", "speed", "minutes", "hours", "duration"]
                            .iter()
                            .any(|word| key.contains(word))
                    );
                    check(value);
                }
            }
            Value::Array(values) => {
                for value in values {
                    check(value);
                }
            }
            _ => (),
        }
    }
    check(&value);
}

/// Planted BD-128 foil: Dijkstra breaking equal-distance ties by the smallest incoming
/// (last) edge id at the relaxed node rather than the full travel-order edge sequence.
fn last_edge_foil(
    edges: &[NetworkEdge],
    origin: &NodeId,
    target: &NodeId,
    month: u8,
) -> Option<Vec<EdgeId>> {
    use std::cmp::Reverse;
    use std::collections::{BTreeSet, BinaryHeap};

    let mut adj: BTreeMap<&str, Vec<(&str, &str, u64)>> = BTreeMap::new();
    for edge in edges {
        if edge.class == RoadClass::Closed || !edge.season.contains_month(month) {
            continue;
        }
        adj.entry(edge.from.as_str()).or_default().push((
            edge.to.as_str(),
            edge.id.as_str(),
            edge.length_mm,
        ));
        adj.entry(edge.to.as_str()).or_default().push((
            edge.from.as_str(),
            edge.id.as_str(),
            edge.length_mm,
        ));
    }
    let mut best: BTreeMap<&str, (u64, &str, &str)> = BTreeMap::new();
    let mut heap: BinaryHeap<Reverse<(u64, &str, &str)>> = BinaryHeap::new();
    best.insert(origin.as_str(), (0, "", ""));
    heap.push(Reverse((0, "", origin.as_str())));
    let mut settled: BTreeSet<&str> = BTreeSet::new();
    while let Some(Reverse((dist, last_e, u))) = heap.pop() {
        let Some(&(bd, be, _)) = best.get(u) else {
            continue;
        };
        if (dist, last_e) != (bd, be) || !settled.insert(u) {
            continue;
        }
        if u == target.as_str() {
            let mut out = Vec::new();
            let mut cur = u;
            while cur != origin.as_str() {
                let &(_, eid, prev) = best.get(cur)?;
                out.push(EdgeId(eid.to_owned()));
                cur = prev;
            }
            out.reverse();
            return Some(out);
        }
        if let Some(nbrs) = adj.get(u) {
            for &(v, eid, w) in nbrs {
                if settled.contains(v) {
                    continue;
                }
                let nd = dist.checked_add(w)?;
                if best.get(v).is_none_or(|&(od, oe, _)| (nd, eid) < (od, oe)) {
                    best.insert(v, (nd, eid, u));
                    heap.push(Reverse((nd, eid, v)));
                }
            }
        }
    }
    None
}

#[test]
fn route_equal_distance_foil_disagrees_on_n1_and_n2() {
    let n1_edges = n1();
    let real_n1 = route_search(&n1_edges, &n("U"), &n("M"), 1)
        .unwrap()
        .unwrap();
    let foil_n1 = last_edge_foil(&n1_edges, &n("U"), &n("M"), 1).unwrap();
    assert_eq!(real_n1.edges(), path(&["e-02", "e-08", "e-05"]));
    assert_eq!(foil_n1, path(&["e-09", "e-01", "e-05"]));
    assert_ne!(real_n1.edges(), foil_n1.as_slice());

    let n2_edges = [
        edge("e-03", "U", "A", 1000, RoadClass::Native),
        edge("e-07", "A", "B", 1000, RoadClass::Native),
        edge("e-04", "A", "C", 1000, RoadClass::Native),
        edge("e-01", "B", "D", 1000, RoadClass::Native),
        edge("e-11", "C", "D", 1000, RoadClass::Native),
        edge("e-05", "D", "M", 1000, RoadClass::Native),
    ];
    let real_n2 = route_search(&n2_edges, &n("U"), &n("M"), 1)
        .unwrap()
        .unwrap();
    let foil_n2 = last_edge_foil(&n2_edges, &n("U"), &n("M"), 1).unwrap();
    assert_eq!(real_n2.edges(), path(&["e-03", "e-04", "e-11", "e-05"]));
    assert_eq!(foil_n2, path(&["e-03", "e-07", "e-01", "e-05"]));
    assert_ne!(real_n2.edges(), foil_n2.as_slice());
}

#[test]
fn route_claim_matches_13_4_fields() {
    route_claim_matches_13_4_fields_and_class_mix_sums();
}

#[test]
fn market_attach_in_haul_cell() {
    market_attach_in_haul_cell_and_missing_access_preserve_full_rosters();
    let mut dup = Fixture::new();
    dup.attach.push(dup.attach[0].clone());
    assert!(matches!(dup.compile(), Err(RouteError::DuplicateAttach { .. })));
}

#[test]
fn open_lb5_off_property_transferred() {
    open_lb5_off_property_transferred_and_oracle_always_transferred();
}

#[test]
fn no_travel_time_anywhere() {
    no_travel_time_fields_in_route_records();
    let RouteClaim {
        from: _,
        to: _,
        distance: _,
        distance_basis: _,
        class_mix: _,
        season: _,
        provenance: _,
    } = Fixture::new().compile().unwrap().claims()[0].clone();
}

#[test]
fn mixed_distance_basis_gives_gap() {
    mixed_distance_basis_gives_gap_without_selecting_a_longer_alternative();
}

#[test]
fn oneway_edge_respected() {
    oneway_edge_respected_and_no_path_is_not_a_closure();
}

#[test]
fn edge_id_byte_order_numeric() {
    assert!(e("E0000000002").as_str().as_bytes() < e("E0000000010").as_str().as_bytes());
    assert!(e("E0000000002") < e("E0000000010"));
    assert!(path(&["E0000000001"]) < path(&["E0000000001", "E0000000002"]));
    let seq_a = path(&["E0000000003", "E0000000004", "E0000000011", "E0000000005"]);
    let seq_b = path(&["E0000000003", "E0000000007", "E0000000001", "E0000000005"]);
    assert!(seq_a < seq_b);
}

#[test]
fn non_positive_length_refused() {
    let mut edges = n1();
    edges.push(edge("e-x", "A", "B", 0, RoadClass::Native));
    assert_eq!(
        RoadNetwork::new(&edges, &[], &[]),
        Err(RouteError::NonPositiveLength { edge: e("e-x") })
    );
}

#[test]
fn class_mix_excludes_closed_and_sums() {
    let mut cases = vec![Fixture::new()];
    let mut closed = Fixture::new();
    closed.edge_mut("e-02").class = RoadClass::Closed;
    cases.push(closed);
    let mut seasonal = Fixture::new();
    seasonal.edge_mut("e-02").class = RoadClass::Closed;
    seasonal.edge_mut("e-01").season = SeasonMask(0x003f);
    cases.push(seasonal);
    let mut all_four = Fixture::new();
    all_four.edges = vec![
        edge("e-01", "U", "A", 111, RoadClass::Native),
        edge("e-02", "A", "B", 222, RoadClass::DryWeather),
        edge("e-03", "B", "C", 333, RoadClass::AllWeather),
        edge("e-04", "C", "M", 444, RoadClass::Paved),
    ];
    all_four.off_property.clear();
    cases.push(all_four);

    for fx in cases {
        let out = fx.compile().unwrap();
        assert!(!out.claims().is_empty());
        for claim in out.claims() {
            claim.validate_units().unwrap();
            let mut prev_rank: Option<RoadClass> = None;
            let mut total: i128 = 0;
            for (rc, qty) in &claim.class_mix {
                assert_ne!(*rc, RoadClass::Closed);
                if let Some(prev) = prev_rank {
                    assert!(prev < *rc, "class_mix must be unique and in declaration order");
                }
                prev_rank = Some(*rc);
                assert!(qty.mantissa > 0);
                total += qty.mantissa;
            }
            assert_eq!(total, claim.distance.mantissa);
        }
    }
}
