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
