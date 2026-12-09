//! Independent brute-force checks of the public monthly route search.
//!
//! The small test-only integer recurrence enumerates reproducible graph
//! fixtures; it is not the project's simulation RNG or a Philox substitute.
use fforest_core::{
    ids::{EdgeId, NodeId},
    time::SeasonMask,
};
use fforest_landbase::network::{DistanceBasis, NetworkEdge, RoadClass, RoadNetwork, RouteError};
use std::collections::BTreeSet;

fn node(name: &str) -> NodeId {
    NodeId::new(name).unwrap()
}
fn edge(name: &str, from: &str, to: &str, length_mm: u64) -> NetworkEdge {
    NetworkEdge {
        id: EdgeId::new(name).unwrap(),
        from: node(from),
        to: node(to),
        length_mm,
        distance_basis: DistanceBasis::LocalTangentGround,
        class: RoadClass::Native,
        grade_permille: 0,
        season: SeasonMask::ALL_YEAR,
    }
}
fn edge_ids(names: &[&str]) -> Vec<EdgeId> {
    names
        .iter()
        .map(|name| EdgeId::new(*name).unwrap())
        .collect()
}

type Answer = Option<(u64, Vec<EdgeId>)>;

/// Enumerate all simple paths directly; no priority queue or Dijkstra labels
/// are used. Strictly positive lengths guarantee an optimum is simple.
fn brute_force(
    edges: &[NetworkEdge],
    one_way: &BTreeSet<EdgeId>,
    origin: &NodeId,
    target: &NodeId,
    month: u8,
) -> Answer {
    struct Enumeration<'a> {
        edges: &'a [NetworkEdge],
        one_way: &'a BTreeSet<EdgeId>,
        target: &'a NodeId,
        month: u8,
        best: Answer,
    }
    impl Enumeration<'_> {
        fn visit(
            &mut self,
            current: &NodeId,
            length: u64,
            visited: &mut BTreeSet<NodeId>,
            path: &mut Vec<EdgeId>,
        ) {
            if current == self.target {
                let candidate = (length, path.clone());
                if self.best.as_ref().is_none_or(|old| &candidate < old) {
                    self.best = Some(candidate);
                }
                return;
            }
            let edges = self.edges;
            for edge in edges {
                if edge.class == RoadClass::Closed || edge.season.0 & (1 << (self.month - 1)) == 0 {
                    continue;
                }
                let next = if &edge.from == current {
                    &edge.to
                } else if &edge.to == current && !self.one_way.contains(&edge.id) {
                    &edge.from
                } else {
                    continue;
                };
                if !visited.insert(next.clone()) {
                    continue;
                }
                path.push(edge.id.clone());
                self.visit(
                    next,
                    length
                        .checked_add(edge.length_mm)
                        .expect("small fixture path fits"),
                    visited,
                    path,
                );
                path.pop();
                visited.remove(next);
            }
        }
    }
    let mut enumeration = Enumeration {
        edges,
        one_way,
        target,
        month,
        best: None,
    };
    enumeration.visit(
        origin,
        0,
        &mut BTreeSet::from([origin.clone()]),
        &mut Vec::new(),
    );
    enumeration.best
}

fn searched(network: &RoadNetwork, from: &NodeId, to: &NodeId, month: u8) -> Answer {
    network
        .route_search(from, to, month)
        .unwrap()
        .map(|path| (path.length_mm(), path.edges().to_vec()))
}

#[test]
fn public_search_matches_all_simple_paths_on_two_thousand_small_graphs() {
    struct FixtureSequence(u64);
    impl FixtureSequence {
        fn next(&mut self) -> u64 {
            self.0 = self
                .0
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            self.0 ^ (self.0 >> 32)
        }
    }
    let mut sequence = FixtureSequence(0x0bd1_2800_f1a7);
    let mut comparisons = 0;
    for case in 0..2000 {
        let node_count = 2 + (sequence.next() % 5) as usize;
        let edge_count = (sequence.next() % 11) as usize;
        let nodes: Vec<_> = (0..node_count)
            .map(|i| node(&format!("N{i:010}")))
            .collect();
        let mut edges = Vec::new();
        let mut one_way = Vec::new();
        let mut off_property = Vec::new();
        for ordinal in 0..edge_count {
            let from = (sequence.next() % node_count as u64) as usize;
            let offset = (sequence.next() % (node_count - 1) as u64) as usize;
            let to = (from + 1 + offset) % node_count;
            let mut row = edge(
                &format!("E{ordinal:010}"),
                nodes[from].as_str(),
                nodes[to].as_str(),
                1 + sequence.next() % 4,
            );
            row.class = match sequence.next() % 5 {
                0 => RoadClass::Paved,
                1 => RoadClass::AllWeather,
                2 => RoadClass::DryWeather,
                3 => RoadClass::Native,
                _ => RoadClass::Closed,
            };
            row.season = SeasonMask(match sequence.next() % 6 {
                0 => 0,
                1 => 0x003f,
                2 => 0x0fc0,
                3 => 0x0555,
                4 => 1 << (sequence.next() % 12),
                _ => 0x0fff,
            });
            if sequence.next().is_multiple_of(3) {
                one_way.push(row.id.clone());
            }
            if sequence.next().is_multiple_of(2) {
                off_property.push(row.id.clone());
            }
            edges.push(row);
        }
        let directed: BTreeSet<_> = one_way.iter().cloned().collect();
        let network = RoadNetwork::new(&edges, &one_way, &off_property).unwrap();
        let mut reversed_edges = edges.clone();
        reversed_edges.reverse();
        let mut reversed_one_way = one_way.clone();
        reversed_one_way.reverse();
        let mut reversed_off_property = off_property.clone();
        reversed_off_property.reverse();
        let reversed =
            RoadNetwork::new(&reversed_edges, &reversed_one_way, &reversed_off_property).unwrap();
        assert_eq!(
            network.id(),
            reversed.id(),
            "network identity, graph {case}"
        );

        for (origin, target) in [
            (&nodes[0], &nodes[node_count - 1]),
            (&nodes[node_count - 1], &nodes[0]),
        ] {
            for month in 1..=12 {
                let expected = brute_force(&edges, &directed, origin, target, month);
                let actual = searched(&network, origin, target, month);
                assert_eq!(
                    actual, expected,
                    "graph {case}, month {month}, {origin:?} -> {target:?}; edges={edges:?}; one_way={one_way:?}"
                );
                assert_eq!(
                    searched(&reversed, origin, target, month),
                    expected,
                    "input order changed graph {case}, month {month}"
                );
                comparisons += 1;
            }
        }
    }
    assert_eq!(comparisons, 48_000);
}

#[test]
fn equal_distance_paths_use_differing_middle_edges_not_the_last_predecessor() {
    let n1 = vec![
        edge("e-09", "U", "A", 1000),
        edge("e-02", "U", "B", 1000),
        edge("e-01", "A", "C", 2000),
        edge("e-08", "B", "C", 2000),
        edge("e-05", "C", "M", 3000),
        edge("e-99", "U", "M", 7000),
    ];
    let n2 = vec![
        edge("e-03", "U", "A", 1000),
        edge("e-07", "A", "B", 1000),
        edge("e-04", "A", "C", 1000),
        edge("e-01", "B", "D", 1000),
        edge("e-11", "C", "D", 1000),
        edge("e-05", "D", "M", 1000),
    ];
    for (edges, length, path) in [
        (n1, 6000, edge_ids(&["e-02", "e-08", "e-05"])),
        (n2, 4000, edge_ids(&["e-03", "e-04", "e-11", "e-05"])),
    ] {
        let network = RoadNetwork::new(&edges, &[], &[]).unwrap();
        let expected = Some((length, path));
        assert_eq!(
            brute_force(&edges, &BTreeSet::new(), &node("U"), &node("M"), 1),
            expected
        );
        assert_eq!(searched(&network, &node("U"), &node("M"), 1), expected);
    }
}

#[test]
fn large_edges_do_not_overflow_on_irrelevant_return_cycles() {
    let huge = edge("e-01", "A", "B", u64::MAX);
    let disconnected =
        RoadNetwork::new(&[huge.clone(), edge("e-02", "C", "D", 1)], &[], &[]).unwrap();
    assert_eq!(
        searched(&disconnected, &node("A"), &node("B"), 1),
        Some((u64::MAX, edge_ids(&["e-01"])))
    );
    assert_eq!(searched(&disconnected, &node("A"), &node("D"), 1), None);
    let overflow = RoadNetwork::new(&[huge, edge("e-02", "B", "C", 1)], &[], &[]).unwrap();
    assert!(matches!(
        overflow.route_search(&node("A"), &node("C"), 1),
        Err(RouteError::LengthOverflow)
    ));
}

mod common;

#[test]
fn route_read_gap_vs_unknown() {
    use fforest_core::ids::{AoaId, CellId, Digest32, MarketNodeId, TileId, UnitId};
    use fforest_core::units::{Known, UnknownWhy};
    use fforest_landbase::{
        LandbaseView, MarketAttach, NodeCell, RouteEvidence, RouteGapReason, RouteInputs,
        RouteProvenanceRow, RouteRead, UnitAccess, compile_routes, encode, load,
    };

    let tile = TileId { y: 0, x: 0 };
    let market = MarketNodeId::new("MILL-A").unwrap();

    // 1. Sealed Landbase compiled with NO network tables reads Unknown(NoEvidence) for every month.
    let no_net_art = common::build_lb1_min_artifact();
    let no_net_sealed = encode(&no_net_art).unwrap();
    let no_net_lb = load(&no_net_sealed.bytes, &no_net_sealed.id).unwrap();
    let view_none: &dyn LandbaseView = &no_net_lb;
    for m in 1..=12 {
        assert_eq!(
            view_none.route(UnitId(0), market.clone(), m),
            Known::Unknown(UnknownWhy::NoEvidence)
        );
    }
    assert_eq!(
        view_none.market_attach(market.clone()),
        Known::Unknown(UnknownWhy::NoEvidence)
    );

    // 2. Sealed Landbase WITH compiled network tables returns Is(Claim) for Jan-Jun and
    //    Is(Gap(Closed)) for Jul-Dec.
    let mut with_net_art = common::build_lb1_min_artifact();
    let mut e1 = edge("E0000000001", "N0000000000", "N0000000001", 6_000);
    e1.class = RoadClass::Paved;
    e1.season = SeasonMask(0x003F);
    let edges = vec![e1];
    let access = vec![UnitAccess {
        unit: UnitId(0),
        node: node("N0000000000"),
    }];
    let attach = vec![MarketAttach {
        node: market.clone(),
        at: node("N0000000001"),
    }];
    let node_cells = vec![
        NodeCell {
            node: node("N0000000000"),
            cell: CellId {
                tile,
                row: 0,
                col: 0,
            },
        },
        NodeCell {
            node: node("N0000000001"),
            cell: CellId {
                tile,
                row: 0,
                col: 1,
            },
        },
    ];
    let market_cells = vec![(
        market.clone(),
        CellId {
            tile,
            row: 0,
            col: 1,
        },
    )];
    let net = RoadNetwork::new(&edges, &[], &[EdgeId::new("E0000000001").unwrap()]).unwrap();
    let compiled = compile_routes(
        &net,
        RouteInputs {
            units: &[UnitId(0)],
            access: &access,
            attach: &attach,
            node_cells: &node_cells,
            market_cells: &market_cells,
            evidence: RouteEvidence {
                oracle_lane: false,
                transfer_aoa: AoaId(Digest32([0x42; 32])),
            },
        },
    )
    .unwrap();

    with_net_art.tables.network_edges = edges;
    with_net_art.tables.unit_access = access;
    with_net_art.tables.market_attach = attach;
    with_net_art.tables.node_cell = node_cells;
    with_net_art.tables.routes = compiled.claims().to_vec();
    with_net_art.tables.route_gaps = compiled.gaps().to_vec();
    with_net_art.tables.route_provenance = compiled
        .provenance_rows()
        .map(|(id, p)| RouteProvenanceRow {
            id,
            provenance: p.clone(),
        })
        .collect();
    with_net_art.tables.route_provenance.sort_by_key(|a| a.id.0.0);
    let sealed = encode(&with_net_art).unwrap();
    let lb = load(&sealed.bytes, &sealed.id).unwrap();
    let view: &dyn LandbaseView = &lb;
    assert_eq!(
        view.market_attach(market.clone()),
        Known::Is(MarketAttach {
            node: market.clone(),
            at: node("N0000000001"),
        })
    );
    for m in 1..=6 {
        match view.route(UnitId(0), market.clone(), m) {
            Known::Is(RouteRead::Claim(c)) => {
                assert_eq!(c.distance.mantissa, 6_000);
                assert_eq!(c.season, SeasonMask(0x003F));
            }
            other => panic!("month {m}: expected Is(Claim), got {other:?}"),
        }
    }
    for m in 7..=12 {
        match view.route(UnitId(0), market.clone(), m) {
            Known::Is(RouteRead::Gap(g)) => {
                assert_eq!(g.reason, RouteGapReason::Closed);
                assert_eq!(g.season, SeasonMask(0x0FC0));
            }
            other => panic!("month {m}: expected Is(Gap(Closed)), got {other:?}"),
        }
    }
}

#[test]
fn route_search_matches_brute_force() {
    use fforest_core::ids::{AoaId, CellId, Digest32, MarketNodeId, TileId, UnitId};
    use fforest_core::lift::philox::philox4x32_10;
    use fforest_landbase::{
        MarketAttach, NodeCell, RouteEvidence, RouteInputs, UnitAccess, compile_routes,
    };
    use std::collections::BTreeMap;

    let key = [0xBD12_8001, 0x5EED_0001];
    let tile = TileId { y: 0, x: 0 };
    let market = MarketNodeId::new("MILL-A").unwrap();
    let aoa = AoaId(Digest32([0x11; 32]));

    for case in 0u32..2_000 {
        let h = philox4x32_10([case, 0, 0, 0], key);
        // Up to 7 nodes & 11 edges for exhaustive simple-path brute force; lengths 1..=10_000 with
        // many repeated values to provoke frequent equal-distance ties.
        let node_count = 2 + (h[0] % 5) as usize;
        let edge_count = (h[1] % 11) as usize;
        let nodes: Vec<NodeId> = (0..node_count)
            .map(|i| node(&format!("N{i:010}")))
            .collect();
        let mut edges = Vec::with_capacity(edge_count);
        let mut one_way = Vec::new();
        let mut off_property = Vec::new();
        let mut rename_map: BTreeMap<EdgeId, EdgeId> = BTreeMap::new();
        let mut renamed_edges = Vec::with_capacity(edge_count);
        let mut renamed_one_way = Vec::new();

        for ord in 0..edge_count {
            let r = philox4x32_10([case, (ord as u32) + 1, 0, 0], key);
            let from = (r[0] as usize) % node_count;
            let to = (from + 1 + (r[1] as usize) % (node_count - 1)) % node_count;
            let len_mm = if r[2] & 1 == 0 {
                // Frequent ties among small multiples of 500 mm.
                500 * (1 + u64::from(r[2] >> 1) % 4)
            } else {
                1 + u64::from(r[2]) % 10_000
            };
            let id = EdgeId::new(format!("E{ord:010}")).unwrap();
            let renamed_id = EdgeId::new(format!("E{:010}", ord * 7 + 3)).unwrap();
            rename_map.insert(id.clone(), renamed_id.clone());

            let class = match r[3] % 5 {
                0 => RoadClass::Paved,
                1 => RoadClass::AllWeather,
                2 => RoadClass::DryWeather,
                3 => RoadClass::Native,
                _ => RoadClass::Closed,
            };
            let season = SeasonMask(match (r[3] >> 4) % 6 {
                0 => 0,
                1 => 0x003F,
                2 => 0x0FC0,
                3 => 0x0555,
                4 => 1 << ((r[3] >> 8) % 12),
                _ => 0x0FFF,
            });
            let mut row = edge(id.as_str(), nodes[from].as_str(), nodes[to].as_str(), len_mm);
            row.class = class;
            row.season = season;
            let mut rrow = row.clone();
            rrow.id = renamed_id.clone();

            if (r[3] >> 12).is_multiple_of(3) {
                one_way.push(id.clone());
                renamed_one_way.push(renamed_id);
            }
            if (r[3] >> 16) & 1 == 1 {
                off_property.push(id);
            }
            edges.push(row);
            renamed_edges.push(rrow);
        }

        let directed: BTreeSet<EdgeId> = one_way.iter().cloned().collect();
        let net = RoadNetwork::new(&edges, &one_way, &off_property).unwrap();
        let rnet = RoadNetwork::new(&renamed_edges, &renamed_one_way, &[]).unwrap();

        // Deterministic Fisher-Yates shuffle of edges using Philox.
        let mut shuffled = edges.clone();
        for i in (1..shuffled.len()).rev() {
            let sr = philox4x32_10([case, 100 + i as u32, 0, 0], key);
            let j = (sr[0] as usize) % (i + 1);
            shuffled.swap(i, j);
        }
        let snet = RoadNetwork::new(&shuffled, &one_way, &off_property).unwrap();

        let origin = &nodes[0];
        let target = &nodes[node_count - 1];
        for month in 1..=12 {
            let expected = brute_force(&edges, &directed, origin, target, month);
            let actual = searched(&net, origin, target, month);
            assert_eq!(actual, expected, "case {case} month {month}");
            let ractual = searched(&rnet, origin, target, month);
            let rexpected = expected.as_ref().map(|(len, seq)| {
                (*len, seq.iter().map(|e| rename_map[e].clone()).collect())
            });
            assert_eq!(ractual, rexpected, "order-preserving rename case {case} month {month}");
        }

        // Byte-identical compiled tables under edge shuffle.
        let node_cells: Vec<NodeCell> = nodes
            .iter()
            .enumerate()
            .map(|(i, nid)| NodeCell {
                node: nid.clone(),
                cell: CellId {
                    tile,
                    row: 0,
                    col: i as u16,
                },
            })
            .collect();
        let access = [UnitAccess {
            unit: UnitId(0),
            node: origin.clone(),
        }];
        let attach = [MarketAttach {
            node: market.clone(),
            at: target.clone(),
        }];
        let mcells = [(market.clone(), node_cells[node_count - 1].cell)];
        let mk_inputs = || RouteInputs {
            units: &[UnitId(0)],
            access: &access,
            attach: &attach,
            node_cells: &node_cells,
            market_cells: &mcells,
            evidence: RouteEvidence {
                oracle_lane: false,
                transfer_aoa: aoa,
            },
        };
        let t1 = compile_routes(&net, mk_inputs()).unwrap();
        let t2 = compile_routes(&snet, mk_inputs()).unwrap();
        assert_eq!(t1.p8_bytes().unwrap(), t2.p8_bytes().unwrap(), "shuffle case {case}");
    }
}

#[test]
fn season_merge_partition() {
    use fforest_core::ids::{AoaId, CellId, Digest32, MarketNodeId, TileId, UnitId};
    use fforest_core::lift::philox::philox4x32_10;
    use fforest_landbase::{
        MarketAttach, NodeCell, RouteEvidence, RouteInputs, UnitAccess, compile_routes,
    };

    let key = [0xBD12_8002, 0x5EED_0002];
    let tile = TileId { y: 0, x: 0 };
    let market = MarketNodeId::new("MILL-A").unwrap();
    let aoa = AoaId(Digest32([0x22; 32]));

    for case in 0u32..2_000 {
        let h = philox4x32_10([case, 0, 0, 0], key);
        // Exercises full spec envelope: up to 12 nodes and 24 edges, lengths 1..=10_000.
        let node_count = 2 + (h[0] % 11) as usize;
        let edge_count = (h[1] % 25) as usize;
        let nodes: Vec<NodeId> = (0..node_count)
            .map(|i| node(&format!("N{i:010}")))
            .collect();
        let mut edges = Vec::with_capacity(edge_count);
        let mut one_way = Vec::new();
        for ord in 0..edge_count {
            let r = philox4x32_10([case, (ord as u32) + 1, 0, 0], key);
            let from = (r[0] as usize) % node_count;
            let to = (from + 1 + (r[1] as usize) % (node_count - 1)) % node_count;
            let len_mm = 1 + u64::from(r[2]) % 10_000;
            let mut row = edge(
                &format!("E{ord:010}"),
                nodes[from].as_str(),
                nodes[to].as_str(),
                len_mm,
            );
            row.class = match r[3] % 5 {
                0 => RoadClass::Paved,
                1 => RoadClass::AllWeather,
                2 => RoadClass::DryWeather,
                3 => RoadClass::Native,
                _ => RoadClass::Closed,
            };
            row.season = SeasonMask(((r[3] >> 4) as u16) & 0x0FFF);
            if (r[3] >> 18).is_multiple_of(8) {
                row.distance_basis = DistanceBasis::GeodesicEllipsoid;
            }
            if (r[3] >> 22).is_multiple_of(4) {
                one_way.push(row.id.clone());
            }
            edges.push(row);
        }
        let net = RoadNetwork::new(&edges, &one_way, &[]).unwrap();
        let node_cells: Vec<NodeCell> = nodes
            .iter()
            .enumerate()
            .map(|(i, nid)| NodeCell {
                node: nid.clone(),
                cell: CellId {
                    tile,
                    row: 0,
                    col: i as u16,
                },
            })
            .collect();
        let access = [UnitAccess {
            unit: UnitId(0),
            node: nodes[0].clone(),
        }];
        let attach = [MarketAttach {
            node: market.clone(),
            at: nodes[node_count - 1].clone(),
        }];
        let mcells = [(market.clone(), node_cells[node_count - 1].cell)];
        let tables = compile_routes(
            &net,
            RouteInputs {
                units: &[UnitId(0)],
                access: &access,
                attach: &attach,
                node_cells: &node_cells,
                market_cells: &mcells,
                evidence: RouteEvidence {
                    oracle_lane: case.is_multiple_of(2),
                    transfer_aoa: aoa,
                },
            },
        )
        .unwrap();

        let mut covered: u16 = 0;
        for c in tables.claims() {
            assert_ne!(c.season.0, 0, "empty claim season case {case}");
            assert_eq!(covered & c.season.0, 0, "overlap month case {case}");
            covered |= c.season.0;
            let mut sum = 0i128;
            for (rc, q) in &c.class_mix {
                assert_ne!(*rc, RoadClass::Closed);
                sum += q.mantissa;
            }
            assert_eq!(sum, c.distance.mantissa);
        }
        for g in tables.gaps() {
            assert_ne!(g.season.0, 0, "empty gap season case {case}");
            assert_eq!(covered & g.season.0, 0, "overlap gap month case {case}");
            covered |= g.season.0;
        }
        assert_eq!(covered, 0x0FFF, "incomplete season partition case {case}");
    }
}

#[test]
fn route_fixtures_are_canonical_p8() {
    use fforest_core::canonical;

    let fixtures = [
        ("n1.json", include_str!("fixtures/routes/n1.json")),
        ("n1_closed.json", include_str!("fixtures/routes/n1_closed.json")),
        ("n1_season.json", include_str!("fixtures/routes/n1_season.json")),
        ("n2.json", include_str!("fixtures/routes/n2.json")),
        (
            "n1_wrong_cell.json",
            include_str!("fixtures/routes/n1_wrong_cell.json"),
        ),
        ("n1_mixed.json", include_str!("fixtures/routes/n1_mixed.json")),
    ];
    for (name, raw) in fixtures {
        let trimmed = raw.trim().as_bytes();
        let val = canonical::decode(trimmed).unwrap_or_else(|e| panic!("{name}: {e}"));
        assert_eq!(
            canonical::encode(&val).unwrap(),
            trimmed,
            "{name} must be canonical P-8 JSON"
        );
    }
}
